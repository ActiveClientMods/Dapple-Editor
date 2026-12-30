//! Turns settings into commands that komorebi carries out at once.
//!
//! komorebi reads its file again about 2 seconds after a change. For what is visible right away there are
//! commands too. They only bridge the time until then, so it does no harm to leave something out.

use serde_json::Value;

use crate::monitor::Monitor;

/// A command of `komorebic` that changes something.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DirectCommand {
    /// Its name.
    pub name: &'static str,
    /// Its options and values.
    pub arguments: Vec<String>,
}

/// How a value is written on the command line.
#[derive(Clone, Copy)]
enum Form {
    /// On or off.
    Switch,
    /// A whole number.
    Number,
    /// One of several words. The file has `OnStack` where the command wants `on-stack`.
    Word,
    /// Any text.
    Text,
    /// The four sides of an area.
    Sides,
}

/// The settings at the top of the file, with their command.
const TOP: [(&str, &str, Form); 9] = [
    ("/border", "border", Form::Switch),
    ("/border_width", "border-width", Form::Number),
    ("/border_offset", "border-offset", Form::Number),
    ("/border_style", "border-style", Form::Word),
    (
        "/border_implementation",
        "border-implementation",
        Form::Word,
    ),
    ("/stackbar/mode", "stackbar-mode", Form::Word),
    ("/transparency", "transparency", Form::Switch),
    ("/transparency_alpha", "transparency-alpha", Form::Number),
    (
        "/global_work_area_offset",
        "global-work-area-offset",
        Form::Sides,
    ),
];

/// The colours of borders, with the kind of window that the command wants.
const COLOURS: [(&str, &str); 6] = [
    ("single", "single"),
    ("stack", "stack"),
    ("monocle", "monocle"),
    ("floating", "floating"),
    ("unfocused", "unfocused"),
    ("unfocused_locked", "unfocused-locked"),
];

/// The settings of a workspace, with their command.
const OF_WORKSPACE: [(&str, &str, Form); 4] = [
    ("/name", "workspace-name", Form::Text),
    ("/workspace_padding", "workspace-padding", Form::Number),
    ("/container_padding", "container-padding", Form::Number),
    (
        "/work_area_offset",
        "workspace-work-area-offset",
        Form::Sides,
    ),
];

/// Settings of a workspace that decide about the layout together with `layout`. A command would get in
/// their way.
const OTHER_LAYOUTS: [&str; 4] = [
    "custom_layout",
    "custom_layout_rules",
    "layout_rules",
    "tile",
];

/// The commands that lead from the old settings to the new ones, as far as there are some.
///
/// `monitors` are the connected ones in the order in which komorebi counts them.
pub fn find_commands(before: &Value, after: &Value, monitors: &[Monitor]) -> Vec<DirectCommand> {
    let known = commands_of(before, after, monitors);
    let mut commands = commands_of(after, after, monitors);
    commands.retain(|command| !known.contains(command));
    commands
}

/// Whether the settings of monitors differ, so that it matters which one is which.
pub fn needs_monitors(before: &Value, after: &Value) -> bool {
    before.get("monitors") != after.get("monitors")
}

/// All commands that lead to these settings. `newest` tells which monitor is which.
fn commands_of(settings: &Value, newest: &Value, monitors: &[Monitor]) -> Vec<DirectCommand> {
    let mut commands = from_table(&TOP, settings, &[]);
    commands.extend(colours_of(settings));
    let described = settings.get("monitors").and_then(Value::as_array);
    for (index, monitor) in described.into_iter().flatten().enumerate() {
        if is_at_its_place(newest, monitors, index) {
            commands.extend(of_monitor(monitor, index));
        }
    }
    commands
}

/// Whether the settings at this position surely belong to the monitor that komorebi counts in the same
/// way. Without that, a command could reach another monitor.
fn is_at_its_place(settings: &Value, monitors: &[Monitor], index: usize) -> bool {
    let Some(monitor) = monitors.get(index) else {
        return false;
    };
    match settings.get("display_index_preferences") {
        None | Some(Value::Null) => true,
        Some(named) => named
            .get(index.to_string())
            .and_then(Value::as_str)
            .is_some_and(|id| monitor.ids.iter().any(|one| one == id)),
    }
}

