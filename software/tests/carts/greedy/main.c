// Writes much more than a console keeps, then loads a small file that describes a million images: both hosts stop it with the same message.
#define ABI(name) __attribute__((import_module("console_v0"), import_name(#name))) extern
ABI(log) void write_log(const char *bytes, int len);
ABI(load_sprites) int load_sprites(const char *name, int len);
ABI(last_error) int last_error(char *bytes, int len);
ABI(fail) void fail(const char *bytes, int len);
ABI(frame) int frame(void);

static char text[100000];

__attribute__((export_name("init"))) void init(void) {
    for (int i = 0; i < (int)sizeof text; i++) text[i] = (char)('a' + i % 26);
}

__attribute__((export_name("update"))) void update(void) {
    // The test reads 1 MB of messages at most.
    for (int i = 0; i < 2000 && frame() < 5; i++) write_log(text, sizeof text);
    if (frame() == 20 && load_sprites("sprites.txt", 11) < 0) fail(text, last_error(text, sizeof text));
}
