// Script runtime: QuickJS plus the console functions, as one cartridge.
// The scripts are read from the files packed in the cartridge ("main.ts" first).
// Types are already blanked out, so line and column numbers match the sources.

#include "quickjs.h"
#include <math.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#define ABI(name) __attribute__((import_module("console_v0"), import_name(#name))) extern
ABI(clear) void abi_clear(int color);
ABI(set_color) void abi_set_color(int index, int rgb);
ABI(rect) void abi_rect(int x, int y, int w, int h, int color);
ABI(button) int abi_button(int button);
ABI(button_pressed) int abi_button_pressed(int button);
ABI(mouse) int abi_mouse(int part);
ABI(capture_mouse) void abi_capture_mouse(int on);
ABI(show_cursor) void abi_show_cursor(int shown);
ABI(cursor) int abi_cursor(const char *name, size_t len, int origin, int origin_x, int origin_y);
ABI(frame) int abi_frame(void);
ABI(random) int abi_random(void);
ABI(sprite_full) void abi_sprite_full(int image, int x, int y, int flags, int priority, float angle, float zoom, int origin, int origin_x, int origin_y, int colors);
ABI(load_sprites) int abi_load_sprites(const char *file, size_t len);
ABI(unload_sprites) int abi_unload_sprites(const char *file, size_t len);
ABI(sheet_image) int abi_sheet_image(const char *sheet, size_t len, int index);
ABI(animation_image) int abi_animation_image(const char *name, size_t len, int since);
ABI(color_list) int abi_color_list(const char *name, size_t len);
ABI(font) int abi_font(const char *name, size_t len);
ABI(use_palette) int abi_use_palette(const char *name, size_t len);
ABI(model) int abi_model(const char *name, size_t len);
ABI(materials) int abi_materials(const char *name, size_t len);
ABI(model_size) int abi_model_size(int model);
ABI(read_model) int abi_read_model(int model, int materials, uint8_t *cubes, size_t len);
ABI(show_map) int abi_show_map(int plane, const char *name, size_t len);
ABI(map_cells) int abi_map_cells(const char *name, size_t name_len, int letter, uint8_t *cells, size_t len);
ABI(plane_colors) void abi_plane_colors(int plane, int colors);
ABI(text_full) void abi_text_full(const char *bytes, size_t len, int x, int y, int color, int font, int zoom, int colors);
ABI(mix_palettes) int abi_mix_palettes(const char *from, size_t from_len, const char *to, size_t to_len, float part);
ABI(color) int abi_color(const char *name, size_t len);
ABI(image_size) int abi_image_size(int image);
ABI(draw_to) void abi_draw_to(int plane);
ABI(plane_off) void abi_plane_off(int plane);
ABI(plane_bitmap) void abi_plane_bitmap(int plane);
ABI(plane_tiles) int abi_plane_tiles(int plane, int columns, int rows, int size);
ABI(set_tile) void abi_set_tile(int plane, int column, int row, int image, int flags);
ABI(tile) int abi_tile(int plane, int column, int row);
ABI(scroll) void abi_scroll(int plane, int x, int y);
ABI(scroll_line) void abi_scroll_line(int plane, int line, int offset);
ABI(transform) void abi_transform(int plane, float x, float y, float angle, float zoom);
ABI(floor) void abi_floor(int plane, float x, float y, float angle, float height, int horizon);
ABI(set_map) int abi_set_map(int plane, const int16_t *cells, size_t len);
ABI(load_image) int abi_load_image(int id, int w, int h, const uint8_t *pixels, size_t len);
ABI(save) int abi_save(const char *bytes, size_t len);
ABI(load) int abi_load(char *bytes, size_t len);
ABI(language) int abi_language(char *bytes, size_t len);
ABI(button_name) int abi_button_name(int button, char *bytes, size_t len);
ABI(log) void abi_log(const char *bytes, size_t len);
ABI(watch) void abi_watch(const char *name, size_t len, double value);
ABI(fail) void abi_fail(const char *bytes, size_t len);
ABI(library_function) int abi_library_function(const char *name, size_t name_len);
ABI(library_call) double abi_library_call(int function, const double *args, int count);
ABI(load_sounds) int abi_load_sounds(const char *text, size_t len);
ABI(load_wav) int abi_load_wav(int sample, const void *file, size_t len);
ABI(load_sample) int abi_load_sample(int sample, int rate, const int16_t *values, size_t len);
ABI(play_sound) int abi_play_sound(const char *name, size_t len, float note, int volume, int pan);
ABI(tune_sound) void abi_tune_sound(int sound, float note, int volume, int pan);
ABI(stop_sound) void abi_stop_sound(int sound);
ABI(play_music) int abi_play_music(const char *name, size_t len, int looped);
ABI(stop_music) void abi_stop_music(void);
ABI(last_error) int abi_last_error(char *bytes, size_t len);
ABI(resource_size) int abi_resource_size(const char *name, size_t name_len);
ABI(resource_read) int abi_resource_read(const char *name, size_t name_len, void *out, size_t len);

#define SDK_MODULE "cart-sdk"
#define MEMORY_LIMIT (12u << 20)
#define STACK_LIMIT (256u << 10)

static JSRuntime *rt;
static JSContext *ctx;
static JSValue update_function;

static _Noreturn void fail(const char *message) {
    abi_fail(message, strlen(message));
    abort();
}

// Reports the pending exception, with its stack, and stops the cartridge.
static _Noreturn void fail_with_exception(void) {
    static char message[4096];
    JSValue error = JS_GetException(ctx);
    const char *text = JS_ToCString(ctx, error);
    const char *stack = NULL;
    if (JS_IsError(error)) stack = JS_ToCString(ctx, JS_GetPropertyStr(ctx, error, "stack"));
    snprintf(message, sizeof message, "%s\n%s", text ? text : "unknown error", stack ? stack : "");
    fail(message);
}

// The console explains what is wrong. `file` is NULL when the text did not come from a file.
static JSValue console_error(JSContext *c, const char *file) {
    char message[1024];
    int len = abi_last_error(message, sizeof message - 1);
    message[len] = 0;
    return file ? JS_ThrowTypeError(c, "%s: %s", file, message) : JS_ThrowTypeError(c, "%s", message);
}

// ---- console functions ----------------------------------------------------

#define JS(name) static JSValue js_##name(JSContext *c, JSValueConst self, int argc, JSValueConst *argv)

