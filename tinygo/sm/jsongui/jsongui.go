// GUIs built from a table "DOM" (sm.jsonGui; see sm.JsonGui).
// Copyright (c) 2026 The ATL Team.

package jsongui

import (
	"atl"
	"atl/sm"
)

// Creates a JsonGui.
//
// Parameters:
//   - settings: how the GUI behaves: isHud, isInteractive, needsCursor, hidesHotbar,
//     backgroundAlpha and so on (see GuiOptions). Pass nil for the defaults.
//
// Returns: the GUI.
func Create(settings atl.Value) sm.JsonGui {
	return atl.CallAs[sm.JsonGui](atl.Cached("sm.jsonGui.createGui"), settings)
}

// A screen size, in 720p units.
type ViewSize struct {
	Width, Height int
}

// [client] The size of the game window, in the 720p units JsonGui layouts use.
//
// Returns: the width and height.
func ReadViewSize() ViewSize {
	r := atl.Cached("sm.jsonGui.getViewSize").CallAll()
	return ViewSize{sm.At[int](r, 0), sm.At[int](r, 1)}
}
