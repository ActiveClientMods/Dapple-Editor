//! Finds the `whkd` of this computer.
//!
//! It has no window. The command line of its process says which file it uses.

use std::ffi::c_void;
use std::io;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use windows::Wdk::System::Threading::{NtQueryInformationProcess, PROCESSINFOCLASS};
use windows::Win32::Foundation::{CloseHandle, HANDLE, HLOCAL, LocalFree, UNICODE_STRING};
use windows::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW, TH32CS_SNAPPROCESS,
};
use windows::Win32::System::Threading::{
    OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_TERMINATE, TerminateProcess,
};
use windows::Win32::UI::Shell::CommandLineToArgvW;
use windows::core::PCWSTR;

use super::running_whkds::{RunningWhkd, RunningWhkds};
use crate::processes::program_of;

/// The name of the program.
const NAME: &str = "whkd.exe";

/// The options that name a file.
const FILE_OPTIONS: [&str; 2] = ["--config", "-c"];

/// Tells Windows to open no console window for the program.
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// Asks Windows for the command line of a process.
const COMMAND_LINE: PROCESSINFOCLASS = PROCESSINFOCLASS(60);

/// The longest command line that Windows has, with what describes it, in units of eight bytes.
const LONGEST: usize = 8_200;

/// The `whkd` of this computer.
#[derive(Debug, Clone, Copy, Default)]
pub struct WindowsWhkds;

impl RunningWhkds for WindowsWhkds {
    fn list(&self) -> io::Result<Vec<RunningWhkd>> {
        let read = |process: u32| {
            Some(RunningWhkd {
                program: program_of(process)?,
                file: file_in(&arguments_of(process).unwrap_or_default()),
                process,
            })
        };
        Ok(processes()?.into_iter().filter_map(read).collect())
    }

    fn start(&self, program: &Path, file: &Path) -> io::Result<u32> {
        let mut command = Command::new(program);
        if let Some(folder) = file.parent() {
            command.current_dir(folder);
        }
        let started = command
            .arg(FILE_OPTIONS[0])
            .arg(file)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .creation_flags(CREATE_NO_WINDOW)
            .spawn()?;
        Ok(started.id())
    }

    fn end(&self, process: u32) -> io::Result<()> {
        // SAFETY: the handle is closed below, and nothing else gets it
        let handle = unsafe { OpenProcess(PROCESS_TERMINATE, false, process) }?;
        // SAFETY: the handle was opened above
        let result = unsafe { TerminateProcess(handle, 0) };
        // SAFETY: the handle isn't used any more. Nobody can do anything if this fails
        let _ = unsafe { CloseHandle(handle) };
        Ok(result?)
    }
}

/// The numbers of all processes of the program.
fn processes() -> io::Result<Vec<u32>> {
    // SAFETY: the handle is closed below, and nothing else gets it
    let list = unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) }?;
    let mut entry = PROCESSENTRY32W {
        dwSize: u32::try_from(size_of::<PROCESSENTRY32W>()).unwrap_or_default(),
        ..PROCESSENTRY32W::default()
    };
    let mut found = Vec::new();
    // SAFETY: the entry knows its own size and lives until the call returns
    let mut next = unsafe { Process32FirstW(list, &raw mut entry) };
    while next.is_ok() {
        let length = entry.szExeFile.iter().position(|one| *one == 0);
        let name = String::from_utf16_lossy(&entry.szExeFile[..length.unwrap_or_default()]);
        if name.eq_ignore_ascii_case(NAME) {
            found.push(entry.th32ProcessID);
        }
        // SAFETY: as above
        next = unsafe { Process32NextW(list, &raw mut entry) };
    }
    // SAFETY: the handle was opened above and isn't used any more. Nobody can do anything if this fails
    let _ = unsafe { CloseHandle(list) };
    Ok(found)
}

/// What a process was started with, without the name of the program. Nothing means that Windows doesn't tell.
fn arguments_of(process: u32) -> Option<Vec<String>> {
    // SAFETY: the handle is closed below, and nothing else gets it
    let handle = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, process) }.ok()?;
    let arguments = command_line_of(handle).map(|line| split(&line));
    // SAFETY: the handle was opened above and isn't used any more. Nobody can do anything if this fails
    let _ = unsafe { CloseHandle(handle) };
    arguments
}