// Numbers are rounded down, so that motion stays even around 0. A missing or NaN argument is an error:
// silently drawing at 0 is hard to notice.
static int read_ints(JSContext *c, int argc, JSValueConst *argv, int count, int required, int *out) {
    for (int i = 0; i < count; i++) {
        double value = 0;
        if (i >= argc && i >= required) { out[i] = 0; continue; }
        if (i < argc && JS_ToFloat64(c, &value, argv[i])) return -1;
        if (i >= argc || isnan(value)) {
            JS_ThrowTypeError(c, "argument %d must be a number", i + 1);
            return -1;
        }
        value = floor(value);
        out[i] = value >= 2147483647.0 ? INT32_MAX : value <= -2147483648.0 ? INT32_MIN : (int)value;
    }
    return 0;
}

static int check_plane(JSContext *c, double plane) {
    if (plane >= 0 && plane <= 4) return 0;
    JS_ThrowRangeError(c, "plane %g does not exist: use 0 to 3, or WINDOW", plane);
    return -1;
}

#define INTS(count, required) int a[count]; if (read_ints(c, argc, argv, count, required, a)) return JS_EXCEPTION

JS(clear) { INTS(1, 1); abi_clear(a[0]); return JS_UNDEFINED; }
JS(setColor) { INTS(2, 2); abi_set_color(a[0], a[1]); return JS_UNDEFINED; }
JS(rect) { INTS(5, 5); abi_rect(a[0], a[1], a[2], a[3], a[4]); return JS_UNDEFINED; }
static int read_floats(JSContext *c, JSValueConst *argv, int first, int count, float *out) {
    for (int i = 0; i < count; i++) {
        double value;
        if (JS_ToFloat64(c, &value, argv[first + i])) return -1;
        if (!isfinite(value)) { JS_ThrowTypeError(c, "argument %d must be a finite number", first + i + 1); return -1; }
        out[i] = (float)value;
    }
    return 0;
}

// A property of an options object. A game asks for the same few names hundreds of times in a frame: QuickJS looks for each
// one once, then it is recognized by the address of its text.
static JSValue option(JSContext *c, JSValueConst options, const char *name) {
    static struct { const char *name; JSAtom atom; } known[24];
    static int count = 0;
    int i = 0;
    while (i < count && known[i].name != name) i++;
    if (i == count) {
        if (count == sizeof known / sizeof *known) return JS_GetPropertyStr(c, options, name);
        JSAtom atom = JS_NewAtom(c, name);
        if (atom == JS_ATOM_NULL) return JS_EXCEPTION;
        known[i].name = name;
        known[i].atom = atom;
        count++;
    }
    return JS_GetProperty(c, options, known[i].atom);
}

// Reads an optional number of an options object.
static int read_option(JSContext *c, JSValueConst options, const char *name, double *value) {
    JSValue property = option(c, options, name);
    if (JS_IsException(property)) return -1;
    if (JS_IsUndefined(property)) return 0;
    int failed = JS_ToFloat64(c, value, property);
    JS_FreeValue(c, property);
    if (!failed && !isfinite(*value)) { JS_ThrowTypeError(c, "option \"%s\" must be a finite number", name); return -1; }
    return failed;
}

static int read_flips(JSContext *c, JSValueConst options, double *flags) {
    double x = 0, y = 0;
    if (read_option(c, options, "flipX", &x) || read_option(c, options, "flipY", &y)) return -1;
    *flags = (x != 0 ? 1 : 0) | (y != 0 ? 2 : 0);
    return 0;
}

// Calls a function of the console that takes a name. -1 when the value is not a string, or when the console
// refuses it: the exception is then ready.
static int find_name(JSContext *c, JSValueConst value, const char *what, int (*find)(const char *, size_t)) {
    size_t len;
    if (!JS_IsString(value)) { JS_ThrowTypeError(c, "%s must be a name between quotes", what); return -1; }
    const char *name = JS_ToCStringLen(c, &len, value);
    if (!name) return -1;
    int found = find(name, len);
    JS_FreeCString(c, name);
    if (found < 0) console_error(c, NULL);
    return found;
}

static int find_color_list(const char *name, size_t len) { return abi_color_list(name, len); }
static int find_font(const char *name, size_t len) { return abi_font(name, len); }

// The origin of a sprite: a name, or [x, y] in pixels of the image.
static int read_origin(JSContext *c, JSValueConst options, int *kind, int *point) {
    static const char *const names[] = {"topleft", "top", "topright", "left", "center", "right", "bottomleft", "bottom", "bottomright"};
    JSValue property = option(c, options, "origin");
    int failed = JS_IsException(property);
    if (JS_IsString(property)) {
        const char *name = JS_ToCString(c, property);
        for (int i = 0; name && i < 9; i++) if (!strcmp(name, names[i])) *kind = i + 1;
        if (!*kind) { JS_ThrowTypeError(c, "unknown origin \"%s\": use topleft, top, topright, left, center, right, bottomleft, bottom, bottomright or [x, y]", name ? name : ""); failed = 1; }
        JS_FreeCString(c, name);
    } else if (!failed && !JS_IsUndefined(property)) {
        JSValue items[2] = {JS_GetPropertyInt64(c, property, 0), JS_GetPropertyInt64(c, property, 1)};
        failed = read_ints(c, 2, items, 2, 2, point);
        JS_FreeValue(c, items[0]);
        JS_FreeValue(c, items[1]);
        *kind = 10;
    }
    JS_FreeValue(c, property);
    return failed ? -1 : 0;
}

static int read_colors(JSContext *c, JSValueConst options, int *colors) {
    JSValue property = option(c, options, "colors");
    int failed = JS_IsException(property);
    if (!failed && !JS_IsUndefined(property) && !JS_IsNull(property)) {
        *colors = find_name(c, property, "option \"colors\"", find_color_list);
        failed = *colors < 0;
    }
    JS_FreeValue(c, property);
    return failed ? -1 : 0;
}

// sprite(image, x, y, options): the image is a number, or the name of a sheet or of an animation.
JS(sprite) {
    int a[2], image = 0, origin = 0, point[2] = {0, 0}, colors = -1;
    double flags = 0, priority = 3, angle = 0, zoom = 1, since = 0;
    int named = argc > 0 && JS_IsString(argv[0]);
    if (!named && read_ints(c, argc, argv, 1, 1, &image)) return JS_EXCEPTION;
    if (argc < 3) return JS_ThrowTypeError(c, "sprite needs an image, x and y");
    if (read_ints(c, argc - 1, argv + 1, 2, 2, a)) return JS_EXCEPTION;
    if (argc > 3 && !JS_IsUndefined(argv[3]) &&
        (read_flips(c, argv[3], &flags) || read_option(c, argv[3], "priority", &priority) || check_plane(c, priority) ||
         read_option(c, argv[3], "angle", &angle) || read_option(c, argv[3], "zoom", &zoom) ||
         read_option(c, argv[3], "since", &since) || read_origin(c, argv[3], &origin, point) ||
         read_colors(c, argv[3], &colors))) return JS_EXCEPTION;
    if (named) {
        size_t len;
        const char *name = JS_ToCStringLen(c, &len, argv[0]);
        if (!name) return JS_EXCEPTION;
        image = abi_animation_image(name, len, (int)since);
        JS_FreeCString(c, name);
        if (image < -1) return console_error(c, NULL);
        if (image < 0) return JS_UNDEFINED;
    }
    abi_sprite_full(image, a[0], a[1], (int)flags, (int)priority, (float)angle, (float)zoom, origin, point[0], point[1], colors);
    return JS_UNDEFINED;
}

