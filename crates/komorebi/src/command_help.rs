//! Reads what `komorebic` says about its own commands.

use serde::Serialize;
use ts_rs::TS;

/// A command of the installed `komorebic`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct CommandInfo {
    /// Its name.
    pub name: String,
    /// What it does, in the words of komorebi.
    pub description: String,
}

/// Something that has to follow the name of a command.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct ArgumentInfo {
    /// Its name, such as `OPERATION_DIRECTION`.
    pub name: String,
    /// What it is for, in the words of komorebi. It is empty if nobody says it.
    pub description: String,
    /// The allowed values. Without any, it can be everything.
    pub values: Vec<String>,
    /// Whether the command also works without it.
    pub is_optional: bool,
}

/// What stands before the values in a single line.
const VALUES: &str = "[possible values: ";

/// Reads the list of commands.
pub fn read_commands(help: &str) -> Vec<CommandInfo> {
    let entries = read_entries(help, "Commands:").into_iter();
    entries
        .map(|(head, lines)| {
            let (name, rest) = head.split_once(' ').unwrap_or((&head, ""));
            let first = lines.into_iter().next().unwrap_or_default();
            let description = if rest.trim().is_empty() {
                first
            } else {
                rest.trim().to_owned()
            };
            CommandInfo {
                name: name.to_owned(),
                description,
            }
        })
        .collect()
}

/// Reads what a command needs.
pub fn read_arguments(help: &str) -> Vec<ArgumentInfo> {
    read_entries(help, "Arguments:")
        .into_iter()
        .map(|(head, lines)| {
            let (name, rest) = head.split_once(['>', ']']).unwrap_or((&head, ""));
            let mut argument = ArgumentInfo {
                name: name.trim_start_matches(['<', '[']).to_owned(),
                is_optional: name.starts_with('['),
                ..ArgumentInfo::default()
            };
            for line in
                std::iter::once(rest.trim_start_matches("...").trim().to_owned()).chain(lines)
            {
                read_line(&line, &mut argument);
            }
            argument
        })
        .collect()
}

/// Adds what one line says about an argument.
fn read_line(line: &str, argument: &mut ArgumentInfo) {
    if let Some(value) = line.strip_prefix("- ") {
        let value = value.split_once(':').map_or(value, |(value, _)| value);
        argument.values.push(value.trim().to_owned());
        return;
    }
    let (text, values) = line.split_once(VALUES).unwrap_or((line, ""));
    let values = values.split_once(']').map_or("", |(values, _)| values);
    let values = values
        .split(',')
        .map(str::trim)
        .filter(|value| !value.is_empty());
    argument.values.extend(values.map(str::to_owned));
    let text = text.trim();
    if argument.description.is_empty() && text != "Possible values:" {
        text.clone_into(&mut argument.description);
    }
}

/// The entries below a title. Each has its first line, and the lines further to the right that follow it.
fn read_entries(help: &str, title: &str) -> Vec<(String, Vec<String>)> {
    let lines = help
        .lines()
        .skip_while(|line| line.trim_end() != title)
        .skip(1);
    let mut entries: Vec<(String, Vec<String>)> = Vec::new();
    for line in lines.take_while(|line| line.is_empty() || line.starts_with(' ')) {
        let text = line.trim();
        let distance = line.len() - line.trim_start().len();
        if text.is_empty() {
            continue;
        }
        match entries.last_mut() {
            Some((_, lines)) if distance > 4 => lines.push(text.to_owned()),
            _ => entries.push((text.to_owned(), Vec::new())),
        }
    }
    entries
}
