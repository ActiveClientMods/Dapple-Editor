//! Says in words which values a setting can have.

use serde_json::Value;

use crate::setting::{Choice, Kind};

/// The most values that a sentence lists.
const MOST_LISTED: usize = 12;

/// Says what a value has to be, so that it fits after "has to be".
pub fn expected(kind: &Kind) -> String {
    match kind {
        Kind::Switch => "true or false".to_owned(),
        Kind::Number {
            is_whole,
            smallest,
            largest,
        } => number(*is_whole, *smallest, *largest),
        Kind::Text => "a text".to_owned(),
        Kind::Path => "the path of a file or folder".to_owned(),
        Kind::Colour => "a colour such as #5c8a64".to_owned(),
        Kind::Choice { choices } => choice(choices),
        Kind::List { fewest, most, .. } => list(*fewest, *most),
        Kind::Map { .. } | Kind::Group { .. } => "a group of settings in { }".to_owned(),
        Kind::Variants { variants } => {
            let mut parts: Vec<_> = variants.iter().map(|one| expected(&one.kind)).collect();
            parts.dedup();
            parts.join(", or ")
        }
        Kind::Other => "something else".to_owned(),
    }
}

/// Says which numbers are allowed.
fn number(is_whole: bool, smallest: Option<f64>, largest: Option<f64>) -> String {
    let what = if is_whole {
        "a whole number"
    } else {
        "a number"
    };
    match (smallest, largest) {
        (Some(smallest), Some(largest)) => format!("{what} from {smallest} to {largest}"),
        (Some(smallest), None) => format!("{what} from {smallest} on"),
        (None, Some(largest)) => format!("{what} up to {largest}"),
        (None, None) => what.to_owned(),
    }
}

/// Lists the values, or says that there are too many.
fn choice(choices: &[Choice]) -> String {
    if choices.len() > MOST_LISTED {
        return format!(
            "one of {} names, such as {}",
            choices.len(),
            text(&choices[0].value)
        );
    }
    let values: Vec<_> = choices.iter().map(|one| text(&one.value)).collect();
    match values.as_slice() {
        [only] => only.clone(),
        values => format!("one of {}", values.join(", ")),
    }
}

/// Says how long a list can be.
fn list(fewest: Option<usize>, most: Option<usize>) -> String {
    match (fewest, most) {
        (Some(fewest), Some(most)) if fewest == most => format!("a list of {fewest} values"),
        (Some(fewest), Some(most)) => format!("a list of {fewest} to {most} values"),
        (Some(fewest), None) => format!("a list of at least {fewest} values"),
        (None, Some(most)) => format!("a list of at most {most} values"),
        (None, None) => "a list in [ ]".to_owned(),
    }
}

/// Writes a value without the quotation marks of a text.
fn text(value: &Value) -> String {
    value
        .as_str()
        .map_or_else(|| value.to_string(), str::to_owned)
}
