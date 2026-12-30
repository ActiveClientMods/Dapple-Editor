//! What can be wrong in a file for `whkd`.

/// Something that `whkd` doesn't accept or that nobody could have meant. Each is a sentence for the user.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum WhkdMistake {
    /// An invisible mark is at the start of the file.
    #[error("whkd refuses a file with a BOM. Save it as UTF-8 without a BOM in a text editor.")]
    Bom,
    /// Something stands before the shell, or there is none.
    #[error("The first line has to say what runs the commands, for example \".shell powershell\".")]
    NoShell,
    /// There is no such shell.
    #[error("whkd doesn't know the shell \"{0}\". Write cmd, powershell or pwsh.")]
    Shell(String),
    /// There is no such setting, or not in this place.
    #[error(
        "whkd doesn't know \"{0}\" here. It has \".shell\", then \".pause\" with keys, and then \".pause_hook\" with a command."
    )]
    Setting(String),
    /// A line has no sign between its keys and its command.
    #[error(
        "Write the keys, \":\" and a command, for example \"alt + h : komorebic focus left\". A line that is only a note starts with \"#\"."
    )]
    NoSign,
    /// Nothing follows the keys.
    #[error("There is no command after the \":\".")]
    NoCommand,
    /// There is no key with this name.
    #[error("whkd has no key \"{0}\". Write \"+\" between the keys, as in \"alt + shift + h\".")]
    Key(String),
    /// The key has another name.
    #[error("whkd has no key \"{written}\". It calls it \"{right}\".")]
    Called {
        /// The name in the file.
        written: String,
        /// The one that `whkd` knows.
        right: String,
    },
    /// Several keys are in one line.
    #[error("whkd knows no \"/\" between keys. Write a line for each of them.")]
    Either,
    /// The keys are held or pressed in an order that means nothing.
    #[error(
        "Write Ctrl, Alt, Shift or Win first and one other key last, as in \"alt + shift + h\"."
    )]
    Order,
    /// It is different in each program, but not above all other hotkeys.
    #[error(
        "whkd only reads hotkeys with \"[\" when they are above all others, directly below its settings."
    )]
    TooLate,
    /// Text follows a bracket in the same line.
    #[error("Nothing can follow a \"[\" or \"]\" in the same line. Start a new one.")]
    BesideBracket,
    /// The brackets are never closed.
    #[error("The \"]\" for this \"[\" is missing.")]
    NotClosed,
    /// Nothing is between the brackets.
    #[error(
        "There has to be a line for at least one program, such as \"Default : komorebic close\"."
    )]
    NoProgram,
    /// A line between the brackets can't be understood.
    #[error(
        "\"{0}\" isn't right. Write the name of a program, \":\" and a command, such as \"notepad : komorebic close\"."
    )]
    ProgramLine(String),
    /// The name of a program has a sign that `whkd` doesn't accept there.
    #[error(
        "whkd doesn't accept \"{0}\" as the name of a program. It only knows words of the letters a to z and digits, and each has to start with a letter."
    )]
    ProgramName(String),
}
