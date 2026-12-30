//! Checks values with the description of a setting.

use document::{Step, ValuePath};
use serde_json::{Map, Value};

use crate::expected::expected;
use crate::setting::{Kind, Setting, Variant};

/// Something about a value that the user should know. Usually a program would refuse it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Problem {
    /// Where it is, seen from the checked value.
    pub path: ValuePath,
    /// What is wrong, as a sentence without the place.
    pub message: String,
}

/// Finds everything in a value that doesn't fit its description.
///
/// Names that the description doesn't know are fine, unless the program refuses them.
#[must_use]
pub fn check(kind: &Kind, value: &Value) -> Vec<Problem> {
    let mut checker = Checker::default();
    checker.value(kind, value);
    checker.problems
}

/// Walks through a value and remembers where it is.
#[derive(Default)]
struct Checker {
    /// The way to the current value.
    steps: Vec<Step>,
    /// What was found so far.
    problems: Vec<Problem>,
}

impl Checker {
    /// Checks the current value.
    fn value(&mut self, kind: &Kind, value: &Value) {
        match (kind, value) {
            (
                Kind::Group {
                    settings,
                    refuses_others,
                },
                Value::Object(values),
            ) => {
                self.group(settings, *refuses_others, values);
            }
            (
                Kind::Map {
                    has_numbers_as_names,
                    item,
                },
                Value::Object(values),
            ) => {
                self.map(*has_numbers_as_names, item, values);
            }
            (Kind::List { item, .. }, Value::Array(values)) if fits(kind, value) => {
                for (index, value) in values.iter().enumerate() {
                    self.inside(index.into(), item, value);
                }
            }
            (Kind::Variants { variants }, _) => self.variants(kind, variants, value),
            _ if fits(kind, value) => {}
            _ => self.wrong(kind),
        }
    }

    /// Checks the settings in a group, and whether one is missing or not known.
    fn group(&mut self, settings: &[Setting], refuses_others: bool, values: &Map<String, Value>) {
        for setting in settings {
            match values.get(&setting.name) {
                Some(Value::Null) if setting.accepts_null => {}
                Some(value) => self.inside(setting.name.as_str().into(), &setting.kind, value),
                None if setting.is_required => {
                    self.add(format!("The setting {} is missing.", setting.name));
                }
                None => {}
            }
        }
        for name in values.keys() {
            if refuses_others && !settings.iter().any(|setting| setting.name == *name) {
                self.add(format!("The setting {name} isn't known here."));
            }
        }
    }

    /// Checks the names and values of a map.
    fn map(&mut self, has_numbers_as_names: bool, item: &Kind, values: &Map<String, Value>) {
        for (name, value) in values {
            if has_numbers_as_names && name.parse::<usize>().is_err() {
                self.add(format!("The name \"{name}\" has to be a whole number."));
            }
            self.inside(name.as_str().into(), item, value);
        }
    }

    /// Checks whether one of the variants fits. If none does, it explains the one that was meant.
    fn variants(&mut self, kind: &Kind, variants: &[Variant], value: &Value) {
        let found: Vec<_> = variants
            .iter()
            .map(|variant| (variant, check(&variant.kind, value)))
            .collect();
        if found.iter().any(|(_, problems)| problems.is_empty()) {
            return;
        }
        let meant = found
            .into_iter()
            .filter(|(variant, _)| fits(&variant.kind, value))
            .min_by_key(|(_, problems)| problems.len());
        let Some((_, problems)) = meant else {
            return self.wrong(kind);
        };
        for problem in problems {
            let steps = [&self.steps, problem.path.steps()].concat();
            self.problems.push(Problem {
                path: ValuePath::new(steps),
                message: problem.message,
            });
        }
    }

    /// Checks a value inside of the current one.
    fn inside(&mut self, step: Step, kind: &Kind, value: &Value) {
        self.steps.push(step);
        self.value(kind, value);
        self.steps.pop();
    }

    /// Notes that the current value is none of those that are allowed.
    fn wrong(&mut self, kind: &Kind) {
        self.add(format!("It has to be {}.", expected(kind)));
    }

    /// Notes a problem at the current place.
    fn add(&mut self, message: String) {
        self.problems.push(Problem {
            path: ValuePath::new(self.steps.clone()),
            message,
        });
    }
}

/// Whether a value fits, not counting what is inside of it.
fn fits(kind: &Kind, value: &Value) -> bool {
    match kind {
        Kind::Switch => value.is_boolean(),
        Kind::Number {
            is_whole,
            smallest,
            largest,
        } => {
            // A program that expects a whole number usually refuses 4.0
            let number = value.as_f64().filter(|_| !is_whole || !value.is_f64());
            number.is_some_and(|number| {
                smallest.is_none_or(|smallest| number >= smallest)
                    && largest.is_none_or(|largest| number <= largest)
            })
        }
        Kind::Text | Kind::Path => value.is_string(),
        Kind::Colour => is_colour(value),
        Kind::Choice { choices } => choices.iter().any(|choice| choice.value == *value),
        Kind::List { fewest, most, .. } => value.as_array().is_some_and(|values| {
            fewest.is_none_or(|fewest| values.len() >= fewest)
                && most.is_none_or(|most| values.len() <= most)
        }),
        Kind::Map { .. } | Kind::Group { .. } => value.is_object(),
        Kind::Variants { variants } => variants.iter().any(|variant| fits(&variant.kind, value)),
        Kind::Other => true,
    }
}

/// Whether a value is a colour: `#` with 3, 6 or 8 digits, or an object with `r`, `g` and `b`.
fn is_colour(value: &Value) -> bool {
    match value {
        Value::String(text) => text.strip_prefix('#').is_some_and(|digits| {
            matches!(digits.len(), 3 | 6 | 8) && digits.bytes().all(|one| one.is_ascii_hexdigit())
        }),
        Value::Object(parts) => ["r", "g", "b"]
            .iter()
            .all(|part| parts.get(*part).is_some_and(Value::is_u64)),
        _ => false,
    }
}
