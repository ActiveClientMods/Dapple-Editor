//! Which workspaces matter at the moment.

use serde_json::Value;

/// A monitor with the workspaces that get commands.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Shown {
    /// What the settings can call the monitor by.
    pub ids: Vec<String>,
    /// The positions of the workspaces. At first it is only the one that can be seen.
    pub workspaces: Vec<usize>,
}

impl Shown {
    /// Reads a monitor in the state of komorebi, or nothing if it has another form.
    fn read(monitor: &Value) -> Option<Self> {
        let id = |name| Some(monitor.get(name)?.as_str()?.to_owned());
        let focused = monitor.pointer("/workspaces/focused")?.as_u64()?;
        Some(Self {
            ids: ["device_id", "serial_number_id"]
                .into_iter()
                .filter_map(id)
                .collect(),
            workspaces: vec![usize::try_from(focused).ok()?],
        })
    }
}

/// Finds the shown workspace of all monitors, in the order in which komorebi counts them. There are none
/// if one can't be read, as the others would then be counted wrongly.
pub fn find_shown(state: &Value) -> Vec<Shown> {
    let monitors = state
        .pointer("/monitors/elements")
        .and_then(Value::as_array);
    let shown: Option<Vec<_>> = monitors.into_iter().flatten().map(Shown::read).collect();
    shown.unwrap_or_default()
}