// image("world", 3) or image("world.stone"): console number of an image, -1 when it is empty.
JS(image) {
    size_t len;
    int index = 0;
    if (argc < 1 || !JS_IsString(argv[0])) return JS_ThrowTypeError(c, "image needs the name of a sheet and a number, or the name of an image");
    if (argc > 1 && !JS_IsUndefined(argv[1]) && read_ints(c, argc - 1, argv + 1, 1, 1, &index)) return JS_EXCEPTION;
    const char *name = JS_ToCStringLen(c, &len, argv[0]);
    if (!name) return JS_EXCEPTION;
    int found = abi_sheet_image(name, len, index);
    JS_FreeCString(c, name);
    return found < -1 ? console_error(c, NULL) : JS_NewInt32(c, found);
}

static int load_sprites(const char *name, size_t len) { return abi_load_sprites(name, len); }
static int unload_sprites(const char *name, size_t len) { return abi_unload_sprites(name, len); }
static int use_palette(const char *name, size_t len) { return abi_use_palette(name, len); }
JS(loadSprites) { return find_name(c, argc > 0 ? argv[0] : JS_UNDEFINED, "the file", load_sprites) < 0 ? JS_EXCEPTION : JS_UNDEFINED; }
JS(unloadSprites) { return find_name(c, argc > 0 ? argv[0] : JS_UNDEFINED, "the file", unload_sprites) < 0 ? JS_EXCEPTION : JS_UNDEFINED; }
JS(usePalette) { return find_name(c, argc > 0 ? argv[0] : JS_UNDEFINED, "the palette", use_palette) < 0 ? JS_EXCEPTION : JS_UNDEFINED; }

// mixPalettes(from, to, part): 0 is the first palette, 1 the second one.
JS(mixPalettes) {
    size_t from_len, to_len;
    double part;
    if (argc < 3 || !JS_IsString(argv[0]) || !JS_IsString(argv[1])) return JS_ThrowTypeError(c, "mixPalettes needs the names of two palettes and a number from 0 to 1");
    if (JS_ToFloat64(c, &part, argv[2])) return JS_EXCEPTION;
    if (!isfinite(part)) return JS_ThrowTypeError(c, "mixPalettes: the part must be a number from 0 to 1");
    const char *from = JS_ToCStringLen(c, &from_len, argv[0]);
    const char *to = from ? JS_ToCStringLen(c, &to_len, argv[1]) : NULL;
    int answer = to ? abi_mix_palettes(from, from_len, to, to_len, (float)part) : 0;
    JS_FreeCString(c, from);
    JS_FreeCString(c, to);
    if (!to) return JS_EXCEPTION;
    return answer < 0 ? console_error(c, NULL) : JS_UNDEFINED;
}

static int find_color(const char *name, size_t len) { return abi_color(name, len); }
JS(color) {
    int entry = find_name(c, argc > 0 ? argv[0] : JS_UNDEFINED, "the color", find_color);
    return entry < 0 ? JS_EXCEPTION : JS_NewInt32(c, entry);
}

// imageSize(image): a number, or a name as for sprite. 0x0 for an empty image.
JS(imageSize) {
    int image = 0;
    if (argc > 0 && JS_IsString(argv[0])) {
        size_t len;
        const char *name = JS_ToCStringLen(c, &len, argv[0]);
        if (!name) return JS_EXCEPTION;
        image = abi_sheet_image(name, len, 0);
        JS_FreeCString(c, name);
        if (image < -1) return console_error(c, NULL);
    } else if (read_ints(c, argc, argv, 1, 1, &image)) return JS_EXCEPTION;
    int size = abi_image_size(image);
    JSValue result = JS_NewObject(c);
    JS_SetPropertyStr(c, result, "width", JS_NewInt32(c, size & 0xffff));
    JS_SetPropertyStr(c, result, "height", JS_NewInt32(c, size >> 16));
    return result;
}

static int find_model(const char *name, size_t len) { return abi_model(name, len); }
static int find_materials(const char *name, size_t len) { return abi_materials(name, len); }

// modelNumber(name), materialsNumber(name): for the modules of the libraries, which only take numbers.
JS(modelNumber) {
    int model = find_name(c, argc > 0 ? argv[0] : JS_UNDEFINED, "the model", find_model);
    return model < 0 ? JS_EXCEPTION : JS_NewInt32(c, model);
}
JS(materialsNumber) {
    if (argc < 1 || JS_IsUndefined(argv[0])) return JS_NewInt32(c, -1);
    int materials = find_name(c, argv[0], "the materials", find_materials);
    return materials < 0 ? JS_EXCEPTION : JS_NewInt32(c, materials);
}

// readModel(name, materials): the size of a model and its cubes.
JS(readModel) {
    static uint8_t cubes[65536];
    int model = find_name(c, argc > 0 ? argv[0] : JS_UNDEFINED, "the model", find_model), materials = -1;
    if (model < 0) return JS_EXCEPTION;
    if (argc > 1 && !JS_IsUndefined(argv[1])) {
        materials = find_name(c, argv[1], "the materials", find_materials);
        if (materials < 0) return JS_EXCEPTION;
    }
    int count = abi_read_model(model, materials, cubes, sizeof cubes), size = abi_model_size(model);
    if (count < 0) return console_error(c, NULL);
    JSValue list = JS_NewArray(c);
    for (int i = 0; i < count; i++) JS_SetPropertyUint32(c, list, (uint32_t)i, JS_NewInt32(c, cubes[i]));
    JSValue result = JS_NewObject(c);
    JS_SetPropertyStr(c, result, "width", JS_NewInt32(c, size & 255));
    JS_SetPropertyStr(c, result, "depth", JS_NewInt32(c, size >> 8 & 255));
    JS_SetPropertyStr(c, result, "height", JS_NewInt32(c, size >> 16));
    JS_SetPropertyStr(c, result, "cubes", list);
    return result;
}

