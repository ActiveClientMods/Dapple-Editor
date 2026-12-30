//! Reads which settings the running komorebi uses.

use serde_json::{Map, Value, json};

/// The settings at the top of the file, with their name in the state of komorebi.
const NAMES: [(&str, &str); 7] = [
    ("border", "border_enabled"),
    ("border_width", "border_width"),
    ("border_offset", "border_offset"),
    ("border_style", "border_style"),
    ("border_colours", "border_colours"),
    ("transparency", "transparency_enabled"),
    ("transparency_alpha", "transparency_alpha"),
];

/// Writes the state of komorebi in the form of the settings file, as far as it has these settings.
pub fn in_form_of_file(state: &Value) -> Value {
    let read = |(name, own): &(&str, &str)| Some(((*name).to_owned(), state.get(own)?.clone()));
    let mut settings: Map<String, Value> = NAMES.iter().filter_map(read).collect();
    if let Some(mode) = state.get("stackbar_mode") {
        settings.insert("stackbar".to_owned(), json!({ "mode": mode }));
    }
    Value::Object(settings)
}
