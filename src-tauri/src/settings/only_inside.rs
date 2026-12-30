//! Keeps builds for development away from real files.

use std::io;
use std::path::{Component, Path, PathBuf};

use saving::FileSystem;

/// Files that can be read everywhere, and changed only inside of some folders.
pub struct OnlyInside<Files> {
    /// The files.
    files: Files,
    /// The folders.
    folders: Vec<PathBuf>,
}

impl<Files: FileSystem> OnlyInside<Files> {
    /// Allows changes in these folders and those inside of them.
    pub fn new(files: Files, folders: Vec<PathBuf>) -> Self {
        Self { files, folders }
    }

    /// Fails for a path outside of the folders.
    fn expect_inside(&self, path: &Path) -> io::Result<()> {
        let goes_up = path.components().any(|part| part == Component::ParentDir);
        if !goes_up && self.folders.iter().any(|folder| path.starts_with(folder)) {
            return Ok(());
        }
        Err(io::Error::other(
            "this build is for development and only writes invented settings",
        ))
    }
}

impl<Files: FileSystem> FileSystem for OnlyInside<Files> {
    fn read(&self, path: &Path) -> io::Result<Vec<u8>> {
        self.files.read(path)
    }

    fn create(&self, path: &Path, content: &[u8]) -> io::Result<()> {
        self.expect_inside(path)?;
        self.files.create(path, content)
    }

    fn replace(&self, replaced: &Path, replacement: &Path) -> io::Result<()> {
        self.expect_inside(replaced)?;
        self.expect_inside(replacement)?;
        self.files.replace(replaced, replacement)
    }

    fn rename(&self, from: &Path, to: &Path) -> io::Result<()> {
        self.expect_inside(from)?;
        self.expect_inside(to)?;
        self.files.rename(from, to)
    }

    fn overwrite(&self, path: &Path, content: &[u8]) -> io::Result<()> {
        self.expect_inside(path)?;
        self.files.overwrite(path, content)
    }

    fn remove(&self, path: &Path) -> io::Result<()> {
        self.expect_inside(path)?;
        self.files.remove(path)
    }

    fn file_names(&self, folder: &Path) -> io::Result<Vec<String>> {
        self.files.file_names(folder)
    }

    fn create_folder(&self, folder: &Path) -> io::Result<()> {
        self.expect_inside(folder)?;
        self.files.create_folder(folder)
    }

    fn follow_link(&self, path: &Path) -> io::Result<PathBuf> {
        self.files.follow_link(path)
    }

    fn has_other_names(&self, path: &Path) -> io::Result<bool> {
        self.files.has_other_names(path)
    }

    fn wait(&self) {
        self.files.wait();
    }
}

#[cfg(test)]
mod tests {
    //! Tests that nothing outside of the folder is touched.

    use std::fs;

    use saving::WindowsFiles;
    use tempfile::tempdir;

    use super::*;

    /// A folder that may be changed, next to one that may not.
    mod given_a_folder {
        use super::*;

        #[test]
        fn when_files_inside_of_it_change_then_it_works() {
            let folder = tempdir().unwrap();
            let files = OnlyInside::new(WindowsFiles, vec![folder.path().to_owned()]);
            let (one, other) = (folder.path().join("one"), folder.path().join("other"));
            files.create(&one, b"1").unwrap();
            files.create(&other, b"2").unwrap();
            files.replace(&one, &other).unwrap();
            files.overwrite(&one, b"3").unwrap();
            files.rename(&one, &other).unwrap();
            files.remove(&other).unwrap();
            files.create_folder(&folder.path().join("new")).unwrap();
        }

        #[test]
        fn when_something_outside_would_change_then_it_fails_and_stays() {
            let folder = tempdir().unwrap();
            let inside = folder.path().join("inside");
            let files = OnlyInside::new(WindowsFiles, vec![inside.clone()]);
            let outside = folder.path().join("real.json");
            fs::write(&outside, "real").unwrap();
            let around = inside.join("..").join("real.json");

            for path in [&outside, &around] {
                assert!(files.overwrite(path, b"").is_err());
                assert!(files.remove(path).is_err());
                assert!(files.replace(path, &inside).is_err());
                assert!(files.replace(&inside, path).is_err());
                assert!(files.rename(path, &inside).is_err());
                assert!(files.rename(&inside, path).is_err());
                assert!(files.read(path).is_ok());
            }
            assert!(files.create(&folder.path().join("new"), b"").is_err());
            assert!(files.create_folder(&folder.path().join("new")).is_err());
            assert_eq!(fs::read(&outside).unwrap(), b"real");
        }
    }
}
