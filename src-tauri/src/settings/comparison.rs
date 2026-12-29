//! Compares the text of the settings file before and after saving.

use serde::Serialize;
use similar::{ChangeTag, TextDiff};
use ts_rs::TS;

/// How many lines without a change are shown around each one with a change.
const AROUND: usize = 2;

/// How a line differs.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum LineKind {
    /// It stays.
    Same,
    /// It goes.
    Removed,
    /// It is new.
    Added,
}

/// One line of the comparison.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct ComparedLine {
    /// How it differs.
    pub kind: LineKind,
    /// Its number in the new text, or in the old one if it goes. Counted from 1.
    pub number: usize,
    /// Its text, without the line ending.
    pub text: String,
}

/// Finds the lines that change. Each part of the answer holds lines that follow each other.
pub fn compare(before: &str, after: &str) -> Vec<Vec<ComparedLine>> {
    let comparison = TextDiff::from_lines(before, after);
    comparison
        .grouped_ops(AROUND)
        .iter()
        .map(|part| {
            part.iter()
                .flat_map(|step| comparison.iter_changes(step))
                .map(|line| ComparedLine {
                    kind: match line.tag() {
                        ChangeTag::Equal => LineKind::Same,
                        ChangeTag::Delete => LineKind::Removed,
                        ChangeTag::Insert => LineKind::Added,
                    },
                    number: line.new_index().or(line.old_index()).unwrap_or(0) + 1,
                    text: line.value().trim_end_matches(['\r', '\n']).to_owned(),
                })
                .collect()
        })
        .collect()
}

#[cfg(test)]
mod tests {
    //! Tests which lines are shown.

    use super::*;

    /// The parts as text, with a sign and the number in front of each line.
    fn shown(before: &str, after: &str) -> Vec<Vec<String>> {
        let line = |line: ComparedLine| {
            let sign = match line.kind {
                LineKind::Same => ' ',
                LineKind::Removed => '-',
                LineKind::Added => '+',
            };
            format!("{sign}{} {}", line.number, line.text)
        };
        compare(before, after)
            .into_iter()
            .map(|part| part.into_iter().map(line).collect())
            .collect()
    }

    /// Two versions of a text.
    mod given_two_texts {
        use super::*;

        #[test]
        fn when_they_are_the_same_then_no_line_is_shown() {
            assert!(shown("a\r\nb", "a\r\nb").is_empty());
        }

        #[test]
        fn when_a_line_changes_then_it_is_shown_with_two_lines_around_it() {
            assert_eq!(
                shown(
                    "1\r\n2\r\n3\r\n4\r\n5\r\n6\r\n",
                    "1\r\n2\r\n3\r\nX\r\n5\r\n6\r\n"
                ),
                [[" 2 2", " 3 3", "-4 4", "+4 X", " 5 5", " 6 6"]]
            );
        }

        #[test]
        fn when_changes_are_far_apart_then_each_is_a_part_of_its_own() {
            let before = "a\n1\n2\n3\n4\n5\n6\nb\n";
            let parts = shown(before, "1\n2\n3\n4\n5\n6\nc\n");
            assert_eq!(
                parts,
                [
                    vec!["-1 a", " 1 1", " 2 2"],
                    vec![" 5 5", " 6 6", "-8 b", "+7 c"]
                ]
            );
        }
    }
}
