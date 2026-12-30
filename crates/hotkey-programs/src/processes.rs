//! What Windows tells about a process.

use std::path::PathBuf;

use windows::Win32::Foundation::CloseHandle;
use windows::Win32::System::Threading::{
    OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW,
};
use windows::core::PWSTR;

/// The longest path that Windows has.
pub const LONGEST: usize = 32_768;

/// The program of a process. It can be gone by now, and then there is none.
pub fn program_of(process: u32) -> Option<PathBuf> {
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
