//! What saving needs from the file system.

use std::io;
use std::path::{Path, PathBuf};

/// All access to files. The tests replace it to let every single step fail.
pub trait FileSystem: Send + Sync {
    /// Reads a whole file.
    ///
    /// # Errors
    ///
    /// Fails with [`io::ErrorKind::NotFound`] when the file doesn't exist.
    fn read(&self, path: &Path) -> io::Result<Vec<u8>>;

    /// Writes a new file and waits until it is on the disk.
    ///
    /// # Errors
    ///
    /// Fails with [`io::ErrorKind::AlreadyExists`] when there is already a file with this name.
    fn create(&self, path: &Path, content: &[u8]) -> io::Result<()>;

    /// Puts a file in the place of another one in the same folder, in one step.
    ///
    /// The replaced file passes on its permissions and attributes.
    ///
    /// # Errors
    ///
    /// Both files are usually still there after an error. In rare cases the replaced one is gone
    /// and the replacement still has its old name.
    fn replace(&self, replaced: &Path, replacement: &Path) -> io::Result<()>;

    /// Gives a file another name in the same folder. A file that has this name already is lost.
    ///
    /// # Errors
    ///
    /// Fails when the file doesn't exist or is in use.
    fn rename(&self, from: &Path, to: &Path) -> io::Result<()>;

    /// Writes into a file that exists and waits until the content is on the disk.
    ///
    /// # Errors
    ///
    /// After an error the file may hold only a part of the content.
    fn overwrite(&self, path: &Path, content: &[u8]) -> io::Result<()>;

    /// Removes a file.
    ///
    /// # Errors
    ///
    /// Fails when the file doesn't exist or is in use.
    fn remove(&self, path: &Path) -> io::Result<()>;

    /// The names of the files in a folder, without any order. A missing folder has none.
    ///
    /// # Errors
    ///
    /// Fails when the folder can't be read.
    fn file_names(&self, folder: &Path) -> io::Result<Vec<String>>;

    /// Creates a folder and those around it. Does nothing if it exists.
    ///
    /// # Errors
    ///
    /// Fails when the folder can't be created.
    fn create_folder(&self, folder: &Path) -> io::Result<()>;

    /// The file that a symbolic link leads to, or the path itself if it is no link.
    ///
    /// # Errors
    ///
    /// Fails when the file doesn't exist.
    fn follow_link(&self, path: &Path) -> io::Result<PathBuf>;

    /// Whether the file has more than one name on the disk.
    ///
    /// Replacing such a file would leave the other names with the old content.
    ///
    /// # Errors
    ///
    /// Fails when the file doesn't exist.
    fn has_other_names(&self, path: &Path) -> io::Result<bool>;

    /// Lets a moment pass, so that another program can finish with a file.
    fn wait(&self);
}
