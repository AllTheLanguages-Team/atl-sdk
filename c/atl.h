// AllTheLanguages C SDK: header-only bindings to the loader's GDT imports.
// Copyright (c) 2026 The ATL Team.
#ifndef ATL_H
#define ATL_H

#ifdef __cplusplus
extern "C" {
#endif

/* A handle to a Lua value held by the host. Handles are owned: free them with
   atl_free when done. 0 is nil. */
typedef int atl_value;

/* The nil handle. */
#define ATL_NIL ((atl_value)0)

/* The Lua type of a value, as returned by atl_type. Game objects (Shape,
   Vec3, Player, ...) report ATL_TYPE_USERDATA. */
enum atl_type {
    ATL_TYPE_NIL = 0,
    ATL_TYPE_BOOLEAN = 1,
    ATL_TYPE_NUMBER = 2,
    ATL_TYPE_STRING = 3,
    ATL_TYPE_TABLE = 4,
    ATL_TYPE_FUNCTION = 5,
    ATL_TYPE_USERDATA = 6,
    ATL_TYPE_THREAD = 7,
};

/* Exports a function from the module under `name`, so the loader can call it
   (lifecycle callbacks, script-class methods, callbacks). */
#define ATL_EXPORT(name) __attribute__((export_name(#name)))

/* The largest single game network send in bytes, counting the method name,
   the data and the game's framing. A string payload costs its length + the
   method name's length + 14. The network also cuts strings at their first
   zero byte. */
#define ATL_NETWORK_PACKET_LIMIT 65437

/* Declares a function imported from the loader's "atl" module. */
#define ATL__IMPORT(name) __attribute__((import_module("atl"), import_name(#name)))

/* Writes `len` bytes at `ptr` to the game log as info / warning / error. */
ATL__IMPORT(log) void atl_raw_log(const char *ptr, int len);
ATL__IMPORT(warn) void atl_raw_warn(const char *ptr, int len);
ATL__IMPORT(error) void atl_raw_error(const char *ptr, int len);
/* Raises a Lua error with the message, trapping (disabling) the mod. */
ATL__IMPORT(abort) void atl_raw_abort(const char *ptr, int len);

/* 1 when running on the server side, 0 on a client. */
ATL__IMPORT(is_server) int atl_is_server(void);
/* Copies this mod's id into `out` (up to `cap` bytes) and returns its full
   length; a result larger than `cap` means it was truncated. */
ATL__IMPORT(mod_id) int atl_mod_id(char *out, int cap);

/* The atl_type of a value. */
ATL__IMPORT(val_type) int atl_type(atl_value v);
/* Creates a new Lua number. */
ATL__IMPORT(val_number) atl_value atl_number(double x);
/* Creates a new Lua string from `len` bytes at `ptr`. */
ATL__IMPORT(val_string) atl_value atl_raw_string(const char *ptr, int len);
/* Creates a new Lua boolean (nonzero is true). */
ATL__IMPORT(val_bool) atl_value atl_bool(int b);
/* Creates a new empty Lua table. */
ATL__IMPORT(val_table) atl_value atl_table(void);
/* Reads a value as a number: true is 1, anything not convertible is 0. */
ATL__IMPORT(val_to_number) double atl_to_number(atl_value v);
/* Copies tostring(v) into `out` (up to `cap` bytes) and returns its full length. */
ATL__IMPORT(val_to_string) int atl_to_string(atl_value v, char *out, int cap);
/* Returns a new string prefix .. base64(v), or nil if v isn't a string. */
ATL__IMPORT(val_base64_encode) atl_value atl_raw_base64_encode(atl_value v, const char *prefix, int len);
/* Reverses atl_raw_base64_encode: returns the decoded bytes, or nil if v
   doesn't start with `prefix` or isn't valid base64. */
ATL__IMPORT(val_base64_decode) atl_value atl_raw_base64_decode(atl_value v, const char *prefix, int len);
/* Like the base64 pair, but COBS-encoded: no zero bytes and ~0.4% larger.
   Use it for strings sent over the game's network. */
ATL__IMPORT(val_cobs_encode) atl_value atl_raw_cobs_encode(atl_value v, const char *prefix, int len);
ATL__IMPORT(val_cobs_decode) atl_value atl_raw_cobs_decode(atl_value v, const char *prefix, int len);
/* Lua truthiness of a value: 0 for nil and false, 1 otherwise. */
ATL__IMPORT(val_to_bool) int atl_to_bool(atl_value v);
/* Returns a new handle to the same value. */
ATL__IMPORT(val_dup) atl_value atl_dup(atl_value v);
/* Releases a handle. Freeing nil is a no-op. */
ATL__IMPORT(val_free) void atl_free(atl_value v);
/* 1 if two values are equal by Lua's ==, else 0. */
ATL__IMPORT(val_equals) int atl_equals(atl_value a, atl_value b);

/* Looks up a dotted path from the Lua globals, e.g. "sm.vec3.new". Returns
   nil if any part is missing. */
ATL__IMPORT(val_global) atl_value atl_raw_global(const char *path, int len);
/* t[key], as a new handle. */
ATL__IMPORT(val_get) atl_value atl_get(atl_value t, atl_value key);
/* t[key] = v. */
ATL__IMPORT(val_set) void atl_set(atl_value t, atl_value key, atl_value v);
/* t[name] with a string key, as a new handle. */
ATL__IMPORT(val_get_field) atl_value atl_raw_get_field(atl_value t, const char *name, int len);
/* t[name] = v with a string key. */
ATL__IMPORT(val_set_field) void atl_raw_set_field(atl_value t, const char *name, int len, atl_value v);
/* t[name] read as a number, without allocating a handle. */
ATL__IMPORT(val_get_number) double atl_raw_get_number(atl_value t, const char *name, int len);
/* t[name] = x without allocating a handle. */
ATL__IMPORT(val_set_number) void atl_raw_set_number(atl_value t, const char *name, int len, double x);
/* t[i], as a new handle. Lua indices start at 1. */
ATL__IMPORT(val_get_index) atl_value atl_get_index(atl_value t, int i);
/* t[i] = v. */
ATL__IMPORT(val_set_index) void atl_set_index(atl_value t, int i, atl_value v);
/* The length operator #v. */
ATL__IMPORT(val_len) int atl_len(atl_value v);
/* The key after `key` in t (Lua's next), or nil at the end. Start with nil;
   read the value with atl_get. */
ATL__IMPORT(val_next) atl_value atl_next(atl_value t, atl_value key);

/* Starts a new call by clearing the argument buffer. */
ATL__IMPORT(call_begin) void atl_begin(void);
/* Append one argument to the current call. */
ATL__IMPORT(arg_nil) void atl_arg_nil(void);
ATL__IMPORT(arg_number) void atl_arg_number(double x);
ATL__IMPORT(arg_string) void atl_raw_arg_string(const char *ptr, int len);
ATL__IMPORT(arg_bool) void atl_arg_bool(int b);
ATL__IMPORT(arg_value) void atl_arg(atl_value v);
/* Calls a function with the buffered arguments. Returns the number of
   results, or -1 if it raised an error (see atl_last_error). */
ATL__IMPORT(call) int atl_call(atl_value fn);
/* Calls obj:name(...) with the buffered arguments. Returns like atl_call. */
ATL__IMPORT(call_method) int atl_raw_call_method(atl_value obj, const char *name, int len);
/* Result `i` (from 0) of the last call, as a new handle. */
ATL__IMPORT(result) atl_value atl_result(int i);
/* Result `i` (from 0) of the last call, read as a number. */
ATL__IMPORT(result_number) double atl_result_number(int i);
/* Copies the last failed call's error message into `out` and returns its full length. */
ATL__IMPORT(last_error) int atl_last_error(char *out, int cap);

/* Wraps one of this module's exports as a Lua function. Calling it from Lua
   calls the export with (self, args) handles. */
ATL__IMPORT(val_callback) atl_value atl_raw_callback(const char *export_name, int len);

/* Minimal strlen/memcpy/memmove/memset for freestanding builds. They are weak,
   so a real libc replaces them. Define ATL_NO_LIBC_SHIMS to leave them out. */
#ifndef ATL_NO_LIBC_SHIMS
__attribute__((weak, no_builtin)) __SIZE_TYPE__ strlen(const char *s) {
    __SIZE_TYPE__ n = 0;
    while (s[n]) n++;
    return n;
}
#ifdef __wasm_bulk_memory__
/* With bulk memory, each is a single memory.copy / memory.fill instruction,
   which the VM runs natively instead of as a byte loop. */
__attribute__((weak, no_builtin)) void *memcpy(void *dst, const void *src, __SIZE_TYPE__ n) {
    __builtin_memcpy(dst, src, n);
    return dst;
}
__attribute__((weak, no_builtin)) void *memmove(void *dst, const void *src, __SIZE_TYPE__ n) {
    __builtin_memmove(dst, src, n);
    return dst;
}
__attribute__((weak, no_builtin)) void *memset(void *dst, int c, __SIZE_TYPE__ n) {
    __builtin_memset(dst, c, n);
    return dst;
}
#else
__attribute__((weak, no_builtin)) void *memcpy(void *dst, const void *src, __SIZE_TYPE__ n) {
    unsigned char *d = (unsigned char *)dst;
    const unsigned char *s = (const unsigned char *)src;
    while (n--) *d++ = *s++;
    return dst;
}
__attribute__((weak, no_builtin)) void *memmove(void *dst, const void *src, __SIZE_TYPE__ n) {
    unsigned char *d = (unsigned char *)dst;
    const unsigned char *s = (const unsigned char *)src;
    if (d < s) {
        while (n--) *d++ = *s++;
    } else {
        while (n--) d[n] = s[n];
    }
    return dst;
}
__attribute__((weak, no_builtin)) void *memset(void *dst, int c, __SIZE_TYPE__ n) {
    unsigned char *d = (unsigned char *)dst;
    while (n--) *d++ = (unsigned char)c;
    return dst;
}
#endif
#endif

/* Length of a zero-terminated string. */
static inline int atl_strlen(const char *s) { return (int)__builtin_strlen(s); }

/* Zero-terminated string versions of the logging imports. */
static inline void atl_log(const char *s) { atl_raw_log(s, atl_strlen(s)); }
static inline void atl_warn(const char *s) { atl_raw_warn(s, atl_strlen(s)); }
static inline void atl_error(const char *s) { atl_raw_error(s, atl_strlen(s)); }
static inline void atl_abort(const char *s) { atl_raw_abort(s, atl_strlen(s)); }

/* Zero-terminated string versions of the value, lookup and call imports. */
static inline atl_value atl_string(const char *s) { return atl_raw_string(s, atl_strlen(s)); }
static inline atl_value atl_global(const char *path) { return atl_raw_global(path, atl_strlen(path)); }
static inline atl_value atl_get_field(atl_value t, const char *name) {
    return atl_raw_get_field(t, name, atl_strlen(name));
}
static inline void atl_set_field(atl_value t, const char *name, atl_value v) {
    atl_raw_set_field(t, name, atl_strlen(name), v);
}
static inline double atl_get_number(atl_value t, const char *name) {
    return atl_raw_get_number(t, name, atl_strlen(name));
}
static inline void atl_set_number(atl_value t, const char *name, double x) {
    atl_raw_set_number(t, name, atl_strlen(name), x);
}
static inline void atl_arg_str(const char *s) { atl_raw_arg_string(s, atl_strlen(s)); }
static inline int atl_call_method(atl_value obj, const char *name) {
    return atl_raw_call_method(obj, name, atl_strlen(name));
}
static inline atl_value atl_callback(const char *export_name) {
    return atl_raw_callback(export_name, atl_strlen(export_name));
}

/* The number of arguments in a script-class callback's `args` table. */
static inline int atl_arg_count(atl_value args) { return (int)atl_get_number(args, "n"); }

/* Looks up a global function by path and calls it with the buffered
   arguments. Returns like atl_call. */
static inline int atl_call_global(const char *path) {
    atl_value fn = atl_global(path);
    int n = atl_call(fn);
    atl_free(fn);
    return n;
}

#ifdef __cplusplus
} /* extern "C" */
#endif

#endif /* ATL_H */
