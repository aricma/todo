use crate::state::catalogue::Event;
use crate::state::{Action, App};
use std::io::Write;

use aricma_todo_lib::error::Error;
use aricma_todo_lib::store;

use crate::helpers::base64;

pub fn perform(app: &mut App, action: Action) {
    match action {
        Action::Save { text } => match store::save(&app.baseline, &text) {
            Ok(saved) => app.saved(saved),
            Err(Error::StaleFile { theirs, .. }) => app.conflict(&theirs),
            Err(Error::Io(error)) if error.kind() == std::io::ErrorKind::NotFound => {
                app.file_is_gone(&app.baseline.path.clone());
            }
            Err(error) => {
                app.forget_cut();
                app.notify(&Event::WriteFailed(error.to_string()));
            }
        },
        Action::Patch(patch) => match store::write(&app.baseline, &patch) {
            Ok(store::Written::Saved(saved)) => app.saved(saved),
            // nothing was written: we cannot tell which line it is, so the screen asks
            Ok(store::Written::Ask { theirs }) => app.conflict(&theirs),
            // a cut whose todo can no longer be found: nothing was removed, the file is shown as
            // it is, and the copy that was taken is still in hand
            Ok(store::Written::NotThere { theirs }) => app.cut_did_not_land(&theirs),
            Err(Error::Io(error)) if error.kind() == std::io::ErrorKind::NotFound => {
                app.file_is_gone(&app.baseline.path.clone());
            }
            Err(error) => app.notify(&Event::WriteFailed(error.to_string())),
        },
        Action::Overwrite { text } => match store::overwrite(&app.baseline, &text) {
            Ok(saved) => {
                app.saved(saved);
                // the file is our version now, so the copy left for a manual merge has no job
                app.forget_copy();
            }
            Err(Error::Io(error)) if error.kind() == std::io::ErrorKind::NotFound => {
                app.file_is_gone(&app.baseline.path.clone());
            }
            Err(error) => app.notify(&Event::WriteFailed(error.to_string())),
        },
        Action::Copy { text } => copy(&text),
        Action::Quit => app.quit = true,
    }
}

fn copy(text: &str) {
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

#[cfg(all(test, target_os = "macos"))]
mod tests {
    use behave::prelude::*;

    use std::os::unix::fs::PermissionsExt;

    use super::{local, pbcopy};

    behave! {
        "performing an action" {
            "a local session uses it and an ssh one does not" {
                    assert!(local(false, false));
                    assert!(!local(true, false));
                    assert!(!local(false, true));
            }

            "pbcopy reads the text off stdin" {
                    let dir = tempfile::tempdir().unwrap();
                    let fake = dir.path().join("pbcopy");
                    let caught = dir.path().join("clip");
                    std::fs::write(
                        &fake,
                        format!("#!/bin/sh\n/bin/cat > {}\n", caught.display()),
                    )
                    .unwrap();
                    std::fs::set_permissions(&fake, std::fs::Permissions::from_mode(0o755)).unwrap();

                    let before = std::env::var_os("PATH");
                    std::env::set_var("PATH", dir.path());
                    let copied = pbcopy("- [ ] pay rent #home");
                    std::env::set_var("PATH", before.unwrap_or_default());

                    copied.unwrap();
                    assert_eq!(
                        std::fs::read_to_string(&caught).unwrap(),
                        "- [ ] pay rent #home"
                    );
            }
        }
    }
}
