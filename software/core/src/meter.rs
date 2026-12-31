//! Counts the work of a module, in points, by adding a few instructions to it when it is loaded.
//!
//! The count only depends on the instructions that ran: it is the same on every machine and in every engine, unlike a
//! time. Points are added once per straight run of instructions, not once per instruction. A function with several
//! runs adds them up in a local variable, which engines keep in a register, and gives the total when it returns.
//!
//! A function left by an exception loses its points: the same ones everywhere.
//!
//! Each turn of a loop also compares the points with `MOST_POINTS`, so that a game that never ends stops at the same place everywhere.
//! A function that calls itself for ever without a loop is not seen: the hosts also have a limit of time, much longer.

use crate::MOST_POINTS;
use wasm_encoder::{BlockType, Encode, Instruction};
use wasmparser::{Catch, FuncType, FunctionBody, Operator, ValType};

/// Global that holds the points since the host last set it to zero, or `FROZEN` when the game was stopped because of them.
/// A host that starts below zero allows as much more.
pub const POINTS: &str = "__points";

/// Value of the global after a loop that did not end.
pub const FROZEN: i64 = i64::MIN;

/// What the metered functions of a module need to know about it.
#[derive(Default)]
pub struct Meter {
    types: Vec<FuncType>,
    /// Type `[] -> results` made for the function types that have several results.
    blocks: Vec<Option<u32>>,
    /// For each imported function, whether it belongs to the console.
    pub imports: Vec<bool>,
    /// Type of each function defined by the module.
    functions: Vec<u32>,
    /// Index of the global that counts.
    pub global: u32,
}

/// Bytes copied or filled for one point.
const BYTES_PER_POINT_LOG2: i32 = 1;

/// Points of an instruction: about half nanoseconds on the reference machine, a Raspberry Pi CM4.
///
/// These costs come from the trials of `tools/speed` and three complete games, whose real time they follow. Two things cannot be seen
/// here: reading more than 128 KB in any order takes 3 to 9 times longer than counted, and a jump takes longer when the processor cannot
/// guess where it leads. Operations on floats are between those of a real game, about 3, and a chain where each one waits for the last, 5.
fn cost(operator: &Operator, imports: &[bool]) -> u32 {
    use Operator::*;
    match operator {
        // What the console then does is counted by `work.rs`.
        Call { function_index } | ReturnCall { function_index } if imports.get(*function_index as usize) == Some(&true) => 80,
        Nop | Block { .. } | Loop { .. } | End | Else | Drop | Unreachable | TryTable { .. } => 0,
        LocalGet { .. } | LocalSet { .. } | LocalTee { .. } => 0,
        I32Const { .. } | I64Const { .. } | F32Const { .. } | F64Const { .. } | V128Const { .. } | RefNull { .. } | RefFunc { .. } => 0,
        I32DivS | I32DivU | I32RemS | I32RemU | I64DivS | I64DivU | I64RemS | I64RemU => 12,
        F32Div | F64Div | F32x4Div | F64x2Div => 12,
        F32Sqrt | F64Sqrt | F32x4Sqrt | F64x2Sqrt => 26,
        F32Add | F32Sub | F32Mul | F32Min | F32Max | F32Abs | F32Neg | F32Copysign | F32Ceil | F32Floor | F32Trunc | F32Nearest => 4,
        F64Add | F64Sub | F64Mul | F64Min | F64Max | F64Abs | F64Neg | F64Copysign | F64Ceil | F64Floor | F64Trunc | F64Nearest => 4,
        F32Eq | F32Ne | F32Lt | F32Gt | F32Le | F32Ge | F64Eq | F64Ne | F64Lt | F64Gt | F64Le | F64Ge => 4,
        F32ConvertI32S | F32ConvertI32U | F32ConvertI64S | F32ConvertI64U | F32DemoteF64 => 4,
        F64ConvertI32S | F64ConvertI32U | F64ConvertI64S | F64ConvertI64U | F64PromoteF32 => 4,
        I32TruncF32S | I32TruncF32U | I32TruncF64S | I32TruncF64U | I64TruncF32S | I64TruncF32U | I64TruncF64S | I64TruncF64U => 4,
        I32TruncSatF32S | I32TruncSatF32U | I32TruncSatF64S | I32TruncSatF64U => 4,
        I64TruncSatF32S | I64TruncSatF32U | I64TruncSatF64S | I64TruncSatF64U => 4,
        GlobalGet { .. } | GlobalSet { .. } => 12,
        Call { .. } | ReturnCall { .. } => 10,
        CallIndirect { .. } | ReturnCallIndirect { .. } => 14,
        If { .. } | Br { .. } | BrIf { .. } | Return => 2,
        BrTable { .. } => 16,
        MemoryCopy { .. } | MemoryFill { .. } | MemoryInit { .. } => 8,
        MemoryGrow { .. } => 2000,
        I32Load { .. } | I32Load8S { .. } | I32Load8U { .. } | I32Load16S { .. } | I32Load16U { .. } => 2,
        I64Load { .. } | I64Load8S { .. } | I64Load8U { .. } | I64Load16S { .. } | I64Load16U { .. } => 2,
        I64Load32S { .. } | I64Load32U { .. } | F32Load { .. } | F64Load { .. } | V128Load { .. } => 2,
        _ => 1,
    }
}

