// Keeps state where a naive save would miss it: WebAssembly globals of every
// type, and memory that grows after the save (frame 300).
#define ABI(name) __attribute__((import_module("console_v0"), import_name(#name))) extern
// Defines a WebAssembly global with its two accessors.
#define GLOBAL(name, type, wasm_type) \
    __asm__(".globaltype " #name ", " #wasm_type "\n" #name ":\n"); \
    static type get_##name(void) { type v; __asm__ volatile("global.get " #name "\nlocal.set %0" : "=r"(v)); return v; } \
    static void set_##name(type v) { __asm__ volatile("local.get %0\nglobal.set " #name : : "r"(v)); }
ABI(clear) void clear(int color);
ABI(rect) void rect(int x, int y, int w, int h, int color);
ABI(frame) int frame(void);

GLOBAL(g32, int, i32)
GLOBAL(g64, long long, i64)
GLOBAL(f32, float, f32)
GLOBAL(f64, double, f64)

__attribute__((export_name("init"))) void init(void) { set_g64(1); set_f32(1); set_f64(1); }

__attribute__((export_name("update"))) void update(void) {
    set_g32(get_g32() + 3);
    set_g64((long long)((unsigned long long)get_g64() * 6364136223846793005ull + 1442695040888963407ull));
    set_f32(get_f32() * 1.01f + 0.1f);
    set_f64(get_f64() * 0.99 + 0.3);
    if (frame() % 100 == 50) {
        unsigned char *page = (unsigned char *)(__builtin_wasm_memory_grow(0, 1) << 16);
        page[7] = 1;
    }
    clear(0);
    rect(0, 0, get_g32() % 320, 8, 1);
    rect(0, 10, (int)((unsigned long long)get_g64() >> 56), 8, 2);
    rect(0, 20, (int)get_f32() % 320, 8, 3);
    rect(0, 30, (int)(get_f64() * 9), 8, 4);
    rect(0, 40, (int)__builtin_wasm_memory_size(0), 8, 5);
}
