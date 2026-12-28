//! Checks a cartridge and prepares it before a host runs it.
//!
//! The rules exist for two promises: identical results everywhere, and save
//! states that contain everything. A cartridge that could break them is refused.

use wasm_encoder::{ExportKind, ExportSection, Module, RawSection};
use wasmparser::{ExternalKind, Operator, Parser, Payload, TypeRef, ValType, Validator, WasmFeatures};

/// 16 MB, in pages of 64 KB.
pub const MAX_MEMORY_PAGES: u64 = 256;
/// Mutable globals are exported under this prefix, so that hosts can save them.
pub const STATE_GLOBAL: &str = "__state_global_";

pub struct Prepared {
    pub wasm: Vec<u8>,
    /// Types of the mutable globals, in export order.
    pub globals: Vec<ValType>,
}

fn features() -> WasmFeatures {
    // No threads, relaxed SIMD, GC, memory64 or multiple memories.
    WasmFeatures::WASM2 | WasmFeatures::TAIL_CALL | WasmFeatures::EXTENDED_CONST | WasmFeatures::EXCEPTIONS
}

pub fn prepare(cart: &[u8]) -> Result<Prepared, String> {
    Validator::new_with_features(features())
        .validate_all(cart)
        .map_err(|e| format!("this cartridge is not supported: {}", e.message()))?;
    let mut module = Module::new();
    let mut globals = Vec::new();
    let mut state = Vec::new();
    let mut exported = false;
    for payload in Parser::new(0).parse_all(cart) {
        let payload = payload.map_err(|e| e.to_string())?;
        match &payload {
            Payload::ImportSection(imports) => {
                for import in imports.clone().into_imports() {
                    let import = import.map_err(|e| e.to_string())?;
                    if !matches!(import.ty, TypeRef::Func(_)) {
                        return Err(format!("import \"{}.{}\": only functions can be imported", import.module, import.name));
                    }
                }
            }
            Payload::MemorySection(memories) => {
                for memory in memories.clone() {
                    let memory = memory.map_err(|e| e.to_string())?;
                    if memory.initial > MAX_MEMORY_PAGES {
                        return Err(format!("the cartridge needs {} KB of memory, the limit is {} KB", memory.initial * 64, MAX_MEMORY_PAGES * 64));
                    }
                    // The engine then enforces the limit by itself.
                    let mut section = wasm_encoder::MemorySection::new();
                    section.memory(wasm_encoder::MemoryType {
                        minimum: memory.initial,
                        maximum: Some(memory.maximum.unwrap_or(MAX_MEMORY_PAGES).min(MAX_MEMORY_PAGES)),
                        memory64: false,
                        shared: false,
                        page_size_log2: None,
                    });
                    module.section(&section);
                }
                continue;
            }
            Payload::GlobalSection(section) => {
                for (index, global) in section.clone().into_iter().enumerate() {
                    let ty = global.map_err(|e| e.to_string())?.ty;
                    if ty.mutable {
                        if !matches!(ty.content_type, ValType::I32 | ValType::I64 | ValType::F32 | ValType::F64) {
                            return Err(format!("mutable global {index} has a type that save states cannot hold"));
                        }
                        state.push(index as u32);
                        globals.push(ty.content_type);
                    }
                }
            }
            Payload::ExportSection(section) => {
                let mut exports = ExportSection::new();
                for export in section.clone() {
                    let export = export.map_err(|e| e.to_string())?;
                    let kind = match export.kind {
                        ExternalKind::Func | ExternalKind::FuncExact => ExportKind::Func,
                        ExternalKind::Table => ExportKind::Table,
                        ExternalKind::Memory => ExportKind::Memory,
                        ExternalKind::Global => ExportKind::Global,
                        ExternalKind::Tag => ExportKind::Tag,
                    };
                    if export.name.starts_with(STATE_GLOBAL) {
                        return Err(format!("export \"{}\" is reserved", export.name));
                    }
                    exports.export(export.name, kind, export.index);
                }
                for (position, index) in state.iter().enumerate() {
                    exports.export(&format!("{STATE_GLOBAL}{position}"), ExportKind::Global, *index);
                }
                module.section(&exports);
                exported = true;
                continue;
            }
            Payload::CodeSectionEntry(body) => {
                let mut reader = body.get_operators_reader().map_err(|e| e.to_string())?;
                while !reader.eof() {
                    let operator = reader.read().map_err(|e| e.to_string())?;
                    // Tables and dropped segments are invisible to hosts: they must never change.
                    if matches!(
                        operator,
                        Operator::TableSet { .. } | Operator::TableGrow { .. } | Operator::TableFill { .. }
                            | Operator::TableCopy { .. } | Operator::TableInit { .. }
                            | Operator::ElemDrop { .. } | Operator::DataDrop { .. }
                    ) {
                        return Err("the cartridge changes a table or drops a segment, which save states cannot hold".into());
                    }
                }
            }
            _ => {}
        }
        if let Some((id, range)) = payload.as_section() {
            module.section(&RawSection { id, data: &cart[range.start as usize..range.end as usize] });
        }
    }
    if !exported {
        return Err("the cartridge does not export \"init\" and \"update\"".into());
    }
    Ok(Prepared { wasm: module.finish(), globals })
}

