## This game is in Rust

- `game/src/lib.rs` holds a type with the `Game` trait: `new()` is called once, `update()` 60 times per second (30 with `fps=30`). Split it into modules as usual.
- `sdk/src/lib.rs` describes every function of the console: read it first (the block `mod raw` at the top, then the rest).
- Pictures, packed by the build without `include_str!`: `load_sprites("sprites.txt")` first, in `new()`, then `use_palette("day")`, `show_map(1, "hall")` and
  `sprite_with("hero.walk", x, y, SpriteOptions { origin: Some(Origin::Bottom), ..Default::default() })`. `tile` gives the number of an image, to
  compare with `image("castle.stone", 0)`. `for (column, row) in map_cells("hall", 'L')` finds what was drawn with an L.
- `text_with("PAUSE", 100, 90, -1, TextOptions { font: Some("title"), zoom: 2, ..Default::default() })` writes with a font of the game, `color("navy")` is
  the number of a named color, `mix_palettes("day", "night", 0.5)` stops halfway.
- `button_of(2, Button::A)` is the button of player 2. `button_name(Button::A)` is what this player reads on it, `button_name_of(2, Button::A)` for player 2, `cross_name(1)` for
  the whole cross, and `language()` one of the `languages=` of `cart.txt`. `save(&str)` keeps a text of your own, `load()` gives it back.
- It needs Rust on this computer. When it is missing, `new` and `build` say what to install: **ask the player first**, or propose TypeScript, which needs nothing.
- Sounds are in `game/sounds.txt`, included with `include_str!("../sounds.txt")`.
- The standard library is there, without files, threads, clock or network. `random(6)` of the SDK is a random integer from 0 to 5: no crate is needed. A panic stops the game
  with its message and line. Overflows wrap in release mode, and indexes out of range panic.
- `sdk/voxel.rs` is an optional library for landscapes seen from above ground, and for objects made of cubes that stand in them (ships,
  trees, explosions). It is described in `sdk/voxel.d.ts`, with names such as `drawModel` for `draw_model`: copy `sdk/voxel.rs` to `game/src/` and add
  `mod voxel;`. `voxel::draw_model("ship", x, y, z, ModelOptions { size: 2.0, ..Default::default() })` shows a `model` of `sprites.txt`.

