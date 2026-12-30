//! What the settings file and the script with the hotkeys have in common.

pub mod comparison;
mod outcome;
mod versions;

use std::path::Path;

pub use self::outcome::{FileOnDisk, Reapplied, SaveOutcome};
pub use self::versions::{EarlierVersion, Versions};

/// Compares two paths as Windows does, which doesn't tell upper and lower case apart.
pub fn is_same_file(one: &Path, other: &Path) -> bool {
    let normal = |path: &Path| path.to_string_lossy().to_lowercase().replace('/', "\\");
    normal(one) == normal(other)
}