enum Edit {
    /// Stops the game here, at the beginning of a loop, when it did too much. With `calls`, the points of the functions called count too:
    /// reading the global each time is slower, so other loops compare with what was left when the function began.
    Limit { calls: bool },
    /// Adds points before the instruction.
    Add(u32),
    /// Adds points for a length on the stack: keeps it before the instruction, counts it after.
    Length,
    /// `return` becomes a branch to the end of the body, where the total is given.
    Return(u32),
    /// The function ends by calling another one: gives the total before.
    TailCall,
}

struct Label {
    /// Place of the `Limit` of a loop in the list of edits.
    limit: Option<usize>,
    is_loop: bool,
    /// A branch leads to its end.
    targeted: bool,
    /// Nothing leads to its beginning.
    dead: bool,
}

/// Finds where points must be added, with the offset of each instruction concerned.
fn edits(body: &FunctionBody, imports: &[bool]) -> Result<Vec<(usize, Edit)>, wasmparser::BinaryReaderError> {
    let mut edits = Vec::new();
    let mut labels = vec![Label { limit: None, is_loop: false, targeted: true, dead: false }];
    let mut dead = false;
    let mut pending = 0u32;
    // The last instruction began a loop.
    let mut entered = false;
    let mut reader = body.get_operators_reader()?;
    while !reader.eof() {
        let (operator, offset) = reader.read_with_offset()?;
        let offset = offset as usize;
        if std::mem::take(&mut entered) {
            labels.last_mut().expect("the loop").limit = Some(edits.len());
            edits.push((offset, Edit::Limit { calls: false }));
        }
        if matches!(operator, Operator::Call { .. } | Operator::CallIndirect { .. }) {
            for limit in labels.iter().filter_map(|label| label.limit) {
                edits[limit].1 = Edit::Limit { calls: true };
            }
        }
        if !dead {
            pending = pending.saturating_add(cost(&operator, imports));
        }
        let mut target = |depth: u32| {
            let index = labels.len() - 1 - depth as usize;
            labels[index].targeted |= !labels[index].is_loop;
        };
        // Whether another path may join or leave here: the points of this one must be added before.
        let mut leaves = false;
        let mut ends = false;
        match &operator {
            Operator::Block { .. } => labels.push(Label { limit: None, is_loop: false, targeted: false, dead }),
            Operator::TryTable { try_table } => {
                for catch in &try_table.catches {
                    match catch {
                        Catch::One { label, .. } | Catch::OneRef { label, .. } | Catch::All { label } | Catch::AllRef { label } => target(*label),
                    }
                }
                labels.push(Label { limit: None, is_loop: false, targeted: false, dead });
            }
            Operator::Loop { .. } => {
                leaves = true;
                entered = !dead;
                labels.push(Label { limit: None, is_loop: true, targeted: false, dead });
            }
            Operator::If { .. } => {
                leaves = true;
                // Both sides join at its end.
                labels.push(Label { limit: None, is_loop: false, targeted: true, dead });
            }
            Operator::Else => {
                leaves = true;
            }
            Operator::End => {
                let label = labels.last().expect("the module is valid");
                leaves = label.targeted;
            }
            Operator::Br { relative_depth } => {
                target(*relative_depth);
                (leaves, ends) = (true, true);
            }
            Operator::BrIf { relative_depth } => {
                target(*relative_depth);
                leaves = true;
            }
            Operator::BrTable { targets } => {
                target(targets.default());
                for depth in targets.targets() {
                    target(depth?);
                }
                (leaves, ends) = (true, true);
            }
            Operator::Return | Operator::ReturnCall { .. } | Operator::ReturnCallIndirect { .. } | Operator::Throw { .. } | Operator::ThrowRef | Operator::Unreachable => {
                (leaves, ends) = (true, true);
            }
            _ => {}
        }
        if leaves && pending > 0 {
            edits.push((offset, Edit::Add(pending)));
            pending = 0;
        }
        if !dead {
            match &operator {
                Operator::MemoryCopy { .. } | Operator::MemoryFill { .. } | Operator::MemoryInit { .. } => edits.push((offset, Edit::Length)),
                Operator::ReturnCall { .. } | Operator::ReturnCallIndirect { .. } => edits.push((offset, Edit::TailCall)),
                _ => {}
            }
        }
        match &operator {
            // Even in dead code: the branch must stay inside of the body.
            Operator::Return => edits.push((offset, Edit::Return(labels.len() as u32 - 1))),
            Operator::Else => dead = labels.last().expect("the module is valid").dead,
            Operator::End => {
                let label = labels.pop().expect("the module is valid");
                dead = label.dead || dead && !label.targeted;
            }
            _ => dead |= ends,
        }
    }
    Ok(edits)
}

