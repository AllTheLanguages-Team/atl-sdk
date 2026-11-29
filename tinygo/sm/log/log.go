// Writing to the game log. `format` uses "{}" placeholders, as atl.Format.
// Copyright (c) 2026 The ATL Team.

package log

import "atl"

// Writes an info line to the log.
//
// Parameters:
//   - format: the text, with "{}" placeholders.
//   - args: the values to fill in.
func Info(format string, args ...any) {
	atl.Cached("sm.log.info").Invoke(atl.Format(format, args...))
}

// Writes a warning to the log.
//
// Parameters:
//   - format: the text, with "{}" placeholders.
//   - args: the values to fill in.
func Warn(format string, args ...any) {
	atl.Cached("sm.log.warning").Invoke(atl.Format(format, args...))
}

// Writes an error to the log. It doesn't stop the mod.
//
// Parameters:
//   - format: the text, with "{}" placeholders.
//   - args: the values to fill in.
func Error(format string, args ...any) {
	atl.Cached("sm.log.error").Invoke(atl.Format(format, args...))
}
