//! Finds commands after which a shell waits for more.
//!
//! `whkd` hands every command to one shell that runs all the time. If a quote or a bracket stays open, `PowerShell`
//! waits for the rest and runs nothing any more.

/// Whether `PowerShell` would wait for more after this command.
pub fn is_open(command: &str) -> bool {
    let mut quote = None;
    let mut depth = 0_i32;
    let mut characters = command.trim_end().chars();
    while let Some(character) = characters.next() {
        match (quote, character) {
            // The next character means only itself. At the end of the line, the next line belongs to this one
            (None | Some('"'), '`') => {
                if characters.next().is_none() {
                    return true;
                }
            }
            (Some(open), _) if open == character => quote = None,
            (Some(_), _) => {}
            (None, '"' | '\'') => quote = Some(character),
            (None, '(' | '{' | '[') => depth += 1,
            (None, ')' | '}' | ']') => depth -= 1,
            (None, _) => {}
        }
    }
    quote.is_some() || depth > 0 || command.trim_end().ends_with('|')
}
