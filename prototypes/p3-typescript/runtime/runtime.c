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
ABI(load_sprite) int abi_load_sprite(int id, int w, int h, const uint8_t *pixels, size_t len);
ABI(text) void abi_text(const char *bytes, size_t len, int x, int y, int color);
ABI(log) void abi_log(const char *bytes, size_t len);
ABI(fail) void abi_fail(const char *bytes, size_t len);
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

// Numbers are truncated like `| 0`, but a missing or NaN argument is an error:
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
        out[i] = value >= 2147483647.0 ? INT32_MAX : value <= -2147483648.0 ? INT32_MIN : (int)value;
    }
    return 0;
}

#define INTS(count, required) int a[count]; if (read_ints(c, argc, argv, count, required, a)) return JS_EXCEPTION

JS(clear) { INTS(1, 1); abi_clear(a[0]); return JS_UNDEFINED; }
JS(setColor) { INTS(2, 2); abi_set_color(a[0], a[1]); return JS_UNDEFINED; }
JS(rect) { INTS(5, 5); abi_rect(a[0], a[1], a[2], a[3], a[4]); return JS_UNDEFINED; }
JS(sprite) { INTS(4, 3); abi_sprite(a[0], a[1], a[2], a[3]); return JS_UNDEFINED; }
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

JS(log) {
    for (int i = 0; i < argc; i++) {
        size_t len;
        const char *message = JS_ToCStringLen(c, &len, argv[i]);
        if (!message) return JS_EXCEPTION;
        abi_log(message, len);
        JS_FreeCString(c, message);
    }
    return JS_UNDEFINED;
}

// loadSprite(id, rows): "." is transparent, 0-9 and a-z are colors 0 to 35.
JS(loadSprite) {
    INTS(1, 1);
    int64_t height = 0;
    static uint8_t pixels[256 * 256];
    size_t width = 0, used = 0;
    if (argc < 2 || JS_GetLength(c, argv[1], &height)) return JS_ThrowTypeError(c, "loadSprite needs an array of rows");
    if (height < 1 || height > 256) return JS_ThrowRangeError(c, "sprite %d: 1 to 256 rows expected", a[0]);
    for (int64_t y = 0; y < height; y++) {
        JSValue item = JS_GetPropertyInt64(c, argv[1], y);
        size_t len;
        const char *row = JS_ToCStringLen(c, &len, item);
        JS_FreeValue(c, item);
        if (!row) return JS_EXCEPTION;
        if (y == 0) width = len;
        if (len != width || len < 1 || len > 256) {
            JS_FreeCString(c, row);
            return JS_ThrowRangeError(c, "sprite %d: row %d has %d pixels, expected %d", a[0], (int)y, (int)len, (int)width);
        }
        for (size_t x = 0; x < len; x++) {
            char p = row[x];
            pixels[used++] = p >= '0' && p <= '9' ? p - '0' : p >= 'a' && p <= 'z' ? p - 'a' + 10 : 0;
        }
        JS_FreeCString(c, row);
    }
    if (!abi_load_sprite(a[0], (int)width, (int)height, pixels, used)) return JS_ThrowRangeError(c, "sprite id %d is out of range", a[0]);
    return JS_UNDEFINED;
}

static const struct { const char *name; JSCFunction *function; int arity; } SDK[] = {
    {"clear", js_clear, 1}, {"setColor", js_setColor, 2}, {"rect", js_rect, 5}, {"sprite", js_sprite, 4},
    {"loadSprite", js_loadSprite, 2}, {"text", js_text, 4}, {"button", js_button, 1},
    {"buttonPressed", js_buttonPressed, 1}, {"frame", js_frame, 0}, {"random", js_random, 1}, {"log", js_log, 1},
};
#define SDK_SIZE (sizeof SDK / sizeof *SDK)

static int fill_sdk(JSContext *c, JSModuleDef *module) {
    for (size_t i = 0; i < SDK_SIZE; i++)
        JS_SetModuleExport(c, module, SDK[i].name, JS_NewCFunction(c, SDK[i].function, SDK[i].name, SDK[i].arity));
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
