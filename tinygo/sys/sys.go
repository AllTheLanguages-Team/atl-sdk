// Raw bindings to the loader's GDT imports (the "atl" import module), as in the C SDK's atl.h.
// Copyright (c) 2026 The ATL Team.

package sys

import "unsafe"

// A handle to a Lua value held by the host. Handles are owned: free them with
// ValFree when done. 0 is nil.
type Handle = int32

// The largest single game network send in bytes, counting the method name,
// the data and the game's framing. A string payload costs its length + the
// method name's length + 14. The network also cuts strings at their first
// zero byte.
const NetworkPacketLimit = 65437

// Writes text to the game log as an info line.
//
// Parameters:
//   - ptr: the text; it doesn't need a terminating zero.
//   - len: its length, in bytes.
//
//go:wasmimport atl log
func Log(ptr unsafe.Pointer, len int32)

// Writes text to the game log as a warning.
//
// Parameters:
//   - ptr: the text; it doesn't need a terminating zero.
//   - len: its length, in bytes.
//
//go:wasmimport atl warn
func Warn(ptr unsafe.Pointer, len int32)

// Writes text to the game log as an error. It doesn't stop the mod.
//
// Parameters:
//   - ptr: the text; it doesn't need a terminating zero.
//   - len: its length, in bytes.
//
//go:wasmimport atl error
func Error(ptr unsafe.Pointer, len int32)

// Raises a Lua error with a message, which stops (traps) the mod.
//
// Parameters:
//   - ptr: the message; it doesn't need a terminating zero.
//   - len: its length, in bytes.
//
//go:wasmimport atl abort
func Abort(ptr unsafe.Pointer, len int32)

// Whether the code is running on the server side.
//
// Returns: 1 on the server, 0 on a client.
//
//go:wasmimport atl is_server
func IsServer() int32

// Copies this mod's id into a buffer.
//
// Parameters:
//   - out: where to write the id; it isn't zero-terminated.
//   - cap: the buffer's size, in bytes.
//
// Returns: the id's full length; larger than `cap` means it was cut short.
//
//go:wasmimport atl mod_id
func ModID(out unsafe.Pointer, cap int32) int32

// The Lua type of a value.
//
// Parameters:
//   - v: the value.
//
// Returns: the type, one of the atl.Type values; game objects such as Shape and Vec3 are userdata.
//
//go:wasmimport atl val_type
func ValType(v Handle) int32

// Creates a Lua number.
//
// Parameters:
//   - x: the number.
//
// Returns: a new handle, which you must free.
//
//go:wasmimport atl val_number
func ValNumber(x float64) Handle

// Creates a Lua string from bytes.
//
// Parameters:
//   - ptr: the bytes, which may include zeros.
//   - len: how many bytes.
//
// Returns: a new handle, which you must free.
//
//go:wasmimport atl val_string
func ValString(ptr unsafe.Pointer, len int32) Handle

// Creates a Lua boolean.
//
// Parameters:
//   - b: nonzero for true, 0 for false.
//
// Returns: a new handle, which you must free.
//
//go:wasmimport atl val_bool
func ValBool(b int32) Handle

// Creates an empty Lua table.
//
// Returns: a new handle, which you must free.
//
//go:wasmimport atl val_table
func ValTable() Handle

// Reads a value as a number.
//
// Parameters:
//   - v: the value.
//
// Returns: the number; true gives 1, and anything that isn't a number gives 0.
//
//go:wasmimport atl val_to_number
func ValToNumber(v Handle) float64

// Copies a value as text, as Lua's tostring() gives it, into a buffer.
//
// Parameters:
//   - v: the value.
//   - out: where to write the text; it isn't zero-terminated.
//   - cap: the buffer's size, in bytes.
//
// Returns: the text's full length; larger than `cap` means it was cut short.
//
//go:wasmimport atl val_to_string
func ValToString(v Handle, out unsafe.Pointer, cap int32) int32

// Encodes a string as base64, with a prefix in front.
//
// Parameters:
//   - v: a Lua string; it may hold any bytes.
//   - prefix: text to put in front, such as "@atl1:".
//   - len: the prefix's length, in bytes.
//
// Returns: a new handle to the encoded string, or nil if `v` isn't a string.
//
//go:wasmimport atl val_base64_encode
func ValBase64Encode(v Handle, prefix unsafe.Pointer, len int32) Handle

// Decodes a string made by ValBase64Encode().
//
// Parameters:
//   - v: the encoded string.
//   - prefix: the prefix it must start with.
//   - len: the prefix's length, in bytes.
//
// Returns: a new handle to the decoded bytes, or nil if `v` doesn't start with the prefix or isn't
// valid base64.
//
//go:wasmimport atl val_base64_decode
func ValBase64Decode(v Handle, prefix unsafe.Pointer, len int32) Handle

