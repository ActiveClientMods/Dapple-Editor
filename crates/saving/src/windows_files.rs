//! The real file system.

use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::os::windows::io::AsRawHandle;
use std::path::{Path, PathBuf};
use std::thread;
use std::time::Duration;

use windows::Win32::Foundation::HANDLE;
use windows::Win32::Storage::FileSystem::{
    BY_HANDLE_FILE_INFORMATION, GetFileInformationByHandle, REPLACE_FILE_FLAGS, ReplaceFileW,
};
use windows::core::{HSTRING, PCWSTR};

use crate::file_system::FileSystem;

/// How long a moment is.
const MOMENT: Duration = Duration::from_millis(50);

/// The files on the disks of this computer.
#[derive(Debug, Clone, Copy, Default)]
pub struct WindowsFiles;

impl FileSystem for WindowsFiles {
    fn read(&self, path: &Path) -> io::Result<Vec<u8>> {
        fs::read(path)
    }

    fn create(&self, path: &Path, content: &[u8]) -> io::Result<()> {
        write_and_flush(
            OpenOptions::new().write(true).create_new(true).open(path)?,
            content,
        )
    }

    fn replace(&self, replaced: &Path, replacement: &Path) -> io::Result<()> {
        let replaced_name = HSTRING::from(replaced);
        let replacement_name = HSTRING::from(replacement);
        // SAFETY: both names live until the call returns, and the optional arguments may be empty
        let result = unsafe {
            ReplaceFileW(
                &replaced_name,
                &replacement_name,
                PCWSTR::null(),
                REPLACE_FILE_FLAGS(0),
                None,
                None,
            )
        };
        result.map_err(io::Error::from).or_else(|error| {
            // Error 1176 leaves only the replacement, still under its old name
            match replaced.try_exists() {
                Ok(false) => fs::rename(replacement, replaced),
                _ => Err(error),
            }
        })
    }

    fn rename(&self, from: &Path, to: &Path) -> io::Result<()> {
        fs::rename(from, to)
    }

    fn overwrite(&self, path: &Path, content: &[u8]) -> io::Result<()> {
        write_and_flush(
            OpenOptions::new().write(true).truncate(true).open(path)?,
            content,
        )
    }

    fn remove(&self, path: &Path) -> io::Result<()> {
        fs::remove_file(path)
    }

    fn file_names(&self, folder: &Path) -> io::Result<Vec<String>> {
        let entries = match fs::read_dir(folder) {
            Ok(entries) => entries,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(error) => return Err(error),
        };
        let mut names = Vec::new();
        for entry in entries {
            let entry = entry?;
            if entry.file_type()?.is_file() {
                names.push(entry.file_name().to_string_lossy().into_owned());
            }
        }
        Ok(names)
    }

    fn create_folder(&self, folder: &Path) -> io::Result<()> {
        fs::create_dir_all(folder)
    }

    fn follow_link(&self, path: &Path) -> io::Result<PathBuf> {
        if fs::symlink_metadata(path)?.is_symlink() {
            Ok(without_verbatim_prefix(fs::canonicalize(path)?))
        } else {
            Ok(path.to_owned())
        }
    }

    fn has_other_names(&self, path: &Path) -> io::Result<bool> {
        let file = File::open(path)?;
        let mut information = BY_HANDLE_FILE_INFORMATION::default();
        // SAFETY: the file stays open until the call returns, and Windows only fills the structure
        unsafe { GetFileInformationByHandle(HANDLE(file.as_raw_handle()), &raw mut information) }?;
        Ok(information.nNumberOfLinks > 1)
    }

    fn wait(&self) {
        thread::sleep(MOMENT);
    }
}

/// Writes the content and waits until the disk has it.
fn write_and_flush(mut file: File, content: &[u8]) -> io::Result<()> {
    file.write_all(content)?;
    file.sync_all()
}

/// Turns `\\?\C:\folder` into `C:\folder`, as other programs can't always read the first form.
///
/// Other paths of this kind, such as those on a network, stay as they are.
fn without_verbatim_prefix(path: PathBuf) -> PathBuf {
    let short = path
        .to_str()
        .and_then(|text| text.strip_prefix(r"\\?\"))
        .filter(|text| text.as_bytes().get(1) == Some(&b':'));
    short.map(PathBuf::from).unwrap_or(path)
}
