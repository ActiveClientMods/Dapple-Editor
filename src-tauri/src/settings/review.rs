//! What the user looks at before saving.

use document::ValuePath;
use schema::Problem;
use serde::Serialize;
use ts_rs::TS;

use super::settings_edit::{PathStep, to_steps};
use crate::files::comparison::ComparedLine;

/// Everything that saving would do, besides the changes themselves.
#[derive(Clone, Debug, PartialEq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct Review {
    /// What is wrong with the settings.
    pub problems: Vec<FoundProblem>,
    /// Settings that komorebi goes on using with their old value until it is restarted.
    pub kept_until_restart: Vec<Vec<PathStep>>,
    /// The lines that change, in parts that belong together.
    pub lines: Vec<Vec<ComparedLine>>,
}

/// A value that komorebi would refuse.
#[derive(Clone, Debug, PartialEq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct FoundProblem {
    /// The way to the value.
    pub path: Vec<PathStep>,
    /// The same as text, such as `monitors[0].workspaces[1].name`.
    pub place: String,
    /// What is wrong, as a sentence without the place.
    pub message: String,
    /// Whether it came with one of the changes. Only then it stops saving.
    pub is_new: bool,
}

/// Tells new problems apart from those that the file already had.
///
/// Positions in lists don't count for this. They move when something else in the list is removed.
pub fn mark_new(now: Vec<Problem>, before: &[Problem]) -> Vec<FoundProblem> {
    let mut old: Vec<_> = before.iter().map(without_positions).collect();
    now.into_iter()
        .map(|problem| {
            let known = without_positions(&problem);
            let position = old.iter().position(|other| *other == known);
            if let Some(position) = position {
                old.swap_remove(position);
            }
            FoundProblem {
                place: problem.path.to_string(),
                path: to_steps(&problem.path),
                message: problem.message,
                is_new: position.is_none(),
            }
        })
        .collect()
}

/// The names on the way to a problem, and its message.
fn without_positions(problem: &Problem) -> (Vec<String>, String) {
    (names(&problem.path), problem.message.clone())
}

/// The names on a way, without the positions in lists.
fn names(path: &ValuePath) -> Vec<String> {
    let name = |step| match step {
        PathStep::Name(name) => Some(name),
        PathStep::Index(_) => None,
    };
    to_steps(path).into_iter().filter_map(name).collect()
}

#[cfg(test)]
mod tests {
    //! Tests which problems stop saving.

    use document::Step;

    use super::*;

    /// A problem with an element of a list.
    fn problem(index: usize, message: &str) -> Problem {
        Problem {
            path: ValuePath::new(vec!["rules".into(), Step::Index(index), "id".into()]),
            message: message.to_owned(),
        }
    }

    /// Which of the problems are new.
    fn new(now: Vec<Problem>, before: &[Problem]) -> Vec<bool> {
        mark_new(now, before).iter().map(|one| one.is_new).collect()
    }

    /// A file that already had a problem.
    mod given_an_old_problem {
        use super::*;

        #[test]
        fn when_an_element_before_it_is_removed_then_it_is_still_old() {
            assert_eq!(new(vec![problem(1, "a")], &[problem(2, "a")]), [false]);
        }

        #[test]
        fn when_there_is_a_second_one_like_it_then_one_is_new() {
            let now = vec![problem(0, "a"), problem(1, "a")];
            assert_eq!(new(now, &[problem(0, "a")]), [false, true]);
        }

        #[test]
        fn when_something_else_is_wrong_in_the_same_place_then_that_is_new() {
            assert_eq!(new(vec![problem(0, "b")], &[problem(0, "a")]), [true]);
        }
    }
}
