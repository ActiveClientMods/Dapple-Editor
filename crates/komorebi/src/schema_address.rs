//! The address in `$schema`, from which text editors get their hints.

use document::ValuePath;
use schema::Problem;
use serde_json::Value;

/// The name of the setting. It is for text editors, and komorebi doesn't use it.
pub const NAME: &str = "$schema";

/// Notes that the address belongs to another version than the installed one. Nothing is loaded from it.
pub fn find_other_version(settings: &Value, installed: &str) -> Option<Problem> {
    let address = settings.get(NAME)?.as_str()?;
    let version = address.split('/').find_map(version_of)?;
    (version != installed).then(|| Problem {
        path: ValuePath::new(vec![NAME.into()]),
        message: format!(
            "This is the address for komorebi {version}, but {installed} is installed. \
             Text editors can show wrong hints. Dapple asks the installed one."
        ),
    })
}

/// The version in a part of an address, such as `v0.1.41`.
fn version_of(part: &str) -> Option<&str> {
    let version = part.strip_prefix('v')?;
    let is_version = version.contains('.')
        && version
            .split('.')
            .all(|number| !number.is_empty() && number.bytes().all(|one| one.is_ascii_digit()));
    is_version.then_some(version)
}
