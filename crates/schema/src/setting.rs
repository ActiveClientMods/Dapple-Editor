//! What a setting is and which values it can have.

use serde::Serialize;
use serde_json::Value;
use ts_rs::TS;

/// One setting in a group of settings.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct Setting {
    /// Its name in the settings file.
    pub name: String,
    /// What it does, in the words of the program.
    pub description: Option<String>,
    /// The value that the program uses without this setting, if the schema tells it.
    pub default: Option<Value>,
    /// Whether the program calls it outdated.
    pub is_outdated: bool,
    /// Whether the group can't do without it.
    pub is_required: bool,
    /// Whether it can be `null`, which is the same as leaving it out.
    pub accepts_null: bool,
    /// Which values it can have.
    pub kind: Kind,
}

/// The values that a setting can have.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[serde(rename_all = "camelCase", tag = "kind")]
#[ts(export)]
pub enum Kind {
    /// On or off.
    Switch,
    /// A number.
    #[serde(rename_all = "camelCase")]
    Number {
        /// Whether it can't have a decimal point.
        is_whole: bool,
        /// The smallest one.
        smallest: Option<f64>,
        /// The largest one.
        largest: Option<f64>,
    },
    /// Any text.
    Text,
    /// The path of a file or folder.
    Path,
    /// A colour such as `#5c8a64`.
    Colour,
    /// One of several values.
    Choice {
        /// The values.
        choices: Vec<Choice>,
    },
    /// Values of the same kind, one after the other.
    List {
        /// What each of them is.
        item: Box<Kind>,
        /// The fewest values.
        fewest: Option<usize>,
        /// The most values.
        most: Option<usize>,
    },
    /// Values of the same kind, each with a name of its own.
    #[serde(rename_all = "camelCase")]
    Map {
        /// Whether the names are whole numbers.
        has_numbers_as_names: bool,
        /// What each of the values is.
        item: Box<Kind>,
    },
    /// Settings that belong together.
    #[serde(rename_all = "camelCase")]
    Group {
        /// The settings.
        settings: Vec<Setting>,
        /// Whether the program refuses names that it doesn't know.
        refuses_others: bool,
    },
    /// One of several kinds of values.
    Variants {
        /// The kinds.
        variants: Vec<Variant>,
    },
    /// Something that the schema describes in a way that is not understood here.
    Other,
}

/// One of the values that a setting can have.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct Choice {
    /// The value.
    pub value: Value,
    /// What it means, in the words of the program.
    pub description: Option<String>,
    /// Whether the program calls it outdated.
    pub is_outdated: bool,
}

/// One of the kinds of values that a setting can have.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct Variant {
    /// Its name in the schema, if it has one.
    pub title: Option<String>,
    /// What it means, in the words of the program.
    pub description: Option<String>,
    /// Which values belong to it.
    pub kind: Kind,
}
