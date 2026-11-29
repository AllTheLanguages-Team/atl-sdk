// Callback slots: lets Rust closures stand in where the game expects a callback method name.
// Copyright (c) 2026 The ATL Team.

use alloc::boxed::Box;
use alloc::string::String;
use alloc::vec::Vec;

use crate::sys::Handle;
use crate::value::{Global, IntoLua, Value};

/// A stored callback: receives the Lua arguments as one Value, returns a Value.
pub type Callback = Box<dyn FnMut(&Value) -> Value>;

struct Slot {
    f: Option<Callback>,
    owner: Handle,
    used: bool,
    generation: u32,
}

static SLOTS: Global<Vec<Slot>> = Global::new(Vec::new());
static CURRENT_SELF: Global<Handle> = Global::new(0);
static DEFERRED: Global<Vec<Box<dyn FnOnce()>>> = Global::new(Vec::new());
static DEPTH: Global<u32> = Global::new(0);
static CLEANUP_HOOKS: Global<Vec<CleanupHook>> = Global::new(Vec::new());

/// The script instance whose code is running right now. Callbacks, GUIs and triggers created now
/// belong to it and are freed when it is destroyed.
///
/// # Returns
/// The instance's handle, or 0 outside any script.
pub fn current_self() -> Handle {
    unsafe { *CURRENT_SELF.get() }
}

/// Runs `f` with `self_h` as the running script instance.
pub(crate) fn with_self<R>(self_h: Handle, f: impl FnOnce() -> R) -> R {
    let saved = core::mem::replace(unsafe { CURRENT_SELF.get() }, self_h);
    let r = f();
    unsafe { *CURRENT_SELF.get() = saved };
    r
}

/// Queues work to run once the current call from the game has returned. Use it to destroy or change
/// something from inside a callback that belongs to it.
///
/// # Arguments
/// * `f` - the work to run.
pub fn defer(f: impl FnOnce() + 'static) {
    unsafe { DEFERRED.get() }.push(Box::new(f));
}

/// Marks a call from the game into the mod. When the outermost one ends, deferred work runs.
pub(crate) struct Entry(());
pub(crate) fn enter() -> Entry {
    unsafe { *DEPTH.get() += 1 };
    Entry(())
}
impl Drop for Entry {
    fn drop(&mut self) {
        let depth = unsafe { DEPTH.get() };
        if *depth > 1 {
            *depth -= 1;
            return;
        }
        // Outermost: run deferred work before leaving the mod.
        loop {
            let next = {
                let list = unsafe { DEFERRED.get() };
                if list.is_empty() {
                    None
                } else {
                    Some(list.remove(0))
                }
            };
            match next {
                Some(f) => f(),
                None => break,
            }
        }
        unsafe { *DEPTH.get() -= 1 };
    }
}

/// Turns a Rust closure into a method name, for game functions that take the name of a method to
/// call later. The method calls the closure with the game's arguments (args.get(1) is the first
/// one). It's
/// freed with the script, like GUI callbacks.
///
/// # Arguments
/// * `f` - the function to call.
///
/// # Returns
/// The method name to pass to the game.
pub fn bind_callback<F, R>(mut f: F) -> (i32, String)
where
    F: FnMut(&Value) -> R + 'static,
    R: IntoLua,
{
    let slots = unsafe { SLOTS.get() };
    let id = match slots.iter().position(|s| !s.used) {
        Some(i) => i,
        None => {
            slots.push(Slot { f: None, owner: 0, used: false, generation: 0 });
            slots.len() - 1
        }
    };
    let slot = &mut slots[id];
    slot.f = Some(Box::new(move |args: &Value| Value::from(&f(args))));
    slot.owner = current_self();
    slot.used = true;
    slot.generation = slot.generation.wrapping_add(1);
    let name = crate::global!("sm.allthelanguages.bindCallback").call::<String>((id as i32,));
    (id as i32, name)
}

/// Frees a callback stored with bind_callback(). Safe to call from inside that callback.
///
/// # Arguments
/// * `id` - the slot id bind_callback() returned.
pub fn unbind_callback(id: i32) {
    let slots = unsafe { SLOTS.get() };
    if id < 0 || id as usize >= slots.len() || !slots[id as usize].used {
        return;
    }
    let slot = &mut slots[id as usize];
    let f = slot.f.take();
    slot.used = false;
    slot.owner = 0;
    drop(f);
}

/// Called when a script instance is destroyed or its client/server side goes away.
pub type CleanupHook = fn(self_h: Handle, destroying: bool);

/// Adds a hook that releases per-script resources (GUIs, triggers and the like) when a script
/// instance goes away.
///
/// # Arguments
/// * `hook` - the function to call with the instance and whether it is being destroyed.
pub fn register_cleanup(hook: CleanupHook) {
    let hooks = unsafe { CLEANUP_HOOKS.get() };
    if !hooks.iter().any(|h| *h as usize == hook as usize) {
        hooks.push(hook);
    }
}

/// Runs the cleanup hooks for a script instance and frees the callbacks it owns.
///
/// # Arguments
/// * `self_h` - the script instance.
/// * `destroying` - true when the instance is being destroyed, false when only one side of it
///   (client or server) goes away.
pub fn release_owned_by(self_h: Handle, destroying: bool) {
    let hooks: Vec<CleanupHook> = unsafe { CLEANUP_HOOKS.get() }.clone();
    for hook in hooks {
        hook(self_h, destroying);
    }
    if destroying {
        return;
    }
    let owned: Vec<i32> = unsafe { SLOTS.get() }
        .iter()
        .enumerate()
        .filter(|(_, s)| s.used && s.owner == self_h)
        .map(|(i, _)| i as i32)
        .collect();
    for id in owned {
        unbind_callback(id);
    }
}

/// The export the loader calls when a bound callback fires: runs slot `id` with the
/// callback's arguments and returns its result handle.
#[no_mangle]

/// Called by the loader when a bound callback fires. Not for mod code.
///
/// # Arguments
/// * `id` - the callback's slot id.
/// * `args` - the callback's arguments, as a handle.
///
/// # Returns
/// The callback's result, as a handle.
pub extern "C" fn atl_callback(id: i32, args: Handle) -> Handle {
    let _entry = enter();
    let taken = {
        let slots = unsafe { SLOTS.get() };
        if id < 0 || id as usize >= slots.len() || !slots[id as usize].used {
            return 0;
        }
        let slot = &mut slots[id as usize];
        slot.f.take().map(|f| (f, slot.owner, slot.generation))
    };
    // A callback that is already running (it re-entered itself) does nothing.
    let Some((mut f, owner, generation)) = taken else { return 0 };
    let result = with_self(owner, || f(&Value::borrow(args)));
    // Put it back unless it was unbound (or the slot reused) meanwhile.
    let slots = unsafe { SLOTS.get() };
    if let Some(slot) = slots.get_mut(id as usize) {
        if slot.used && slot.generation == generation && slot.f.is_none() {
            slot.f = Some(f);
        }
    }
    result.release()
}
