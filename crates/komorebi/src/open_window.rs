//! The open windows, as komorebi describes them.

use serde::Serialize;
use serde_json::Value;
use ts_rs::TS;

/// An open window. Its title can be private, so this type can't be printed for a log.
#[derive(Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct OpenWindow {
    /// The text in its title bar.
    pub title: String,
    /// The file name of its program.
    pub exe: String,
    /// The class that its program gave it.
    pub class: String,
}

impl OpenWindow {
    /// Reads a window, or nothing if the value is something else.
    fn read(value: &Value) -> Option<Self> {
        let text = |name| value.get(name)?.as_str().map(str::to_owned);
        Some(Self {
            title: text("title")?,
            exe: text("exe")?,
            class: text("class")?,
        })
    }
}

/// Finds all windows in the state of komorebi, each only once.
///
/// They are in several places, for example apart when they float. It looks everywhere, so it also finds
/// them when a newer komorebi has another place for some.
pub fn find_windows(state: &Value) -> Vec<OpenWindow> {
    let mut windows = Vec::new();
    collect(state, &mut windows);
    windows
}

/// Adds the windows in a value to those that were found before.
fn collect(value: &Value, windows: &mut Vec<OpenWindow>) {
    if let Some(window) = OpenWindow::read(value) {
        if !windows.contains(&window) {
            windows.push(window);
        }
        return;
    }
    match value {
        Value::Array(values) => values.iter().for_each(|value| collect(value, windows)),
        Value::Object(values) => values.values().for_each(|value| collect(value, windows)),
        _ => {}
    }
}
