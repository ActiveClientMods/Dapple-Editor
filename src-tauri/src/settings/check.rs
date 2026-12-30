//! What is wrong or doubtful in the whole file, with the lines.

use document::Document;
use schema::Problem;
use serde::Serialize;
use tracing::warn;
use ts_rs::TS;

use super::settings_edit::{PathStep, to_steps};
use super::{HAS_MISTAKE, NOTHING_OPEN, Settings};

/// The result of checking the whole file.
#[derive(Clone, Debug, PartialEq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct FileCheck {
    /// The version of the program that says what is allowed.
    pub version: String,
    /// What was found, from top to bottom.
    pub findings: Vec<Finding>,
}

/// Something about one place in the file.
#[derive(Clone, Debug, PartialEq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct Finding {
    /// The line, counted from 1.
    pub line: usize,
    /// The way to the value.
    pub path: Vec<PathStep>,
    /// The same as text, such as `monitors[0].workspaces[1].name`.
    pub place: String,
    /// What there is to know, as a sentence without the place.
    pub message: String,
    /// Whether the program would refuse it. Otherwise it is only a hint.
    pub is_problem: bool,
}

impl Settings {
    /// Checks the open file with all changes.
    ///
    /// # Errors
    ///
    /// Fails with a sentence for the user when the file has to be corrected first, or when the program
    /// can't tell what it allows.
    pub(super) fn check_whole(&self) -> Result<FileCheck, String> {
        // The program takes a moment to answer. Nobody has to wait for the file until then
        let document = {
            let mut opened = self.lock();
            let draft = opened.as_mut().ok_or(NOTHING_OPEN)?.draft();
            draft.ok_or(HAS_MISTAKE)?.document().clone()
        };
        self.check_document(&document)
            .inspect_err(|_| warn!("The settings can't be checked"))
    }

    /// Checks a text.
    fn check_document(&self, document: &Document) -> Result<FileCheck, String> {
        let value = document.value();
        let problems = self.program.find_problems(&value);
        let hints = self.program.find_hints(&value);
        let version = self.program.version().map_err(|error| error.to_string())?;
        let problems = problems.map_err(|error| error.to_string())?;
        let hints = hints.map_err(|error| error.to_string())?;

        let problems = problems.into_iter().map(|one| (one, true));
        let hints = hints.into_iter().map(|one| (one, false));
        let mut findings: Vec<_> = problems
            .chain(hints)
            .map(|(found, is_problem)| locate(document, found, is_problem))
            .collect();
        findings.sort_by_key(|finding| finding.line);
        Ok(FileCheck { version, findings })
    }
}

/// Finds the line of something that was found.
fn locate(document: &Document, found: Problem, is_problem: bool) -> Finding {
    Finding {
        line: document.line_of(&found.path),
        path: to_steps(&found.path),
        place: found.path.to_string(),
        message: found.message,
        is_problem,
    }
}
