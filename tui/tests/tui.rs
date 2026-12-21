//! What the TUI binary does, as a script sees it: it refuses to run without a
//! terminal, and it says which binary to use instead.
//!
//! The three tests that drive the screen through a pty are unix only: under `ConPTY` the
//! child dies at startup or draws nothing (see `TODOs.md`), so on Windows they would hang
//! the suite instead of proving anything.

use std::fs;

use testkit::{run, stderr, stdout};

const BIN: &str = env!("CARGO_BIN_EXE_lazytodo");

/// A pty test reads the child's output to the end, so a child that never closes it would hold
/// the suite until someone cancels CI. Half a minute is longer than a frame takes; the kill makes
/// the reads return, and the assertions then say what the child did draw.
#[cfg(unix)]
fn quit_after_half_a_minute(killer: Box<dyn portable_pty::ChildKiller + Send + Sync>) {
    std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_secs(30));
        let mut killer = killer;
        let _ = killer.kill();
    });
}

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
        stderr(&output).contains("use aricma-todo-cli "),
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
fn the_version_answers_to_a_capital_v() {
    let long = run(BIN, &["--version"]);
    let short = run(BIN, &["-V"]);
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
#[cfg(unix)]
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
        quit_after_half_a_minute(child.clone_killer());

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
#[cfg(unix)]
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
    quit_after_half_a_minute(child.clone_killer());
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
    for flag in ["--help", "--version", "-V"] {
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

/// The screen arrives on a real terminal, and a key leaves it cleanly: the header, the file's
/// row and a todo are drawn, `q` is read, and the child exits zero. This test used to be the one
/// that drove the screen through a pty on every platform, so that a Windows run said whether the
/// screen arrived at all; it does not, because under `ConPTY` the child draws nothing and the
/// read never ends (`TODOs.md`), and a run that hangs proves less than one that is skipped.
#[cfg(unix)]
#[test]
fn the_screen_arrives_on_a_real_terminal_and_a_key_leaves_it() {
    use portable_pty::{native_pty_system, CommandBuilder, PtySize};
    use std::io::{Read as _, Write as _};
    use std::sync::{Arc, Mutex};
    use std::time::{Duration, Instant};

    let tmp = tempfile::tempdir().unwrap();
    fs::write(tmp.path().join("TODOs.md"), "- [ ] a drawn todo\n").unwrap();
    let (rows, cols) = (24_u16, 80_u16);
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
    command.env("TERM", "xterm-256color");
    let mut child = pair.slave.spawn_command(command).unwrap();
    drop(pair.slave);
    quit_after_half_a_minute(child.clone_killer());

    // what the child has written so far, read while it runs: a frame is only proof once it is on
    // the wire, and the key that quits has to be pressed after it has been drawn
    let drawn = Arc::new(Mutex::new(String::new()));
    let shared = Arc::clone(&drawn);
    let mut reader = pair.master.try_clone_reader().unwrap();
    std::thread::spawn(move || {
        let mut buffer = [0_u8; 4096];
        while let Ok(read) = reader.read(&mut buffer) {
            if read == 0 {
                break;
            }
            if let Ok(mut text) = shared.lock() {
                text.push_str(&String::from_utf8_lossy(&buffer[..read]));
            }
        }
    });
    let seen = |what: &str| drawn.lock().is_ok_and(|text| text.contains(what));
    let deadline = Instant::now() + Duration::from_secs(10);
    while Instant::now() < deadline && !seen("a drawn todo") {
        std::thread::sleep(Duration::from_millis(20));
    }
    let so_far = drawn.lock().map(|text| text.clone()).unwrap_or_default();
    assert!(
        so_far.contains("lazytodo") && so_far.contains("a drawn todo"),
        "the frame was drawn before the key went in: {so_far:?}"
    );

    // the parser the case suite reads the screen with sees the same frame. It is read while the app
    // runs, because on the way out it gives the screen back
    let size = |cells: u16| std::num::NonZeroU16::new(cells).unwrap_or(std::num::NonZeroU16::MIN);
    let mut parser = vt100::Parser::new(size(rows), size(cols), 0);
    parser.process(so_far.as_bytes());
    let screen = parser.screen().contents();
    assert!(
        screen.contains("lazytodo") && screen.contains("a drawn todo"),
        "the screen as vt100 reads it: {screen:?}"
    );

    let mut writer = pair.master.take_writer().unwrap();
    writer.write_all(b"q").unwrap();
    writer.flush().unwrap();
    let status = child.wait().unwrap();
    let text = drawn.lock().map(|text| text.clone()).unwrap_or_default();

    assert!(status.success(), "the child left with {status}: {so_far}");
    assert!(text.contains("lazytodo"), "the header was drawn: {text}");
    assert!(
        text.contains("TODOs.md"),
        "the file's row was drawn: {text}"
    );
    assert!(text.contains("a drawn todo"), "the todo was drawn: {text}");
}
