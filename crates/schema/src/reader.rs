//! Reads the schema.

use serde_json::Value;

use crate::check::check;
use crate::node::Node;
use crate::setting::{Choice, Kind, Setting, Variant};

/// The whole numbers that JavaScript, which shows them, can tell apart.
const LARGEST_EXACT: f64 = 9_007_199_254_740_991.0;

/// Reads the settings that a schema describes.
///
/// It never fails. What isn't understood becomes [`Kind::Other`].
#[must_use]
pub fn read(schema: &Value) -> Vec<Setting> {
    let reader = Reader {
        definitions: schema.get("$defs").unwrap_or(&Value::Null),
    };
    let root = Node::new(schema, reader.definitions);
    reader.settings(&root)
}

/// Reads the parts of one schema.
struct Reader<'schema> {
    /// The parts that others refer to by name.
    definitions: &'schema Value,
}

impl Reader<'_> {
    /// Reads the settings in a group.
    fn settings(&self, group: &Node) -> Vec<Setting> {
        let Some(Value::Object(properties)) = group.get("properties") else {
            return Vec::new();
        };
        let required = group.get("required").and_then(Value::as_array);
        properties
            .iter()
            .map(|(name, part)| {
                let node = group.child(part, self.definitions);
                let kind = self.kind(&node);
                Setting {
                    name: name.clone(),
                    description: node.description(),
                    // Some schemas name a default that the setting can't have
                    default: node
                        .get("default")
                        .filter(|value| !value.is_null() && check(&kind, value).is_empty())
                        .cloned(),
                    is_outdated: node.is_outdated(),
                    is_required: required.is_some_and(|names| names.iter().any(|one| one == name)),
                    accepts_null: node.accepts_null,
                    kind,
                }
            })
            .collect()
    }

    /// Reads which values a part allows.
    fn kind(&self, node: &Node) -> Kind {
        if let Some(parts) = node.alternatives() {
            return self.alternatives(node, parts);
        }
        if let Some(value) = node.get("const") {
            return Kind::Choice {
                choices: vec![choice(node, value)],
            };
        }
        if let Some(Value::Array(values)) = node.get("enum") {
            let choices = values.iter().map(|value| Choice {
                value: value.clone(),
                description: None,
                is_outdated: false,
            });
            return Kind::Choice {
                choices: choices.collect(),
            };
        }
        match node.text("type") {
            Some("boolean") => Kind::Switch,
            Some("integer") => number(node, true),
            Some("number") => number(node, false),
            Some("string") => match node.text("format") {
                Some("color-hex") => Kind::Colour,
                Some("path") => Kind::Path,
                _ => Kind::Text,
            },
            Some("array") => self.list(node),
            Some("object") => self.object(node),
            _ => Kind::Other,
        }
    }

    /// Reads a list. The places of a list with a fixed length have to be of the same kind.
    fn list(&self, node: &Node) -> Kind {
        let item = match (node.get("items"), node.get("prefixItems")) {
            (Some(item @ Value::Object(_)), None) => self.kind(&node.child(item, self.definitions)),
            (None, Some(Value::Array(places))) => {
                let mut kinds = places
                    .iter()
                    .map(|place| self.kind(&node.child(place, self.definitions)));
                match kinds.next() {
                    Some(first) if kinds.all(|kind| kind == first) => first,
                    _ => return Kind::Other,
                }
            }
            _ => return Kind::Other,
        };
        Kind::List {
            item: Box::new(item),
            fewest: node.count("minItems"),
            most: node.count("maxItems"),
        }
    }

    /// Reads a group, or a map if the names are free.
    fn object(&self, node: &Node) -> Kind {
        if node.get("properties").is_some() {
            return Kind::Group {
                settings: self.settings(node),
                refuses_others: node.get("additionalProperties") == Some(&Value::Bool(false)),
            };
        }
        let patterns = node.get("patternProperties").and_then(Value::as_object);
        let only_pattern = patterns.filter(|patterns| patterns.len() == 1);
        let (pattern, part) = match (only_pattern.and_then(|one| one.iter().next()), node) {
            (Some((pattern, part)), _) => (Some(pattern.as_str()), part),
            (None, node) => match node.get("additionalProperties") {
                Some(part @ Value::Object(_)) => (None, part),
                _ => return Kind::Other,
            },
        };
        let has_numbers_as_names = match pattern {
            None => false,
            Some(r"^\d+$") => true,
            Some(_) => return Kind::Other,
        };
        Kind::Map {
            has_numbers_as_names,
            item: Box::new(self.kind(&node.child(part, self.definitions))),
        }
    }

    /// Reads several alternatives. Fixed values among them become one choice.
    fn alternatives(&self, node: &Node, parts: &[Value]) -> Kind {
        let parts: Vec<_> = parts
            .iter()
            .map(|part| node.child(part, self.definitions))
            .collect();
        let choices: Vec<_> = parts
            .iter()
            .filter_map(|part| Some(choice(part, part.get("const")?)))
            .collect();
        let others: Vec<_> = parts
            .iter()
            .filter(|part| part.get("const").is_none())
            .map(|part| Variant {
                title: part.text("title").map(str::to_owned),
                description: part.description(),
                kind: self.kind(part),
            })
            .collect();

        if is_colour(&others) && choices.is_empty() {
            return Kind::Colour;
        }
        if others.is_empty() {
            return Kind::Choice { choices };
        }
        let fixed = (!choices.is_empty()).then_some(Variant {
            title: None,
            description: None,
            kind: Kind::Choice { choices },
        });
        Kind::Variants {
            variants: fixed.into_iter().chain(others).collect(),
        }
    }
}

/// Whether the variants are the two ways to write a colour, as a text and as three numbers.
fn is_colour(variants: &[Variant]) -> bool {
    let is_rgb = |kind: &Kind| match kind {
        Kind::Group { settings, .. } => {
            settings.len() == 3
                && settings
                    .iter()
                    .all(|one| matches!(one.name.as_str(), "r" | "g" | "b"))
        }
        _ => false,
    };
    match variants {
        [one, other] => {
            one.kind == Kind::Colour && is_rgb(&other.kind)
                || other.kind == Kind::Colour && is_rgb(&one.kind)
        }
        _ => false,
    }
}

/// Describes a fixed value.
fn choice(node: &Node, value: &Value) -> Choice {
    Choice {
        value: value.clone(),
        description: node.description(),
        is_outdated: node.is_outdated(),
    }
}

/// Reads the limits of a number. Generated schemas often give only the name of a type.
fn number(node: &Node, is_whole: bool) -> Kind {
    let (smallest, largest) = match node.text("format") {
        Some("int8") => (Some(-128.0), Some(127.0)),
        Some("int16") => (Some(-32_768.0), Some(32_767.0)),
        Some("int32") => (Some(f64::from(i32::MIN)), Some(f64::from(i32::MAX))),
        Some("uint8") => (Some(0.0), Some(255.0)),
        Some("uint16") => (Some(0.0), Some(65_535.0)),
        Some("uint32") => (Some(0.0), Some(f64::from(u32::MAX))),
        Some("uint" | "uint64") => (Some(0.0), Some(LARGEST_EXACT)),
        _ if is_whole => (Some(-LARGEST_EXACT), Some(LARGEST_EXACT)),
        _ => (None, None),
    };
    Kind::Number {
        is_whole,
        smallest: node.number("minimum").or(smallest),
        largest: node.number("maximum").or(largest),
    }
}
