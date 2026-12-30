//! Turns a JSON schema into descriptions of settings, and checks values with them.
//!
//! [`read`] understands the parts of JSON Schema that programs usually generate for their settings.
//! Where it doesn't understand something, the setting is [`Kind::Other`]: it can still be edited as
//! JSON, and nothing is said about its value. This crate knows no program.

mod check;
mod expected;
mod hint;
mod node;
mod reader;
mod setting;

pub use check::{Problem, check};
pub use hint::find_hints;
pub use reader::read;
pub use setting::{Choice, Kind, Setting, Variant};
