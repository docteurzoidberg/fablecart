// Gives to every function of the console values that cannot exist, as a wrong game would: both hosts must do nothing, and say the same.
#define ABI(name) __attribute__((import_module("console_v0"), import_name(#name))) extern
ABI(set_color) void set_color(int index, int rgb);
ABI(clear) void clear(int color);
ABI(rect) void rect(int x, int y, int w, int h, int color);
ABI(text) void text(const char *bytes, int len, int x, int y, int color);
ABI(text_full) void text_full(const char *bytes, int len, int x, int y, int color, int font, int zoom, int colors);
ABI(load_image) int load_image(int image, int w, int h, const unsigned char *pixels, int len);
ABI(image_size) int image_size(int image);
ABI(read_image) int read_image(int image, unsigned char *pixels, int len);
ABI(draw_pixels) int draw_pixels(int x, int y, int w, int h, const unsigned char *pixels, int len);
ABI(sprite_full) void sprite_full(int image, int x, int y, int flags, int priority, float angle, float zoom, int origin, int ox, int oy, int colors);
ABI(draw_to) void draw_to(int plane);
ABI(plane_off) void plane_off(int plane);
ABI(plane_bitmap) void plane_bitmap(int plane);
ABI(plane_tiles) int plane_tiles(int plane, int columns, int rows, int size);
ABI(plane_colors) void plane_colors(int plane, int colors);
ABI(set_map) int set_map(int plane, const short *cells, int len);
ABI(set_tile) void set_tile(int plane, int column, int row, int image, int flags);
ABI(tile) int tile(int plane, int column, int row);
ABI(scroll) void scroll(int plane, int x, int y);
ABI(scroll_line) void scroll_line(int plane, int line, int offset);
ABI(transform) void transform(int plane, float x, float y, float angle, float zoom);
ABI(floor) void lay_down(int plane, float x, float y, float angle, float height, int horizon);
ABI(button) int button(int button);
ABI(button_pressed) int button_pressed(int button);
ABI(button_name) int button_name(int button, char *text, int len);
ABI(mouse) int mouse(int part);
ABI(model_size) int model_size(int model);
ABI(read_model) int read_model(int model, int materials, unsigned char *cubes, int len);
ABI(texture) int texture(int index, int part);
ABI(load_sample) int load_sample(int sample, int rate, const short *values, int len);
ABI(play_sound) int play_sound(const char *name, int len, float note, int volume, int pan);
ABI(tune_sound) void tune_sound(int sound, float note, int volume, int pan);
ABI(stop_sound) void stop_sound(int sound);
ABI(frame) int frame(void);

static unsigned char pixels[64];
static short cells[4] = {0, 0, -1, 0};
static char name[16];

__attribute__((export_name("init"))) void init(void) {
    for (int i = 0; i < 64; i++) pixels[i] = (unsigned char)(i + 1);
    load_image(0, 8, 8, pixels, 64);
    plane_tiles(1, 2, 2, 8);
    set_map(1, cells, 8);
}

__attribute__((export_name("update"))) void update(void) {
    static const int wrongs[] = {-2147483647 - 1, -2, 256, 1024, 16777216, 2147483647};
    static const float floats[] = {__builtin_nanf(""), __builtin_inff(), -__builtin_inff(), 1e30f, -1e30f, 0.0f};
    int turn = frame() / 50, wrong = wrongs[turn % 6], sum = 0;
    float odd = floats[turn % 6];
    short bad[4] = {0, (short)(wrong == 1024 ? 1024 : -2), 0, 0};

    // What exists, which must stay as it is.
    clear(40);
    rect(frame() % 320, 100, 20, 20, 9);
    sprite_full(0, 50, 50, frame() % 4, 3, 0, 1, 0, 0, 0, -1);
    scroll(1, frame(), 0);

    set_color(wrong == 1024 ? -1 : wrong, 0xffffff);
    set_color(40, wrong == 256 || wrong == 1024 ? -1 : wrong);
    clear(wrong);
    rect(0, 0, 320, 240, wrong);
    text("A", 1, 0, 0, wrong);
    text_full("A", 1, 0, 0, 7, -1, wrong, -1);
    text_full("A", 1, 0, 0, 7, -1, 1, wrong);
    text_full("A", 1, 0, 0, 7, wrong, 1, -1);
    draw_to(wrong);
    plane_off(wrong);
    plane_bitmap(wrong);
    sum += plane_tiles(wrong, 1, 1, 8) + plane_tiles(1, wrong == 256 ? 257 : wrong, 1, 8);
    plane_colors(wrong, -1);
    plane_colors(1, wrong);
    sum += set_map(wrong, cells, 8) + set_map(1, bad, 8);
    set_tile(wrong, 0, 0, 0, 0);
    set_tile(1, 0, 0, wrong == 256 ? 1025 : wrong, 0);
    set_tile(1, 0, 0, 0, wrong);
    set_tile(1, wrong, wrong, 0, 0);
    sum += tile(wrong, 0, 0) + tile(1, wrong, 0);
    scroll(wrong, 1, 1);
    scroll_line(wrong, 1, 1);
    scroll_line(1, wrong, 1);
    transform(wrong, 0, 0, 0, 1);
    lay_down(wrong, 0, 0, 0, 10, 10);
    sprite_full(wrong == 256 ? 1025 : wrong, 0, 0, 0, 3, 0, 1, 0, 0, 0, -1);
    sprite_full(0, 0, 0, wrong, 3, 0, 1, 0, 0, 0, -1);
    sprite_full(0, 0, 0, 0, wrong, 0, 1, 0, 0, 0, -1);
    sprite_full(0, 0, 0, 0, 3, 0, 1, wrong, 0, 0, -1);
    sprite_full(0, 0, 0, 0, 3, 0, 1, 0, 0, 0, wrong);
    sum += load_image(wrong, 8, 8, pixels, 64) + image_size(wrong) + read_image(wrong, pixels, 0) + draw_pixels(0, 0, wrong, 1, pixels, 64);
    sum += button(wrong) + button_pressed(wrong) + button_name(wrong, name, sizeof name) + mouse(wrong);
    sum += model_size(wrong) + read_model(wrong, wrong, pixels, 0) + texture(wrong, wrong);
    sum += load_sample(wrong, wrong, cells, 8) + play_sound("none", 4, odd, wrong, wrong);
    tune_sound(wrong, odd, wrong, wrong);
    stop_sound(wrong);

    // Measures without a limit are allowed: the same picture everywhere.
    transform(2, odd, odd, odd, odd);
    lay_down(3, odd, odd, odd, odd, wrong);
    sprite_full(0, 200, 50, 0, 3, odd, 1, 10, wrong, wrong, -1);
    sprite_full(0, 200, 90, 0, 3, 30, odd, 5, 0, 0, -1);
    rect(0, 200, (sum & 255) + 1, 8, 3);
}