#define PLANE() if (check_plane(c, a[0])) return JS_EXCEPTION

JS(drawTo) { INTS(1, 1); PLANE(); abi_draw_to(a[0]); return JS_UNDEFINED; }
JS(planeOff) { INTS(1, 1); PLANE(); abi_plane_off(a[0]); return JS_UNDEFINED; }
JS(planeBitmap) { INTS(1, 1); PLANE(); abi_plane_bitmap(a[0]); return JS_UNDEFINED; }
JS(planeTiles) {
    INTS(4, 4); PLANE();
    if (!abi_plane_tiles(a[0], a[1], a[2], a[3])) return JS_ThrowRangeError(c, "planeTiles: 1 to 256 columns and rows, tiles of 8 or 16");
    return JS_UNDEFINED;
}
JS(setTile) {
    INTS(4, 4); PLANE();
    double flags = 0;
    if (argc > 4 && !JS_IsUndefined(argv[4]) && read_flips(c, argv[4], &flags)) return JS_EXCEPTION;
    abi_set_tile(a[0], a[1], a[2], a[3], (int)flags);
    return JS_UNDEFINED;
}
JS(getTile) { INTS(3, 3); PLANE(); return JS_NewInt32(c, abi_tile(a[0], a[1], a[2])); }
JS(scroll) { INTS(3, 3); PLANE(); abi_scroll(a[0], a[1], a[2]); return JS_UNDEFINED; }
JS(scrollLine) { INTS(3, 3); PLANE(); abi_scroll_line(a[0], a[1], a[2]); return JS_UNDEFINED; }
JS(transform) {
    INTS(5, 5); PLANE();
    float f[4];
    if (read_floats(c, argv, 1, 4, f)) return JS_EXCEPTION;
    abi_transform(a[0], f[0], f[1], f[2], f[3]);
    return JS_UNDEFINED;
}
JS(floorView) {
    INTS(6, 6); PLANE();
    float f[4];
    if (read_floats(c, argv, 1, 4, f)) return JS_EXCEPTION;
    abi_floor(a[0], f[0], f[1], f[2], f[3], a[5]);
    return JS_UNDEFINED;
}

// setMap(plane, cells): image numbers row by row, -1 for an empty cell.
JS(setMap) {
    INTS(1, 1); PLANE();
    static int16_t cells[65536];
    int64_t count = 0;
    if (argc < 2 || JS_GetLength(c, argv[1], &count)) return JS_ThrowTypeError(c, "setMap needs an array of image numbers");
    if (count > 65536) return JS_ThrowRangeError(c, "setMap: at most 65536 cells");
    for (int64_t i = 0; i < count; i++) {
        JSValue item = JS_GetPropertyInt64(c, argv[1], i);
        int value = -1;
        int failed = JS_ToInt32(c, &value, item);
        JS_FreeValue(c, item);
        if (failed) return JS_EXCEPTION;
        if (value < -1 || value > 1023) return JS_ThrowRangeError(c, "setMap: image %d does not exist, use 0 to 1023, or -1 for an empty cell", value);
        cells[i] = (int16_t)value;
    }
    if (!abi_set_map(a[0], cells, (size_t)count * 2)) return JS_ThrowRangeError(c, "setMap: plane %d is not a tile map with %d cells", a[0], (int)count);
    return JS_UNDEFINED;
}

// showMap(plane, name): the size of the map comes back.
JS(showMap) {
    INTS(1, 1); PLANE();
    size_t len;
    if (argc < 2 || !JS_IsString(argv[1])) return JS_ThrowTypeError(c, "showMap needs a plane and the name of a map");
    const char *name = JS_ToCStringLen(c, &len, argv[1]);
    if (!name) return JS_EXCEPTION;
    int size = abi_show_map(a[0], name, len);
    JS_FreeCString(c, name);
    if (size < 0) return console_error(c, NULL);
    JSValue result = JS_NewObject(c);
    JS_SetPropertyStr(c, result, "columns", JS_NewInt32(c, size & 0xffff));
    JS_SetPropertyStr(c, result, "rows", JS_NewInt32(c, size >> 16));
    return result;
}

// The only character of a UTF-8 text, or -1.
static int one_character(const uint8_t *text, size_t len) {
    size_t size = len == 0 ? 1 : text[0] < 0x80 ? 1 : text[0] < 0xe0 ? 2 : text[0] < 0xf0 ? 3 : 4;
    if (len != size) return -1;
    int code = size == 1 ? text[0] : text[0] & (0x7f >> size);
    for (size_t i = 1; i < size; i++) code = code << 6 | (text[i] & 0x3f);
    return code;
}

// mapCells(map, letter): the cells drawn with this character, in reading order.
JS(mapCells) {
    static uint8_t cells[2 * 65536];
    size_t len, letter_len;
    if (argc < 2 || !JS_IsString(argv[0]) || !JS_IsString(argv[1])) return JS_ThrowTypeError(c, "mapCells needs the name of a map and a character");
    const char *letter = JS_ToCStringLen(c, &letter_len, argv[1]);
    if (!letter) return JS_EXCEPTION;
    int code = one_character((const uint8_t *)letter, letter_len);
    JS_FreeCString(c, letter);
    if (code < 0) return JS_ThrowTypeError(c, "mapCells needs one character, such as \"L\"");
    const char *name = JS_ToCStringLen(c, &len, argv[0]);
    if (!name) return JS_EXCEPTION;
    int count = abi_map_cells(name, len, code, cells, sizeof cells);
    JS_FreeCString(c, name);
    if (count < 0) return console_error(c, NULL);
    JSValue result = JS_NewArray(c);
    for (int i = 0; i < count; i++) {
        JSValue cell = JS_NewObject(c);
        JS_SetPropertyStr(c, cell, "column", JS_NewInt32(c, cells[i * 2]));
        JS_SetPropertyStr(c, cell, "row", JS_NewInt32(c, cells[i * 2 + 1]));
        JS_SetPropertyUint32(c, result, (uint32_t)i, cell);
    }
    return result;
}

// planeColors(plane, name): without a name, the plane has its own colors again.
JS(planeColors) {
    INTS(1, 1); PLANE();
    int colors = -1;
    if (argc > 1 && !JS_IsUndefined(argv[1]) && !JS_IsNull(argv[1])) {
        colors = find_name(c, argv[1], "the color list", find_color_list);
        if (colors < 0) return JS_EXCEPTION;
    }
    abi_plane_colors(a[0], colors);
    return JS_UNDEFINED;
}

