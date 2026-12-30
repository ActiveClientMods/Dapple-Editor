//! A file system in memory that can fail at any step.

// Each test file is a crate of its own and uses only some of these. Clippy allows unwrap only in
// the tests themselves and not in their helpers
#![allow(dead_code, clippy::unwrap_used)]

use std::collections::BTreeMap;
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard};
use std::time::{Duration, SystemTime};

use saving::{Backups, FileSystem, OpenedFile, SafeSave, SaveError, Saved};

/// The settings file of the tests.
pub const FILE: &str = r"C:\config\settings.json";

/// The folder for the backups of the tests.
pub const BACKUPS: &str = r"C:\backups";

/// What Windows reports when another program uses the file that should be replaced.
const CAN_NOT_REMOVE_REPLACED: i32 = 1175;

/// What goes wrong, and when.
#[derive(Debug, Clone, Copy)]
pub struct Trouble {
    /// The step that fails, counted from 0.
    pub step: usize,
    /// The error that Windows reports.
    pub kind: ErrorKind,
    /// Whether everything after that fails too, as if the app had crashed.
    pub is_crash: bool,
}

/// The content of the memory.
#[derive(Default)]
struct State {
    /// All files with their content.
    files: BTreeMap<PathBuf, Vec<u8>>,
    /// Symbolic links with their targets.
    links: BTreeMap<PathBuf, PathBuf>,
    /// Files that have a second name.
    files_with_other_names: Vec<PathBuf>,
    /// The names of the steps so far.
    steps: Vec<&'static str>,
    /// What goes wrong.
    trouble: Option<Trouble>,
    /// Whether a failed replacement removes the original, as Windows does in rare cases.
    replacing_loses_original: bool,
    /// How many more replacements fail, as another program uses the file.
    uses_by_others: usize,
    /// A step before which another program writes this into the settings file.
    writes_by_others: Option<(usize, Option<Vec<u8>>)>,
}

/// Files in memory.
#[derive(Default)]
pub struct MemoryFiles(Mutex<State>);

impl MemoryFiles {
    /// Starts with a settings file.
    pub fn with_settings(content: &str) -> Self {
        let files = Self::default();
        files.put(FILE, content);
        files
    }

    /// Locks the memory.
    fn state(&self) -> MutexGuard<'_, State> {
        self.0.lock().unwrap()
    }

    /// Writes a file without counting it as a step.
    pub fn put(&self, path: &str, content: &str) {
        let content = content.as_bytes().to_owned();
        self.state().files.insert(path.into(), content);
    }

    /// Reads a file without counting it as a step.
    pub fn get(&self, path: &str) -> Option<String> {
        let content = self.state().files.get(Path::new(path)).cloned()?;
        Some(String::from_utf8(content).unwrap())
    }

    /// The paths of all files.
    pub fn paths(&self) -> Vec<PathBuf> {
        self.state().files.keys().cloned().collect()
    }

    /// The contents of all finished backups, the oldest one first.
    pub fn backups(&self) -> Vec<String> {
        let backups = Backups::new(self, BACKUPS.into());
        let mut contents: Vec<_> = backups
            .list(Path::new(FILE))
            .unwrap()
            .iter()
            .map(|backup| self.get(backup.path().to_str().unwrap()).unwrap())
            .collect();
        contents.reverse();
        contents
    }

    /// Lets a step go wrong, counted from now on.
    pub fn plan(&self, trouble: Trouble) {
        let mut state = self.state();
        state.steps.clear();
        state.trouble = Some(trouble);
    }

    /// Ends all trouble, as after a restart.
    pub fn recover(&self) {
        self.state().trouble = None;
    }

    /// Lets a failed replacement remove the original.
    pub fn lose_original_when_replacing(&self) {
        self.state().replacing_loses_original = true;
    }

    /// Lets another program write into the settings file, or remove it, before a step.
    pub fn let_others_write(&self, step: usize, content: Option<&str>) {
        let content = content.map(|content| content.as_bytes().to_owned());
        self.state().writes_by_others = Some((step, content));
    }

    /// Lets another program use the settings file until this many replacements have failed.
    pub fn let_others_use(&self, replacements: usize) {
        self.state().uses_by_others = replacements;
    }

    /// Makes a path a symbolic link.
    pub fn link(&self, link: &str, target: &str) {
        self.state().links.insert(link.into(), target.into());
    }

    /// Gives a file a second name.
    pub fn add_other_name(&self, path: &str) {
        self.state().files_with_other_names.push(path.into());
    }

    /// The names of the steps so far.
    pub fn steps(&self) -> Vec<&'static str> {
        self.state().steps.clone()
    }

    /// Starts a step. Gives the memory, and the error if this step goes wrong.
    fn step(&self, name: &'static str) -> (MutexGuard<'_, State>, io::Result<()>) {
        let mut state = self.state();
        let number = state.steps.len();
        state.steps.push(name);
        if let Some((_, content)) = state.writes_by_others.take_if(|(step, _)| *step == number) {
            match content {
                Some(content) => state.files.insert(FILE.into(), content),
                None => state.files.remove(Path::new(FILE)),
            };
        }
        let result = match state.trouble {
            Some(trouble)
                if trouble.step == number || (trouble.is_crash && trouble.step < number) =>
            {
                Err(trouble.kind.into())
            }
            _ => Ok(()),
        };
        // After a crash nothing happens any more, not even in part
        if matches!(state.trouble, Some(trouble) if trouble.is_crash && trouble.step < number) {
            state.steps.pop();
            state.steps.push("nothing");
        }
        (state, result)
    }
}

