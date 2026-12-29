//! What is connected to this computer, and which windows are open.

use komorebi::{Area, Monitor, OpenWindow};
use serde::Serialize;
use tauri::{State, Window};
use tracing::error;
use ts_rs::TS;

use crate::settings::Settings;

/// The connected monitors.
#[derive(Debug, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct Desktop {
    /// The monitors.
    pub monitors: Vec<Monitor>,
    /// Whether komorebi named them. Otherwise they come from Windows, and komorebi can count them in
    /// another order.
    pub is_certain: bool,
    /// The installed version of komorebi, if nobody compared the layouts that Dapple draws with it.
    pub unmeasured_version: Option<String>,
}

/// Lists the connected monitors.
///
/// # Errors
///
/// Fails with a sentence for the user when neither komorebi nor Windows can tell.
#[tauri::command(async)]
pub fn describe_desktop(window: Window, settings: State<'_, Settings>) -> Result<Desktop, String> {
    let unmeasured_version = settings.unmeasured_version()?;
    if let Some(monitors) = settings.monitors()? {
        return Ok(Desktop {
            monitors,
            is_certain: true,
            unmeasured_version,
        });
    }
    let monitors = window.available_monitors().map_err(|cause| {
        error!(%cause, "Windows doesn't list the monitors");
        "Windows doesn't tell which monitors are connected. Start komorebi and look again."
            .to_owned()
    })?;
    Ok(Desktop {
        monitors: monitors.iter().map(describe).collect(),
        is_certain: false,
        unmeasured_version,
    })
}

/// Lists the windows that komorebi arranges.
///
/// # Errors
///
/// Fails with a sentence for the user when komorebi isn't running or can't tell.
#[tauri::command(async)]
pub fn list_windows(settings: State<'_, Settings>) -> Result<Vec<OpenWindow>, String> {
    settings.windows()
}

/// Describes a monitor as Windows sees it. Windows doesn't know what komorebi calls it.
fn describe(monitor: &tauri::Monitor) -> Monitor {
    let name = monitor.name().map_or("", String::as_str);
    let work_area = monitor.work_area();
    Monitor {
        name: name.trim_start_matches(r"\\.\").to_owned(),
        ids: Vec::new(),
        area: to_area(*monitor.position(), *monitor.size()),
        work_area: to_area(work_area.position, work_area.size),
    }
}

/// Joins a place and a size.
fn to_area(position: tauri::PhysicalPosition<i32>, size: tauri::PhysicalSize<u32>) -> Area {
    let length = |pixels| i32::try_from(pixels).unwrap_or(i32::MAX);
    Area {
        left: position.x,
        top: position.y,
        width: length(size.width),
        height: length(size.height),
    }
}
