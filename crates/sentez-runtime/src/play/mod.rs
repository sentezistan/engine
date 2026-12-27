//! The egui-facing half of Play, shared by every client that shows a running game:
//! egui input to the Luau input bridge, and the game's `CurrentCamera` as a render camera.

pub mod camera;
pub mod cursor;
pub mod input;
pub mod key_gate;
pub mod text_box;
