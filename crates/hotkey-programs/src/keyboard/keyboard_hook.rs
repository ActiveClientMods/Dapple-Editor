//! Records keys with a keyboard hook of Windows.
//!
//! Keys that already belong to a hotkey never reach a window, so the window can't record them itself. The
//! hook gets them first. It is only there while the user records, and goes away with the first key, when the
//! window loses the focus, or after a while.

use std::cell::RefCell;
use std::io;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::{Duration, Instant};

use windows::Win32::Foundation::{LPARAM, LRESULT, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Input::KeyboardAndMouse::{MAPVK_VK_TO_CHAR, MapVirtualKeyW};
use windows::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, GetForegroundWindow, GetWindowThreadProcessId, HC_ACTION, KBDLLHOOKSTRUCT,
    LLKHF_EXTENDED, LLKHF_UP, MSG, PM_REMOVE, PeekMessageW, SetWindowsHookExW, UnhookWindowsHookEx,
    WH_KEYBOARD_LL,
};

use super::key_recorder::{KeyRecorder, RecordError};
use super::recording::{KeyCode, KeyEvent, Recording};

/// How long to wait for keys. Nobody should lose their keyboard to a window that they forgot.
const LIMIT: Duration = Duration::from_secs(15);

/// How long to wait before looking again.
const PAUSE: Duration = Duration::from_millis(10);

thread_local! {
    /// The recording of this thread. Windows calls the hook in the thread that made it.
    static RECORDING: RefCell<Option<Recording>> = const { RefCell::new(None) };
}

/// Records keys while the window of this process has the focus.
#[derive(Debug, Default)]
pub struct KeyboardHook {
    /// Whether there is a recording.
    is_recording: AtomicBool,
    /// Whether it should end.
    is_stopped: AtomicBool,
}

impl KeyRecorder for KeyboardHook {
    fn record(&self) -> Result<Option<String>, RecordError> {
        if self.is_recording.swap(true, Ordering::SeqCst) {
            return Err(RecordError::Busy);
        }
        self.is_stopped.store(false, Ordering::SeqCst);
        // A thread of its own, as others may have to do something else in the meantime
        let result = thread::scope(|scope| {
            let recording = scope.spawn(|| wait_for_keys(&self.is_stopped));
            recording
                .join()
                .unwrap_or_else(|_| Err(io::Error::other("The recording broke off.")))
        });
        self.is_recording.store(false, Ordering::SeqCst);
        result.map_err(RecordError::Refused)
    }

    fn stop(&self) {
        self.is_stopped.store(true, Ordering::SeqCst);
    }
}

/// Puts the hook in place, waits, and takes it away again.
fn wait_for_keys(is_stopped: &AtomicBool) -> io::Result<Option<String>> {
    RECORDING.set(Some(Recording::new(character_on)));
    // SAFETY: the function lives as long as the program, and the hook is removed below
    let hook = unsafe {
        let module = GetModuleHandleW(None)?;
        SetWindowsHookExW(WH_KEYBOARD_LL, Some(take_key), Some(module.into()), 0)
    }?;
    let start = Instant::now();
    let mut result = None;
    while result.is_none()
        && start.elapsed() < LIMIT
        && !is_stopped.load(Ordering::SeqCst)
        && has_focus()
    {
        let mut message = MSG::default();
        // SAFETY: Windows only fills the message. Asking for one is what lets it call the hook
        while unsafe { PeekMessageW(&raw mut message, None, 0, 0, PM_REMOVE) }.as_bool() {}
        result = RECORDING.with_borrow(|recording| {
            recording
                .as_ref()
                .and_then(Recording::result)
                .map(str::to_owned)
        });
        thread::sleep(PAUSE);
    }
    RECORDING.set(None);
    // SAFETY: the hook was made above and is removed only once
    unsafe { UnhookWindowsHookEx(hook) }?;
    Ok(result)
}

/// Whether the window in front belongs to this process.
fn has_focus() -> bool {
    let mut process = 0;
    // SAFETY: the number lives until the call returns
    unsafe { GetWindowThreadProcessId(GetForegroundWindow(), Some(&raw mut process)) };
    process == std::process::id()
}

/// Gets each key before all other programs.
unsafe extern "system" fn take_key(code: i32, message: WPARAM, data: LPARAM) -> LRESULT {
    if u32::try_from(code) == Ok(HC_ACTION) {
        // SAFETY: with this code, Windows hands over a key that lives until the function returns
        let key = unsafe { &*(data.0 as *const KBDLLHOOKSTRUCT) };
        let is_hidden = KeyCode::try_from(key.vkCode).is_ok_and(|number| {
            let event = KeyEvent {
                key: number,
                is_extended: key.flags.contains(LLKHF_EXTENDED),
                is_down: !key.flags.contains(LLKHF_UP),
            };
            RECORDING.with_borrow_mut(|recording| {
                recording
                    .as_mut()
                    .is_some_and(|recording| recording.take(event))
            })
        });
        if is_hidden {
            return LRESULT(1);
        }
    }
    // SAFETY: the values are handed on as they came
    unsafe { CallNextHookEx(None, code, message, data) }
}

/// The character on a key without Shift, on the keyboard that is used now. The key is the number that Windows has
/// for it.
#[must_use]
pub fn character_on(key: u8) -> Option<char> {
    // SAFETY: this only looks something up
    let found = unsafe { MapVirtualKeyW(key.into(), MAPVK_VK_TO_CHAR) };
    // The highest bit says that it is an accent for the next letter
    char::from_u32(found & 0x7FFF_FFFF).filter(|one| !one.is_control() && !one.is_whitespace())
}
