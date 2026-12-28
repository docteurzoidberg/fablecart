//! Bindings of the "voxel" library. The functions are described in `library/voxel.d.ts`.

#[link(wasm_import_module = "voxel")]
#[allow(dead_code)]
unsafe extern "C" {
    pub safe fn landscape(seed: i32, first_color: i32);
    pub safe fn load(heights_image: i32, colors_image: i32, scale: f32);
    pub safe fn blocks(size: i32);
    pub safe fn height(x: f32, y: f32) -> f32;
    pub safe fn draw(x: f32, y: f32, z: f32, angle: f32, horizon: f32, distance: f32);
    pub safe fn look(x: f32, y: f32, z: f32, angle: f32, horizon: f32, distance: f32);
    pub safe fn material(number: i32, first_color: i32, rgb: i32);
    #[link_name = "drawModel"]
    pub safe fn draw_model(image: i32, layers: i32, x: f32, y: f32, z: f32, size: f32, angle: f32, pitch: f32, roll: f32, flash: i32);
    #[link_name = "drawCube"]
    pub safe fn draw_cube(x: f32, y: f32, z: f32, size: f32, material: i32);
    pub safe fn project(x: f32, y: f32, z: f32) -> i32;
    #[link_name = "screenX"]
    pub safe fn screen_x() -> f32;
    #[link_name = "screenY"]
    pub safe fn screen_y() -> f32;
    pub safe fn scale() -> f32;
}
