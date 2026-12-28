## This game is in Rust

- `src/lib.rs` holds a type with the `Game` trait: `new()` is called once, `update()` 60 times per second. Split it into modules as usual.
- `sdk/src/lib.rs` describes every function of the console: read it first (the block `mod raw` at the top, then the rest).
- Sounds are in `src/sounds.txt`, included with `include_str!`.
- The standard library is there, without files, threads, clock or network. Use `random` of the SDK, never a crate. A panic stops the game
  with its message and line. Overflows wrap in release mode, and indexes out of range panic.
- `sdk/voxel.rs` is an optional library for landscapes seen from above ground, and for objects made of cubes that stand in them (ships,
  trees, explosions). It is described in `sdk/voxel.d.ts`, with names such as `drawModel` for `draw_model`: copy it to `src/` and add
  `mod voxel;`.

