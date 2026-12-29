//! Runs real programs.

use std::ffi::OsStr;
use std::io::{self, Read};
use std::os::windows::process::CommandExt;
use std::process::{Child, Command, ExitStatus, Stdio};
use std::thread;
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
        arguments: &[&str],
        limit: Duration,
    ) -> Result<Finished, RunError> {
        let mut child = Command::new(program)
            .args(arguments)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .creation_flags(CREATE_NO_WINDOW)
            .spawn()
            .map_err(|error| match error.kind() {
                io::ErrorKind::NotFound => RunError::NotFound,
                _ => RunError::Failed(error),
            })?;

        // Read while it runs. A program waits when nobody takes what it prints.
        let mut stdout = child.stdout.take();
        let reader = thread::spawn(move || {
            let mut output = Vec::new();
            if let Some(stdout) = &mut stdout {
                stdout.read_to_end(&mut output)?;
            }
            io::Result::Ok(output)
        });

        let status = wait(&mut child, limit)?;
        let output = reader
            .join()
            .map_err(|_| io::Error::other("the output could not be read"))??;
        Ok(Finished {
            is_success: status.success(),
            output,
        })
    }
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
