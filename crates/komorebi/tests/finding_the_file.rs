//! Tests how the settings file of komorebi is found, with invented answers of `komorebic`.

use std::ffi::OsStr;
use std::io;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use komorebi::{Komorebi, Komorebic, SettingsProgram};
use programs::{CommandRunner, Finished, RunError};

/// Gives the same answer to every command, and fails the test when another one is asked.
struct Answer(fn() -> Result<Finished, RunError>);

impl CommandRunner for Answer {
    fn run(
        &self,
        program: &OsStr,
        arguments: &[&OsStr],
        _: Duration,
    ) -> Result<Finished, RunError> {
        assert_eq!(program, "komorebic");
        assert_eq!(arguments, ["configuration"]);
        (self.0)()
    }
}

/// Looks for the file, with this answer and this value of `KOMOREBI_CONFIG_HOME`.
///
/// A failure is returned as its sentence.
fn find(
    answer: fn() -> Result<Finished, RunError>,
    config_home: Option<&str>,
) -> Result<Option<PathBuf>, String> {
    let komorebic = Komorebic::new("komorebic", Arc::new(Answer(answer)));
    Komorebi::new(komorebic, config_home.map(Into::into))
        .find()
        .map_err(|error| error.to_string())
}

/// A program that ended well after printing this.
fn printed(output: &[u8]) -> Result<Finished, RunError> {
    Ok(Finished {
        is_success: true,
        output: output.to_vec(),
        errors: Vec::new(),
    })
}

/// A program that ended with a failure.
fn failed() -> Result<Finished, RunError> {
    Ok(Finished {
        is_success: false,
        output: Vec::new(),
        errors: b"KOMOREBI_CONFIG_HOME is wrong".to_vec(),
    })
}

/// `komorebic` works.
mod given_komorebic_answers {
    use super::*;

    #[test]
    fn when_there_is_a_file_then_its_path_is_found() {
        let found = find(
            || printed("C:\\Users\\Zoë\\.config\\komorebi.json\r\n".as_bytes()),
            None,
        );
        assert_eq!(
            found,
            Ok(Some("C:\\Users\\Zoë\\.config\\komorebi.json".into()))
        );
    }

    #[test]
    fn when_there_is_no_file_then_nothing_is_found() {
        assert_eq!(find(|| printed(b"\n"), None), Ok(None));
    }

    #[test]
    fn when_the_answer_is_no_text_then_the_user_hears_about_the_version() {
        let sentence = find(|| printed(&[0xff]), None).unwrap_err();
        assert!(sentence.contains("too new"), "{sentence}");
    }
}

/// `komorebic` doesn't work.
mod given_komorebic_gives_no_answer {
    use super::*;

    #[test]
    fn when_it_is_missing_then_the_user_hears_how_to_get_it() {
        let sentence = find(|| Err(RunError::NotFound), Some("C:\\folder")).unwrap_err();
        assert!(sentence.contains("Install komorebi"), "{sentence}");
        assert!(sentence.contains("choose the settings file yourself"));
    }

    #[test]
    fn when_it_is_too_slow_then_the_user_hears_what_to_try() {
        let sentence = find(|| Err(RunError::TooSlow), None).unwrap_err();
        assert!(sentence.contains("Try again"), "{sentence}");
    }

    #[test]
    fn when_windows_cannot_run_it_then_the_user_hears_what_windows_said() {
        let sentence =
            find(|| Err(io::Error::other("Access is denied.").into()), None).unwrap_err();
        assert!(sentence.contains("Access is denied."), "{sentence}");
    }

    #[test]
    fn when_it_fails_with_a_folder_set_then_the_user_hears_which_one() {
        let sentence = find(failed, Some("C:\\gone")).unwrap_err();
        assert!(
            sentence.contains("KOMOREBI_CONFIG_HOME is set to \"C:\\gone\""),
            "{sentence}"
        );
    }

    #[test]
    fn when_it_fails_without_a_folder_set_then_the_user_hears_which_command_it_was() {
        let sentence = find(failed, None).unwrap_err();
        assert!(sentence.contains("komorebic configuration"), "{sentence}");
    }
}
