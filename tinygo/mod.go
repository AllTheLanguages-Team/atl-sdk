// atl.Mod: the mod-wide lifecycle callbacks the loader calls.
// Copyright (c) 2026 The ATL Team.

package atl

import (
	"unsafe"

	"atl/sys"
)

// Code that runs for the whole mod, without anything placed: define any of these callbacks on a
// type and register it with SetMod. The loader calls each callback once per tick, however many
// players there are.
type Mod interface {
	// Called once on the server when the mod starts.
	ServerOnCreate()

	// Called on the server every physics tick, 40 times a second.
	//
	// Parameters:
	//   - dt: the time since the last tick, in seconds.
	ServerOnFixedUpdate(dt float64)

	// Called on the server when the mod shuts down.
	ServerOnDestroy()

	// Called once on each client when the mod starts.
	ClientOnCreate()

	// Called on each client every physics tick.
	//
	// Parameters:
	//   - dt: the time since the last tick, in seconds.
	ClientOnFixedUpdate(dt float64)

	// Called on each client every rendered frame.
	//
	// Parameters:
	//   - dt: the time since the last frame, in seconds.
	ClientOnUpdate(dt float64)

	// Called on each client when the mod shuts down.
	ClientOnDestroy()
}

// The SetMod instance, if any.
var mod any

// Registers the mod-wide lifecycle object (see Mod). Call it from main() or a package-level var.
//
// Parameters:
//   - m: a value whose type defines any of the Mod callbacks.
func SetMod(m any) { mod = m }

// This mod's id, as given in its mod.json.
//
// Returns: the id.
func ModID() string {
	var buf [256]byte
	n := sys.ModID(unsafe.Pointer(&buf[0]), int32(len(buf)))
	if int(n) <= len(buf) {
		return string(buf[:max(n, 0)])
	}
	big := make([]byte, n)
	sys.ModID(unsafe.Pointer(&big[0]), n)
	return string(big)
}

// Runs a lifecycle callback of the SetMod instance, if it defines it.
func lifecycle[I any](call func(I)) {
	if m, ok := mod.(I); ok {
		Dispatch(currentSelf, func() Value {
			call(m)
			return Value{}
		})
	}
}

// The SetMod lifecycle callbacks the loader calls.
//
//go:wasmexport server_onCreate
func modServerOnCreate() {
	lifecycle(func(m interface{ ServerOnCreate() }) { m.ServerOnCreate() })
}

//go:wasmexport server_onFixedUpdate
func modServerOnFixedUpdate(dt float64) {
	lifecycle(func(m interface{ ServerOnFixedUpdate(float64) }) { m.ServerOnFixedUpdate(dt) })
}

//go:wasmexport server_onDestroy
func modServerOnDestroy() {
	lifecycle(func(m interface{ ServerOnDestroy() }) { m.ServerOnDestroy() })
}

//go:wasmexport client_onCreate
func modClientOnCreate() {
	lifecycle(func(m interface{ ClientOnCreate() }) { m.ClientOnCreate() })
}

//go:wasmexport client_onFixedUpdate
func modClientOnFixedUpdate(dt float64) {
	lifecycle(func(m interface{ ClientOnFixedUpdate(float64) }) { m.ClientOnFixedUpdate(dt) })
}

//go:wasmexport client_onUpdate
func modClientOnUpdate(dt float64) {
	lifecycle(func(m interface{ ClientOnUpdate(float64) }) { m.ClientOnUpdate(dt) })
}

//go:wasmexport client_onDestroy
func modClientOnDestroy() {
	lifecycle(func(m interface{ ClientOnDestroy() }) { m.ClientOnDestroy() })
}