/// The colours of borders. A theme has its own, so there are none next to it.
fn colours_of(settings: &Value) -> Vec<DirectCommand> {
    if settings.get("theme").is_some_and(|theme| !theme.is_null()) {
        return Vec::new();
    }
    let colour = |(name, kind): &(&str, &str)| {
        let [red, green, blue] = read_colour(settings.get("border_colours")?.get(name)?)?;
        let options = ["-w", kind].map(str::to_owned);
        let values = [red, green, blue].map(|part| part.to_string());
        Some(command("border-colour", &options, &values))
    };
    COLOURS.iter().filter_map(colour).collect()
}

/// The commands for a monitor and its workspaces.
fn of_monitor(monitor: &Value, index: usize) -> Vec<DirectCommand> {
    let place = [index.to_string()];
    let offset = [("/work_area_offset", "monitor-work-area-offset", Form::Sides)];
    let mut commands = from_table(&offset, monitor, &place);
    let workspaces = monitor.get("workspaces").and_then(Value::as_array);
    for (number, workspace) in workspaces.into_iter().flatten().enumerate() {
        let place = [index.to_string(), number.to_string()];
        if OTHER_LAYOUTS
            .iter()
            .all(|name| workspace.get(name).is_none())
        {
            let layout = [("/layout", "workspace-layout", Form::Word)];
            commands.extend(from_table(&layout, workspace, &place));
        }
        commands.extend(from_table(&OF_WORKSPACE, workspace, &place));
    }
    commands
}

/// The commands for all settings in a table that have a value. Each starts with `place`.
fn from_table(
    table: &[(&str, &'static str, Form)],
    settings: &Value,
    place: &[String],
) -> Vec<DirectCommand> {
    let read = |(pointer, name, form): &(&str, &'static str, Form)| {
        let values = write(settings.pointer(pointer)?, *form)?;
        Some(command(name, &[], &[place, &values].concat()))
    };
    table.iter().filter_map(read).collect()
}

/// Builds a command. Two dashes keep a negative number from being read as an option.
fn command(name: &'static str, options: &[String], values: &[String]) -> DirectCommand {
    let dashes = ["--".to_owned()];
    DirectCommand {
        name,
        arguments: [options, &dashes, values].concat(),
    }
}

/// Writes a value for the command line, or nothing if it has another form.
fn write(value: &Value, form: Form) -> Option<Vec<String>> {
    let one = match form {
        Form::Switch if value.as_bool()? => "enable".to_owned(),
        Form::Switch => "disable".to_owned(),
        Form::Number => value.as_i64()?.to_string(),
        Form::Word => with_dashes(value.as_str()?),
        Form::Text => value.as_str()?.to_owned(),
        Form::Sides => {
            let side = |name| Some(value.get(name)?.as_i64()?.to_string());
            return ["left", "top", "right", "bottom"]
                .into_iter()
                .map(side)
                .collect();
        }
    };
    Some(vec![one])
}

/// Writes `OnStack` as `on-stack`, and `BSP` as `bsp`.
fn with_dashes(word: &str) -> String {
    let mut result = String::new();
    let mut was_small = false;
    for letter in word.chars() {
        if was_small && letter.is_uppercase() {
            result.push('-');
        }
        was_small = letter.is_lowercase();
        result.extend(letter.to_lowercase());
    }
    result
}

/// Reads a colour in one of its two forms, `"#5c8a64"` or an object with `r`, `g` and `b`.
fn read_colour(value: &Value) -> Option<[u8; 3]> {
    let parts = match value.as_str() {
        Some(text) => {
            let digits = text.strip_prefix('#').unwrap_or(text);
            let is_long = digits.len() == 6 && digits.is_ascii();
            let part = |start| u8::from_str_radix(digits.get(start..start + 2)?, 16).ok();
            [0, 2, 4].map(|start| is_long.then(|| part(start)).flatten())
        }
        None => ["r", "g", "b"].map(|name| u8::try_from(value.get(name)?.as_u64()?).ok()),
    };
    let [Some(red), Some(green), Some(blue)] = parts else {
        return None;
    };
    Some([red, green, blue])
}
