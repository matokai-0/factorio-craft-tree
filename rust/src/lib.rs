// godot
use godot::prelude::*;
struct MyExtension;
#[gdextension]
unsafe impl ExtensionLibrary for MyExtension {}

// rust zone
#[path = "mod.rs"]
pub mod general;
