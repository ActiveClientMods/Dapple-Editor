//! Files for `whkd`.
//!
//! `whkd` can't be asked whether it accepts a file. It ends when it doesn't know a key. At any other line that it
//! can't read, it says nothing and ignores all hotkeys below it. So these lines are found here, and no change can
//! add one.

mod broken_part;
mod correct;
mod edit;
mod key_layout;
mod key_names;
mod keys;
mod mistake;
mod open_ends;
mod per_program;
mod places;
mod reader;
mod whkdrc;

pub use broken_part::BrokenPart;
pub use key_layout::KeyLayout;
pub use mistake::WhkdMistake;
pub use whkdrc::Whkdrc;
