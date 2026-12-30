//! Turns settings into commands that komorebi carries out at once.
//!
//! komorebi reads its file again about 2 seconds after a change. For what is visible right away there are
//! commands too. They only bridge the time until then, so it does no harm to leave something out. That is
//! why workspaces that nobody sees at the moment get no commands.

use serde_json::Value;

use crate::shown::Shown;

/// A command of `komorebic` that changes something.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DirectCommand {
    /// Its name.
    pub name: &'static str,
    /// Its options, for example for which kind of window a colour is.
    options: Vec<String>,
    /// The positions of the monitor and the workspace that it is for, as far as it needs them.
    place: Vec<String>,
    /// The new values.
    values: Vec<String>,
}

impl DirectCommand {
    /// Everything after the name. Two dashes keep a negative number from being read as an option.
    pub fn arguments(&self) -> Vec<String> {
        let dashes = ["--".to_owned()];
        [&self.options[..], &dashes, &self.place, &self.values].concat()
    }

    /// Whether both change the same thing, no matter to which value.
    pub fn has_target_of(&self, other: &Self) -> bool {
        let target =
            |command: &Self| (command.name, command.options.clone(), command.place.clone());
        target(self) == target(other)
    }

    /// The positions of the monitor and the workspace, if it is for a workspace.
    pub fn workspace(&self) -> Option<(usize, usize)> {
        let [monitor, workspace] = &self.place[..] else {
            return None;
        };
        Some((monitor.parse().ok()?, workspace.parse().ok()?))
    }

    /// The command that takes an offset away again. It needs no old value, as none is the same as zero.
    pub fn without_offset(&self) -> Option<Self> {
        self.name.ends_with("work-area-offset").then(|| Self {
            values: vec!["0".to_owned(); 4],
            ..self.clone()
        })
    }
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
const OF_WORKSPACE: [(&str, &str, Form); 2] = [
    ("/name", "workspace-name", Form::Text),
    (
        "/work_area_offset",
        "workspace-work-area-offset",
        Form::Sides,
    ),
];

/// The paddings of a workspace, with their command and the setting for all workspaces that have none.
const PADDINGS: [(&str, &str, &str); 2] = [
    (
        "workspace_padding",
        "workspace-padding",
        "default_workspace_padding",
    ),
    (
        "container_padding",
        "container-padding",
        "default_container_padding",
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
/// `shown` has the connected monitors in the order in which komorebi counts them.
pub fn find_commands(before: &Value, after: &Value, shown: &[Shown]) -> Vec<DirectCommand> {
    let known = commands_of(before, after, shown);
    let mut commands = commands_of(after, after, shown);
    commands.retain(|command| !known.contains(command));
    commands
}

/// Whether something for workspaces differs, so that it matters which ones can be seen.
pub fn needs_workspaces(before: &Value, after: &Value) -> bool {
    let differs = |name: &str| before.get(name) != after.get(name);
    differs("monitors") || PADDINGS.iter().any(|(_, _, default)| differs(default))
}

/// All commands that lead to these settings. `newest` tells which monitor is which.
pub fn commands_of(settings: &Value, newest: &Value, shown: &[Shown]) -> Vec<DirectCommand> {
    let mut commands = from_table(&TOP, settings, &[]);
    commands.extend(colours_of(settings));
    for (index, shown) in shown.iter().enumerate() {
        let monitor = settings.pointer(&format!("/monitors/{index}"));
        if let Some(monitor) = monitor.filter(|_| is_at_its_place(newest, shown, index)) {
            commands.extend(of_monitor(settings, monitor, index, &shown.workspaces));
        }
    }
    commands
}

/// Whether the settings at this position surely belong to the monitor that komorebi counts in the same
/// way. Without that, a command could reach another monitor.
fn is_at_its_place(settings: &Value, shown: &Shown, index: usize) -> bool {
    match settings.get("display_index_preferences") {
        None | Some(Value::Null) => true,
        Some(named) => named
            .get(index.to_string())
            .and_then(Value::as_str)
            .is_some_and(|id| shown.ids.iter().any(|one| one == id)),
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
        Some(DirectCommand {
            name: "border-colour",
            options: options.to_vec(),
            place: Vec::new(),
            values: values.to_vec(),
        })
    };
    COLOURS.iter().filter_map(colour).collect()
}

/// The commands for a monitor and its workspaces at the positions `numbers`.
fn of_monitor(
    settings: &Value,
    monitor: &Value,
    index: usize,
    numbers: &[usize],
) -> Vec<DirectCommand> {
    let offset = [("/work_area_offset", "monitor-work-area-offset", Form::Sides)];
    let mut commands = from_table(&offset, monitor, &[index.to_string()]);
    for number in numbers {
        commands.extend(of_workspace(settings, monitor, index, *number));
    }
    commands
}

/// The commands for the workspace at the position `number`. There are none if the file doesn't have it.
fn of_workspace(
    settings: &Value,
    monitor: &Value,
    index: usize,
    number: usize,
) -> Vec<DirectCommand> {
    let mut commands = Vec::new();
    let Some(workspace) = monitor.pointer(&format!("/workspaces/{number}")) else {
        return commands;
    };

    let place = [index.to_string(), number.to_string()];
    if OTHER_LAYOUTS
        .iter()
        .all(|name| workspace.get(name).is_none())
    {
        let layout = [("/layout", "workspace-layout", Form::Word)];
        commands.extend(from_table(&layout, workspace, &place));
    }
    commands.extend(from_table(&OF_WORKSPACE, workspace, &place));
    commands.extend(PADDINGS.iter().filter_map(|(own, name, default)| {
        // The workspace decides, then its monitor, then the setting for all
        let values = [workspace.get(own), monitor.get(own), settings.get(default)];
        let value = values
            .into_iter()
            .flatten()
            .find(|value| !value.is_null())?;
        Some(command(name, &place, write(value, Form::Number)?))
    }));
    commands
}

/// The commands for all settings in a table that have a value. Each starts with `place`.
fn from_table(
    table: &[(&str, &'static str, Form)],
    settings: &Value,
    place: &[String],
) -> Vec<DirectCommand> {
    let read = |(pointer, name, form): &(&str, &'static str, Form)| {
        Some(command(
            name,
            place,
            write(settings.pointer(pointer)?, *form)?,
        ))
    };
    table.iter().filter_map(read).collect()
}

/// Builds a command without options.
fn command(name: &'static str, place: &[String], values: Vec<String>) -> DirectCommand {
    DirectCommand {
        name,
        options: Vec::new(),
        place: place.to_vec(),
        values,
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
