//! Runs real programs.

use std::ffi::OsStr;
use std::io::{self, Read};
use std::os::windows::process::CommandExt;
use std::process::{Child, Command, ExitStatus, Stdio};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use crate::command_runner::{CommandRunner, Finished, RunError};

/// Tells Windows to open no console window for the program.
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// How long to wait before looking again whether the program ended.
const PAUSE: Duration = Duration::from_millis(5);

/// Runs programs without a shell and without a window.
#[derive(Debug, Clone, Copy, Default)]
pub struct SystemCommands;

impl CommandRunner for SystemCommands {
    fn run(
        &self,
        program: &OsStr,
        arguments: &[&OsStr],
        limit: Duration,
    ) -> Result<Finished, RunError> {
        let mut child = Command::new(program)
            .args(arguments)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .creation_flags(CREATE_NO_WINDOW)
            .spawn()
            .map_err(|error| match error.kind() {
                io::ErrorKind::NotFound => RunError::NotFound,
                _ => RunError::Failed(error),
            })?;

        // Read while it runs. A program waits when nobody takes what it prints.
        let output = read_all(child.stdout.take());
        let errors = read_all(child.stderr.take());

        let status = wait(&mut child, limit)?;
        Ok(Finished {
            is_success: status.success(),
            output: result_of(output)?,
            errors: result_of(errors)?,
        })
    }
}

/// Starts to read everything that a program prints to one place.
fn read_all(source: Option<impl Read + Send + 'static>) -> JoinHandle<io::Result<Vec<u8>>> {
    thread::spawn(move || {
        let mut content = Vec::new();
        if let Some(mut source) = source {
            source.read_to_end(&mut content)?;
        }
        Ok(content)
    })
}

/// Waits until everything is read.
fn result_of(reader: JoinHandle<io::Result<Vec<u8>>>) -> io::Result<Vec<u8>> {
    reader
        .join()
        .map_err(|_| io::Error::other("the output could not be read"))?
}

/// Waits until a program ends, and ends it itself after `limit`.
fn wait(child: &mut Child, limit: Duration) -> Result<ExitStatus, RunError> {
    let start = Instant::now();
    loop {
        if let Some(status) = child.try_wait()? {
            return Ok(status);
        }
        if start.elapsed() >= limit {
            child.kill()?;
            child.wait()?;
            return Err(RunError::TooSlow);
        }
        thread::sleep(PAUSE);
    }
}