#define MAX_LIBRARY_ARGUMENTS 16
static JSValue call_library(JSContext *c, JSValueConst self, int argc, JSValueConst *argv, int function, JSValueConst *data) {
    double args[MAX_LIBRARY_ARGUMENTS];
    if (argc > MAX_LIBRARY_ARGUMENTS) return JS_ThrowTypeError(c, "too many arguments");
    for (int i = 0; i < argc; i++) {
        if (JS_ToFloat64(c, &args[i], argv[i])) return JS_EXCEPTION;
        if (!isfinite(args[i])) return JS_ThrowTypeError(c, "argument %d must be a finite number", i + 1);
    }
    return JS_NewFloat64(c, abi_library_call(function, args, argc));
}

// libraryFunction("voxel.draw"): used by the modules that the build tool writes for each library.
JS(libraryFunction) {
    size_t len;
    const char *name = argc > 0 ? JS_ToCStringLen(c, &len, argv[0]) : NULL;
    if (!name) return JS_ThrowTypeError(c, "libraryFunction needs a name");
    int function = abi_library_function(name, len);
    JSValue result = function < 0 ? JS_ThrowReferenceError(c, "library function \"%s\" is not in the cartridge", name)
                                  : JS_NewCFunctionData(c, call_library, 0, function, 0, NULL);
    JS_FreeCString(c, name);
    return result;
}

// loadPixels(id, width, height, pixels): palette indices, row by row.
JS(loadPixels) {
    INTS(3, 3);
    static uint8_t pixels[256 * 256];
    int64_t count = 0;
    if (argc < 4 || JS_GetLength(c, argv[3], &count)) return JS_ThrowTypeError(c, "loadPixels needs an array of colors");
    if (a[1] < 1 || a[1] > 256 || a[2] < 1 || a[2] > 256 || count != (int64_t)a[1] * a[2])
        return JS_ThrowRangeError(c, "image %d: %d pixels for a size of %dx%d", a[0], (int)count, a[1], a[2]);
    for (int64_t i = 0; i < count; i++) {
        JSValue item = JS_GetPropertyInt64(c, argv[3], i);
        int value = 0;
        int failed = JS_ToInt32(c, &value, item);
        JS_FreeValue(c, item);
        if (failed) return JS_EXCEPTION;
        if (value < 0 || value > 255) return JS_ThrowRangeError(c, "loadPixels: color %d does not exist, use 0 to 255", value);
        pixels[i] = (uint8_t)value;
    }
    if (!abi_load_image(a[0], a[1], a[2], pixels, (size_t)count)) return console_error(c, NULL);
    return JS_UNDEFINED;
}
JS(frame) { return JS_NewInt32(c, abi_frame()); }

JS(random) {
    INTS(1, 1);
    if (a[0] < 1) return JS_ThrowRangeError(c, "random(limit) needs a limit of at least 1");
    return JS_NewInt32(c, (int)((uint32_t)abi_random() % (uint32_t)a[0]));
}

// Replaces Math.random, which QuickJS seeds from the clock.
JS(mathRandom) { return JS_NewFloat64(c, (uint32_t)abi_random() / 4294967296.0); }

// Number of a button for the console: 16 more for each player after the first. The cross is not a button, it only has a name.
static int read_button(JSContext *c, int argc, JSValueConst *argv, int with_cross) {
    static const char *const names[] = {"left", "right", "up", "down", "a", "b", "start", "select", "x", "y", "l", "r", "click", "rightclick", "cross"};
    int player = 1;
    if (argc > 1 && !JS_IsUndefined(argv[1])) {
        if (read_ints(c, 1, argv + 1, 1, 1, &player)) return -1;
        if (player < 1 || player > 4) { JS_ThrowRangeError(c, "player %d does not exist: use 1 to 4", player); return -1; }
    }
    const char *name = argc > 0 ? JS_ToCString(c, argv[0]) : NULL;
    int found = -1;
    for (int i = 0; name && i < 14 + with_cross; i++) if (!strcmp(name, names[i])) found = i + (player - 1) * 16;
    if (player > 1 && (found % 16 == 12 || found % 16 == 13)) { JS_ThrowRangeError(c, "only player 1 has a mouse"); found = -1; }
    if (found < 0 && !JS_HasException(c)) JS_ThrowTypeError(c, "unknown button \"%s\"", name ? name : "");
    JS_FreeCString(c, name);
    return found;
}

JS(button) { int b = read_button(c, argc, argv, 0); return b < 0 ? JS_EXCEPTION : JS_NewBool(c, abi_button(b)); }
JS(buttonPressed) { int b = read_button(c, argc, argv, 0); return b < 0 ? JS_EXCEPTION : JS_NewBool(c, abi_button_pressed(b)); }

// Both are short: 8 characters for a button, 12 for a language.
JS(buttonName) {
    char name[32];
    int b = read_button(c, argc, argv, 1);
    if (b < 0) return JS_EXCEPTION;
    int len = abi_button_name(b, name, sizeof name);
    return JS_NewStringLen(c, name, len);
}

JS(language) {
    char name[32];
    int len = abi_language(name, sizeof name);
    return JS_NewStringLen(c, name, len);
}

// mouse(): { x, y, dx, dy, captured }
JS(mouse) {
    static const char *const names[] = {"x", "y", "dx", "dy"};
    JSValue result = JS_NewObject(c);
    for (int i = 0; i < 4; i++) JS_SetPropertyStr(c, result, names[i], JS_NewInt32(c, abi_mouse(i)));
    JS_SetPropertyStr(c, result, "captured", JS_NewBool(c, abi_mouse(4)));
    return result;
}

JS(captureMouse) {
    if (argc < 1 || !JS_IsBool(argv[0])) return JS_ThrowTypeError(c, "captureMouse needs true or false");
    abi_capture_mouse(JS_ToBool(c, argv[0]));
    return JS_UNDEFINED;
}

// cursor("aim.turn", { origin: "center" }), cursor(false) to hide it, cursor() for the arrow of the console.
JS(cursor) {
    if (argc < 1 || JS_IsUndefined(argv[0]) || JS_IsBool(argv[0])) {
        abi_show_cursor(argc < 1 || JS_IsUndefined(argv[0]) || JS_ToBool(c, argv[0]));
        return JS_UNDEFINED;
    }
    size_t len;
    int origin = 0, point[2] = {0, 0};
    if (!JS_IsString(argv[0])) return JS_ThrowTypeError(c, "cursor needs the name of an image or of an animation, false to hide it, or nothing for the arrow");
    if (argc > 1 && !JS_IsUndefined(argv[1]) && read_origin(c, argv[1], &origin, point)) return JS_EXCEPTION;
    const char *name = JS_ToCStringLen(c, &len, argv[0]);
    if (!name) return JS_EXCEPTION;
    int answer = abi_cursor(name, len, origin, point[0], point[1]);
    JS_FreeCString(c, name);
    return answer < 0 ? console_error(c, NULL) : JS_UNDEFINED;
}

