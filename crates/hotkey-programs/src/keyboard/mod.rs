//! The keyboard: which keys somebody presses, and what is on them.

mod key_recorder;
mod keyboard_hook;
mod recording;

pub use key_recorder::{KeyRecorder, RecordError};
pub use keyboard_hook::{KeyboardHook, character_on};
