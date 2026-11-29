//! What the TUI binary does, as a script sees it: it refuses to run without a
//! terminal, and it says which binary to use instead.

use std::fs;

use testkit::{run, stderr, stdout};

const BIN: &str = env!("CARGO_BIN_EXE_lazytodo");

#[test]
fn the_tui_refuses_to_start_without_a_terminal() {
    let tmp = tempfile::tempdir().unwrap();
    fs::write(tmp.path().join("TODOs.md"), "- [ ] a\n").unwrap();
    let output = run(BIN, &[tmp.path().to_str().unwrap()]);
    assert_eq!(output.status.code(), Some(1));
    assert!(
        stderr(&output).contains("needs a terminal"),
        "{}",
        stderr(&output)
    );
    assert!(
        stderr(&output).contains("use aricma-todo "),
        "it names the CLI binary: {}",
        stderr(&output)
    );
}

#[test]
fn help_exits_zero() {
    let output = run(BIN, &["--help"]);
    assert_eq!(output.status.code(), Some(0));
    let text = String::from_utf8_lossy(&output.stdout).into_owned();
    assert!(text.contains("lazytodo"), "{text}");
    // the version a bug report is asked for, in the same spelling the status bar's
    // corner and `--version` use
    assert!(
        text.starts_with(concat!("lazytodo v", env!("CARGO_PKG_VERSION"))),
        "{text}"
    );
}

#[test]
fn the_version_answers_to_a_lowercase_v() {
    let long = run(BIN, &["--version"]);
    let short = run(BIN, &["-v"]);
    assert_eq!(short.status.code(), Some(0));
    assert_eq!(stdout(&short), stdout(&long), "one number, two spellings");
    assert!(
        stdout(&short).starts_with(concat!("lazytodo v", env!("CARGO_PKG_VERSION"))),
        "{}",
        stdout(&short)
    );
}

/// A terminal under the minimum is refused, not drawn into: the two numbers are said on
/// the way out and the exit is a failure. Each axis is tried on its own, so a check that
/// only measured one of them fails here.
#[test]
fn the_tui_refuses_a_terminal_smaller_than_80x24() {
    use portable_pty::{native_pty_system, CommandBuilder, PtySize};
    use std::io::Read as _;

    for (cols, rows) in [(79_u16, 24_u16), (80, 23)] {
        let tmp = tempfile::tempdir().unwrap();
        fs::write(tmp.path().join("TODOs.md"), "- [ ] a\n").unwrap();

        let pair = native_pty_system()
            .openpty(PtySize {
                rows,
                cols,
                pixel_width: 0,
                pixel_height: 0,
            })
            .unwrap();
        let mut command = CommandBuilder::new(BIN);
        command.arg(tmp.path().to_str().unwrap());
        let mut child = pair.slave.spawn_command(command).unwrap();
        drop(pair.slave);

        let mut reader = pair.master.try_clone_reader().unwrap();
        let mut text = String::new();
        reader.read_to_string(&mut text).unwrap();
        let status = child.wait().unwrap();

        assert_eq!(status.exit_code(), 1, "{cols}x{rows} was accepted: {text}");
        assert!(
            text.contains("the minimum is 80x24"),
            "{cols}x{rows}: {text}"
        );
        assert!(
            text.contains(&format!("{cols}x{rows}")),
            "the size it found is said too: {text}"
        );
    }
}
