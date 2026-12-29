## This game is in Rust

- `game/src/lib.rs` holds a type with the `Game` trait: `new()` is called once, `update()` 60 times per second. Split it into modules as usual.
- `sdk/src/lib.rs` describes every function of the console: read it first (the block `mod raw` at the top, then the rest).
- Pictures, packed by the build without `include_str!`: `load_sprites("sprites.txt")`, `use_palette("day")`, `show_map(1, "hall")`, then
  `sprite_with("hero.walk", x, y, SpriteOptions { origin: Some(Origin::Bottom), ..Default::default() })`. `tile` gives the number of an image, to
  compare with `image("castle.stone", 0)`. `for (column, row) in map_cells("hall", 'L')` finds what was drawn with an L.
- `button_of(2, Button::A)` is the button of player 2. `save(&str)` keeps a text of your own, `load()` gives it back.
- Sounds are in `game/sounds.txt`, included with `include_str!("../sounds.txt")`.
- The standard library is there, without files, threads, clock or network. Use `random` of the SDK, never a crate. A panic stops the game
  with its message and line. Overflows wrap in release mode, and indexes out of range panic.
- `sdk/voxel.rs` is an optional library for landscapes seen from above ground, and for objects made of cubes that stand in them (ships,
  trees, explosions). It is described in `sdk/voxel.d.ts`, with names such as `drawModel` for `draw_model`: copy it to `game/src/` and add
  `mod voxel;`.

