//! Checks a cartridge and prepares it before a host runs it.
//!
//! The rules exist for two promises: identical results everywhere, and save
//! states that contain everything. A cartridge that could break them is refused.

use crate::{contract::{self, ABI}, meter::{Meter, POINTS, extended}, sections::{LIBRARY_PREFIX, packed}};
use wasm_encoder::{ExportKind, ExportSection, Module, RawSection};
use wasmparser::{ExternalKind, Operator, Parser, Payload, TypeRef, ValType, Validator, WasmFeatures};

/// 16 MB, in pages of 64 KB.
pub const MAX_MEMORY_PAGES: u64 = 256;
/// Mutable globals are exported under this prefix, so that hosts can save them.
pub const STATE_GLOBAL: &str = "__state_global_";

/// A module ready to run: a library, or the cartridge itself.
pub struct Prepared {
    /// Empty for the cartridge.
    pub name: String,
    pub wasm: Vec<u8>,
    /// Largest memory, in pages.
    pages: u64,
    /// Types of the mutable globals, in export order.
    pub globals: Vec<ValType>,
}

fn features() -> WasmFeatures {
    // No threads, relaxed SIMD, GC, memory64 or multiple memories.
    WasmFeatures::WASM2 | WasmFeatures::TAIL_CALL | WasmFeatures::EXTENDED_CONST | WasmFeatures::EXCEPTIONS
}

/// Prepares the libraries packed in the cartridge, then the cartridge itself, which comes last.
/// All of them share the memory limit. `counted` adds the instructions that count their work, see `meter.rs`.
pub fn prepare(cart: &[u8], counted: bool) -> Result<Vec<Prepared>, String> {
    let mut modules: Vec<Prepared> = Vec::new();
    let mut free = MAX_MEMORY_PAGES;
    for (name, wasm) in packed(cart, LIBRARY_PREFIX) {
        if modules.iter().any(|m| m.name == name) {
            return Err(format!("library \"{name}\" is packed twice"));
        }
        let library = prepare_module(wasm, name, &[], free, counted).map_err(|e| format!("library \"{name}\": {e}"))?;
        free -= library.pages;
        modules.push(library);
    }
    let libraries: Vec<&str> = modules.iter().map(|m| m.name.as_str()).collect();
    let cart = prepare_module(cart, "", &libraries, free, counted)?;
    modules.push(cart);
    Ok(modules)
}

/// The same program without the files that it carries: two games made with the same engine then have the same bytes.
pub fn without_files(wasm: &[u8]) -> Result<Vec<u8>, String> {
    let mut module = Module::new();
    for payload in Parser::new(0).parse_all(wasm) {
        let payload = payload.map_err(|e| e.to_string())?;
        // The names of the functions are in the messages about a mistake.
        if matches!(&payload, Payload::CustomSection(section) if section.name() != "name") {
            continue;
        }
        if let Some((id, range)) = payload.as_section() {
            module.section(&RawSection { id, data: &wasm[range.start as usize..range.end as usize] });
        }
    }
    Ok(module.finish())
}

