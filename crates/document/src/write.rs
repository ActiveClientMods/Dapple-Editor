//! Writes new values as text.

use serde_json::Value;

/// How the values around a new one are written.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Style {
    /// Whether there are no spaces after colons and commas.
    pub compact: bool,
    /// Whether an object on one line has spaces inside its braces.
    pub padded: bool,
}

impl Style {
    /// What stands between two values on one line.
    pub fn separator(self) -> &'static str {
        if self.compact { "," } else { ", " }
    }
}

/// How a new value is spread over lines.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Layout {
    /// Everything on the line where it starts.
    OneLine,
    /// Objects and lists of objects get one line for each value.
    Lines {
        /// The line end to use.
        line_end: String,
        /// The indentation of the line where the value starts.
        indentation: String,
        /// What a deeper level adds to the indentation.
        step: String,
    },
}

impl Layout {
    /// The layout one level further in.
    fn deeper(&self) -> Self {
        match self {
            Self::OneLine => Self::OneLine,
            Self::Lines {
                line_end,
                indentation,
                step,
            } => Self::Lines {
                line_end: line_end.clone(),
                indentation: format!("{indentation}{step}"),
                step: step.clone(),
            },
        }
    }
}

/// Writes a value, with its name if it has one.
pub fn write_item(name: Option<&str>, value: &Value, layout: &Layout, style: Style) -> String {
    let value = write_value(value, layout, style);
    match name {
        Some(name) => {
            let colon = if style.compact { ":" } else { ": " };
            format!("{}{colon}{value}", Value::from(name))
        }
        None => value,
    }
}

/// Writes a value without a name.
pub fn write_value(value: &Value, layout: &Layout, style: Style) -> String {
    let inner = layout.deeper();
    match value {
        Value::Array(elements) => {
            // Numbers and names stay together on one line, as in [0.3, 0.7]
            let layout = if elements.iter().any(holds_values) {
                layout
            } else {
                &Layout::OneLine
            };
            let elements = elements
                .iter()
                .map(|element| write_item(None, element, &inner, style));
            enclose(['[', ']'], elements.collect(), layout, style, "")
        }
        Value::Object(properties) => {
            let properties = properties
                .iter()
                .map(|(name, value)| write_item(Some(name), value, &inner, style));
            let padding = if style.padded { " " } else { "" };
            enclose(['{', '}'], properties.collect(), layout, style, padding)
        }
        scalar => scalar.to_string(),
    }
}

/// Puts written items between brackets.
fn enclose(
    [open, close]: [char; 2],
    items: Vec<String>,
    layout: &Layout,
    style: Style,
    padding: &str,
) -> String {
    if items.is_empty() {
        return format!("{open}{close}");
    }
    match layout {
        Layout::OneLine => {
            let items = items.join(style.separator());
            format!("{open}{padding}{items}{padding}{close}")
        }
        Layout::Lines {
            line_end,
            indentation,
            step,
        } => {
            let items = items.join(&format!(",{line_end}{indentation}{step}"));
            format!("{open}{line_end}{indentation}{step}{items}{line_end}{indentation}{close}")
        }
    }
}

/// Whether a value is an object or a list that isn't empty.
pub fn holds_values(value: &Value) -> bool {
    match value {
        Value::Array(elements) => !elements.is_empty(),
        Value::Object(properties) => !properties.is_empty(),
        _ => false,
    }
}
