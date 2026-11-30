#![no_std]
extern crate alloc;

use atl::prelude::*;

mod jumper;
mod lamp;

// Mod-wide code: runs once per side as soon as the mod loads, with nothing placed.
#[derive(Default)]
struct HelloMod;

impl Mod for HelloMod {
    fn server_on_create(&mut self) {
        log::info!("Hello Rust is running on the server");
    }
    fn client_on_create(&mut self) {
        log::info!("Hello Rust is running on the client");
    }
}
atl::export_mod!(HelloMod);
