// godot
use godot::prelude::*;
struct MyExtension;
#[gdextension]
unsafe impl ExtensionLibrary for MyExtension {}

// rust zone
#[path = "mod.rs"]
pub mod general;

#[derive(Default, GodotClass)]
#[class(init, base=Node)]
pub struct Derer {}
