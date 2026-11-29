// Callback slots: lets Go funcs stand in where the game expects a callback method name.
// Copyright (c) 2026 The ATL Team.

package atl

import "atl/sys"

// A stored callback: receives the Lua arguments as one Value, returns a Value.
type Callback func(args Value) Value

// One numbered callback slot and the script instance that owns it.
type callbackSlot struct {
	fn    Callback
	owner int32
	used  bool
}

// All callback slots; the slot number is the id the Lua side calls back with.
var callbackSlots []callbackSlot

// Work queued to run at the start of the next callback.
var deferred []func()

// The script instance whose code is running, which owns new callbacks and GUIs.
var currentSelf int32

// Queues work to run at the start of the next callback, outside whatever is running now. Use it to
// destroy or change something from inside a callback that belongs to it.
//
// Parameters:
//   - fn: the work to run.
func Defer(fn func()) { deferred = append(deferred, fn) }

// Runs deferred work.
func runDeferred() {
	for len(deferred) > 0 {
		fn := deferred[len(deferred)-1]
		deferred = deferred[:len(deferred)-1]
		fn()
	}
}

// The script instance whose code is running right now. Callbacks, GUIs and triggers created now
// belong to it and are freed when it is destroyed.
//
// Returns: the instance's handle, or 0 outside any script.
func CurrentSelf() int32 { return currentSelf }

// A call from the loader in progress (see BeginCall).
type CallFrame struct {
	mark  int
	saved int32
}

// Starts a call from the loader on behalf of a script instance, and runs deferred work. Values
// created until the matching EndCall are freed by it. Dispatch does this for you.
//
// Parameters:
//   - self: the script instance the call is for.
//
// Returns: the frame to pass to EndCall.
func BeginCall(self int32) CallFrame {
	f := CallFrame{mark: len(temps), saved: currentSelf}
	depth++
	currentSelf = self
	runDeferred()
	return f
}

// Ends a call started with BeginCall, freeing the values created during it.
//
// Parameters:
//   - f: the frame BeginCall returned.
func EndCall(f CallFrame) {
	currentSelf = f.saved
	endScope(f.mark)
	depth--
}

// Runs a function as a call from the loader on behalf of a script instance, between BeginCall and
// EndCall.
//
// Parameters:
//   - self: the script instance the call is for.
//   - fn: the work to run.
//
// Returns: fn's result, as a new raw handle for the loader.
func Dispatch(self int32, fn func() Value) int32 {
	f := BeginCall(self)
	var h int32
	if r := fn().raw(); r != 0 {
		h = sys.ValDup(r)
	}
	EndCall(f)
	return h
}

// Stores a Go function where the game expects the name of a callback method, such as a GUI
// button callback. The callback belongs to the running script and is freed with it.
//
// Parameters:
//   - fn: the function; it receives the Lua arguments as one list and returns a Value.
//
// Returns: the Lua method name to give the game, and the slot id to pass to UnbindCallback.
func BindCallback(fn Callback) (string, int) {
	id := -1
	for i := range callbackSlots {
		if !callbackSlots[i].used {
			id = i
			break
		}
	}
	if id < 0 {
		callbackSlots = append(callbackSlots, callbackSlot{})
		id = len(callbackSlots) - 1
	}
	callbackSlots[id] = callbackSlot{fn: fn, owner: currentSelf, used: true}
	return CallAs[string](Cached("sm.allthelanguages.bindCallback"), id), id
}

// Frees a callback stored with BindCallback. Safe to call from inside that callback.
//
// Parameters:
//   - id: the slot id BindCallback returned.
func UnbindCallback(id int) {
	if id < 0 || id >= len(callbackSlots) || !callbackSlots[id].used {
		return
	}
	callbackSlots[id] = callbackSlot{}
}

// Called when a script instance is destroyed or its client/server side goes away.
type CleanupHook func(self int32, destroying bool)

// Hooks that release per-script resources (GUIs, triggers, ...).
var cleanupHooks []CleanupHook

// Adds a hook that releases per-script resources when a script instance goes away. Returns a bool
// so it can initialize a package-level variable: var _ = atl.RegisterCleanup(...).
//
// Parameters:
//   - hook: the function to call with the instance and whether it is being destroyed.
//
// Returns: always true.
func RegisterCleanup(hook CleanupHook) bool {
	cleanupHooks = append(cleanupHooks, hook)
	return true
}

// Runs the cleanup hooks for a script instance and frees the callbacks it owns.
//
// Parameters:
//   - self: the script instance.
//   - destroying: true when the instance is being destroyed, false when only one side of it
//     (client or server) goes away.
func ReleaseOwnedBy(self int32, destroying bool) {
	for _, hook := range cleanupHooks {
		hook(self, destroying)
	}
	if destroying {
		return
	}
	for i := range callbackSlots {
		if callbackSlots[i].used && callbackSlots[i].owner == self {
			UnbindCallback(i)
		}
	}
}

// The export the loader calls when a bound callback fires: runs slot `id`
// with the callback's arguments and returns its result handle.
//
//go:wasmexport atl_callback
func atlCallback(id int32, args int32) int32 {
	owner := currentSelf
	if id >= 0 && int(id) < len(callbackSlots) && callbackSlots[id].used {
		owner = callbackSlots[id].owner
	}
	return Dispatch(owner, func() Value {
		if id < 0 || int(id) >= len(callbackSlots) || !callbackSlots[id].used {
			return Value{}
		}
		return callbackSlots[id].fn(Borrow(args))
	})
}
