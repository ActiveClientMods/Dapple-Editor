//! The connected monitors, as komorebi describes them.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// A part of the desktop, in pixels.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct Area {
    /// The distance from the left edge of the first monitor. It is negative on a monitor further left.
    pub left: i32,
    /// The distance from the upper edge of the first monitor.
    pub top: i32,
    /// The width.
    pub width: i32,
    /// The height.
    pub height: i32,
}

/// A connected monitor.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct Monitor {
    /// A short name, such as that of the model.
    pub name: String,
    /// What the settings can call it by, to give it a fixed position in the list of monitors.
    pub ids: Vec<String>,
    /// Where it is.
    pub area: Area,
    /// Where windows can go. The taskbar is not part of it.
    pub work_area: Area,
}

/// The part of `komorebic state` that Dapple reads. Everything else is skipped, as it has the titles of
/// all windows.
#[derive(Deserialize)]
pub struct State {
    /// The monitors, in the order in which komorebi counts them.
    monitors: Ring<StateMonitor>,
}

/// A list in which one element has the focus.
#[derive(Deserialize)]
struct Ring<Element> {
    /// The elements.
    elements: Vec<Element>,
}

/// A monitor in the state.
#[derive(Deserialize)]
struct StateMonitor {
    /// The code of the model.
    device: String,
    /// The code of the model and the socket.
    device_id: String,
    /// The serial number, if the monitor tells it.
    serial_number_id: Option<String>,
    /// Where it is.
    size: Edges,
    /// The same without the taskbar.
    work_area_size: Edges,
}

/// How komorebi writes an area. The names lead astray: `right` is the width and `bottom` the height.
#[derive(Deserialize)]
struct Edges {
    /// The distance from the left.
    left: i32,
    /// The distance from the top.
    top: i32,
    /// The width.
    right: i32,
    /// The height.
    bottom: i32,
}

impl From<Edges> for Area {
    fn from(edges: Edges) -> Self {
        Self {
            left: edges.left,
            top: edges.top,
            width: edges.right,
            height: edges.bottom,
        }
    }
}

impl From<StateMonitor> for Monitor {
    fn from(monitor: StateMonitor) -> Self {
        Self {
            name: monitor.device,
            ids: std::iter::once(monitor.device_id)
                .chain(monitor.serial_number_id)
                .collect(),
            area: monitor.size.into(),
            work_area: monitor.work_area_size.into(),
        }
    }
}

impl State {
    /// The connected monitors.
    pub fn into_monitors(self) -> Vec<Monitor> {
        self.monitors
            .elements
            .into_iter()
            .map(Monitor::from)
            .collect()
    }
}
