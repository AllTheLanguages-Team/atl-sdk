// AllTheLanguages Rust SDK: `use atl::prelude::*;` to get the whole sm API.
// Copyright (c) 2026 The ATL Team.

#![no_std]
#![allow(clippy::new_without_default)]

extern crate alloc;

pub mod callback;
pub mod math;
pub mod script;
pub mod sm;
pub mod sys;
pub mod value;
pub mod wire;

#[cfg(all(feature = "runtime", target_arch = "wasm32"))]
mod runtime;

pub struct SdkVersion {
    pub major: u32,
    pub minor: u32,
    pub micro: u32,
}

pub use atl_macros::{class, client, server, Message};
pub use value::{
    invoke, invoke_method, lua_error, Arg, Args, FromLua, GlobalCell, IntoLua, Key, Nil, Object, Pairs, Type, Value,
};

/// Everything a mod usually needs.
pub mod prelude {
    pub use crate::script::{
        bind_chat_command, call_base, this, with_mut, CharacterClass, ChatParam, ClientNetwork,
        ClientScriptableObjectClass, ClientShapeClass, GameClass, HarvestableClass, Mod, PlayerClass,
        ScriptableObjectClass, ServerNetwork, ServerShapeClass, ShapeClass, TerrainScript, ToolClass, UnitClass,
        WorldClass,
    };
    pub use crate::sm::*;
    pub use crate::wire::Message;
    pub use atl_macros::Message;
    pub use crate::{class, client, export_mod, global, server, FromLua, IntoLua, Nil, Object, Type, Value};
    pub use alloc::boxed::Box;
    pub use alloc::string::{String, ToString};
    pub use alloc::vec::Vec;
    pub use alloc::{format, vec};
}

#[doc(hidden)]
pub mod __private {
    pub use alloc::format;
}

/// Logs an info line.
#[macro_export]
macro_rules! info {
    ($($arg:tt)*) => { $crate::sm::log::info(&$crate::__private::format!($($arg)*)) };
}
/// Logs a warning.
#[macro_export]
macro_rules! warn {
    ($($arg:tt)*) => { $crate::sm::log::warn(&$crate::__private::format!($($arg)*)) };
}
/// Logs an error.
#[macro_export]
macro_rules! error {
    ($($arg:tt)*) => { $crate::sm::log::error(&$crate::__private::format!($($arg)*)) };
}

/// This mod's id, as given in its mod.json.
///
/// # Returns
/// The id.
pub fn mod_id() -> alloc::string::String {
    let mut buf = [0u8; 256];
    let n = unsafe { sys::mod_id(buf.as_mut_ptr(), buf.len() as i32) }.max(0) as usize;
    if n <= buf.len() {
        return alloc::string::String::from_utf8_lossy(&buf[..n]).into_owned();
    }
    let mut big = alloc::vec![0u8; n];
    unsafe { sys::mod_id(big.as_mut_ptr(), n as i32) };
    alloc::string::String::from_utf8_lossy(&big).into_owned()
}

pub const SDK_VERSION: SdkVersion = SdkVersion {
    major: 1,
    minor: 0,
    micro: 0,
};