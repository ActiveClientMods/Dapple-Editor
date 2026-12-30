//! Corrects the schema of komorebi where the program itself reads the file differently.
//!
//! All of this was found with komorebi 0.1.41 by trying values, see `docs/layouts.md`,
//! `docs/animations.md` and `docs/schema.md`. What isn't there or has another form is left alone, as a newer version may have
//! it right.

use serde_json::{Map, Value, json};

/// The smallest and the largest ratio. komorebi changes others to these.
const RATIOS: (f64, f64) = (0.1, 0.9);

/// Corrects all parts of a schema.
pub fn correct(schema: &mut Value) {
    if let Some(path) = schema
        .pointer_mut("/$defs/PathBuf")
        .and_then(Value::as_object_mut)
    {
        path.insert("format".to_owned(), json!("path"));
    }
    walk(schema);
}

/// Corrects a part and everything inside of it.
fn walk(part: &mut Value) {
    match part {
        Value::Object(keywords) => {
            if let Some(curve) = own_curve(keywords) {
                *part = curve;
                return;
            }
            if let Some(Value::Object(properties)) = keywords.get_mut("properties") {
                correct_ratios(properties);
                correct_counts(properties);
            }
            keywords.values_mut().for_each(walk);
        }
        Value::Array(parts) => parts.iter_mut().for_each(walk),
        _ => {}
    }
}

/// Allows fewer ratios than five, and names their limits.
fn correct_ratios(properties: &mut Map<String, Value>) {
    for name in ["column_ratios", "row_ratios"] {
        let Some(Value::Object(ratios)) = properties.get_mut(name) else {
            continue;
        };
        ratios.remove("minItems");
        if let Some(Value::Object(ratio)) = ratios.get_mut("items") {
            ratio.insert("minimum".to_owned(), json!(RATIOS.0));
            ratio.insert("maximum".to_owned(), json!(RATIOS.1));
        }
    }
}

/// Forbids 0 where komorebi crashes or gets stuck with it.
fn correct_counts(properties: &mut Map<String, Value>) {
    for name in ["rows", "columns", "fps"] {
        if let Some(Value::Object(count)) = properties.get_mut(name)
            && is_whole(count)
        {
            count.insert("minimum".to_owned(), json!(1));
        }
    }
}

/// Whether a value is a whole number, or may be nothing instead.
fn is_whole(keywords: &Map<String, Value>) -> bool {
    match keywords.get("type") {
        Some(Value::Array(types)) => types.contains(&json!("integer")),
        other => other == Some(&json!("integer")),
    }
}

/// An own curve for an animation is a plain list, and not an object with the name `CubicBezier`.
fn own_curve(keywords: &Map<String, Value>) -> Option<Value> {
    let properties = keywords.get("properties")?.as_object()?;
    let mut curve = properties
        .get("CubicBezier")
        .filter(|_| properties.len() == 1)?
        .clone();
    let list = curve.as_object_mut()?;
    for keyword in ["title", "description"] {
        if let Some(text) = keywords.get(keyword) {
            list.insert(keyword.to_owned(), text.clone());
        }
    }
    Some(curve)
}
