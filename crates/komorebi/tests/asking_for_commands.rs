//! Tests what Dapple knows about the commands of `komorebic`. All answers are invented.

use std::ffi::OsStr;
use std::sync::Arc;
use std::time::Duration;

use komorebi::{ArgumentInfo, CommandInfo, Komorebic};
use programs::{CommandRunner, Finished, RunError};

/// The answer to `--help`, in the form of the real one.
const COMMANDS: &str = "An invented program

Usage: komorebic.exe <COMMAND>

Commands:
  jump
          Jump to a place
          and stay there
  sing-song  Sing at once

Options:
  -h, --help
          Print help
";

/// An invented `komorebic` that only knows the command `jump`.
struct Fake;

impl CommandRunner for Fake {
    fn run(&self, _: &OsStr, arguments: &[&OsStr], _: Duration) -> Result<Finished, RunError> {
        let line: Vec<_> = arguments.iter().map(|one| one.to_string_lossy()).collect();
        let answer = match line.join(" ").as_str() {
            "--help" => COMMANDS,
            "help jump" => {
                "Jump\n\nUsage: komorebic.exe jump <WAY> <PLACE>\n\nArguments:\n  <WAY>      How to jump [possible values: high, far]\n  <PLACE>\n          Possible values:\n          - here:     Near\n          - over-there: Not near\n\n  [COUNT]    How often\n\nOptions:\n  -h, --help  Print help\n"
            }
            _ => "",
        };
        Ok(Finished {
            is_success: !answer.is_empty(),
            output: answer.into(),
            errors: Vec::new(),
        })
    }
}

/// The command line that knows the commands.
fn komorebic() -> Komorebic {
    Komorebic::new("komorebic", Arc::new(Fake))
}

/// An installed komorebi.
mod given_a_program_that_describes_its_commands {
    use super::*;

    #[test]
    fn when_all_are_asked_for_then_each_has_one_line_about_it() {
        let command = |name: &str, description: &str| CommandInfo {
            name: name.to_owned(),
            description: description.to_owned(),
        };
        let expected = [
            command("jump", "Jump to a place"),
            command("sing-song", "Sing at once"),
        ];
        assert_eq!(komorebic().commands().unwrap(), expected);
    }

    #[test]
    fn when_one_is_asked_for_then_its_arguments_have_their_values() {
        let argument = |name: &str, description: &str, values: &[&str], is_optional| ArgumentInfo {
            name: name.to_owned(),
            description: description.to_owned(),
            values: values.iter().map(|&one| one.to_owned()).collect(),
            is_optional,
        };
        let expected = [
            argument("WAY", "How to jump", &["high", "far"], false),
            argument("PLACE", "", &["here", "over-there"], false),
            argument("COUNT", "How often", &[], true),
        ];
        assert_eq!(komorebic().arguments("jump").unwrap(), expected);
    }

    #[test]
    fn when_one_does_not_exist_or_is_no_name_then_it_has_no_arguments() {
        for name in ["fly", "--version", "", "jump high"] {
            assert_eq!(komorebic().arguments(name).unwrap(), []);
        }
    }
}