fn write(out: &mut Vec<u8>, instructions: &[Instruction]) {
    for instruction in instructions {
        instruction.encode(out);
    }
}

impl Meter {
    /// Reads the types. Returns those to add after them, and their number.
    pub fn read_types(&mut self, types: impl Iterator<Item = wasmparser::Result<FuncType>>) -> wasmparser::Result<(u32, Vec<u8>)> {
        self.types = types.collect::<Result<_, _>>()?;
        let mut added = wasm_encoder::TypeSection::new();
        for ty in &self.types {
            let several = ty.results().len() > 1;
            self.blocks.push(several.then(|| self.types.len() as u32 + added.len()));
            if several {
                added.ty().function([], ty.results().iter().map(|ty| encoded(*ty)));
            }
        }
        let mut section = Vec::new();
        added.encode(&mut section);
        Ok((added.len(), without_header(&section).to_vec()))
    }

    pub fn read_function(&mut self, ty: u32) {
        self.functions.push(ty);
    }

    /// The global to add after those of the module, as written in a section.
    pub const GLOBAL: [u8; 5] = [0x7e, 0x01, 0x42, 0x00, 0x0b];

    fn give(&self, out: &mut Vec<u8>, points: Instruction) {
        write(out, &[Instruction::GlobalGet(self.global), points, Instruction::I64Add, Instruction::GlobalSet(self.global)]);
    }