impl State {
    /// Whether the app has already crashed before this step.
    fn is_dead(&self) -> bool {
        self.steps.last() == Some(&"nothing")
    }

    /// The path a link leads to.
    fn resolve(&self, path: &Path) -> PathBuf {
        self.links.get(path).cloned().unwrap_or(path.to_owned())
    }

    /// Writes a file. When the step fails, only the first half arrives.
    fn write(&mut self, path: &Path, content: &[u8], result: &io::Result<()>) {
        if self.is_dead() {
            return;
        }
        let length = if result.is_ok() {
            content.len()
        } else {
            content.len() / 2
        };
        self.files
            .insert(path.to_owned(), content[..length].to_owned());
    }
}

impl FileSystem for MemoryFiles {
    fn read(&self, path: &Path) -> io::Result<Vec<u8>> {
        let (state, result) = self.step("read");
        result?;
        let content = state.files.get(&state.resolve(path));
        content.cloned().ok_or(ErrorKind::NotFound.into())
    }

    fn create(&self, path: &Path, content: &[u8]) -> io::Result<()> {
        let (mut state, result) = self.step("create");
        if state.files.contains_key(path) {
            return Err(ErrorKind::AlreadyExists.into());
        }
        state.write(path, content, &result);
        result
    }

    fn replace(&self, replaced: &Path, replacement: &Path) -> io::Result<()> {
        let (mut state, result) = self.step("replace");
        if let Err(error) = result {
            if state.replacing_loses_original {
                state.files.remove(replaced);
            }
            return Err(error);
        }
        if state.uses_by_others > 0 {
            state.uses_by_others -= 1;
            return Err(io::Error::from_raw_os_error(CAN_NOT_REMOVE_REPLACED));
        }
        assert!(state.files.contains_key(replaced));
        let content = state.files.remove(replacement).unwrap();
        state.files.insert(replaced.to_owned(), content);
        Ok(())
    }

    fn rename(&self, from: &Path, to: &Path) -> io::Result<()> {
        let (mut state, result) = self.step("rename");
        result?;
        let content = state.files.remove(from).ok_or(ErrorKind::NotFound)?;
        state.files.insert(to.to_owned(), content);
        Ok(())
    }

    fn overwrite(&self, path: &Path, content: &[u8]) -> io::Result<()> {
        let (mut state, result) = self.step("overwrite");
        state.write(path, content, &result);
        result
    }

    fn remove(&self, path: &Path) -> io::Result<()> {
        let (mut state, result) = self.step("remove");
        result?;
        let removed = state.files.remove(path);
        removed.map(|_| ()).ok_or(ErrorKind::NotFound.into())
    }

    fn file_names(&self, folder: &Path) -> io::Result<Vec<String>> {
        let (state, result) = self.step("list");
        result?;
        let names = state
            .files
            .keys()
            .filter(|path| path.parent() == Some(folder))
            .map(|path| path.file_name().unwrap().to_str().unwrap().to_owned());
        Ok(names.collect())
    }

    fn create_folder(&self, _folder: &Path) -> io::Result<()> {
        self.step("create folder").1
    }

    fn follow_link(&self, path: &Path) -> io::Result<PathBuf> {
        let (state, result) = self.step("follow link");
        result.map(|()| state.resolve(path))
    }

    fn has_other_names(&self, path: &Path) -> io::Result<bool> {
        let (state, result) = self.step("look for other names");
        result.map(|()| state.files_with_other_names.iter().any(|file| file == path))
    }

    fn wait(&self) {
        // Nothing can go wrong while waiting
        let _ = self.step("wait");
    }
}

/// A moment, in seconds since 1970.
pub fn at(seconds: u64) -> SystemTime {
    SystemTime::UNIX_EPOCH + Duration::from_secs(seconds)
}

/// Opens the settings file.
pub fn open(files: &dyn FileSystem) -> OpenedFile {
    let backups = Backups::new(files, BACKUPS.into());
    SafeSave::new(files, &backups)
        .open(Path::new(FILE))
        .unwrap()
}

/// Saves the settings file. The temporary file is always fine.
pub fn save(
    files: &dyn FileSystem,
    file: &OpenedFile,
    content: &str,
    now: SystemTime,
) -> Result<Saved, SaveError> {
    let backups = Backups::new(files, BACKUPS.into());
    SafeSave::new(files, &backups).save(file, content.as_bytes(), &|_| Ok(()), now)
}
