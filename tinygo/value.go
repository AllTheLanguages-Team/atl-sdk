// atl.Value: a handle to a Lua value, and the conversions between Go and Lua types.
// Copyright (c) 2026 The ATL Team.

package atl

import (
	"reflect"
	"unsafe"

	"atl/sys"
)

// The Lua type of a Value. Game objects (Shape, Vec3, ...) are TypeUserdata.
type Type int32

const (
	TypeNil Type = iota
	TypeBoolean
	TypeNumber
	TypeString
	TypeTable
	TypeFunction
	TypeUserdata
	TypeThread
)

// Converts a Go value to Lua. Implement it to pass your own types to Lua.
type IntoLua interface {
	// Builds the Lua value for this Go value.
	//
	// Returns: a new Lua value.
	IntoLua() Value
}

// Converts a Lua value to Go. Implement it on a pointer to read your own types from Lua.
type FromLua interface {
	// Fills the Go value from a Lua value.
	//
	// Parameters:
	//   - v: the Lua value. It is only valid during the call, unless the type is a Wrapper.
	FromLua(v Value)
}

// Implemented by Object and the game object types that embed it, such as Shape and Character.
type Wrapper interface {
	// The wrapped Lua value.
	//
	// Returns: the value.
	Value() Value
}

// Any Lua value: a number, string, table, function or game object, held by the game on the mod's
// behalf. Use it for anything the typed API doesn't cover, such as calling a Lua function by name
// or reading a table.
//
// A Value made during a callback is freed when that callback returns. To store one in a field,
// keep it with Keep() and free it with Free() when done.
type Value struct {
	h     int32
	gen   uint32
	owned bool
}

// Per-handle generation, bumped whenever this module frees a handle or receives it again.
var gens []uint32

// A handle created during a call from the loader, freed when that call returns.
type temp struct {
	h   int32
	gen uint32
}

var temps []temp

// Number of calls from the loader currently running.
var depth int

func grow(h int32) {
	if int(h) >= len(gens) {
		grown := make([]uint32, int(h)*2+64)
		copy(grown, gens)
		gens = grown
	}
}

func bump(h int32) uint32 {
	grow(h)
	gens[h]++
	return gens[h]
}

func adoptKept(h int32) Value {
	if h == 0 {
		return Value{}
	}
	return Value{h: h, gen: bump(h), owned: true}
}

// Takes ownership of a raw handle from the sys package. The handle is freed at the end of the
// current callback, or with Free.
//
// Parameters:
//   - h: the raw handle.
//
// Returns: the value.
func Adopt(h int32) Value {
	v := adoptKept(h)
	if h != 0 && depth > 0 {
		temps = append(temps, temp{h, v.gen})
	}
	return v
}

// Wraps a raw handle without taking ownership; it is never freed through this Value.
//
// Parameters:
//   - h: the raw handle.
//
// Returns: the value.
func Borrow(h int32) Value {
	if h == 0 {
		return Value{}
	}
	grow(h)
	return Value{h: h, gen: gens[h]}
}

// Frees the handles created since mark.
func endScope(mark int) {
	for _, t := range temps[mark:] {
		if gens[t.h] == t.gen {
			sys.ValFree(t.h)
			gens[t.h]++
		}
	}
	temps = temps[:mark]
}

// The raw handle, after checking it is still alive.
func (v Value) raw() int32 {
	if v.h != 0 && (int(v.h) >= len(gens) || gens[v.h] != v.gen) {
		sys.AbortStr("atl: a Value was used after it was freed (Keep a Value to use it in a later callback)")
	}
	return v.h
}

// Gives up the handle without freeing it, for passing to the C API.
//
// Returns: the handle, which the caller must now free.
func (v Value) Release() int32 {
	h := v.raw()
	if h == 0 {
		return 0
	}
	n := sys.ValDup(h)
	v.Free()
	return n
}

// A copy that stays valid after the current callback returns, until it is freed with Free. Values
// are otherwise freed when the callback that made them ends.
//
// Returns: the kept copy.
func (v Value) Keep() Value {
	h := v.raw()
	if h == 0 {
		return Value{}
	}
	return adoptKept(sys.ValDup(h))
}

// Frees the handle now. The Value and its copies can't be used afterwards.
func (v Value) Free() {
	if v.h == 0 || !v.owned || int(v.h) >= len(gens) || gens[v.h] != v.gen {
		return
	}
	sys.ValFree(v.h)
	gens[v.h]++
}

