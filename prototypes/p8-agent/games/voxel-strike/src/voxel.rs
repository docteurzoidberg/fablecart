//! Bindings of the "voxel" library. The functions are described in `library/voxel.d.ts`.

#[link(wasm_import_module = "voxel")]
unsafe extern "C" {
    pub safe fn landscape(seed: i32, first_color: i32);
    // Declared in voxel.d.ts, missing from the Rust bindings of the SDK: signature deduced.
    pub safe fn load(heights_image: i32, colors_image: i32, scale: f32);
    pub safe fn blocks(size: i32);
    pub safe fn height(x: f32, y: f32) -> f32;
    pub safe fn draw(x: f32, y: f32, z: f32, angle: f32, horizon: f32, distance: f32);
    pub safe fn project(x: f32, y: f32, z: f32) -> i32;
    #[link_name = "screenX"]
    pub safe fn screen_x() -> f32;
    #[link_name = "screenY"]
    pub safe fn screen_y() -> f32;
    pub safe fn scale() -> f32;
}