JS(text) {
    size_t len;
    int a[3];
    if (argc < 1) return JS_ThrowTypeError(c, "text needs a message");
    if (read_ints(c, argc - 1, argv + 1, 3, 3, a)) return JS_EXCEPTION;
    int font = -1, colors = -1;
    double zoom = 1;
    // The options, or only the name of a font.
    int options = argc > 4 && JS_IsObject(argv[4]);
    JSValue name = options ? option(c, argv[4], "font") : argc > 4 ? JS_DupValue(c, argv[4]) : JS_UNDEFINED;
    int failed = JS_IsException(name) || (!JS_IsUndefined(name) && (font = find_name(c, name, "the font", find_font)) < 0);
    JS_FreeValue(c, name);
    if (failed || (options && (read_option(c, argv[4], "zoom", &zoom) || read_colors(c, argv[4], &colors)))) return JS_EXCEPTION;
    if (zoom != floor(zoom) || zoom < 1 || zoom > 16) return JS_ThrowRangeError(c, "option \"zoom\" of a text must be a whole number from 1 to 16");
    const char *message = JS_ToCStringLen(c, &len, argv[0]);
    if (!message) return JS_EXCEPTION;
    abi_text_full(message, len, a[0], a[1], a[2], font, (int)zoom, colors);
    JS_FreeCString(c, message);
    return JS_UNDEFINED;
}

// save(value): kept as JSON, in place of what was kept before.
JS(save) {
    if (argc < 1) return JS_ThrowTypeError(c, "save needs a value");
    JSValue json = JS_JSONStringify(c, argv[0], JS_UNDEFINED, JS_UNDEFINED);
    if (JS_IsException(json)) return JS_EXCEPTION;
    if (!JS_IsString(json)) return JS_ThrowTypeError(c, "save needs a value that JSON can hold: a number, a text, an array or an object");
    size_t len;
    const char *text = JS_ToCStringLen(c, &len, json);
    JS_FreeValue(c, json);
    if (!text) return JS_EXCEPTION;
    int answer = abi_save(text, len);
    JS_FreeCString(c, text);
    return answer < 0 ? console_error(c, NULL) : JS_UNDEFINED;
}

JS(load) {
    int size = abi_load(NULL, 0);
    if (size < 0) return JS_UNDEFINED;
    char *text = malloc((size_t)size + 1);
    if (!text) return JS_ThrowOutOfMemory(c);
    abi_load(text, size);
    text[size] = 0;
    JSValue value = JS_ParseJSON(c, text, size, "save");
    free(text);
    return value;
}

// Writes its values on one line, separated by spaces.
JS(log) {
    char *line = NULL;
    size_t length = 0;
    for (int i = 0; i < argc; i++) {
        size_t len;
        const char *text = JS_ToCStringLen(c, &len, argv[i]);
        char *longer = text ? realloc(line, length + len + 1) : NULL;
        if (!longer) {
            free(line);
            JS_FreeCString(c, text);
            return text ? JS_ThrowOutOfMemory(c) : JS_EXCEPTION;
        }
        line = longer;
        if (i > 0) line[length++] = ' ';
        memcpy(line + length, text, len);
        length += len;
        JS_FreeCString(c, text);
    }
    abi_log(line ? line : "", length);
    free(line);
    return JS_UNDEFINED;
}

JS(watch) {
    double value;
    size_t len;
    if (argc < 2) return JS_ThrowTypeError(c, "watch needs a name and a number");
    if (JS_ToFloat64(c, &value, argv[1])) return JS_EXCEPTION;
    const char *name = JS_ToCStringLen(c, &len, argv[0]);
    if (!name) return JS_EXCEPTION;
    abi_watch(name, len, value);
    JS_FreeCString(c, name);
    return JS_UNDEFINED;
}

// loadImage(id, rows): "." is transparent, 0-9 and a-z are colors 0 to 35.
JS(loadImage) {
    INTS(1, 1);
    int64_t height = 0;
    static uint8_t pixels[256 * 256];
    size_t width = 0, used = 0;
    if (argc < 2 || JS_GetLength(c, argv[1], &height)) return JS_ThrowTypeError(c, "loadImage needs an array of rows");
    if (height < 1 || height > 256) return JS_ThrowRangeError(c, "image %d: 1 to 256 rows expected", a[0]);
    for (int64_t y = 0; y < height; y++) {
        JSValue item = JS_GetPropertyInt64(c, argv[1], y);
        size_t len;
        const char *row = JS_ToCStringLen(c, &len, item);
        JS_FreeValue(c, item);
        if (!row) return JS_EXCEPTION;
        if (y == 0) width = len;
        if (len != width || len < 1 || len > 256) {
            JS_FreeCString(c, row);
            return JS_ThrowRangeError(c, "image %d: row %d has %d pixels, expected %d", a[0], (int)y, (int)len, (int)width);
        }
        for (size_t x = 0; x < len; x++) {
            char p = row[x];
            pixels[used++] = p >= '0' && p <= '9' ? p - '0' : p >= 'a' && p <= 'z' ? p - 'a' + 10 : 0;
        }
        JS_FreeCString(c, row);
    }
    if (!abi_load_image(a[0], (int)width, (int)height, pixels, used)) return console_error(c, NULL);
    return JS_UNDEFINED;
}

// ---- sound -------------------------------------------------------------------

// Reads a file of the cartridge. The caller frees both the content and the name.
static char *read_file(JSContext *c, JSValueConst value, const char **name, int *size) {
    size_t len;
    *name = JS_ToCStringLen(c, &len, value);
    if (!*name) return NULL;
    *size = abi_resource_size(*name, len);
    char *content = *size < 0 ? NULL : malloc((size_t)*size + 1);
    if (content) abi_resource_read(*name, len, content, *size);
    else if (*size < 0) JS_ThrowReferenceError(c, "file \"%s\" is not in the cartridge", *name);
    else JS_ThrowOutOfMemory(c);
    if (!content) JS_FreeCString(c, *name);
    return content;
}

JS(loadSounds) {
    const char *name;
    int size;
    if (argc < 1) return JS_ThrowTypeError(c, "loadSounds needs a file name");
    char *text = read_file(c, argv[0], &name, &size);
    if (!text) return JS_EXCEPTION;
    JSValue result = abi_load_sounds(text, size) < 0 ? console_error(c, name) : JS_UNDEFINED;
    free(text);
    JS_FreeCString(c, name);
    return result;
}

