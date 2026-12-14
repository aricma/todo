//! The terminal's clipboard, which is the one action the screen hands back.
//!
//! A terminal has no clipboard API of its own, so the text goes out as OSC 52 — the sequence a
//! terminal emulator reads and puts on the system clipboard — and, on a Mac with no ssh in the
//! way, to `pbcopy` as well. Which of those a machine has is a fact about the machine, so the
//! screen does not know it exists (RFC-075 rule 6).

use std::io::Write;

use crate::helpers::base64;

pub fn copy(text: &str) {
    let sequence = format!("\u{1b}]52;c;{}\u{1b}\\", base64(text.as_bytes()));
    let mut out = std::io::stdout();
    let _ = out.write_all(sequence.as_bytes());
    let _ = out.flush();
    #[cfg(target_os = "macos")]
    if local(
        std::env::var_os("SSH_CONNECTION").is_some(),
        std::env::var_os("SSH_TTY").is_some(),
    ) {
        let _ = pbcopy(text);
    }
}

#[cfg(target_os = "macos")]
fn local(ssh: bool, ssh_tty: bool) -> bool {
    !ssh && !ssh_tty
}

#[cfg(target_os = "macos")]
fn pbcopy(text: &str) -> std::io::Result<()> {
    use std::process::{Command, Stdio};
    let mut child = Command::new("pbcopy").stdin(Stdio::piped()).spawn()?;
    if let Some(mut stdin) = child.stdin.take() {
        stdin.write_all(text.as_bytes())?;
    }
    child.wait()?;
    Ok(())
}