    /// The body of a function, with its points counted. `module` is what the offsets of the body refer to.
    pub fn body(&self, position: usize, body: &FunctionBody, module: &[u8]) -> Result<Vec<u8>, wasmparser::BinaryReaderError> {
        let edits = edits(body, &self.imports)?;
        let all = body.range();
        let start = body.get_operators_reader()?.original_position() as usize;
        let (first, end) = (all.start as usize, all.end as usize);
        let mut out = Vec::with_capacity((end - first) * 5 / 4 + 32);
        // Straight functions, often the smallest ones: no local.
        if let [] | [(_, Edit::Add(_))] = edits[..] {
            let Some((offset, Edit::Add(points))) = edits.first() else { return Ok(module[first..end].to_vec()) };
            out.extend(&module[first..*offset]);
            self.give(&mut out, Instruction::I64Const(i64::from(*points)));
            out.extend(&module[*offset..end]);
            return Ok(out);
        }
        let ty = &self.types[self.functions[position] as usize];
        let mut locals = body.get_locals_reader()?;
        let groups = locals.get_count();
        let mut total = ty.params().len() as u32;
        let groups_start = locals.original_position() as usize;
        for _ in 0..groups {
            total += locals.read()?.0;
        }
        (groups + 2).encode(&mut out);
        out.extend(&module[groups_start..start]);
        for (count, ty) in [(2u32, wasm_encoder::ValType::I64), (1, wasm_encoder::ValType::I32)] {
            count.encode(&mut out);
            ty.encode(&mut out);
        }
        let (points, left, length) = (total, total + 1, total + 2);
        let add = |out: &mut Vec<u8>, added: &[Instruction]| {
            write(out, &[Instruction::LocalGet(points)]);
            write(out, added);
            write(out, &[Instruction::I64Add, Instruction::LocalSet(points)]);
        };
        let results = ty.results();
        let block = match (results, self.blocks[self.functions[position] as usize]) {
            ([], _) => BlockType::Empty,
            ([one], _) => BlockType::Result(encoded(*one)),
            (_, ty) => BlockType::FunctionType(ty.expect("made for several results")),
        };
        if edits.iter().any(|(_, edit)| matches!(edit, Edit::Limit { calls: false })) {
            let most = Instruction::I64Const(MOST_POINTS as i64);
            write(&mut out, &[most, Instruction::GlobalGet(self.global), Instruction::I64Sub, Instruction::LocalSet(left)]);
        }
        // Branches out of the function now lead to the end of this block.
        write(&mut out, &[Instruction::Block(block)]);
        let mut copied = start;
        let mut reader = body.get_operators_reader()?;
        for (offset, edit) in edits {
            out.extend(&module[copied..offset]);
            copied = offset;
            match edit {
                Edit::Limit { calls } => {
                    write(&mut out, &[Instruction::LocalGet(points)]);
                    if calls {
                        write(&mut out, &[Instruction::GlobalGet(self.global), Instruction::I64Add, Instruction::I64Const(MOST_POINTS as i64)]);
                    } else {
                        write(&mut out, &[Instruction::LocalGet(left)]);
                    }
                    let stop = [Instruction::I64Const(FROZEN), Instruction::GlobalSet(self.global), Instruction::Unreachable, Instruction::End];
                    write(&mut out, &[Instruction::I64GtS, Instruction::If(BlockType::Empty)]);
                    write(&mut out, &stop);
                }
                Edit::Add(count) => add(&mut out, &[Instruction::I64Const(i64::from(count))]),
                Edit::TailCall => self.give(&mut out, Instruction::LocalGet(points)),
                Edit::Return(depth) => {
                    write(&mut out, &[Instruction::Br(depth)]);
                    copied += 1;
                }
                Edit::Length => {
                    write(&mut out, &[Instruction::LocalTee(length)]);
                    while (reader.original_position() as usize) <= offset {
                        reader.read()?;
                    }
                    copied = reader.original_position() as usize;
                    out.extend(&module[offset..copied]);
                    let shift = Instruction::I32Const(BYTES_PER_POINT_LOG2);
                    add(&mut out, &[Instruction::LocalGet(length), shift, Instruction::I32ShrU, Instruction::I64ExtendI32U]);
                }
            }
        }
        out.extend(&module[copied..end]);
        self.give(&mut out, Instruction::LocalGet(points));
        write(&mut out, &[Instruction::End]);
        Ok(out)
    }
}

fn encoded(ty: ValType) -> wasm_encoder::ValType {
    use wasm_encoder::{AbstractHeapType, HeapType, RefType};
    match ty {
        ValType::I32 => wasm_encoder::ValType::I32,
        ValType::I64 => wasm_encoder::ValType::I64,
        ValType::F32 => wasm_encoder::ValType::F32,
        ValType::F64 => wasm_encoder::ValType::F64,
        ValType::V128 => wasm_encoder::ValType::V128,
        ValType::Ref(ty) => {
            let kind = match ty {
                ty if ty.is_func_ref() => AbstractHeapType::Func,
                ty if ty.is_extern_ref() => AbstractHeapType::Extern,
                _ => AbstractHeapType::Exn,
            };
            wasm_encoder::ValType::Ref(RefType { nullable: ty.is_nullable(), heap_type: HeapType::Abstract { shared: false, ty: kind } })
        }
    }
}

/// Reads a number written as in a section, and returns what follows.
fn number(bytes: &[u8]) -> (u32, &[u8]) {
    let mut value = 0;
    for (index, byte) in bytes.iter().enumerate() {
        value |= u32::from(byte & 0x7f) << (7 * index);
        if byte & 0x80 == 0 {
            return (value, &bytes[index + 1..]);
        }
    }
    (value, &[])
}

/// The entries of an encoded section, without its size and their number.
fn without_header(section: &[u8]) -> &[u8] {
    number(number(section).1).1
}

/// The data of a section, with more entries at the end.
pub fn extended(data: &[u8], count: u32, entries: &[u8]) -> Vec<u8> {
    let (known, rest) = number(data);
    let mut out = Vec::with_capacity(data.len() + entries.len() + 1);
    (known + count).encode(&mut out);
    out.extend(rest);
    out.extend(entries);
    out
}