/// The command line of a process, with a zero at its end.
fn command_line_of(process: HANDLE) -> Option<Vec<u16>> {
    // Eight bytes each, as Windows writes a description with an address before the text
    let mut buffer = vec![0_u64; LONGEST];
    let size = u32::try_from(size_of_val(buffer.as_slice())).ok()?;
    let mut length = 0;
    // SAFETY: `size` tells Windows how much `buffer` holds, and both live until the call returns
    let status = unsafe {
        NtQueryInformationProcess(
            process,
            COMMAND_LINE,
            buffer.as_mut_ptr().cast::<c_void>(),
            size,
            &raw mut length,
        )
    };
    status.ok().ok()?;
    // SAFETY: Windows wrote this at the start of the buffer, which is long enough and starts at the right place
    let text = unsafe { &*buffer.as_ptr().cast::<UNICODE_STRING>() };
    if text.Buffer.is_null() {
        return None;
    }
    // SAFETY: the text is in the buffer too, and its length is counted in bytes
    let characters =
        unsafe { std::slice::from_raw_parts(text.Buffer.0, usize::from(text.Length) / 2) };
    Some(characters.iter().copied().chain([0]).collect())
}

/// Splits a command line, which ends with a zero, as Windows does. The name of the program is left out.
fn split(line: &[u16]) -> Vec<String> {
    let mut count = 0;
    // SAFETY: the line ends with a zero, and the number lives until the call returns
    let list = unsafe { CommandLineToArgvW(PCWSTR(line.as_ptr()), &raw mut count) };
    if list.is_null() {
        return Vec::new();
    }
    let arguments = (1..usize::try_from(count).unwrap_or_default())
        // SAFETY: Windows made this many texts, and each ends with a zero
        .filter_map(|index| unsafe { (*list.add(index)).to_string() }.ok())
        .collect();
    // SAFETY: Windows asks for this, and nobody uses the list any more
    unsafe { LocalFree(Some(HLOCAL(list.cast::<c_void>()))) };
    arguments
}

/// The file that the arguments name.
fn file_in(arguments: &[String]) -> Option<PathBuf> {
    let mut rest = arguments.iter();
    while let Some(argument) = rest.next() {
        for option in FILE_OPTIONS {
            let Some(after) = argument.strip_prefix(option) else {
                continue;
            };
            let named = after.strip_prefix('=').unwrap_or(after);
            return if named.is_empty() {
                rest.next().map(PathBuf::from)
            } else {
                Some(named.into())
            };
        }
    }
    None
}

#[cfg(test)]
mod tests {
    //! Tests how a command line is read. A real `whkd` is only used in Windows Sandbox.

    use super::*;

    /// The file in a command line.
    fn file(line: &str) -> Option<PathBuf> {
        let line: Vec<u16> = line.encode_utf16().chain([0]).collect();
        file_in(&split(&line))
    }

    /// The command line of a process.
    mod given_a_command_line {
        use super::*;

        #[test]
        fn when_it_names_a_file_then_that_one_is_found() {
            let expected = Some(PathBuf::from(r"C:\my files\whkdrc"));
            for line in [
                r#"whkd.exe --config "C:\my files\whkdrc""#,
                r#""C:\a b\whkd.exe" "--config=C:\my files\whkdrc""#,
                r#"whkd -c "C:\my files\whkdrc""#,
                r#"whkd "-cC:\my files\whkdrc""#,
            ] {
                assert_eq!(file(line), expected, "{line}");
            }
        }

        #[test]
        fn when_it_names_none_then_there_is_none() {
            assert_eq!(file("whkd.exe"), None);
            assert_eq!(file(r#""C:\-c x\whkd.exe" "#), None);
        }

        #[test]
        fn when_a_process_of_this_test_is_asked_then_its_arguments_are_known() {
            let own = arguments_of(std::process::id()).unwrap_or_default();
            let expected: Vec<String> = std::env::args().skip(1).collect();
            assert_eq!(own, expected);
        }
    }
}
