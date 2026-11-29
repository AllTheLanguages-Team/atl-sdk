// Raw bindings to the loader's GDT imports (the "atl" import module), as in the C SDK's atl.h.
// Copyright (c) 2026 The ATL Team.

/// A handle to a Lua value held by the host. 0 is nil.
pub type Handle = i32;

/// The largest single game network send in bytes, counting the method name, the data
/// and the game's framing. A string payload costs its length + the method name's
/// length + 14. The network also cuts strings at their first zero byte.
pub const NETWORK_PACKET_LIMIT: usize = 65437;

#[cfg(target_arch = "wasm32")]
#[link(wasm_import_module = "atl")]
extern "C" {
    /// Writes text to the game log as an info line.
    ///
    /// # Arguments
    /// * `ptr` - the text; it doesn't need a terminating zero.
    /// * `len` - its length, in bytes.
    #[link_name = "log"]
    pub fn log(ptr: *const u8, len: i32);

    /// Writes text to the game log as a warning.
    ///
    /// # Arguments
    /// * `ptr` - the text; it doesn't need a terminating zero.
    /// * `len` - its length, in bytes.
    #[link_name = "warn"]
    pub fn warn(ptr: *const u8, len: i32);

    /// Writes text to the game log as an error. It doesn't stop the mod.
    ///
    /// # Arguments
    /// * `ptr` - the text; it doesn't need a terminating zero.
    /// * `len` - its length, in bytes.
    #[link_name = "error"]
    pub fn error(ptr: *const u8, len: i32);

    /// Raises a Lua error with a message, which stops (traps) the mod.
    ///
    /// # Arguments
    /// * `ptr` - the message; it doesn't need a terminating zero.
    /// * `len` - its length, in bytes.
    #[link_name = "abort"]
    pub fn abort(ptr: *const u8, len: i32);

    /// Whether the code is running on the server side.
    ///
    /// # Returns
    /// 1 on the server, 0 on a client.
    pub fn is_server() -> i32;

    /// Copies this mod's id into a buffer.
    ///
    /// # Arguments
    /// * `out` - where to write the id; it isn't zero-terminated.
    /// * `cap` - the buffer's size, in bytes.
    ///
    /// # Returns
    /// The id's full length; larger than `cap` means it was cut short.
    pub fn mod_id(out: *mut u8, cap: i32) -> i32;

    /// The Lua type of a value.
    ///
    /// # Arguments
    /// * `v` - the value.
    ///
    /// # Returns
    /// The type, as a Type value; game objects such as Shape and Vec3 are userdata.
    pub fn val_type(v: Handle) -> i32;

    /// Creates a Lua number.
    ///
    /// # Arguments
    /// * `x` - the number.
    ///
    /// # Returns
    /// A new handle, which you must free.
    pub fn val_number(x: f64) -> Handle;

    /// Creates a Lua string from bytes.
    ///
    /// # Arguments
    /// * `ptr` - the bytes, which may include zeros.
    /// * `len` - how many bytes.
    ///
    /// # Returns
    /// A new handle, which you must free.
    pub fn val_string(ptr: *const u8, len: i32) -> Handle;

    /// Creates a Lua boolean.
    ///
    /// # Arguments
    /// * `b` - nonzero for true, 0 for false.
    ///
    /// # Returns
    /// A new handle, which you must free.
    pub fn val_bool(b: i32) -> Handle;

    /// Creates an empty Lua table.
    ///
    /// # Returns
    /// A new handle, which you must free.
    pub fn val_table() -> Handle;

    /// Reads a value as a number.
    ///
    /// # Arguments
    /// * `v` - the value.
    ///
    /// # Returns
    /// The number; true gives 1, and anything that isn't a number gives 0.
    pub fn val_to_number(v: Handle) -> f64;

    /// Copies a value as text, as Lua's tostring() gives it, into a buffer.
    ///
    /// # Arguments
    /// * `v` - the value.
    /// * `out` - where to write the text; it isn't zero-terminated.
    /// * `cap` - the buffer's size, in bytes.
    ///
    /// # Returns
    /// The text's full length; larger than `cap` means it was cut short.
    pub fn val_to_string(v: Handle, out: *mut u8, cap: i32) -> i32;

    /// Encodes a string as base64, with a prefix in front.
    ///
    /// # Arguments
    /// * `v` - a Lua string; it may hold any bytes.
    /// * `prefix` - text to put in front, such as "@atl1:".
    /// * `len` - the prefix's length, in bytes.
    ///
    /// # Returns
    /// A new handle to the encoded string, or nil if `v` isn't a string.
    pub fn val_base64_encode(v: Handle, prefix: *const u8, len: i32) -> Handle;

    /// Decodes a string made by val_base64_encode().
    ///
    /// # Arguments
    /// * `v` - the encoded string.
    /// * `prefix` - the prefix it must start with.
    /// * `len` - the prefix's length, in bytes.
    ///
    /// # Returns
    /// A new handle to the decoded bytes, or nil if `v` doesn't start with the prefix or isn't valid
    /// base64.
    pub fn val_base64_decode(v: Handle, prefix: *const u8, len: i32) -> Handle;

    /// Encodes a string with COBS, with a prefix in front: the result has no zero bytes and is only
    /// about 0.4% larger. Use it for strings sent over the game's network, which cuts strings at a zero
    /// byte.
    ///
    /// # Arguments
    /// * `v` - a Lua string; it may hold any bytes.
    /// * `prefix` - text to put in front, such as "@atl2:".
    /// * `len` - the prefix's length, in bytes.
    ///
    /// # Returns
    /// A new handle to the encoded string, or nil if `v` isn't a string.
    pub fn val_cobs_encode(v: Handle, prefix: *const u8, len: i32) -> Handle;

    /// Decodes a string made by val_cobs_encode().
    ///
    /// # Arguments
    /// * `v` - the encoded string.
    /// * `prefix` - the prefix it must start with.
    /// * `len` - the prefix's length, in bytes.
    ///
    /// # Returns
    /// A new handle to the decoded bytes, or nil if `v` doesn't start with the prefix or isn't valid.
    pub fn val_cobs_decode(v: Handle, prefix: *const u8, len: i32) -> Handle;

    /// Whether Lua treats a value as true: everything but nil and false is.
    ///
    /// # Arguments
    /// * `v` - the value.
    ///
    /// # Returns
    /// 1 for true, 0 for nil and false.
    pub fn val_to_bool(v: Handle) -> i32;

    /// Makes a second handle to the same value.
    ///
    /// # Arguments
    /// * `v` - the value.
    ///
    /// # Returns
    /// A new handle, which you must free.
    pub fn val_dup(v: Handle) -> Handle;

    /// Releases a handle. Every handle you receive must be freed once; freeing nil does nothing.
    ///
    /// # Arguments
    /// * `v` - the handle to free.
    pub fn val_free(v: Handle);

    /// Whether two values are equal by Lua's ==.
    ///
    /// # Arguments
    /// * `a` - the first value.
    /// * `b` - the second value.
    ///
    /// # Returns
    /// 1 if equal, 0 otherwise.
    pub fn val_equals(a: Handle, b: Handle) -> i32;

    /// Looks up a global by its dotted path, such as "sm.vec3.new".
    ///
    /// # Arguments
    /// * `path` - the dotted path, such as "sm.vec3.new"; it doesn't need a terminating zero.
    /// * `len` - the path's length, in bytes.
    ///
    /// # Returns
    /// A new handle to the value, or nil if any part of the path is missing.
    pub fn val_global(path: *const u8, len: i32) -> Handle;

    /// Reads a table entry: t[key].
    ///
    /// # Arguments
    /// * `t` - the table.
    /// * `key` - the key: any value, such as a string or number handle.
    ///
    /// # Returns
    /// A new handle to the value.
    pub fn val_get(t: Handle, key: Handle) -> Handle;

    /// Sets a table entry: t[key] = v.
    ///
    /// # Arguments
    /// * `t` - the table.
    /// * `key` - the key: any value, such as a string or number handle.
    /// * `v` - the value.
    pub fn val_set(t: Handle, key: Handle, v: Handle);

    /// Reads a field of a table by name: t.name.
    ///
    /// # Arguments
    /// * `t` - the table.
    /// * `name` - the field's name.
    /// * `len` - the name's length, in bytes.
    ///
    /// # Returns
    /// A new handle to the value.
    pub fn val_get_field(t: Handle, name: *const u8, len: i32) -> Handle;

    /// Sets a field of a table by name: t.name = v.
    ///
    /// # Arguments
    /// * `t` - the table.
    /// * `name` - the field's name.
    /// * `len` - the name's length, in bytes.
    /// * `v` - the value.
    pub fn val_set_field(t: Handle, name: *const u8, len: i32, v: Handle);

    /// Reads a number field of a table by name, without creating a handle.
    ///
    /// # Arguments
    /// * `t` - the table.
    /// * `name` - the field's name.
    /// * `len` - the name's length, in bytes.
    ///
    /// # Returns
    /// The number, or 0 if the field isn't a number.
    pub fn val_get_number(t: Handle, name: *const u8, len: i32) -> f64;

    /// Sets a number field of a table by name, without creating a handle.
    ///
    /// # Arguments
    /// * `t` - the table.
    /// * `name` - the field's name.
    /// * `len` - the name's length, in bytes.
    /// * `x` - the number.
    pub fn val_set_number(t: Handle, name: *const u8, len: i32, x: f64);

    /// Reads an element of a table by index: t[i]. Lua indices start at 1.
    ///
    /// # Arguments
    /// * `t` - the table.
    /// * `i` - the index, starting at 1.
    ///
    /// # Returns
    /// A new handle to the element.
    pub fn val_get_index(t: Handle, i: i32) -> Handle;

    /// Sets an element of a table by index: t[i] = v.
    ///
    /// # Arguments
    /// * `t` - the table.
    /// * `i` - the index, starting at 1.
    /// * `v` - the value.
    pub fn val_set_index(t: Handle, i: i32, v: Handle);

    /// The length of a table or string, as Lua's # operator gives it.
    ///
    /// # Arguments
    /// * `v` - the value.
    ///
    /// # Returns
    /// The length.
    pub fn val_len(v: Handle) -> i32;

    /// Steps through a table's keys, like Lua's next(). Start with nil (0), and read each value with
    /// val_get().
    ///
    /// # Arguments
    /// * `t` - the table.
    /// * `key` - the previous key, or nil to start.
    ///
    /// # Returns
    /// A new handle to the next key, or nil at the end.
    pub fn val_next(t: Handle, key: Handle) -> Handle;

    /// Starts a new call by clearing the argument buffer. Push the arguments with the atl_arg
    /// functions, then call.
    pub fn call_begin();

    /// Adds nil as the next argument of the call being built.
    pub fn arg_nil();

    /// Adds a number as the next argument.
    ///
    /// # Arguments
    /// * `x` - the number.
    pub fn arg_number(x: f64);

    /// Adds a string as the next argument.
    ///
    /// # Arguments
    /// * `ptr` - the string's bytes.
    /// * `len` - its length, in bytes.
    pub fn arg_string(ptr: *const u8, len: i32);

    /// Adds a boolean as the next argument.
    ///
    /// # Arguments
    /// * `b` - nonzero for true, 0 for false.
    pub fn arg_bool(b: i32);

    /// Adds any value as the next argument.
    ///
    /// # Arguments
    /// * `v` - the value.
    pub fn arg_value(v: Handle);

    /// Calls a function with the arguments pushed since call_begin().
    ///
    /// # Arguments
    /// * `f` - the function.
    ///
    /// # Returns
    /// How many results it returned, or -1 if it raised an error (see last_error()).
    pub fn call(f: Handle) -> i32;

    /// Calls a method, like obj:name(...) in Lua, with the arguments pushed since call_begin().
    ///
    /// # Arguments
    /// * `obj` - the object.
    /// * `name` - the method's name.
    /// * `len` - the name's length, in bytes.
    ///
    /// # Returns
    /// How many results it returned, or -1 if it raised an error.
    pub fn call_method(obj: Handle, name: *const u8, len: i32) -> i32;

    /// One of the last call's results.
    ///
    /// # Arguments
    /// * `i` - which result, starting at 0.
    ///
    /// # Returns
    /// A new handle to it.
    pub fn result(i: i32) -> Handle;

    /// One of the last call's results, read as a number.
    ///
    /// # Arguments
    /// * `i` - which result, starting at 0.
    ///
    /// # Returns
    /// The number.
    pub fn result_number(i: i32) -> f64;

    /// Copies the last failed call's error message into a buffer.
    ///
    /// # Arguments
    /// * `out` - where to write the message; it isn't zero-terminated.
    /// * `cap` - the buffer's size, in bytes.
    ///
    /// # Returns
    /// The message's full length; larger than `cap` means it was cut short.
    pub fn last_error(out: *mut u8, cap: i32) -> i32;

    /// Wraps one of this module's exports as a Lua function. When Lua calls it, the export is called
    /// with (self, args) handles.
    ///
    /// # Arguments
    /// * `export_name` - the export's name.
    /// * `len` - the name's length, in bytes.
    ///
    /// # Returns
    /// A new handle to the function.
    pub fn val_callback(export_name: *const u8, len: i32) -> Handle;
}