// Encodes a string with COBS, with a prefix in front: the result has no zero bytes and is only
// about 0.4% larger. Use it for strings sent over the game's network, which cuts strings at a zero
// byte.
//
// Parameters:
//   - v: a Lua string; it may hold any bytes.
//   - prefix: text to put in front, such as "@atl2:".
//   - len: the prefix's length, in bytes.
//
// Returns: a new handle to the encoded string, or nil if `v` isn't a string.
//
//go:wasmimport atl val_cobs_encode
func ValCobsEncode(v Handle, prefix unsafe.Pointer, len int32) Handle

// Decodes a string made by ValCobsEncode().
//
// Parameters:
//   - v: the encoded string.
//   - prefix: the prefix it must start with.
//   - len: the prefix's length, in bytes.
//
// Returns: a new handle to the decoded bytes, or nil if `v` doesn't start with the prefix or isn't
// valid.
//
//go:wasmimport atl val_cobs_decode
func ValCobsDecode(v Handle, prefix unsafe.Pointer, len int32) Handle

// Whether Lua treats a value as true: everything but nil and false is.
//
// Parameters:
//   - v: the value.
//
// Returns: 1 for true, 0 for nil and false.
//
//go:wasmimport atl val_to_bool
func ValToBool(v Handle) int32

// Makes a second handle to the same value.
//
// Parameters:
//   - v: the value.
//
// Returns: a new handle, which you must free.
//
//go:wasmimport atl val_dup
func ValDup(v Handle) Handle

// Releases a handle. Every handle you receive must be freed once; freeing nil does nothing.
//
// Parameters:
//   - v: the handle to free.
//
//go:wasmimport atl val_free
func ValFree(v Handle)

// Whether two values are equal by Lua's ==.
//
// Parameters:
//   - a: the first value.
//   - b: the second value.
//
// Returns: 1 if equal, 0 otherwise.
//
//go:wasmimport atl val_equals
func ValEquals(a, b Handle) int32

// Looks up a global by its dotted path, such as "sm.vec3.new".
//
// Parameters:
//   - path: the dotted path, such as "sm.vec3.new"; it doesn't need a terminating zero.
//   - len: the path's length, in bytes.
//
// Returns: a new handle to the value, or nil if any part of the path is missing.
//
//go:wasmimport atl val_global
func ValGlobal(path unsafe.Pointer, len int32) Handle

// Reads a table entry: t[key].
//
// Parameters:
//   - t: the table.
//   - key: the key: any value, such as a string or number handle.
//
// Returns: a new handle to the value.
//
//go:wasmimport atl val_get
func ValGet(t, key Handle) Handle

// Sets a table entry: t[key] = v.
//
// Parameters:
//   - t: the table.
//   - key: the key: any value, such as a string or number handle.
//   - v: the value.
//
//go:wasmimport atl val_set
func ValSet(t, key, v Handle)

// Reads a field of a table by name: t.name.
//
// Parameters:
//   - t: the table.
//   - name: the field's name.
//   - len: the name's length, in bytes.
//
// Returns: a new handle to the value.
//
//go:wasmimport atl val_get_field
func ValGetField(t Handle, name unsafe.Pointer, len int32) Handle

// Sets a field of a table by name: t.name = v.
//
// Parameters:
//   - t: the table.
//   - name: the field's name.
//   - len: the name's length, in bytes.
//   - v: the value.
//
//go:wasmimport atl val_set_field
func ValSetField(t Handle, name unsafe.Pointer, len int32, v Handle)

// Reads a number field of a table by name, without creating a handle.
//
// Parameters:
//   - t: the table.
//   - name: the field's name.
//   - len: the name's length, in bytes.
//
// Returns: the number, or 0 if the field isn't a number.
//
//go:wasmimport atl val_get_number
func ValGetNumber(t Handle, name unsafe.Pointer, len int32) float64

// Sets a number field of a table by name, without creating a handle.
//
// Parameters:
//   - t: the table.
//   - name: the field's name.
//   - len: the name's length, in bytes.
//   - x: the number.
//
//go:wasmimport atl val_set_number
func ValSetNumber(t Handle, name unsafe.Pointer, len int32, x float64)

// Reads an element of a table by index: t[i]. Lua indices start at 1.
//
// Parameters:
//   - t: the table.
//   - i: the index, starting at 1.
//
// Returns: a new handle to the element.
//
//go:wasmimport atl val_get_index
func ValGetIndex(t Handle, i int32) Handle

