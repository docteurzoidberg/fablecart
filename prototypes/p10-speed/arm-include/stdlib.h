/* Enough for the one C file of wasmtime: this computer has no C library for ARM. */
#ifndef STDLIB_H
#define STDLIB_H
#include <stddef.h>
void abort(void) __attribute__((noreturn));
void *malloc(size_t size);
void free(void *block);
#endif
