// A function that calls itself without end on the eleventh frame: both hosts stop it with the same message.
#define ABI(name) __attribute__((import_module("console_v0"), import_name(#name))) extern
ABI(frame) int frame(void);

static volatile int result;

static __attribute__((noinline)) int deep(int n) {
    return n == 0 ? result : deep(n - 1) * 3 + n;
}

__attribute__((export_name("init"))) void init(void) {}

__attribute__((export_name("update"))) void update(void) {
    result = deep(frame() == 10 ? -1 : 1000);
}
