//! The points added by the console are compared with those that wasmtime counts by itself, with the same costs.

use native::machine::Machine;
use console_core::{FUNCTIONS, POINTS, prepare};
use wasmtime::{Config, Engine, Instance, Module, OperatorCost, Store, Val};

/// Every way to leave a run of instructions, in functions called by `update` with several numbers.
const MODULE: &str = r#"(module
  (memory (export "memory") 2)
  (global $calls (mut i32) (i32.const 0))
  (table funcref (elem $straight $loops))
  (type $one (func (param i32) (result i32)))
  (func (export "init"))
  (func $empty)
  (func $straight (param i32) (result i32) (i32.add (i32.mul (local.get 0) (i32.const 3)) (i32.const 1)))
  (func $loops (param $n i32) (result i32) (local $i i32) (local $sum i64)
    (loop $again
      (local.set $sum (i64.add (local.get $sum) (i64.extend_i32_u (i32.rem_u (local.get $i) (i32.const 7)))))
      (br_if $again (i32.lt_u (local.tee $i (i32.add (local.get $i) (i32.const 1))) (local.get $n))))
    (i32.wrap_i64 (local.get $sum)))
  (func $early (param $n i32) (result i32)
    (if (i32.eqz (local.get $n)) (then (return (i32.const 5))))
    (block $out
      (br_if $out (i32.gt_u (local.get $n) (i32.const 10)))
      (loop $again
        (local.set $n (i32.sub (local.get $n) (i32.const 1)))
        (br_if 2 (i32.const 7) (i32.eq (local.get $n) (i32.const 3)))
        (drop)
        (br_if $out (i32.eqz (local.get $n)))
        (br $again))
      (unreachable))
    (i32.add (local.get $n) (i32.const 2)))
  (func $switch (param $n i32) (result i32)
    (block $c (block $b (block $a
      (br_table $a $b $c (local.get $n)))
      (return (call $straight (i32.const 1))))
      (br 1 (i32.mul (i32.const 2) (i32.const 4))))
    (if (result i32) (i32.and (local.get $n) (i32.const 1))
      (then (i32.popcnt (local.get $n)))
      (else (i32.clz (i32.ctz (local.get $n))))))
  (func $pair (param $n i32) (result i32 i64)
    (if (local.get $n) (then (return (i32.add (local.get $n) (local.get $n)) (i64.const 1))))
    (i32.const 4) (i64.div_u (i64.const 100) (i64.const 7)))
  (func $recursive (param $n i32) (result i32)
    (if (result i32) (i32.eqz (local.get $n)) (then (i32.const 0))
      (else (i32.add (i32.const 1) (call $recursive (i32.sub (local.get $n) (i32.const 1)))))))
  (func $tail (param $n i32) (result i32)
    (if (i32.eqz (local.get $n)) (then (return_call $straight (i32.const 9))))
    (return_call $tail (i32.sub (local.get $n) (i32.const 1))))
  (func $copies (param $n i32)
    (if (local.get $n) (then
      (memory.fill (i32.const 0) (i32.const 1) (i32.mul (local.get $n) (i32.const 100)))
      (memory.copy (i32.const 5000) (i32.const 0) (i32.mul (local.get $n) (i32.const 33))))))
  (func (export "update") (param $n i32)
    (global.set $calls (i32.add (global.get $calls) (i32.const 1)))
    (call $empty)
    (drop (call $straight (local.get $n)))
    (drop (call $loops (local.get $n)))
    (drop (call $early (local.get $n)))
    (drop (call $switch (local.get $n)))
    (call $pair (local.get $n)) (drop) (drop)
    (drop (call $recursive (local.get $n)))
    (drop (call $tail (local.get $n)))
    (call $copies (local.get $n))
    (drop (call_indirect (type $one) (local.get $n) (i32.and (local.get $n) (i32.const 1))))))"#;

/// The same costs as `cost` in `meter.rs`.
fn costs() -> OperatorCost {
    let mut costs = OperatorCost::new();
    macro_rules! set { ($value:expr, $($name:ident)*) => { $(costs.$name = $value;)* } }
    set!(0, Nop Block Loop End Else Drop Unreachable TryTable LocalGet LocalSet LocalTee I32Const I64Const F32Const F64Const);
    set!(12, I32DivS I32DivU I32RemS I32RemU I64DivS I64DivU I64RemS I64RemU F32Div F64Div GlobalGet GlobalSet);
    set!(26, F32Sqrt F64Sqrt);
    // One less than ours: wasmtime counts one more when a function begins.
    set!(9, Call ReturnCall);
    set!(13, CallIndirect ReturnCallIndirect);
    set!(8, MemoryCopy MemoryFill MemoryInit);
    set!(2, Return If Br BrIf);
    set!(16, BrTable);
    // Lengths are added by the test: wasmtime can only count whole points per byte.
    costs.variable.memory_copy_per_byte = 0;
    costs.variable.memory_fill_per_byte = 0;
    costs
}