// Sets an element of a table by index: t[i] = v.
//
// Parameters:
//   - t: the table.
//   - i: the index, starting at 1.
//   - v: the value.
//
//go:wasmimport atl val_set_index
func ValSetIndex(t Handle, i int32, v Handle)

// The length of a table or string, as Lua's # operator gives it.
//
// Parameters:
//   - v: the value.
//
// Returns: the length.
//
//go:wasmimport atl val_len
func ValLen(v Handle) int32

// Steps through a table's keys, like Lua's next(). Start with nil (0), and read each value with
// ValGet().
//
// Parameters:
//   - t: the table.
//   - key: the previous key, or nil to start.
//
// Returns: a new handle to the next key, or nil at the end.
//
//go:wasmimport atl val_next
func ValNext(t, key Handle) Handle

// Starts a new call by clearing the argument buffer. Push the arguments with the Arg
// functions, then call.
//
//go:wasmimport atl call_begin
func CallBegin()

// Adds nil as the next argument of the call being built.
//
//go:wasmimport atl arg_nil
func ArgNil()

// Adds a number as the next argument.
//
// Parameters:
//   - x: the number.
//
//go:wasmimport atl arg_number
func ArgNumber(x float64)

// Adds a string as the next argument.
//
// Parameters:
//   - ptr: the string's bytes.
//   - len: its length, in bytes.
//
//go:wasmimport atl arg_string
func ArgString(ptr unsafe.Pointer, len int32)

// Adds a boolean as the next argument.
//
// Parameters:
//   - b: nonzero for true, 0 for false.
//
//go:wasmimport atl arg_bool
func ArgBool(b int32)

// Adds any value as the next argument.
//
// Parameters:
//   - v: the value.
//
//go:wasmimport atl arg_value
func ArgValue(v Handle)

// Calls a function with the arguments pushed since CallBegin().
//
// Parameters:
//   - fn: the function.
//
// Returns: how many results it returned, or -1 if it raised an error (see LastError()).
//
//go:wasmimport atl call
func Call(fn Handle) int32

// Calls a method, like obj:name(...) in Lua, with the arguments pushed since CallBegin().
//
// Parameters:
//   - obj: the object.
//   - name: the method's name.
//   - len: the name's length, in bytes.
//
// Returns: how many results it returned, or -1 if it raised an error.
//
//go:wasmimport atl call_method
func CallMethod(obj Handle, name unsafe.Pointer, len int32) int32

// One of the last call's results.
//
// Parameters:
//   - i: which result, starting at 0.
//
// Returns: a new handle to it.
//
//go:wasmimport atl result
func Result(i int32) Handle

// One of the last call's results, read as a number.
//
// Parameters:
//   - i: which result, starting at 0.
//
// Returns: the number.
//
//go:wasmimport atl result_number
func ResultNumber(i int32) float64

// Copies the last failed call's error message into a buffer.
//
// Parameters:
//   - out: where to write the message; it isn't zero-terminated.
//   - cap: the buffer's size, in bytes.
//
// Returns: the message's full length; larger than `cap` means it was cut short.
//
//go:wasmimport atl last_error
func LastError(out unsafe.Pointer, cap int32) int32

// Wraps one of this module's exports as a Lua function. When Lua calls it, the export is called
// with (self, args) handles.
//
// Parameters:
//   - exportName: the export's name.
//   - len: the name's length, in bytes.
//
// Returns: a new handle to the function.
//
//go:wasmimport atl val_callback
func ValCallback(exportName unsafe.Pointer, len int32) Handle

// A pointer to the bytes of a string, for the imports that take a pointer and a length.
//
// Parameters:
//   - s: the string; it must stay alive while the pointer is used.
//
// Returns: the pointer.
func Str(s string) unsafe.Pointer { return unsafe.Pointer(unsafe.StringData(s)) }

// Writes a string to the game log as info.
//
// Parameters:
//   - s: the text.
func LogStr(s string) { Log(Str(s), int32(len(s))) }

// Writes a string to the game log as a warning.
//
// Parameters:
//   - s: the text.
func WarnStr(s string) { Warn(Str(s), int32(len(s))) }

// Writes a string to the game log as an error.
//
// Parameters:
//   - s: the text.
func ErrorStr(s string) { Error(Str(s), int32(len(s))) }

// Raises a Lua error with the message, trapping (disabling) the mod.
//
// Parameters:
//   - s: the message.
func AbortStr(s string) {
	Abort(Str(s), int32(len(s)))
	panic(s)
}
