//! Hotkeys that belong together, as the comments of a script say it.

use std::ops::Range;

/// Characters that people draw lines with.
const DRAWN: [char; 7] = ['-', '=', '*', '#', '~', '_', ' '];

/// Hotkeys that follow each other and belong together.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Group {
    /// What the comment above them says.
    pub title: Option<String>,
    /// When they work, as code. Without a condition, they always do.
    pub condition: Option<String>,
    /// The positions of the hotkeys in the script.
    pub hotkeys: Range<usize>,
}

/// What a comment is for.
#[derive(Debug, PartialEq, Eq)]
enum Comment {
    /// Only a drawn line.
    Line,
    /// The title of a part of the script, as it stands in a drawn line.
    Heading(String),
    /// Anything else.
    Plain(String),
}

/// Reads a comment.
fn read(text: &str) -> Comment {
    let text = text.trim().trim_start_matches(';').trim();
    let inner = text.trim_matches(DRAWN);
    let drawn = text
        .chars()
        .take_while(|one| DRAWN.contains(one) && *one != ' ')
        .count();
    if inner.is_empty() {
        Comment::Line
    } else if drawn >= 2 {
        Comment::Heading(inner.to_owned())
    } else {
        Comment::Plain(text.to_owned())
    }
}

/// Collects the hotkeys of a script in groups while it is read from its start to its end.
pub struct Grouping {
    /// The groups so far.
    pub groups: Vec<Group>,
    /// Whether the script draws lines around its titles. Other comments are no titles then.
    has_headings: bool,
    /// The title that counts at the moment.
    title: Option<String>,
    /// Whether a hotkey already has this title.
    is_used: bool,
    /// The plain comment in the line before.
    above: Option<String>,
    /// Whether the line before was a drawn line.
    is_below_line: bool,
    /// Whether the line before was a title that a drawn line below it can close.
    is_title: bool,
}

impl Grouping {
    /// Starts at the first line. `comments` are all comments of the script outside of its functions.
    pub fn new<'text>(comments: impl Iterator<Item = &'text str>) -> Self {
        let mut has_headings = false;
        let mut is_below_line = false;
        for comment in comments {
            let comment = read(comment);
            has_headings |= matches!(comment, Comment::Heading(_))
                || is_below_line && matches!(comment, Comment::Plain(_));
            is_below_line = comment == Comment::Line;
        }
        Self {
            groups: Vec::new(),
            has_headings,
            title: None,
            is_used: false,
            above: None,
            is_below_line: false,
            is_title: false,
        }
    }

    /// Goes on with a comment that has its own line.
    pub fn comment(&mut self, text: &str) {
        let is_below_line = std::mem::take(&mut self.is_below_line);
        let is_below_title = std::mem::take(&mut self.is_title);
        match read(text) {
            Comment::Line => self.is_below_line = !is_below_title,
            Comment::Heading(title) => self.start(title),
            // Code that is switched off says nothing about the hotkeys below it
            Comment::Plain(text) if text.contains("::") => {}
            Comment::Plain(text) if is_below_line => {
                self.start(text);
                self.is_title = true;
            }
            Comment::Plain(text) if self.has_headings => self.above = Some(text),
            Comment::Plain(text) => {
                // Only the first line of a longer comment is a title
                if self.above.is_none() {
                    self.start(text.clone());
                }
                self.above = Some(text);
            }
        }
    }

    /// Goes on with an empty line.
    pub fn blank(&mut self) {
        self.above = None;
        self.is_below_line = false;
        self.is_title = false;
        if !self.has_headings && self.is_used {
            self.title = None;
        }
    }

    /// Goes on with code that is no hotkey.
    pub fn other_code(&mut self) {
        self.above = None;
        if !self.has_headings {
            self.title = None;
        }
    }

    /// Goes on with a hotkey that can't be read. It keeps its title for the others.
    pub fn unreadable(&mut self) {
        self.above = None;
        self.is_used = true;
    }

    /// Goes on with another condition.
    pub fn condition(&mut self) {
        self.above = None;
        if self.is_used {
            self.title = None;
        }
    }

    /// Goes on with the hotkey at `position`. Returns the comment above it, if it is only about this one.
    pub fn hotkey(&mut self, position: usize, condition: Option<&String>) -> Option<String> {
        self.is_used = true;
        let is_same =
            |group: &&mut Group| group.title == self.title && group.condition.as_ref() == condition;
        match self.groups.last_mut().filter(is_same) {
            Some(group) => group.hotkeys.end = position + 1,
            None => self.groups.push(Group {
                title: self.title.clone(),
                condition: condition.cloned(),
                hotkeys: position..position + 1,
            }),
        }
        self.above.take().filter(|_| self.has_headings)
    }

    /// Starts a part of the script with this title.
    fn start(&mut self, title: String) {
        self.title = Some(title);
        self.is_used = false;
        self.above = None;
    }
}
