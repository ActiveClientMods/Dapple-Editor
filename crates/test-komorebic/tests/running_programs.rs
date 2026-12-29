//! Tests that real programs are run and ended, with the stand-in for `komorebic`.

// Clippy allows this only in the tests themselves and not in their helpers
#![allow(clippy::unwrap_used)]

use std::ffi::OsStr;
use std::fs;
use std::process::Command;
use std::time::{Duration, Instant};

use komorebi::{CommandRunner, RunError, SystemCommands};
use tempfile::tempdir;

/// The stand-in.
const PROGRAM: &str = env!("CARGO_BIN_EXE_komorebic");
/// More than any of these programs needs.
const PLENTY: Duration = Duration::from_secs(30);

/// A program that ends by itself.
mod given_a_program {
    use super::*;

    #[test]
    fn when_it_prints_more_than_windows_holds_back_then_all_of_it_arrives() {
        let folder = tempdir().unwrap();
        let file = folder.path().join("long.txt");
        let content = "0123456789\r\n".repeat(50_000);
        fs::write(&file, &content).unwrap();

        let finished = SystemCommands
            .run(
                OsStr::new("cmd"),
                &[
                    "/d".as_ref(),
                    "/c".as_ref(),
                    "type".as_ref(),
                    file.as_os_str(),
                ],
                PLENTY,
            )
            .unwrap();

        assert!(finished.is_success);
        assert_eq!(finished.output.len(), content.len());
    }

    #[test]
    fn when_it_ends_with_a_failure_then_that_is_told() {
        let finished = SystemCommands
            .run(OsStr::new(PROGRAM), &["unknown-command".as_ref()], PLENTY)
            .unwrap();
        assert!(!finished.is_success);
    }
}

/// A program that isn't there.
mod given_no_program {
    use super::*;

    #[test]
    fn when_it_is_run_then_the_error_says_that_it_is_missing() {
        let result = SystemCommands.run(OsStr::new("no-such-komorebic"), &[], PLENTY);
        assert!(matches!(result, Err(RunError::NotFound)));
    }
}

/// A program that never answers.
mod given_a_program_that_hangs {
    use super::*;

    #[test]
    fn when_the_time_is_over_then_it_is_ended() {
        let start = Instant::now();
        let result = SystemCommands.run(
            OsStr::new("ping"),
            &["-n".as_ref(), "30".as_ref(), "127.0.0.1".as_ref()],
            Duration::from_millis(200),
        );
        assert!(matches!(result, Err(RunError::TooSlow)));
        assert!(start.elapsed() < Duration::from_secs(10));
    }
}

/// The stand-in has to answer as the real program does.
mod given_the_stand_in {
    use super::*;

    /// Runs `komorebic configuration` with this folder.
    fn configuration(folder: Option<&OsStr>) -> (bool, String) {
        let mut command = Command::new(PROGRAM);
        command
            .arg("configuration")
            .env_remove("KOMOREBI_CONFIG_HOME");
        if let Some(folder) = folder {
            command.env("KOMOREBI_CONFIG_HOME", folder);
        }
        let output = command.output().unwrap();
        (
            output.status.success(),
            String::from_utf8(output.stdout).unwrap(),
        )
    }

    #[test]
    fn when_there_is_a_file_then_it_prints_the_path() {
        let folder = tempdir().unwrap();
        let file = folder.path().join("komorebi.json");
        fs::write(&file, "{}").unwrap();
        assert_eq!(
            configuration(Some(folder.path().as_os_str())),
            (true, format!("{}\n", file.display()))
        );
    }

    #[test]
    fn when_there_is_no_file_then_it_prints_nothing() {
        let folder = tempdir().unwrap();
        assert_eq!(
            configuration(Some(folder.path().as_os_str())),
            (true, String::new())
        );
    }

    #[test]
    fn when_the_folder_is_wrong_then_it_fails() {
        assert!(!configuration(Some(OsStr::new("C:\\no\\such\\folder"))).0);
    }

    #[test]
    fn when_it_checks_a_file_then_a_refusal_comes_with_a_reason() {
        let folder = tempdir().unwrap();
        let file = folder.path().join("komorebi.json");
        let check = || {
            let arguments = [
                "check".as_ref(),
                "--komorebi-config".as_ref(),
                file.as_os_str(),
            ];
            let finished = SystemCommands.run(OsStr::new(PROGRAM), &arguments, PLENTY);
            let finished = finished.unwrap();
            (
                finished.is_success,
                String::from_utf8(finished.errors).unwrap(),
            )
        };
        fs::write(&file, "{}").unwrap();
        assert_eq!(check(), (true, String::new()));
        fs::write(&file, "{ \"a\": \"komorebi refuses this\" }").unwrap();
        let (is_success, errors) = check();
        assert!(!is_success);
        assert!(errors.starts_with("Error: an invented reason"), "{errors}");
    }

    #[test]
    fn when_no_folder_is_set_then_it_never_looks_for_a_real_file() {
        assert!(!configuration(None).0);
    }
}
