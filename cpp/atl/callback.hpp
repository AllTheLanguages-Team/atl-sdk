// Callback slots: lets C++ lambdas stand in where the game expects a callback method name.
// Copyright (c) 2026 The ATL Team.
#pragma once

#include "function.hpp"
#include "value.hpp"

namespace atl::detail {

/// A stored callback: receives the Lua arguments as one Value, returns a Value.
using Callback = Function<Value(const Value &args)>;

/// One numbered callback slot and the script instance that owns it.
struct CallbackSlot {
    Callback fn;
    atl_value owner = 0;
    bool used = false;
};

/// All callback slots; the slot number is the id the Lua side calls back with.
inline Vector<CallbackSlot> &callbackSlots() {
    static Vector<CallbackSlot> slots;
    return slots;
}

/// Work queued to run at the start of the next callback.
inline Vector<Function<void()>> &deferred() {
    static Vector<Function<void()>> list;
    return list;
}
/// Callbacks unbound during a call, kept alive until that call has returned.
inline Vector<Callback> &callbackGraveyard() {
    static Vector<Callback> graveyard;
    return graveyard;
}
/// Destroys unbound callbacks and runs deferred work.
inline void collectGraveyard() {
    callbackGraveyard().clear();
    auto &list = deferred();
    while (!list.empty()) {
        Function<void()> fn = move(list.back());
        list.pop();
        fn();
    }
}
/// The script instance whose code is running, which owns new callbacks and GUIs.
inline atl_value &currentSelf() {
    static atl_value self = 0;
    return self;
}

/// Adapts a lambda taking a Value to the Callback signature; a void result becomes nil.
template <class F> Callback toCallback(F fn) {
    if constexpr (is_same_v<decltype(fn(static_cast<const Value &>(Value()))), void>) {
        return [fn](const Value &args) mutable -> Value {
            fn(args);
            return Value();
        };
    } else {
        return [fn](const Value &args) mutable -> Value { return Value::from(fn(args)); };
    }
}
/// Stores fn in a free slot and returns the name of a Lua method that calls it.
/// The slot id is written to *outId.
template <class F> String bindCallback(F fn, int *outId) {
    auto &slots = callbackSlots();
    int id = -1;
    for (size_t i = 0; i < slots.size(); i++) {
        if (!slots[i].used) {
            id = static_cast<int>(i);
            break;
        }
    }
    if (id < 0) {
        slots.push({});
        id = static_cast<int>(slots.size() - 1);
    }
    slots[id].fn = toCallback(move(fn));
    slots[id].owner = currentSelf();
    slots[id].used = true;
    *outId = id;
    return ATL_GLOBAL("sm.allthelanguages.bindCallback").call<String>(id);
}

/// Frees a callback slot. Safe to call from inside that callback.
inline void unbindCallback(int id) {
    auto &slots = callbackSlots();
    if (id < 0 || static_cast<size_t>(id) >= slots.size() || !slots[id].used) return;
    callbackGraveyard().push(move(slots[id].fn));
    slots[id] = {};
}
/// Called when a script instance is destroyed or its client/server side goes away.
using CleanupHook = void (*)(atl_value self, bool destroying);

/// Hooks that release per-script resources (GUIs, triggers, ...).
inline Vector<CleanupHook> &cleanupHooks() {
    static Vector<CleanupHook> hooks;
    return hooks;
}
/// Adds a cleanup hook. Returns true so it can initialize a static.
inline bool registerCleanup(CleanupHook hook) {
    cleanupHooks().push(hook);
    return true;
}

/// Runs the cleanup hooks for a script instance and frees the callbacks it owns.
inline void releaseOwnedBy(atl_value self, bool destroying) {
    for (CleanupHook hook : cleanupHooks()) hook(self, destroying);
    if (destroying) return;
    auto &slots = callbackSlots();
    for (size_t i = 0; i < slots.size(); i++)
        if (slots[i].used && slots[i].owner == self) unbindCallback(static_cast<int>(i));
}

} // namespace atl::detail

/// The export the loader calls when a bound callback fires: runs slot `id`
/// with the callback's arguments and returns its result handle.
extern "C" __attribute__((weak, export_name("atl_callback"))) atl_value atl_callback(int id, atl_value args) {
    auto &slots = atl::detail::callbackSlots();
    atl::detail::collectGraveyard();
    if (id < 0 || static_cast<size_t>(id) >= slots.size() || !slots[id].used) return 0;
    atl_value saved = atl::detail::currentSelf();
    atl::detail::currentSelf() = slots[id].owner;
    atl::Value result = slots[id].fn(atl::Value::borrow(args));
    atl::detail::currentSelf() = saved;
    return result.release();
}
