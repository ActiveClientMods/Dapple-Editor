//! Finds what a program accepts, but probably not as it was meant.

use document::{Step, ValuePath};
use serde_json::{Map, Value};

use crate::check::{Problem, check};
use crate::setting::{Kind, Setting, Variant};

/// Finds names that have no effect, and settings and values that are outdated.
///
/// A name that the program refuses is a problem and no hint, see [`check`].
#[must_use]
pub fn find_hints(kind: &Kind, value: &Value) -> Vec<Problem> {
    let mut finder = Finder::default();
    finder.value(kind, value);
    finder.hints
}

/// Walks through a value and remembers where it is.
#[derive(Default)]
struct Finder {
    /// The way to the current value.
    steps: Vec<Step>,
    /// What was found so far.
    hints: Vec<Problem>,
}

impl Finder {
    /// Looks at the current value.
    fn value(&mut self, kind: &Kind, value: &Value) {
        match (kind, value) {
            (
                Kind::Group {
                    settings,
                    refuses_others,
                },
                Value::Object(values),
            ) => self.group(settings, *refuses_others, values),
            (Kind::Map { item, .. }, Value::Object(values)) => {
                for (name, value) in values {
                    self.inside(name.as_str().into(), item, value);
                }
            }
            (Kind::List { item, .. }, Value::Array(values)) => {
                for (index, value) in values.iter().enumerate() {
                    self.inside(index.into(), item, value);
                }
            }
            (Kind::Choice { choices }, _) => {
                let chosen = choices.iter().find(|choice| choice.value == *value);
                if chosen.is_some_and(|choice| choice.is_outdated) {
                    self.add("This value is outdated.");
                }
            }
            (Kind::Variants { variants }, _) => self.variants(variants, value),
            _ => {}
        }
    }

    /// Looks at the names in a group.
    fn group(&mut self, settings: &[Setting], refuses_others: bool, values: &Map<String, Value>) {
        for (name, value) in values {
            let known = settings.iter().find(|setting| setting.name == *name);
            self.steps.push(name.as_str().into());
            match known {
                Some(setting) => {
                    if setting.is_outdated {
                        self.add("This setting is outdated.");
                    }
                    self.value(&setting.kind, value);
                }
                None if refuses_others => {}
                None => {
                    self.add("Nothing here has this name, so it has no effect. Is it misspelled?")
                }
            }
            self.steps.pop();
        }
    }

    /// Looks at the value with the variant that fits it best. A value that fits none is a problem, and
    /// hints about it would only confuse.
    fn variants(&mut self, variants: &[Variant], value: &Value) {
        let best = variants
            .iter()
            .filter(|variant| check(&variant.kind, value).is_empty())
            .map(|variant| find_hints(&variant.kind, value))
            .min_by_key(Vec::len);
        for hint in best.into_iter().flatten() {
            let steps = [&self.steps, hint.path.steps()].concat();
            self.hints.push(Problem {
                path: ValuePath::new(steps),
                message: hint.message,
            });
        }
    }

    /// Looks at a value inside of the current one.
    fn inside(&mut self, step: Step, kind: &Kind, value: &Value) {
        self.steps.push(step);
        self.value(kind, value);
        self.steps.pop();
    }

    /// Notes something about the current place.
    fn add(&mut self, message: &str) {
        self.hints.push(Problem {
            path: ValuePath::new(self.steps.clone()),
            message: message.to_owned(),
        });
    }
}
