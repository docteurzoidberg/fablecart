// Deterministic replacement for the few WASI calls that libc still references.
// Defining them here removes the imports: the cartridge only needs the console.
// The clock advances with the frame counter, never with real time.

#include <stdint.h>
#include <string.h>

__attribute__((import_module("console_v0"), import_name("frame"))) extern int abi_frame(void);
__attribute__((import_module("console_v0"), import_name("random"))) extern int abi_random(void);

#define WASI(name) int32_t __imported_wasi_snapshot_preview1_##name
enum { SUCCESS = 0, BADF = 8, NOSYS = 52 };

WASI(environ_get)(int32_t a, int32_t b) { return SUCCESS; }
WASI(environ_sizes_get)(int32_t count, int32_t size) {
    *(uint32_t *)count = 0;
    *(uint32_t *)size = 0;
    return SUCCESS;
}
WASI(clock_time_get)(int32_t clock, int64_t precision, int32_t out) {
    *(uint64_t *)out = (uint64_t)abi_frame() * 1000000000ull / 60;
    return SUCCESS;
}
WASI(random_get)(int32_t buffer, int32_t len) {
    for (int32_t i = 0; i < len; i++) ((uint8_t *)buffer)[i] = (uint8_t)(abi_random() >> 24);
    return SUCCESS;
}
WASI(fd_close)(int32_t fd) { return BADF; }
WASI(fd_fdstat_get)(int32_t fd, int32_t out) { return BADF; }
WASI(fd_seek)(int32_t fd, int64_t offset, int32_t whence, int32_t out) { return BADF; }
WASI(fd_write)(int32_t fd, int32_t vectors, int32_t count, int32_t out) { return BADF; }
WASI(poll_oneoff)(int32_t in, int32_t out, int32_t count, int32_t events) { return NOSYS; }
_Noreturn void __imported_wasi_snapshot_preview1_proc_exit(int32_t code) { __builtin_trap(); }