JS(loadWav) {
    INTS(1, 1);
    const char *name;
    int size;
    if (argc < 2) return JS_ThrowTypeError(c, "loadWav needs a sample number and a file name");
    char *file = read_file(c, argv[1], &name, &size);
    if (!file) return JS_EXCEPTION;
    JSValue result = abi_load_wav(a[0], file, size) < 0 ? console_error(c, name) : JS_UNDEFINED;
    free(file);
    JS_FreeCString(c, name);
    return result;
}

// loadSample(sample, rate, values): values from -1 to 1.
JS(loadSample) {
    INTS(2, 2);
    int64_t count = 0;
    if (argc < 3 || JS_GetLength(c, argv[2], &count)) return JS_ThrowTypeError(c, "loadSample needs an array of values from -1 to 1");
    if (count > 1 << 20) return JS_ThrowRangeError(c, "loadSample: at most 1048576 values");
    int16_t *values = malloc((size_t)count * 2 + 1);
    if (!values) return JS_ThrowOutOfMemory(c);
    for (int64_t i = 0; i < count; i++) {
        JSValue item = JS_GetPropertyInt64(c, argv[2], i);
        double value = 0;
        int failed = JS_ToFloat64(c, &value, item);
        JS_FreeValue(c, item);
        if (failed) { free(values); return JS_EXCEPTION; }
        values[i] = (int16_t)(value >= 1 ? 32767 : value > -1 ? value * 32767 : value <= -1 ? -32767 : 0);
    }
    int answer = abi_load_sample(a[0], a[1], values, (size_t)count * 2);
    free(values);
    return answer < 0 ? console_error(c, NULL) : JS_UNDEFINED;
}

// "C4", "F#3", "Bb2" or a number of semitones, where 60 is C4.
static int read_note(JSContext *c, JSValueConst options, float *note) {
    JSValue property = option(c, options, "note");
    if (JS_IsException(property)) return -1;
    double value = -1;
    int failed = 0;
    if (JS_IsString(property)) {
        static const int steps[] = {9, 11, 0, 2, 4, 5, 7};
        const char *text = JS_ToCString(c, property), *p = text;
        int step = text && *p >= 'A' && *p <= 'G' ? steps[*p++ - 'A'] : -1;
        int shift = step < 0 ? 0 : *p == '#' ? 1 : *p == 'b' ? -1 : 0;
        if (shift) p++;
        if (step >= 0 && *p >= '0' && *p <= '9' && !p[1]) value = (*p - '0' + 1) * 12 + step + shift;
        else { JS_ThrowTypeError(c, "\"%s\" is not a note: write C4, F#3 or Bb2, from C0 to B9", text ? text : ""); failed = -1; }
        JS_FreeCString(c, text);
    } else if (!JS_IsUndefined(property)) {
        failed = JS_ToFloat64(c, &value, property);
        if (!failed && !(value >= 0 && value <= 131)) { JS_ThrowRangeError(c, "option \"note\" must be from 0 to 131: 60 is C4"); failed = -1; }
    }
    JS_FreeValue(c, property);
    *note = (float)value;
    return failed;
}

static int read_sound_options(JSContext *c, int argc, JSValueConst *argv, float *note, double *volume, double *pan) {
    if (argc < 2 || JS_IsUndefined(argv[1])) return 0;
    return read_note(c, argv[1], note) || read_option(c, argv[1], "volume", volume) || read_option(c, argv[1], "pan", pan);
}

JS(playSound) {
    float note = -1;
    double volume = 100, pan = 0;
    size_t len;
    if (argc < 1) return JS_ThrowTypeError(c, "playSound needs the name of a sound");
    if (read_sound_options(c, argc, argv, &note, &volume, &pan)) return JS_EXCEPTION;
    const char *name = JS_ToCStringLen(c, &len, argv[0]);
    if (!name) return JS_EXCEPTION;
    int sound = abi_play_sound(name, len, note, (int)fmin(fmax(volume, 0), 100), (int)fmin(fmax(pan, -100), 100));
    JS_FreeCString(c, name);
    return sound < 0 ? console_error(c, NULL) : JS_NewInt32(c, sound);
}

JS(tuneSound) {
    INTS(1, 1);
    float note = -1;
    double volume = -1, pan = -101;
    if (read_sound_options(c, argc, argv, &note, &volume, &pan)) return JS_EXCEPTION;
    abi_tune_sound(a[0], note, (int)fmin(fmax(volume, -1), 100), (int)fmin(fmax(pan, -101), 100));
    return JS_UNDEFINED;
}

JS(stopSound) { INTS(1, 1); abi_stop_sound(a[0]); return JS_UNDEFINED; }

JS(playMusic) {
    double looped = 1;
    size_t len;
    if (argc < 1) return JS_ThrowTypeError(c, "playMusic needs the name of a song");
    if (argc > 1 && !JS_IsUndefined(argv[1]) && read_option(c, argv[1], "loop", &looped)) return JS_EXCEPTION;
    const char *name = JS_ToCStringLen(c, &len, argv[0]);
    if (!name) return JS_EXCEPTION;
    int answer = abi_play_music(name, len, looped != 0);
    JS_FreeCString(c, name);
    return answer < 0 ? console_error(c, NULL) : JS_UNDEFINED;
}

JS(stopMusic) { abi_stop_music(); return JS_UNDEFINED; }

