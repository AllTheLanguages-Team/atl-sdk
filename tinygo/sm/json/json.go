// JSON (sm.json).
// Copyright (c) 2026 The ATL Team.

package json

import "atl"

// Reads JSON text into a Lua value.
//
// Parameters:
//   - text: the JSON text.
//
// Returns: the value.
func Parse(text string) atl.Value { return atl.Cached("sm.json.parseJsonString").Call(text) }

// Turns a Lua value into JSON text.
//
// Parameters:
//   - v: the value to convert: a table, number, string or bool.
//   - pretty: true to indent the text for reading.
//
// Returns: the JSON text.
func Stringify(v atl.Value, pretty bool) string {
	return atl.CallAs[string](atl.Cached("sm.json.writeJsonString"), v, pretty)
}

// Reads a JSON file.
//
// Parameters:
//   - path: the file's path, such as "$CONTENT_DATA/data.json".
//
// Returns: the file's contents.
func Open(path string) atl.Value { return atl.Cached("sm.json.open").Call(path) }

// Whether a file exists.
//
// Parameters:
//   - path: the file's path.
//
// Returns: true if it exists.
func Exists(path string) bool { return atl.CallAs[bool](atl.Cached("sm.json.fileExists"), path) }

// Writes a table to a JSON file. Only works in folders the game lets mods write to, such as
// "$CONTENT_DATA/...".
//
// Parameters:
//   - root: the table to write; nested tables become JSON objects or arrays.
//   - path: the file's path.
func Save(root atl.Value, path string) { atl.Cached("sm.json.save").Invoke(root, path) }
