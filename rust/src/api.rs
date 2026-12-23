use godot::prelude::*;

#[derive(GodotClass)]
#[class(init, base=Node)]
struct Api {}

#[godot_api]
impl Api {
    #[func]
    fn execute() {}
}
