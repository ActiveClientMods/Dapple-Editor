//! Files for `whkd`.
//!
//! `whkd` can't be asked whether it accepts a file. It just ends when it doesn't. So everything it refuses is
//! refused here too, and also the few things it accepts without doing what they look like.

mod edit;
mod key_layout;
mod key_names;
mod keys;
mod mistake;
mod open_ends;
mod per_program;
mod whkdrc;

pub use key_layout::KeyLayout;
pub use mistake::WhkdMistake;
pub use whkdrc::Whkdrc;
