// Compiles the scripts of a game ahead of time, so that the published game does not show its source.
// Same engine as runtime.c: what this module writes can only be read by the runtime built with it.
// The build tool runs it: reserve() twice, for a name and a source that both end with a zero, then compile().

#include "quickjs.h"
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#define EXPORT(name) __attribute__((export_name(#name))) name
extern void __wasm_call_ctors(void);

static uint8_t *output;

uint8_t *EXPORT(reserve)(size_t size) {
    static int started;
    if (!started++) __wasm_call_ctors();
    return malloc(size);
}

uint8_t *EXPORT(result)(void) { return output; }

static int no_exports(JSContext *c, JSModuleDef *module) { return 0; }

// Imports are found by the runtime: here, any name is a module.
static JSModuleDef *any_module(JSContext *c, const char *name, void *opaque) { return JS_NewCModule(c, name, no_exports); }

// Length of the compiled script in result(), or of an error message with a minus sign.
int EXPORT(compile)(const char *name, const char *source, size_t len) {
    JSRuntime *rt = JS_NewRuntime();
    JSContext *ctx = rt ? JS_NewContext(rt) : NULL;
    if (!ctx) abort();
    JS_SetModuleLoaderFunc(rt, NULL, any_module, NULL);
    JSValue module = JS_Eval(ctx, source, len, name, JS_EVAL_TYPE_MODULE | JS_EVAL_FLAG_COMPILE_ONLY);
    size_t size = 0;
    uint8_t *compiled = JS_IsException(module) ? NULL
        : JS_WriteObject(ctx, &size, module, JS_WRITE_OBJ_BYTECODE | JS_WRITE_OBJ_STRIP_SOURCE | JS_WRITE_OBJ_STRIP_DEBUG);
    if (!compiled) {
        const char *message = JS_ToCString(ctx, JS_GetException(ctx));
        size = message ? strlen(message) : 0;
        output = malloc(size + 1);
        memcpy(output, message, size);
        return -(int)size - 1;
    }
    output = malloc(size);
    memcpy(output, compiled, size);
    return (int)size;
}