// Off wasm32 there is no loader: every import is a stub that traps if it's ever called.
#[cfg(not(target_arch = "wasm32"))]
mod host {
    #![allow(unused_variables, clippy::missing_safety_doc)]
    use super::Handle;
    fn no_host() -> ! {
        panic!("atl: the GDT is only available inside the AllTheLanguages loader (wasm32)")
    }
    macro_rules! stubs {
        ($(pub fn $name:ident($($arg:ident: $ty:ty),*) $(-> $ret:ty)?;)*) => {
            $(pub unsafe fn $name($($arg: $ty),*) $(-> $ret)? { no_host() })*
        };
    }
    stubs! {
        pub fn log(ptr: *const u8, len: i32);
        pub fn warn(ptr: *const u8, len: i32);
        pub fn error(ptr: *const u8, len: i32);
        pub fn abort(ptr: *const u8, len: i32);
        pub fn is_server() -> i32;
        pub fn mod_id(out: *mut u8, cap: i32) -> i32;
        pub fn val_type(v: Handle) -> i32;
        pub fn val_number(x: f64) -> Handle;
        pub fn val_string(ptr: *const u8, len: i32) -> Handle;
        pub fn val_bool(b: i32) -> Handle;
        pub fn val_table() -> Handle;
        pub fn val_to_number(v: Handle) -> f64;
        pub fn val_to_string(v: Handle, out: *mut u8, cap: i32) -> i32;
        pub fn val_base64_encode(v: Handle, prefix: *const u8, len: i32) -> Handle;
        pub fn val_base64_decode(v: Handle, prefix: *const u8, len: i32) -> Handle;
        pub fn val_cobs_encode(v: Handle, prefix: *const u8, len: i32) -> Handle;
        pub fn val_cobs_decode(v: Handle, prefix: *const u8, len: i32) -> Handle;
        pub fn val_to_bool(v: Handle) -> i32;
        pub fn val_dup(v: Handle) -> Handle;
        pub fn val_free(v: Handle);
        pub fn val_equals(a: Handle, b: Handle) -> i32;
        pub fn val_global(path: *const u8, len: i32) -> Handle;
        pub fn val_get(t: Handle, key: Handle) -> Handle;
        pub fn val_set(t: Handle, key: Handle, v: Handle);
        pub fn val_get_field(t: Handle, name: *const u8, len: i32) -> Handle;
        pub fn val_set_field(t: Handle, name: *const u8, len: i32, v: Handle);
        pub fn val_get_number(t: Handle, name: *const u8, len: i32) -> f64;
        pub fn val_set_number(t: Handle, name: *const u8, len: i32, x: f64);
        pub fn val_get_index(t: Handle, i: i32) -> Handle;
        pub fn val_set_index(t: Handle, i: i32, v: Handle);
        pub fn val_len(v: Handle) -> i32;
        pub fn val_next(t: Handle, key: Handle) -> Handle;
        pub fn call_begin();
        pub fn arg_nil();
        pub fn arg_number(x: f64);
        pub fn arg_string(ptr: *const u8, len: i32);
        pub fn arg_bool(b: i32);
        pub fn arg_value(v: Handle);
        pub fn call(f: Handle) -> i32;
        pub fn call_method(obj: Handle, name: *const u8, len: i32) -> i32;
        pub fn result(i: i32) -> Handle;
        pub fn result_number(i: i32) -> f64;
        pub fn last_error(out: *mut u8, cap: i32) -> i32;
        pub fn val_callback(export_name: *const u8, len: i32) -> Handle;
    }
}
#[cfg(not(target_arch = "wasm32"))]
pub use host::*;

/// Writes a string to the game log as info.
///
/// # Arguments
/// * `s` - the text.
pub fn log_str(s: &str) {
    unsafe { log(s.as_ptr(), s.len() as i32) }
}

/// Writes a string to the game log as a warning.
///
/// # Arguments
/// * `s` - the text.
pub fn warn_str(s: &str) {
    unsafe { warn(s.as_ptr(), s.len() as i32) }
}

/// Writes a string to the game log as an error.
///
/// # Arguments
/// * `s` - the text.
pub fn error_str(s: &str) {
    unsafe { error(s.as_ptr(), s.len() as i32) }
}

/// Raises a Lua error with the message, trapping (disabling) the mod.
///
/// # Arguments
/// * `s` - the message.
///
/// # Returns
/// Never returns.
pub fn abort_str(s: &str) -> ! {
    unsafe { abort(s.as_ptr(), s.len() as i32) }
    // The host never returns from abort; if it ever does, trap.
    #[cfg(target_arch = "wasm32")]
    core::arch::wasm32::unreachable();
    #[cfg(not(target_arch = "wasm32"))]
    panic!("{}", s)
}
