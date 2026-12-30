//! The program `whkd`.
//!
//! It reads its file only when it starts, and ends when it doesn't accept it. It can't check a file.

mod running_whkds;
#[allow(
    clippy::module_inception,
    reason = "the folder and its main type are about the same program"
)]
mod whkd;
mod windows_whkds;

pub use running_whkds::{RunningWhkd, RunningWhkds};
pub use whkd::Whkd;
pub use windows_whkds::WindowsWhkds;
