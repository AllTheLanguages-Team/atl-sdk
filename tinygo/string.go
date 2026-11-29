// ToString and Format.
// Copyright (c) 2026 The ATL Team.

package atl

import (
	"reflect"
	"strconv"
	"strings"
	"unsafe"

	"atl/sys"
)

// Something that can turn itself into text for Format and the logging functions. Implement it on
// your own type to make it formattable.
type Stringer interface {
	// Turns the value into text.
	//
	// Returns: the text.
	String() string
}

// Turns a value into text for Format and the logging functions: strings, booleans, integers in
// decimal, floats as Lua prints them, and Stringers.
//
// Parameters:
//   - x: the value.
//
// Returns: the text.
func ToString(x any) string {
	switch x := x.(type) {
	case nil:
		return "nil"
	case string:
		return x
	case bool:
		if x {
			return "true"
		}
		return "false"
	case int:
		return strconv.FormatInt(int64(x), 10)
	case int8:
		return strconv.FormatInt(int64(x), 10)
	case int16:
		return strconv.FormatInt(int64(x), 10)
	case int32:
		return strconv.FormatInt(int64(x), 10)
	case int64:
		return strconv.FormatInt(x, 10)
	case uint:
		return strconv.FormatUint(uint64(x), 10)
	case uint8:
		return strconv.FormatUint(uint64(x), 10)
	case uint16:
		return strconv.FormatUint(uint64(x), 10)
	case uint32:
		return strconv.FormatUint(uint64(x), 10)
	case uint64:
		return strconv.FormatUint(x, 10)
	case float32:
		return formatNumber(float64(x))
	case float64:
		return formatNumber(x)
	case Stringer:
		return x.String()
	case error:
		return x.Error()
	}
	rv := reflect.ValueOf(x)
	switch rv.Kind() {
	case reflect.Bool:
		return ToString(rv.Bool())
	case reflect.Int, reflect.Int8, reflect.Int16, reflect.Int32, reflect.Int64:
		return strconv.FormatInt(rv.Int(), 10)
	case reflect.Uint, reflect.Uint8, reflect.Uint16, reflect.Uint32, reflect.Uint64, reflect.Uintptr:
		return strconv.FormatUint(rv.Uint(), 10)
	case reflect.Float32, reflect.Float64:
		return formatNumber(rv.Float())
	case reflect.String:
		return rv.String()
	}
	return "<" + rv.Type().String() + ">"
}

// Whole numbers print without a fraction, anything else through Lua's tostring,
// so the output matches what a Lua mod would print.
func formatNumber(v float64) string {
	if v == float64(int64(v)) && v < 1e15 && v > -1e15 {
		return strconv.FormatInt(int64(v), 10)
	}
	h := sys.ValNumber(v)
	var buf [64]byte
	n := sys.ValToString(h, unsafe.Pointer(&buf[0]), int32(len(buf)))
	sys.ValFree(h)
	if int(n) > len(buf) {
		n = int32(len(buf))
	}
	return string(buf[:n])
}

// Builds a string by replacing each "{}" with the next argument, turned into text by ToString:
// Format("pos {} speed {}", pos, 12.5). Arguments beyond the last "{}" are ignored.
//
// Parameters:
//   - format: the text, with "{}" placeholders.
//   - args: the values to fill in.
//
// Returns: the finished text.
func Format(format string, args ...any) string {
	var out strings.Builder
	for _, a := range args {
		i := strings.Index(format, "{}")
		if i < 0 {
			break
		}
		out.WriteString(format[:i])
		out.WriteString(ToString(a))
		format = format[i+2:]
	}
	out.WriteString(format)
	return out.String()
}