#[cfg(test)]
mod tests {
    use super::*;
    use wasm_encoder::{
        CodeSection, ConstExpr, EntityType, Function, FunctionSection, GlobalSection, GlobalType, ImportSection,
        Instruction, MemorySection, MemoryType, RefType, TableSection, TableType, TypeSection, ValType as Type,
    };

    #[derive(Default)]
    struct Cart {
        import: Option<EntityType>,
        pages: u64,
        shared: bool,
        global: Option<Type>,
        body: Vec<Instruction<'static>>,
        export: Option<&'static str>,
    }

    fn check(cart: Cart) -> Result<Prepared, String> {
        let mut module = Module::new();
        let mut types = TypeSection::new();
        types.ty().function([], []);
        module.section(&types);
        if let Some(ty) = cart.import {
            module.section(ImportSection::new().import("console_v0", "thing", ty));
        }
        module.section(FunctionSection::new().function(0));
        module.section(TableSection::new().table(TableType {
            element_type: RefType::FUNCREF, table64: false, minimum: 1, maximum: None, shared: false,
        }));
        module.section(MemorySection::new().memory(MemoryType {
            minimum: cart.pages, maximum: cart.shared.then_some(cart.pages), memory64: false, shared: cart.shared, page_size_log2: None,
        }));
        if let Some(val_type) = cart.global {
            let value = if val_type == Type::V128 { ConstExpr::v128_const(0) } else { ConstExpr::i32_const(0) };
            module.section(GlobalSection::new().global(GlobalType { val_type, mutable: true, shared: false }, &value));
        }
        module.section(ExportSection::new().export(cart.export.unwrap_or("init"), ExportKind::Func, 0));
        let mut function = Function::new([]);
        for instruction in &cart.body {
            function.instruction(instruction);
        }
        function.instruction(&Instruction::End);
        module.section(CodeSection::new().function(&function));
        prepare(&module.finish())
    }

    fn refusal(cart: Cart) -> String {
        check(cart).err().expect("this cartridge must be refused")
    }

    #[test]
    fn a_plain_cartridge_is_accepted_and_its_globals_exported() {
        let prepared = check(Cart { pages: 256, global: Some(Type::I32), ..Default::default() }).unwrap();
        assert_eq!(prepared.globals, [ValType::I32]);
        // The result is itself refused, because the reserved names are taken.
        assert!(prepare(&prepared.wasm).err().unwrap().contains("reserved"));
    }

    #[test]
    fn simd_is_accepted() {
        let body = vec![Instruction::V128Const(1), Instruction::Drop];
        assert!(check(Cart { body, ..Default::default() }).is_ok());
    }

    #[test]
    fn cartridges_that_break_the_promises_are_refused() {
        assert!(refusal(Cart { pages: 257, ..Default::default() }).contains("limit is 16384 KB"));
        assert!(refusal(Cart { pages: 1, shared: true, ..Default::default() }).contains("threads"));
        assert!(refusal(Cart { global: Some(Type::V128), ..Default::default() }).contains("save states"));
        assert!(refusal(Cart { export: Some("__state_global_0"), ..Default::default() }).contains("reserved"));
        let memory = MemoryType { minimum: 1, maximum: None, memory64: false, shared: false, page_size_log2: None };
        assert!(prepare(b"not wasm").is_err());
        let mut module = Module::new();
        module.section(ImportSection::new().import("console_v0", "memory", EntityType::Memory(memory)));
        assert!(prepare(&module.finish()).err().unwrap().contains("only functions"));
        use wasm_encoder::HeapType::Abstract;
        let func = Abstract { shared: false, ty: wasm_encoder::AbstractHeapType::Func };
        let body = vec![Instruction::I32Const(0), Instruction::RefNull(func), Instruction::TableSet(0)];
        assert!(refusal(Cart { body, ..Default::default() }).contains("changes a table"));
    }
}
