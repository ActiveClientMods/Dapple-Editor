//! Finds the scripts of this computer.
//!
//! Each script has a hidden window. Its title starts with the path of the file.

use std::io;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use windows::Win32::Foundation::{CloseHandle, HWND, LPARAM};
use windows::Win32::System::Threading::{
    OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW,
};
use windows::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GetClassNameW, GetWindowTextW, GetWindowThreadProcessId,
};
use windows::core::{BOOL, PWSTR};

use crate::running_scripts::{RunningScript, RunningScripts};

/// The class of the hidden windows.
const CLASS: &str = "AutoHotkey";

/// What follows the path in the title of a script for version 2.
const AFTER_PATH: &str = " - AutoHotkey v2";

/// The longest path that Windows has.
const LONGEST: usize = 32_768;

/// The scripts of this computer.
#[derive(Debug, Clone, Copy, Default)]
pub struct WindowsScripts;

impl RunningScripts for WindowsScripts {
    fn list(&self) -> io::Result<Vec<RunningScript>> {
        let mut windows: Vec<HWND> = Vec::new();
        // SAFETY: Windows calls the function only until the call returns, and `windows` lives longer
        unsafe { EnumWindows(Some(collect), LPARAM(&raw mut windows as isize)) }?;
        Ok(windows.into_iter().filter_map(read_script).collect())
    }

    fn start_again(&self, program: &Path, script: &Path) -> io::Result<()> {
        let mut command = Command::new(program);
        if let Some(folder) = script.parent() {
            command.current_dir(folder);
        }
        command
            .arg("/restart")
            .arg(script)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map(|_| ())
    }
}

/// Adds a window to the list if a script could own it.
unsafe extern "system" fn collect(window: HWND, list: LPARAM) -> BOOL {
    let mut class = [0; 64];
    // SAFETY: Windows writes no more than the array holds
    let length = unsafe { GetClassNameW(window, &mut class) };
    if to_text(&class, length) == CLASS {
        // SAFETY: `list` is the list of the caller, which nobody else uses in the meantime
        unsafe { &mut *(list.0 as *mut Vec<HWND>) }.push(window);
    }
    true.into()
}

/// Reads which script owns a window. It can be gone by now, and then there is none.
fn read_script(window: HWND) -> Option<RunningScript> {
    let mut title = vec![0; LONGEST];
    // SAFETY: Windows writes no more than the list holds
    let length = unsafe { GetWindowTextW(window, &mut title) };
    let path = script_in_title(&to_text(&title, length))?;
    let mut process = 0;
    // SAFETY: the number lives until the call returns
    unsafe { GetWindowThreadProcessId(window, Some(&raw mut process)) };
    Some(RunningScript {
        path,
        program: program_of(process)?,
        process,
    })
}

/// The path of the script in the title of its hidden window.
fn script_in_title(title: &str) -> Option<PathBuf> {
    title.rfind(AFTER_PATH).map(|end| title[..end].into())
}

/// The program of a process.
fn program_of(process: u32) -> Option<PathBuf> {
    // SAFETY: the handle is closed below, and nothing else gets it
    let handle = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, process) }.ok()?;
    let mut name = vec![0; LONGEST];
    let mut length = u32::try_from(name.len()).ok()?;
    // SAFETY: `length` tells Windows how much `name` holds, and both live until the call returns
    let result = unsafe {
        QueryFullProcessImageNameW(
            handle,
            PROCESS_NAME_WIN32,
            PWSTR(name.as_mut_ptr()),
            &raw mut length,
        )
    };
    // SAFETY: the handle was opened above and isn't used any more. Nobody can do anything if this fails
    let _ = unsafe { CloseHandle(handle) };
    result.ok()?;
    let length = usize::try_from(length).ok()?;
    Some(String::from_utf16_lossy(&name[..length]).into())
}

/// The first characters of a list that Windows filled.
fn to_text(characters: &[u16], length: i32) -> String {
    let length = usize::try_from(length).unwrap_or_default();
    String::from_utf16_lossy(&characters[..length.min(characters.len())])
}

#[cfg(test)]
mod tests {
    //! Tests how the title of a window is read. Real scripts are only used in Windows Sandbox.

    use super::*;

    /// The title of a hidden window.
    mod given_a_title {
        use super::*;

        #[test]
        fn when_it_is_from_version_2_then_it_has_the_path() {
            let title = r"C:\a - AutoHotkey v2 files\my.ahk - AutoHotkey v2.0.22";
            let expected = Path::new(r"C:\a - AutoHotkey v2 files\my.ahk");
            assert_eq!(script_in_title(title).as_deref(), Some(expected));
        }

        #[test]
        fn when_it_is_from_version_1_or_from_something_else_then_there_is_none() {
            assert_eq!(script_in_title(r"C:\my.ahk - AutoHotkey v1.1.37"), None);
            assert_eq!(script_in_title("A window"), None);
        }
    }
}