/// A library memory only grows up to the maximum that it declares. The cartridge gets the rest.
/// `libraries` are the only modules that this one can import from, beside the console.
fn prepare_module(cart: &[u8], name: &str, libraries: &[&str], limit: u64, counted: bool) -> Result<Prepared, String> {
    let mut pages = 0;
    Validator::new_with_features(features())
        .validate_all(cart)
        .map_err(|e| format!("this cartridge is not supported: {}", e.message()))?;
    let mut module = Module::new();
    let mut globals = Vec::new();
    let mut state = Vec::new();
    let mut exported = false;
    let mut meter = Meter::default();
    let mut has_globals = false;
    let mut code = wasm_encoder::CodeSection::new();
    let mut bodies = 0;
    let mut types = Vec::new();
    for payload in Parser::new(0).parse_all(cart) {
        let payload = payload.map_err(|e| e.to_string())?;
        let data = |range: &std::ops::Range<u64>| &cart[range.start as usize..range.end as usize];
        if let Payload::TypeSection(section) = &payload {
            types = section.clone().into_iter_err_on_gc_types().collect::<Result<Vec<_>, _>>().map_err(|e| e.to_string())?;
        }
        match &payload {
            Payload::TypeSection(section) if counted => {
                let (count, types) = meter.read_types(section.clone().into_iter_err_on_gc_types()).map_err(|e| e.to_string())?;
                module.section(&RawSection { id: 1, data: &extended(data(&section.range()), count, &types) });
                continue;
            }
            Payload::FunctionSection(section) => {
                for ty in section.clone() {
                    meter.read_function(ty.map_err(|e| e.to_string())?);
                }
            }
            // Its offsets would be wrong, and it only helps engines.
            Payload::CustomSection(section) if counted && section.name().starts_with("metadata.code.") => continue,
            Payload::ImportSection(imports) => {
                for import in imports.clone().into_imports() {
                    let import = import.map_err(|e| e.to_string())?;
                    let TypeRef::Func(ty) = import.ty else {
                        return Err(format!("import \"{}.{}\": only functions can be imported", import.module, import.name));
                    };
                    if import.module == ABI {
                        contract::check(import.name, &types[ty as usize])?;
                    } else if !libraries.contains(&import.module) {
                        return Err(format!("the cartridge needs \"{}.{}\", which this console does not provide", import.module, import.name));
                    }
                    meter.imports.push(import.module == ABI);
                }
            }
            Payload::MemorySection(memories) => {
                for memory in memories.clone() {
                    let memory = memory.map_err(|e| e.to_string())?;
                    let wanted = if name.is_empty() { limit } else { memory.initial };
                    pages = memory.maximum.unwrap_or(wanted).min(limit);
                    if memory.initial > limit {
                        return Err(format!("{} KB of memory needed, the limit is {} KB", memory.initial * 64, limit * 64));
                    }
                    // The engine then enforces the limit by itself.
                    let mut section = wasm_encoder::MemorySection::new();
                    section.memory(wasm_encoder::MemoryType {
                        minimum: memory.initial,
                        maximum: Some(pages),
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
                if counted {
                    has_globals = true;
                    meter.global = section.count();
                    module.section(&RawSection { id: 6, data: &extended(data(&section.range()), 1, &Meter::GLOBAL) });
                    continue;
                }
            }
            Payload::ExportSection(section) => {
                if counted && !has_globals {
                    module.section(&RawSection { id: 6, data: &extended(&[0], 1, &Meter::GLOBAL) });
                }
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
                    if export.name.starts_with(STATE_GLOBAL) || export.name == POINTS {
                        return Err(format!("export \"{}\" is reserved", export.name));
                    }
                    exports.export(export.name, kind, export.index);
                }
                for (position, index) in state.iter().enumerate() {
                    exports.export(&format!("{STATE_GLOBAL}{position}"), ExportKind::Global, *index);
                }
                if counted {
                    exports.export(POINTS, ExportKind::Global, meter.global);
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
        if counted {
            match &payload {
                Payload::CodeSectionStart { count, .. } if *count > 0 => {
                    bodies = *count;
                    continue;
                }
                Payload::CodeSectionEntry(body) => {
                    code.raw(&meter.body(code.len() as usize, body, cart).map_err(|e| e.to_string())?);
                    if code.len() == bodies {
                        module.section(&code);
                    }
                    continue;
                }
                _ => {}
            }
        }
        if let Some((id, range)) = payload.as_section() {
            module.section(&RawSection { id, data: &cart[range.start as usize..range.end as usize] });
        }
    }
    if !exported {
        return Err("nothing is exported: a cartridge exports \"init\", \"update\" and \"memory\"".into());
    }
    Ok(Prepared { name: name.to_owned(), wasm: module.finish(), globals, pages })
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
        prepare(&encode(cart), true).map(|mut modules| modules.remove(0))
    }

    fn encode(cart: Cart) -> Vec<u8> {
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
        module.finish()
    }

    fn refusal(cart: Cart) -> String {
        check(cart).err().expect("this cartridge must be refused")
    }

    #[test]
    fn files_do_not_change_the_program() {
        let plain = encode(Cart { pages: 1, ..Default::default() });
        let with = |name: &str| {
            let mut wasm = plain.clone();
            let mut section = vec![name.len() as u8];
            section.extend(name.bytes().chain(*b"content"));
            wasm.extend([0, section.len() as u8]);
            wasm.extend(section);
            wasm
        };
        assert_eq!(without_files(&plain).unwrap(), plain);
        assert_eq!(without_files(&with("res:cart.txt")).unwrap(), plain);
        assert_eq!(without_files(&with("name")).unwrap(), with("name"));
        assert!(without_files(b"nothing").is_err());
    }

    #[test]
    fn a_plain_cartridge_is_accepted_and_its_globals_exported() {
        let prepared = check(Cart { pages: 256, global: Some(Type::I32), ..Default::default() }).unwrap();
        assert_eq!(prepared.globals, [ValType::I32]);
        // The result is itself refused, because the reserved names are taken.
        assert!(prepare(&prepared.wasm, true).err().unwrap().contains("reserved"));
    }

    #[test]
    fn libraries_come_first_and_share_the_memory_limit() {
        let with = |pages, library: Cart| {
            let mut cart = encode(Cart { pages, ..Default::default() });
            let data = encode(library);
            let mut module = Vec::from(&cart[..8]);
            let mut section = Vec::new();
            wasm_encoder::Encode::encode(&wasm_encoder::CustomSection { name: "lib:voxel".into(), data: (&data).into() }, &mut section);
            module.push(0);
            module.append(&mut section);
            module.extend(cart.drain(8..));
            prepare(&module, true)
        };
        let modules = with(100, Cart { pages: 6, ..Default::default() }).unwrap();
        assert_eq!(modules.iter().map(|m| (m.name.as_str(), m.pages)).collect::<Vec<_>>(), [("voxel", 6), ("", 250)]);
        assert!(with(251, Cart { pages: 6, ..Default::default() }).err().unwrap().contains("the limit is 16000 KB"));
        assert!(with(1, Cart { pages: 1, shared: true, ..Default::default() }).err().unwrap().starts_with("library \"voxel\": "));
    }

    #[test]
    fn only_the_console_and_the_packed_libraries_can_be_imported() {
        let importing_one = |from: &str, function: &str| {
            let mut module = Module::new();
            let mut types = TypeSection::new();
            types.ty().function([], []);
            module.section(&types);
            module.section(ImportSection::new().import(from, function, EntityType::Function(0)));
            module.section(ExportSection::new().export("init", ExportKind::Func, 0));
            module.finish()
        };
        let importing = |from: &str| importing_one(from, "stop_music");
        let with_library = |from: &str, library: &[u8]| {
            let mut wasm = importing(from);
            let mut section = Vec::new();
            wasm_encoder::Encode::encode(&wasm_encoder::CustomSection { name: "lib:voxel".into(), data: library.into() }, &mut section);
            wasm.push(0);
            wasm.append(&mut section);
            prepare(&wasm, true).map(|modules| modules.len())
        };
        let refused = |function: &str| prepare(&importing_one(ABI, function), true).err().unwrap();
        let plain = importing(ABI);
        assert!(prepare(&plain, true).is_ok());
        assert_eq!(with_library("voxel", &plain), Ok(2));
        // The objects of JavaScript answer to these names in a page.
        for from in ["voxel", "console_v9", "toString", "constructor", "__proto__", ""] {
            assert!(prepare(&importing(from), true).err().unwrap().contains("does not provide"), "{from}");
        }
        // No function of the console has these names, or this one has other numbers.
        assert_eq!(refused("fly"), "the cartridge needs \"console_v0.fly\", which this console does not provide");
        assert!(refused("sprite").ends_with("it was removed in Fablecart 0.3.0, build the game again with a newer console"));
        assert!(refused("clear").contains("\"console_v0.clear\" with other numbers"));
        // A library only sees the console.
        assert!(with_library("voxel", &importing("voxel")).unwrap_err().starts_with("library \"voxel\": "));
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
        assert!(prepare(b"not wasm", true).is_err());
        let mut module = Module::new();
        module.section(ImportSection::new().import("console_v0", "memory", EntityType::Memory(memory)));
        assert!(prepare(&module.finish(), true).err().unwrap().contains("only functions"));
        use wasm_encoder::HeapType::Abstract;
        let func = Abstract { shared: false, ty: wasm_encoder::AbstractHeapType::Func };
        let body = vec![Instruction::I32Const(0), Instruction::RefNull(func), Instruction::TableSet(0)];
        assert!(refusal(Cart { body, ..Default::default() }).contains("changes a table"));
    }
}