// Keeps a game object past the current callback, so it can be stored in a field (see Value.Keep).
//
// Parameters:
//   - x: the object, such as a Shape or Character.
//
// Returns: a copy of the object that stays valid until it is freed.
func Keep[T Wrapper, P interface {
	*T
	FromLua
}](x T) T {
	var out T
	P(&out).FromLua(x.Value().Keep())
	return out
}

// Looks up a global by its dotted path. Use Cached for paths you look up often.
//
// Parameters:
//   - path: the path, such as "sm.vec3.new".
//
// Returns: the value, or nil if it doesn't exist.
func Global(path string) Value { return Adopt(sys.ValGlobal(sys.Str(path), int32(len(path)))) }

// Creates an empty Lua table. Fill it with Set, SetIndex and Append.
//
// Returns: the new table.
func Table() Value { return Adopt(sys.ValTable()) }

// Converts a Go value to Lua: numbers, strings, booleans, nil, slices, maps, game objects, and any
// type that implements IntoLua.
//
// Parameters:
//   - x: the Go value.
//
// Returns: the Lua value.
func ValueOf(x any) Value {
	if v, ok := x.(Value); ok {
		return v
	}
	a := toArg(x)
	switch a.kind {
	case argNumber:
		return Adopt(sys.ValNumber(a.number))
	case argBool:
		return Adopt(sys.ValBool(int32(a.number)))
	case argString:
		return Adopt(sys.ValString(sys.Str(a.str), int32(len(a.str))))
	case argHandle:
		if a.owned {
			return a.value
		}
		return Adopt(sys.ValDup(a.value.raw()))
	}
	return Value{}
}

// The raw handle, for passing to the C API. The Value still owns it.
//
// Returns: the handle.
func (v Value) Handle() int32 { return v.raw() }

// Whether the value is nil.
//
// Returns: true for nil.
func (v Value) IsNil() bool { return v.h == 0 }

// The value's Lua type.
//
// Returns: the type; game objects such as Shape and Vec3 are Type.Userdata.
func (v Value) Type() Type { return Type(sys.ValType(v.raw())) }

// Whether the value has a Lua type.
//
// Parameters:
//   - t: the type to test for.
//
// Returns: true if it has that type.
func (v Value) Is(t Type) bool { return v.Type() == t }

// Whether Lua would treat the value as true: everything but nil and false is.
//
// Returns: the value's truth.
func (v Value) Truthy() bool { return v.h != 0 && sys.ValToBool(v.raw()) != 0 }

// The value as a number.
//
// Returns: the number, or 0 if it isn't one.
func (v Value) ToNumber() float64 { return sys.ValToNumber(v.raw()) }

// The value as text, as Lua's tostring() gives it.
//
// Returns: the text.
func (v Value) String() string {
	h := v.raw()
	var buf [256]byte
	n := sys.ValToString(h, unsafe.Pointer(&buf[0]), int32(len(buf)))
	if int(n) <= len(buf) {
		return string(buf[:n])
	}
	big := make([]byte, n)
	sys.ValToString(h, unsafe.Pointer(&big[0]), n)
	return string(big)
}

// Reads a table field: v[field].
//
// Parameters:
//   - field: the key.
//
// Returns: the field's value, or nil.
func (v Value) Field(field string) Value {
	return Adopt(sys.ValGetField(v.raw(), sys.Str(field), int32(len(field))))
}

// Reads an array element: v[index].
//
// Parameters:
//   - index: the index. Lua indices start at 1.
//
// Returns: the element, or nil.
func (v Value) Index(index int) Value { return Adopt(sys.ValGetIndex(v.raw(), int32(index))) }

// Reads a table entry with any kind of key.
//
// Parameters:
//   - key: any Lua value used as a key: a string, number, table or object.
//
// Returns: the entry's value, or nil.
func (v Value) Get(key Value) Value { return Adopt(sys.ValGet(v.raw(), key.raw())) }

// Reads a number field of a table, faster than get<double>() because it skips creating a handle.
//
// Parameters:
//   - field: the field's name.
//
// Returns: the number, or 0 if the field isn't a number.
func (v Value) Number(field string) float64 {
	return sys.ValGetNumber(v.raw(), sys.Str(field), int32(len(field)))
}

