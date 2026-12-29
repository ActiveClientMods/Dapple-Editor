//! One part of a schema, with everything in one place that JSON Schema can spread over several.

use serde_json::{Map, Value};

/// How a reference to a definition in the same schema starts.
const DEFINITIONS: &str = "#/$defs/";

/// A part of a schema without references, and without `null` as one of its values.
#[derive(Debug, Clone)]
pub struct Node {
    /// What the schema says about it.
    keywords: Map<String, Value>,
    /// The names of the definitions that it went through. One that contains itself has no end.
    path: Vec<String>,
    /// Whether it can also be `null`.
    pub accepts_null: bool,
}

impl Node {
    /// Reads a part of a schema. Without a value for it, it says nothing.
    pub fn new(part: &Value, definitions: &Value) -> Self {
        Self {
            keywords: part.as_object().cloned().unwrap_or_default(),
            path: Vec::new(),
            accepts_null: false,
        }
        .resolve(definitions)
    }

    /// Reads a part inside of this one.
    pub fn child(&self, part: &Value, definitions: &Value) -> Self {
        Self {
            keywords: part.as_object().cloned().unwrap_or_default(),
            path: self.path.clone(),
            accepts_null: false,
        }
        .resolve(definitions)
    }

    /// Puts referenced definitions in, and takes `null` out, until there is nothing more to do.
    fn resolve(mut self, definitions: &Value) -> Self {
        loop {
            self.take_null_out();
            if let Some(reference) = self.keywords.remove("$ref") {
                let name = reference
                    .as_str()
                    .and_then(|text| text.strip_prefix(DEFINITIONS));
                let definition = name.and_then(|name| definitions.get(name)?.as_object());
                match (name, definition) {
                    (Some(name), Some(definition)) if !self.path.iter().any(|one| one == name) => {
                        self.path.push(name.to_owned());
                        self.add(definition);
                    }
                    // Nothing is known about it, or it contains itself
                    _ => return self.unknown(),
                }
            } else if let Some(only) = self.only_alternative() {
                self.add(&only);
            } else {
                return self;
            }
        }
    }

    /// Says nothing about the values any more. The description stays.
    fn unknown(mut self) -> Self {
        self.keywords
            .retain(|keyword, _| matches!(keyword.as_str(), "description" | "deprecated"));
        self
    }

    /// Adds what another part says. Where both say something, this one counts.
    fn add(&mut self, other: &Map<String, Value>) {
        for (keyword, value) in other {
            match (self.keywords.get_mut(keyword), value) {
                (Some(Value::Object(own)), Value::Object(more)) if keyword == "properties" => {
                    for (name, setting) in more {
                        own.entry(name).or_insert_with(|| setting.clone());
                    }
                }
                (Some(Value::Array(own)), Value::Array(more)) if keyword == "required" => {
                    own.extend(more.iter().cloned());
                }
                (Some(_), _) => {}
                (None, _) => {
                    self.keywords.insert(keyword.clone(), value.clone());
                }
            }
        }
    }

    /// Removes `null` from the types and alternatives, and remembers that it was there.
    fn take_null_out(&mut self) {
        if let Some(Value::Array(types)) = self.keywords.get_mut("type") {
            let count = types.len();
            types.retain(|name| name != "null");
            self.accepts_null |= types.len() < count;
            if let [only] = types.as_slice() {
                let only = only.clone();
                self.keywords.insert("type".to_owned(), only);
            }
        }
        for keyword in ["anyOf", "oneOf"] {
            if let Some(Value::Array(parts)) = self.keywords.get_mut(keyword) {
                let count = parts.len();
                parts.retain(|part| part.get("type").is_none_or(|name| name != "null"));
                self.accepts_null |= parts.len() < count;
            }
        }
    }

    /// Takes the alternative out if there is only one.
    fn only_alternative(&mut self) -> Option<Map<String, Value>> {
        let keyword = ["anyOf", "oneOf"].into_iter().find(|keyword| {
            let parts = self.keywords.get(*keyword).and_then(Value::as_array);
            matches!(parts.map(Vec::as_slice), Some([Value::Object(_)]))
        })?;
        match self.keywords.remove(keyword)?.get_mut(0)?.take() {
            Value::Object(only) => Some(only),
            _ => None,
        }
    }

    /// What the schema says for a keyword.
    pub fn get(&self, keyword: &str) -> Option<&Value> {
        self.keywords.get(keyword)
    }

    /// The text for a keyword.
    pub fn text(&self, keyword: &str) -> Option<&str> {
        self.get(keyword)?.as_str()
    }

    /// The number for a keyword, for example a limit.
    pub fn number(&self, keyword: &str) -> Option<f64> {
        self.get(keyword)?.as_f64()
    }

    /// The count for a keyword.
    pub fn count(&self, keyword: &str) -> Option<usize> {
        self.get(keyword)?.as_u64()?.try_into().ok()
    }

    /// Whether the program calls it outdated.
    pub fn is_outdated(&self) -> bool {
        self.get("deprecated") == Some(&Value::Bool(true))
    }

    /// What it does, in the words of the program.
    pub fn description(&self) -> Option<String> {
        self.text("description").map(str::to_owned)
    }

    /// The alternatives, if there are several.
    pub fn alternatives(&self) -> Option<&[Value]> {
        self.get("anyOf")
            .or_else(|| self.get("oneOf"))?
            .as_array()
            .map(Vec::as_slice)
    }
}
