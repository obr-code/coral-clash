use godot::prelude::*;

struct MyExtension;

#[gdextension]
unsafe impl ExtensionLibrary for MyExtension {}

mod board;
mod game;
mod piece;
mod selector;
mod state;
mod utils;