// Sets a field of a table: `t.set("name", value)`.
//
// Parameters:
//   - field: the index, starting at 1.
//   - x: the value to store; converted to Lua.
//
// Returns: this Value, so calls can be chained.
func (v Value) Set(field string, x any) Value {
	val := ValueOf(x)
	sys.ValSetField(v.raw(), sys.Str(field), int32(len(field)), val.raw())
	return v
}

// Sets an array element: v[index] = x.
//
// Parameters:
//   - index: the index. Lua indices start at 1.
//   - x: the new value, converted to Lua.
//
// Returns: v, so calls can be chained.
func (v Value) SetIndex(index int, x any) Value {
	val := ValueOf(x)
	sys.ValSetIndex(v.raw(), int32(index), val.raw())
	return v
}

// The length of a table or string, as Lua's # operator gives it.
//
// Returns: the length.
func (v Value) Len() int { return int(sys.ValLen(v.raw())) }

// Adds a value after a table's last element.
//
// Parameters:
//   - x: the value to add; converted to Lua.
//
// Returns: this Value, so calls can be chained.
func (v Value) Append(x any) Value { return v.SetIndex(v.Len()+1, x) }

// Lists a table's keys and values, for `for (auto &[key, value] : t.Pairs())`.
//
// Returns: the range to loop over.
func (v Value) Pairs() func(yield func(key, value Value) bool) {
	return func(yield func(key, value Value) bool) {
		k := Adopt(sys.ValNext(v.raw(), 0))
		for !k.IsNil() {
			if !yield(k, v.Get(k)) {
				return
			}
			k = Adopt(sys.ValNext(v.raw(), k.raw()))
		}
	}
}

// Calls the value as a function. A Lua error in the call stops the mod, like an uncaught error in
// a Lua script; use TryCall() to handle errors yourself.
//
// Parameters:
//   - args: the arguments; each is converted to Lua.
//
// Returns: the first result. Use CallAs to convert it to a Go type.
func (v Value) Call(args ...any) Value { return CallAs[Value](v, args...) }

// Calls a method on the value, v:name(args...). A Lua error traps the mod.
//
// Parameters:
//   - name: the method's name.
//   - args: the arguments, converted to Lua.
//
// Returns: the first result. Use MethodAs to convert it to a Go type.
func (v Value) Method(name string, args ...any) Value { return MethodAs[Value](v, name, args...) }

// Calls the value as a function, ignoring its results. A Lua error traps the mod.
//
// Parameters:
//   - args: the arguments, converted to Lua.
func (v Value) Invoke(args ...any) {
	if invoke(v.raw(), args) < 0 {
		luaError("atl: call failed")
	}
}

// Calls a method on the value, v:name(args...), ignoring its results. A Lua error traps the mod.
//
// Parameters:
//   - name: the method's name.
//   - args: the arguments, converted to Lua.
func (v Value) InvokeMethod(name string, args ...any) {
	if invokeMethod(v.raw(), name, args) < 0 {
		luaError(":" + name)
	}
}

// Calls the value as a function, catching Lua errors instead of stopping the mod.
//
// Parameters:
//   - args: the arguments; each is converted to Lua.
//
// Returns: every result and true, or false if the call raised an error.
func (v Value) TryCall(args ...any) ([]Value, bool) {
	n := invoke(v.raw(), args)
	if n < 0 {
		return nil, false
	}
	return results(n), true
}

// Calls a method on the value and keeps every result, for Lua functions that return several
// values.
//
// Parameters:
//   - name: the method's name.
//   - args: the arguments; each is converted to Lua.
//
// Returns: all the results.
func (v Value) MethodAll(name string, args ...any) []Value {
	n := invokeMethod(v.raw(), name, args)
	if n < 0 {
		luaError(":" + name)
	}
	return results(n)
}

// Calls the value as a function and keeps every result.
//
// Parameters:
//   - args: the arguments; each is converted to Lua.
//
// Returns: all the results.
func (v Value) CallAll(args ...any) []Value {
	n := invoke(v.raw(), args)
	if n < 0 {
		luaError("atl: call failed")
	}
	return results(n)
}

// Compares two values with Lua's == operator.
//
// Parameters:
//   - o: the other value.
//
// Returns: true if they are equal.
func (v Value) Equals(o Value) bool { return sys.ValEquals(v.raw(), o.raw()) != 0 }

