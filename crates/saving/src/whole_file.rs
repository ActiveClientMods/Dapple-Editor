//! Writes small files that belong to the app itself.

use std::ffi::OsString;
use std::io;
use std::path::Path;

use crate::file_system::FileSystem;

/// Writes a file and creates its folder. A file with this name is lost.
///
/// The content is written under another name first, so a crash never leaves half of a file. It makes no backup, so
/// it is not for files of the user. See [`crate::SafeSave`] for them.
///
/// # Errors
///
/// Fails when Windows refuses a step. The old file is still there then.
pub fn write_whole(files: &dyn FileSystem, path: &Path, content: &[u8]) -> io::Result<()> {
    let mut name = path.file_name().map(OsString::from).unwrap_or_default();
    name.push(".tmp");
    let unfinished = path.with_file_name(name);
    if let Some(folder) = path.parent() {
        files.create_folder(folder)?;
    }
    match files.remove(&unfinished) {
        // Usually there is none. A crash can leave one
        Err(error) if error.kind() != io::ErrorKind::NotFound => return Err(error),
        _ => {}
    }
    files.create(&unfinished, content)?;
    files.rename(&unfinished, path).inspect_err(|_| {
        // The first error says more than one about the leftover
        let _ = files.remove(&unfinished);
    })
}