static const struct { const char *name; JSCFunction *function; int arity; } SDK[] = {
    {"clear", js_clear, 1}, {"setColor", js_setColor, 2}, {"rect", js_rect, 5}, {"sprite", js_sprite, 4},
    {"loadImage", js_loadImage, 2}, {"loadPixels", js_loadPixels, 4}, {"drawTo", js_drawTo, 1},
    {"planeOff", js_planeOff, 1}, {"planeBitmap", js_planeBitmap, 1}, {"planeTiles", js_planeTiles, 4},
    {"setMap", js_setMap, 2}, {"setTile", js_setTile, 5}, {"getTile", js_getTile, 3}, {"scroll", js_scroll, 3},
    {"scrollLine", js_scrollLine, 3}, {"transform", js_transform, 5}, {"floor", js_floorView, 6},
    {"libraryFunction", js_libraryFunction, 1}, {"text", js_text, 5}, {"button", js_button, 2},
    {"buttonPressed", js_buttonPressed, 2}, {"buttonName", js_buttonName, 2}, {"language", js_language, 0}, {"mouse", js_mouse, 0}, {"captureMouse", js_captureMouse, 1},
    {"cursor", js_cursor, 2}, {"frame", js_frame, 0}, {"random", js_random, 1}, {"log", js_log, 1},
    {"watch", js_watch, 2}, {"save", js_save, 1}, {"load", js_load, 0},
    {"loadSprites", js_loadSprites, 1}, {"unloadSprites", js_unloadSprites, 1}, {"image", js_image, 2},
    {"usePalette", js_usePalette, 1}, {"mixPalettes", js_mixPalettes, 3}, {"color", js_color, 1}, {"imageSize", js_imageSize, 1},
    {"modelNumber", js_modelNumber, 1}, {"materialsNumber", js_materialsNumber, 1}, {"readModel", js_readModel, 2},
    {"showMap", js_showMap, 2}, {"mapCells", js_mapCells, 2}, {"planeColors", js_planeColors, 2},
    {"loadSounds", js_loadSounds, 1}, {"loadWav", js_loadWav, 2}, {"loadSample", js_loadSample, 3},
    {"playSound", js_playSound, 2}, {"tuneSound", js_tuneSound, 2}, {"stopSound", js_stopSound, 1},
    {"playMusic", js_playMusic, 2}, {"stopMusic", js_stopMusic, 0},
};
#define SDK_SIZE (sizeof SDK / sizeof *SDK)

static int fill_sdk(JSContext *c, JSModuleDef *module) {
    for (size_t i = 0; i < SDK_SIZE; i++)
        JS_SetModuleExport(c, module, SDK[i].name, JS_NewCFunction(c, SDK[i].function, SDK[i].name, SDK[i].arity));
    JS_SetModuleExport(c, module, "WINDOW", JS_NewInt32(c, 4));
    return 0;
}

// ---- modules ----------------------------------------------------------------

// Start of a script that compiler.c already compiled, for a game that does not show its source.
static const char COMPILED[4] = "FQJS";

static JSValue compile_file(const char *name) {
    size_t name_len = strlen(name);
    int size = abi_resource_size(name, name_len);
    if (size < 0) return JS_ThrowReferenceError(ctx, "file \"%s\" is not in the cartridge", name);
    char *source = malloc((size_t)size + 1);
    if (!source) return JS_ThrowOutOfMemory(ctx);
    abi_resource_read(name, name_len, source, size);
    source[size] = 0;
    JSValue module = size > (int)sizeof COMPILED && !memcmp(source, COMPILED, sizeof COMPILED)
        ? JS_ReadObject(ctx, (const uint8_t *)source + sizeof COMPILED, (size_t)size - sizeof COMPILED, JS_READ_OBJ_BYTECODE)
        : JS_Eval(ctx, source, size, name, JS_EVAL_TYPE_MODULE | JS_EVAL_FLAG_COMPILE_ONLY);
    free(source);
    return module;
}

static JSModuleDef *load_module(JSContext *c, const char *name, void *opaque) {
    if (!strcmp(name, SDK_MODULE)) {
        JSModuleDef *sdk = JS_NewCModule(c, name, fill_sdk);
        for (size_t i = 0; sdk && i < SDK_SIZE; i++) JS_AddModuleExport(c, sdk, SDK[i].name);
        if (sdk) JS_AddModuleExport(c, sdk, "WINDOW");
        return sdk;
    }
    JSValue module = compile_file(name);
    if (JS_IsException(module)) return NULL;
    JSModuleDef *definition = JS_VALUE_GET_PTR(module);
    JS_FreeValue(c, module);
    return definition;
}

// ---- cartridge entry points ---------------------------------------------------

static void run_pending_jobs(void) {
    JSContext *c;
    int result;
    while ((result = JS_ExecutePendingJob(rt, &c)) > 0) {}
    if (result < 0) fail_with_exception();
}

static JSValue exported_function(JSValue module, const char *name) {
    JSValue function = JS_GetPropertyStr(ctx, module, name);
    if (!JS_IsFunction(ctx, function)) {
        JS_ThrowTypeError(ctx, "main.ts must export a function named \"%s\"", name);
        fail_with_exception();
    }
    return function;
}

static void call(JSValue function) {
    JSValue result = JS_Call(ctx, function, JS_UNDEFINED, 0, NULL);
    if (JS_IsException(result)) fail_with_exception();
    JS_FreeValue(ctx, result);
    run_pending_jobs();
}

extern void __wasm_call_ctors(void);

__attribute__((export_name("init"))) void init(void) {
    __wasm_call_ctors();
    rt = JS_NewRuntime();
    if (!rt || !(ctx = JS_NewContext(rt))) fail("the script runtime could not start");
    JS_SetMemoryLimit(rt, MEMORY_LIMIT);
    JS_SetMaxStackSize(rt, STACK_LIMIT);
    JS_SetModuleLoaderFunc(rt, NULL, load_module, NULL);

    JSValue global = JS_GetGlobalObject(ctx);
    JSValue console = JS_NewObject(ctx);
    JS_SetPropertyStr(ctx, console, "log", JS_NewCFunction(ctx, js_log, "log", 1));
    JS_SetPropertyStr(ctx, global, "console", console);
    JSValue math = JS_GetPropertyStr(ctx, global, "Math");
    JS_SetPropertyStr(ctx, math, "random", JS_NewCFunction(ctx, js_mathRandom, "random", 0));
    JS_FreeValue(ctx, math);
    JS_FreeValue(ctx, global);

    // Games have their code in src/, small demos of the console do not.
    JSValue module = compile_file(abi_resource_size("src/main.ts", 11) < 0 ? "main.ts" : "src/main.ts");
    // A script read from its source already has its imports.
    if (JS_IsException(module) || JS_ResolveModule(ctx, module) < 0) fail_with_exception();
    JSModuleDef *definition = JS_VALUE_GET_PTR(module);
    JSValue loaded = JS_EvalFunction(ctx, module);
    if (JS_IsException(loaded)) fail_with_exception();
    if (JS_PromiseState(ctx, loaded) == JS_PROMISE_REJECTED) {
        JS_Throw(ctx, JS_PromiseResult(ctx, loaded));
        fail_with_exception();
    }
    JS_FreeValue(ctx, loaded);
    run_pending_jobs();

    JSValue exports = JS_GetModuleNamespace(ctx, definition);
    if (JS_IsException(exports)) fail_with_exception();
    update_function = exported_function(exports, "update");
    JSValue init_function = exported_function(exports, "init");
    JS_FreeValue(ctx, exports);
    call(init_function);
    JS_FreeValue(ctx, init_function);
}

__attribute__((export_name("update"))) void update(void) { call(update_function); }