#[test]
fn points_are_those_that_wasmtime_counts() {
    let wasm = wat::parse_str(MODULE).unwrap();
    let mut config = Config::new();
    config.consume_fuel(true).operator_cost(costs());
    let fuel = Engine::new(&config).unwrap();
    let mut reference = Store::new(&fuel, ());
    reference.set_fuel(1 << 50).unwrap();
    let plain = Instance::new(&mut reference, &Module::new(&fuel, &wasm).unwrap(), &[]).unwrap();
    let expected = plain.get_func(&mut reference, "update").unwrap();

    let engine = Engine::default();
    let mut store = Store::new(&engine, ());
    let prepared = prepare(&wasm, true).unwrap().pop().unwrap();
    let counted = Instance::new(&mut store, &Module::new(&engine, prepared.wasm).unwrap(), &[]).unwrap();
    let update = counted.get_func(&mut store, "update").unwrap();
    let points = counted.get_global(&mut store, POINTS).unwrap();

    for n in 0..60 {
        let before = reference.get_fuel().unwrap();
        expected.call(&mut reference, &[Val::I32(n)], &mut []).unwrap();
        // `update` itself is called by nobody.
        let used = before - reference.get_fuel().unwrap() - 1;
        points.set(&mut store, Val::I64(0)).unwrap();
        update.call(&mut store, &[Val::I32(n)], &mut []).unwrap();
        // One point for 2 bytes filled or copied.
        let bytes = (n * 100 / 2 + n * 33 / 2) as u64;
        assert_eq!(points.get(&mut store).unwrap_i64() as u64, used + bytes, "with {n}");
    }
}

#[test]
fn without_counting_nothing_is_added() {
    let wasm = wat::parse_str(MODULE).unwrap();
    let [plain, counted] = [false, true].map(|counted| prepare(&wasm, counted).unwrap().pop().unwrap());
    assert!(plain.wasm.len() < counted.wasm.len());
    // The number that counts is not part of a save state.
    assert_eq!(plain.globals, counted.globals);
    assert!(prepare(&counted.wasm, true).err().unwrap().contains("reserved"));
}

/// Plays a game whose `init` turns `start` times around a loop, and whose `update` never ends. Each turn takes 10 points and more.
fn stopped(start: u32, body: &str) -> (Result<(), String>, Result<(), String>) {
    let text = format!(
        r#"(module
            (func $call (param i32) (result i32) (i32.add (local.get 0) (i32.const 1)))
            (func $turn (param $times i32) (local $n i32)
                (loop $again
                    (local.set $n {body})
                    (br_if $again (i32.lt_u (local.get $n) (local.get $times)))))
            (memory (export "memory") 1 1)
            (func (export "init") (call $turn (i32.const {start})))
            (func (export "update") (call $turn (i32.const -1))))"#
    );
    let mut machine = Machine::new(&wat::parse_str(text).unwrap(), true).unwrap();
    let init = machine.init();
    (init, machine.play(0, Default::default()))
}

#[test]
fn a_loop_that_never_ends_is_stopped_by_its_work() {
    let frozen = |result: Result<(), String>, seconds: u32| result.is_err_and(|e| e.starts_with(&format!("timeout: the work would last more than {seconds} seconds, in ")));
    // A loop alone, then one that calls a function: they are not watched in the same way.
    for (body, points) in [("(i32.add (local.get $n) (i32.const 1))", 4), ("(call $call (local.get $n))", 14)] {
        let turns = |seconds: u32| 1_200_000_000 / points * seconds;
        let (init, update) = stopped(turns(9), body);
        assert_eq!(init, Ok(()), "{body}");
        assert!(frozen(update, 2), "{body}");
        assert!(frozen(stopped(turns(11), body).0, 10), "{body}");
    }
}

/// Each function of the contract is given by this host, with the same numbers, and only these.
#[test]
fn every_function_of_the_contract_is_there() {
    let types = |letters: &str| letters.chars().map(|l| match l { 'i' => " i32", 'f' => " f32", _ => " f64" }).collect::<String>();
    let imports: String = FUNCTIONS
        .iter()
        .map(|(name, numbers)| {
            let (given, result) = numbers.split_once(':').unwrap_or((numbers, ""));
            format!("(import \"console_v0\" \"{name}\" (func (param{}) (result{})))", types(given), types(result))
        })
        .collect();
    let cart = |imports: &str| wat::parse_str(format!("(module {imports} (memory (export \"memory\") 1) (func (export \"init\")) (func (export \"update\")))")).unwrap();
    assert!(Machine::new(&cart(&imports), true).is_ok());
    let refusal = Machine::new(&cart("(import \"console_v0\" \"clear\" (func (param f32)))"), true).err().unwrap();
    assert!(refusal.to_string().contains("with other numbers"));
}