// Converts a Lua value to a Go type: numbers, strings, booleans, slices, maps, game objects, and
// any type that implements FromLua.
//
// Parameters:
//   - v: the Lua value.
//
// Returns: the value as a T, or T's zero value if it doesn't fit.
func As[T any](v Value) T {
	var out T
	fromValue(&out, v)
	return out
}

// Reads a table field and converts it to a Go type, as As does.
//
// Parameters:
//   - v: the table.
//   - field: the key.
//
// Returns: v[field] as a T.
func FieldAs[T any](v Value, field string) T { return As[T](v.Field(field)) }

// Converts an array table to a slice.
//
// Parameters:
//   - v: the table, with its elements at indices 1 to n.
//
// Returns: the elements converted to T, or nil if v isn't a table.
func AsSlice[T any](v Value) []T {
	if !v.Is(TypeTable) {
		return nil
	}
	out := make([]T, v.Len())
	for i := range out {
		fromValue(&out[i], v.Index(i+1))
	}
	return out
}

// Builds a Lua array table from Go values.
//
// Parameters:
//   - items: the elements, converted to Lua.
//
// Returns: the new table, with the elements at indices 1 to n.
func List[T any](items []T) Value {
	t := Table()
	for i := range items {
		t.SetIndex(i+1, items[i])
	}
	return t
}

// Calls a Lua function and converts its first result. A Lua error traps the mod.
//
// Parameters:
//   - fn: the function, often from Cached().
//   - args: the arguments, converted to Lua.
//
// Returns: the first result as an R.
func CallAs[R any](fn Value, args ...any) R {
	n := invoke(fn.raw(), args)
	if n < 0 {
		luaError("atl: call failed")
	}
	return firstResult[R](n)
}

// Calls a method, obj:name(args...), and converts its first result. A Lua error traps the mod.
//
// Parameters:
//   - obj: the object to call it on.
//   - name: the method's name.
//   - args: the arguments, converted to Lua.
//
// Returns: the first result as an R.
func MethodAs[R any](obj Value, name string, args ...any) R {
	n := invokeMethod(obj.raw(), name, args)
	if n < 0 {
		luaError(":" + name)
	}
	return firstResult[R](n)
}

// The Lua error message of the last failed call.
func lastError() string {
	var buf [512]byte
	n := sys.LastError(unsafe.Pointer(&buf[0]), int32(len(buf)))
	if int(n) > len(buf) {
		n = int32(len(buf))
	}
	return string(buf[:n])
}

// Traps the mod with `context` and the host's last error message.
func luaError(context string) {
	sys.AbortStr(context + ": " + lastError())
}

// Kinds of argument, converted without creating a handle where possible.
const (
	argNil = iota
	argNumber
	argBool
	argString
	argHandle
)

// One argument of a pending call.
type arg struct {
	kind   uint8
	owned  bool
	number float64
	str    string
	value  Value
}

// Converts a Go value to an arg.
func toArg(x any) arg {
	switch x := x.(type) {
	case nil:
		return arg{}
	case Value:
		if x.raw() == 0 {
			return arg{}
		}
		return arg{kind: argHandle, value: x}
	case bool:
		if x {
			return arg{kind: argBool, number: 1}
		}
		return arg{kind: argBool}
	case int:
		return arg{kind: argNumber, number: float64(x)}
	case int8:
		return arg{kind: argNumber, number: float64(x)}
	case int16:
		return arg{kind: argNumber, number: float64(x)}
	case int32:
		return arg{kind: argNumber, number: float64(x)}
	case int64:
		return arg{kind: argNumber, number: float64(x)}
	case uint:
		return arg{kind: argNumber, number: float64(x)}
	case uint8:
		return arg{kind: argNumber, number: float64(x)}
	case uint16:
		return arg{kind: argNumber, number: float64(x)}
	case uint32:
		return arg{kind: argNumber, number: float64(x)}
	case uint64:
		return arg{kind: argNumber, number: float64(x)}
	case float32:
		return arg{kind: argNumber, number: float64(x)}
	case float64:
		return arg{kind: argNumber, number: x}
	case string:
		return arg{kind: argString, str: x}
	case IntoLua:
		if nilPointer(x) {
			return arg{}
		}
		v := x.IntoLua()
		if v.IsNil() {
			return arg{}
		}
		return arg{kind: argHandle, owned: true, value: v}
	case Wrapper:
		if nilPointer(x) {
			return arg{}
		}
		v := x.Value()
		if v.raw() == 0 {
			return arg{}
		}
		return arg{kind: argHandle, value: v}
	}
	return reflectArg(reflect.ValueOf(x))
}

