//! Finds texts with so many values inside of each other that reading them could break the app.

/// How many lists and groups can be inside of each other. Settings have less than ten. Everything that reads the
/// values calls itself for each level, and Windows ends a program that does this too often.
const DEEPEST: usize = 100;

/// Finds the first bracket that is too deep. Brackets in texts and comments don't count.
///
/// The text doesn't have to be valid JSON. This only has to notice every text that is too deep.
pub fn find_too_deep(text: &str) -> Option<usize> {
    let bytes = text.as_bytes();
    let mut depth = 0_usize;
    let mut position = 0;
    while let Some(byte) = bytes.get(position) {
        let rest = bytes.get(position..).unwrap_or_default();
        position += match byte {
            b'"' => length_of_text(rest),
            b'/' if rest.starts_with(b"//") => length_until(rest, b"\n"),
            b'/' if rest.starts_with(b"/*") => {
                2 + length_until(rest.get(2..).unwrap_or_default(), b"*/")
            }
            b'[' | b'{' => {
                depth += 1;
                if depth > DEEPEST {
                    return Some(position);
                }
                1
            }
            b']' | b'}' => {
                depth = depth.saturating_sub(1);
                1
            }
            _ => 1,
        };
    }
    None
}

/// The length of a text with both quotation marks. Without the second one, it goes to the end.
fn length_of_text(rest: &[u8]) -> usize {
    let mut is_escaped = false;
    let end = rest.iter().skip(1).position(|byte| {
        let is_end = *byte == b'"' && !is_escaped;
        is_escaped = *byte == b'\\' && !is_escaped;
        is_end
    });
    end.map_or(rest.len(), |end| end + 2)
}

/// The length of everything until `end`, together with it. Without it, it goes to the end of the text.
fn length_until(rest: &[u8], end: &[u8]) -> usize {
    rest.windows(end.len())
        .position(|part| part == end)
        .map_or(rest.len(), |start| start + end.len())
}

#[cfg(test)]
mod tests {
    //! Tests which brackets count.

    use super::*;

    /// Many brackets.
    mod given_a_text_with_many_brackets {
        use super::*;

        #[test]
        fn when_they_are_next_to_each_other_then_it_is_fine() {
            assert_eq!(find_too_deep(&"[{}],".repeat(1000)), None);
        }

        #[test]
        fn when_they_are_in_texts_or_comments_then_it_is_fine() {
            let many = "[".repeat(1000);
            for text in [
                format!("\"{many}\\\"{many}\""),
                format!("// {many}\n[]"),
                format!("/* {many} */ []"),
            ] {
                assert_eq!(find_too_deep(&text), None);
            }
        }

        #[test]
        fn when_there_is_one_level_too_many_then_its_place_is_found() {
            let before = "/* [ */ \"\\\\\" // [\n";
            assert_eq!(find_too_deep(&format!("{before}{}", "[".repeat(100))), None);
            let text = format!("{before}{}", "{".repeat(101));
            assert_eq!(find_too_deep(&text), Some(before.len() + 100));
        }
    }
}
