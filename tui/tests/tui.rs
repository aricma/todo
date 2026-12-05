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

/// The terminal keeps its own scrolling while the TUI runs — a tmux pane drops into
/// copy-mode, a terminal scrolls its scrollback — and the only thing that stops it is
/// asking for the wheel. The program has no mouse bindings, so what it asks for is events
/// it drops; the terminal is given its wheel back on the way out, and from the panic hook
/// too. The sequences are what the terminal obeys, so they are what this reads.
#[test]
fn the_terminal_does_not_scroll_while_the_tui_runs() {
    use portable_pty::{native_pty_system, CommandBuilder, PtySize};
    use std::io::{Read as _, Write as _};

    let tmp = tempfile::tempdir().unwrap();
    fs::write(tmp.path().join("TODOs.md"), "- [ ] a\n").unwrap();
    let pair = native_pty_system()
        .openpty(PtySize {
            rows: 24,
            cols: 80,
            pixel_width: 0,
            pixel_height: 0,
        })
        .unwrap();
    let mut command = CommandBuilder::new(BIN);
    command.arg(tmp.path().to_str().unwrap());
    let mut child = pair.slave.spawn_command(command).unwrap();
    drop(pair.slave);
    // quit as soon as the frame is drawn: the key waits in the queue for the loop
    let mut writer = pair.master.take_writer().unwrap();
    writer.write_all(b"q").unwrap();
    writer.flush().unwrap();
    let mut reader = pair.master.try_clone_reader().unwrap();
    let mut text = String::new();
    reader.read_to_string(&mut text).unwrap();
    child.wait().unwrap();

    // button events and SGR coordinates: the two that make the wheel ours. Motion
    // reporting is not asked for — it would be an event per cell crossed, and nothing
    // here reads one
    let on = text
        .find("\x1b[?1000h")
        .unwrap_or_else(|| panic!("the wheel is the terminal's: {text:?}"));
    assert!(
        text.contains("\x1b[?1006h"),
        "SGR coordinates too: {text:?}"
    );
    assert!(
        !text.contains("\x1b[?1003h"),
        "no motion reporting, nothing reads a pointer: {text:?}"
    );
    let off = text
        .find("\x1b[?1000l")
        .unwrap_or_else(|| panic!("the terminal is handed back: {text:?}"));
    assert!(
        on < off,
        "the wheel is only ours while the screen is: {text:?}"
    );
}

/// The arguments are read in one order: an answer first, the path after it. A flag is
/// answered wherever it sits, and a path beside it is not looked at — which is also why
/// this test runs with no terminal anywhere and still exits zero.
#[test]
fn an_answer_is_read_before_the_path() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path().to_str().unwrap();
    for flag in ["--help", "--version", "-v"] {
        let output = run(BIN, &[flag, dir]);
        assert_eq!(output.status.code(), Some(0), "{flag} with a path");
        assert!(
            stdout(&output).starts_with("lazytodo v"),
            "{flag}: {}",
            stdout(&output)
        );
    }
    // a second path is a usage mistake: the program says so and opens neither
    let output = run(BIN, &[dir, dir]);
    assert_eq!(output.status.code(), Some(2), "{}", stderr(&output));
}