// True for a nil pointer, passed as nil.
func nilPointer(x any) bool {
	rv := reflect.ValueOf(x)
	return rv.Kind() == reflect.Pointer && rv.IsNil()
}

// Converts named numbers, booleans and strings, pointers (nil or the pointed-to value)
// and slices (a 1-based array table).
func reflectArg(rv reflect.Value) arg {
	switch rv.Kind() {
	case reflect.Bool:
		if rv.Bool() {
			return arg{kind: argBool, number: 1}
		}
		return arg{kind: argBool}
	case reflect.Int, reflect.Int8, reflect.Int16, reflect.Int32, reflect.Int64:
		return arg{kind: argNumber, number: float64(rv.Int())}
	case reflect.Uint, reflect.Uint8, reflect.Uint16, reflect.Uint32, reflect.Uint64, reflect.Uintptr:
		return arg{kind: argNumber, number: float64(rv.Uint())}
	case reflect.Float32, reflect.Float64:
		return arg{kind: argNumber, number: rv.Float()}
	case reflect.String:
		return arg{kind: argString, str: rv.String()}
	case reflect.Pointer:
		if rv.IsNil() {
			return arg{}
		}
		return toArg(rv.Elem().Interface())
	case reflect.Slice, reflect.Array:
		t := Table()
		for i := 0; i < rv.Len(); i++ {
			t.SetIndex(i+1, rv.Index(i).Interface())
		}
		return arg{kind: argHandle, owned: true, value: t}
	}
	sys.AbortStr("atl: can't pass a " + rv.Type().String() + " to Lua")
	return arg{}
}

// Appends the arg to the host's argument buffer.
func (a *arg) push() {
	switch a.kind {
	case argNil:
		sys.ArgNil()
	case argNumber:
		sys.ArgNumber(a.number)
	case argBool:
		sys.ArgBool(int32(a.number))
	case argString:
		sys.ArgString(sys.Str(a.str), int32(len(a.str)))
	case argHandle:
		sys.ArgValue(a.value.raw())
	}
}

// Converts every argument before the call starts, since converting may itself call Lua.
func prepare(args []any) []arg {
	out := make([]arg, len(args))
	for i, x := range args {
		out[i] = toArg(x)
	}
	sys.CallBegin()
	for i := range out {
		out[i].push()
	}
	return out
}

// Frees the handles converting the arguments created.
func release(prepared []arg) {
	for i := range prepared {
		if prepared[i].owned {
			prepared[i].value.Free()
		}
	}
}

// Calls fn(args...) on the host; returns the result count, or -1 on a Lua error.
func invoke(fn int32, args []any) int32 {
	prepared := prepare(args)
	n := sys.Call(fn)
	release(prepared)
	return n
}

// Calls obj:name(args...) on the host; returns the result count, or -1 on a Lua error.
func invokeMethod(obj int32, name string, args []any) int32 {
	prepared := prepare(args)
	n := sys.CallMethod(obj, sys.Str(name), int32(len(name)))
	release(prepared)
	return n
}

// Every result of the last call.
func results(n int32) []Value {
	out := make([]Value, n)
	for i := range out {
		out[i] = Adopt(sys.Result(int32(i)))
	}
	return out
}

// Reads the first result of the last call as R (the zero value when there was none).
// Numbers skip creating a handle.
func firstResult[R any](n int32) R {
	var out R
	if n <= 0 {
		return out
	}
	switch p := any(&out).(type) {
	case *float64:
		*p = sys.ResultNumber(0)
		return out
	case *int:
		*p = int(sys.ResultNumber(0))
		return out
	case *int32:
		*p = int32(sys.ResultNumber(0))
		return out
	case *float32:
		*p = float32(sys.ResultNumber(0))
		return out
	}
	v := Adopt(sys.Result(0))
	fromValue(&out, v)
	switch any(&out).(type) {
	case *Value, Wrapper:
	default:
		v.Free()
	}
	return out
}

