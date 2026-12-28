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
ABI(sprite) void abi_sprite(int id, int x, int y, int flags);
ABI(button) int abi_button(int button);
ABI(button_pressed) int abi_button_pressed(int button);
ABI(frame) int abi_frame(void);
ABI(random) int abi_random(void);
ABI(sprite_ex) void abi_sprite_ex(int image, int x, int y, int flags, int priority, float angle, float zoom);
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
ABI(text) void abi_text(const char *bytes, size_t len, int x, int y, int color);
ABI(log) void abi_log(const char *bytes, size_t len);
ABI(fail) void abi_fail(const char *bytes, size_t len);
ABI(library_function) int abi_library_function(const char *name, size_t name_len);
ABI(library_call) double abi_library_call(int function, const double *args, int count);
ABI(resource_size) int abi_resource_size(const char *name, size_t name_len);
ABI(resource_read) int abi_resource_read(const char *name, size_t name_len, void *out, size_t len);

#define SDK_MODULE "cart-sdk"
#define MEMORY_LIMIT (12u << 20)
#define STACK_LIMIT (512u << 10)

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

// Reads an optional number of an options object.
static int read_option(JSContext *c, JSValueConst options, const char *name, double *value) {
    JSValue property = JS_GetPropertyStr(c, options, name);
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

JS(sprite) {
    INTS(3, 3);
    double flags = 0, priority = 3, angle = 0, zoom = 1;
    if (argc > 3 && !JS_IsUndefined(argv[3]) &&
        (read_flips(c, argv[3], &flags) || read_option(c, argv[3], "priority", &priority) ||
         read_option(c, argv[3], "angle", &angle) || read_option(c, argv[3], "zoom", &zoom))) return JS_EXCEPTION;
    abi_sprite_ex(a[0], a[1], a[2], (int)flags, (int)priority, (float)angle, (float)zoom);
    return JS_UNDEFINED;
}

static int check_plane(JSContext *c, int plane) {
    if (plane >= 0 && plane <= 4) return 0;
    JS_ThrowRangeError(c, "plane %d does not exist: use 0 to 3, or WINDOW", plane);
    return -1;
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
        cells[i] = (int16_t)value;
    }
    if (!abi_set_map(a[0], cells, (size_t)count * 2)) return JS_ThrowRangeError(c, "setMap: plane %d is not a tile map with %d cells", a[0], (int)count);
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
        pixels[i] = (uint8_t)value;
    }
    if (!abi_load_image(a[0], a[1], a[2], pixels, (size_t)count)) return JS_ThrowRangeError(c, "image number %d is out of range", a[0]);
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

static int read_button(JSContext *c, int argc, JSValueConst *argv) {
    static const char *const names[] = {"left", "right", "up", "down", "a", "b", "start", "select"};
    const char *name = argc > 0 ? JS_ToCString(c, argv[0]) : NULL;
    int found = -1;
    for (int i = 0; name && i < 8; i++) if (!strcmp(name, names[i])) found = i;
    if (found < 0 && !JS_HasException(c)) JS_ThrowTypeError(c, "unknown button \"%s\"", name ? name : "");
    JS_FreeCString(c, name);
    return found;
}

JS(button) { int b = read_button(c, argc, argv); return b < 0 ? JS_EXCEPTION : JS_NewBool(c, abi_button(b)); }
JS(buttonPressed) { int b = read_button(c, argc, argv); return b < 0 ? JS_EXCEPTION : JS_NewBool(c, abi_button_pressed(b)); }

JS(text) {
    size_t len;
    int a[3];
    if (argc < 1) return JS_ThrowTypeError(c, "text needs a message");
    if (read_ints(c, argc - 1, argv + 1, 3, 3, a)) return JS_EXCEPTION;
    const char *message = JS_ToCStringLen(c, &len, argv[0]);
    if (!message) return JS_EXCEPTION;
    abi_text(message, len, a[0], a[1], a[2]);
    JS_FreeCString(c, message);
    return JS_UNDEFINED;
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
    if (!abi_load_image(a[0], (int)width, (int)height, pixels, used)) return JS_ThrowRangeError(c, "image number %d is out of range", a[0]);
    return JS_UNDEFINED;
}

static const struct { const char *name; JSCFunction *function; int arity; } SDK[] = {
    {"clear", js_clear, 1}, {"setColor", js_setColor, 2}, {"rect", js_rect, 5}, {"sprite", js_sprite, 4},
    {"loadImage", js_loadImage, 2}, {"loadPixels", js_loadPixels, 4}, {"drawTo", js_drawTo, 1},
    {"planeOff", js_planeOff, 1}, {"planeBitmap", js_planeBitmap, 1}, {"planeTiles", js_planeTiles, 4},
    {"setMap", js_setMap, 2}, {"setTile", js_setTile, 5}, {"getTile", js_getTile, 3}, {"scroll", js_scroll, 3},
    {"scrollLine", js_scrollLine, 3}, {"transform", js_transform, 5}, {"floor", js_floorView, 6},
    {"libraryFunction", js_libraryFunction, 1}, {"text", js_text, 4}, {"button", js_button, 1},
    {"buttonPressed", js_buttonPressed, 1}, {"frame", js_frame, 0}, {"random", js_random, 1}, {"log", js_log, 1},
};
#define SDK_SIZE (sizeof SDK / sizeof *SDK)

static int fill_sdk(JSContext *c, JSModuleDef *module) {
    for (size_t i = 0; i < SDK_SIZE; i++)
        JS_SetModuleExport(c, module, SDK[i].name, JS_NewCFunction(c, SDK[i].function, SDK[i].name, SDK[i].arity));
    JS_SetModuleExport(c, module, "WINDOW", JS_NewInt32(c, 4));
    return 0;
}

// ---- modules ----------------------------------------------------------------

static JSValue compile_file(const char *name) {
    size_t name_len = strlen(name);
    int size = abi_resource_size(name, name_len);
    if (size < 0) return JS_ThrowReferenceError(ctx, "file \"%s\" is not in the cartridge", name);
    char *source = malloc((size_t)size + 1);
    if (!source) return JS_ThrowOutOfMemory(ctx);
    abi_resource_read(name, name_len, source, size);
    source[size] = 0;
    JSValue module = JS_Eval(ctx, source, size, name, JS_EVAL_TYPE_MODULE | JS_EVAL_FLAG_COMPILE_ONLY);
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

    JSValue module = compile_file("main.ts");
    if (JS_IsException(module)) fail_with_exception();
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