// Converts v into *p. Built-in conversions: Value, booleans, numbers, strings,
// FromLua types, pointers (nil for nil) and slices (from a 1-based array table).
func fromValue(p any, v Value) {
	switch p := p.(type) {
	case *Value:
		*p = v
	case *bool:
		*p = v.Truthy()
	case *int:
		*p = int(v.ToNumber())
	case *int8:
		*p = int8(v.ToNumber())
	case *int16:
		*p = int16(v.ToNumber())
	case *int32:
		*p = int32(v.ToNumber())
	case *int64:
		*p = int64(v.ToNumber())
	case *uint:
		*p = uint(v.ToNumber())
	case *uint8:
		*p = uint8(v.ToNumber())
	case *uint16:
		*p = uint16(v.ToNumber())
	case *uint32:
		*p = uint32(v.ToNumber())
	case *uint64:
		*p = uint64(v.ToNumber())
	case *float32:
		*p = float32(v.ToNumber())
	case *float64:
		*p = v.ToNumber()
	case *string:
		if v.IsNil() {
			*p = ""
		} else {
			*p = v.String()
		}
	case FromLua:
		p.FromLua(v)
	default:
		reflectFrom(reflect.ValueOf(p).Elem(), v)
	}
}

func reflectFrom(rv reflect.Value, v Value) {
	switch rv.Kind() {
	case reflect.Bool:
		rv.SetBool(v.Truthy())
	case reflect.Int, reflect.Int8, reflect.Int16, reflect.Int32, reflect.Int64:
		rv.SetInt(int64(v.ToNumber()))
	case reflect.Uint, reflect.Uint8, reflect.Uint16, reflect.Uint32, reflect.Uint64, reflect.Uintptr:
		rv.SetUint(uint64(v.ToNumber()))
	case reflect.Float32, reflect.Float64:
		rv.SetFloat(v.ToNumber())
	case reflect.String:
		if v.IsNil() {
			rv.SetString("")
		} else {
			rv.SetString(v.String())
		}
	case reflect.Pointer:
		if v.IsNil() {
			rv.Set(reflect.Zero(rv.Type()))
			return
		}
		e := reflect.New(rv.Type().Elem())
		fromValue(e.Interface(), v)
		rv.Set(e)
	case reflect.Slice:
		if !v.Is(TypeTable) {
			rv.Set(reflect.Zero(rv.Type()))
			return
		}
		n := v.Len()
		s := reflect.MakeSlice(rv.Type(), n, n)
		for i := 0; i < n; i++ {
			fromValue(s.Index(i).Addr().Interface(), v.Index(i+1))
		}
		rv.Set(s)
	default:
		sys.AbortStr("atl: can't convert a Lua value to " + rv.Type().String())
	}
}

// The base of every game object type: Shape, Body, Player, World and the rest. It holds the Lua
// object and calls its methods. Use Valid() to see whether it refers to anything, and Exists() to
// see whether that thing is still in the game.
type Object struct {
	v Value
}

// Wraps a Lua object.
//
// Parameters:
//   - v: the Lua value.
//
// Returns: the wrapper.
func NewObject(v Value) Object { return Object{v} }

// The wrapped Lua value, for passing to functions that take a Value.
//
// Returns: the value.
func (o Object) Value() Value { return o.v }

// Whether the wrapper holds an object at all. The object may still have been destroyed; use
// Exists() for that.
//
// Returns: true if it holds one.
func (o Object) Valid() bool { return !o.v.IsNil() }

// Whether the object still exists in the game. A Shape that was destroyed, for example, is still
// Valid() but not Exists().
//
// Returns: true if it exists.
func (o Object) Exists() bool { return !o.v.IsNil() && CallAs[bool](Cached("sm.exists"), o.v) }

// Whether two wrappers refer to the same game object.
//
// Parameters:
//   - other: the other object.
//
// Returns: true if they are the same object.
func (o Object) Equals(other Wrapper) bool { return o.v.Equals(other.Value()) }

// The object as text, as Lua's tostring() gives it.
//
// Returns: the text.
func (o Object) String() string { return o.v.String() }

// Wraps a Lua object. Called for you when the game returns one.
//
// Parameters:
//   - v: the Lua value.
func (o *Object) FromLua(v Value) { o.v = v }

var cachedGlobals = map[string]Value{}

// Looks up a global by its dotted path once, then returns the same Value every time:
// CallAs[int](Cached("sm.game.getDifficulty")).
//
// Parameters:
//   - path: the path, such as "sm.game.getDifficulty".
//
// Returns: the value. Don't free it.
func Cached(path string) Value {
	if v, ok := cachedGlobals[path]; ok {
		return v
	}
	v := adoptKept(sys.ValGlobal(sys.Str(path), int32(len(path))))
	cachedGlobals[path] = v
	return v
}
