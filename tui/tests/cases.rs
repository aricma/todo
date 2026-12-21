//! Every `tui.txt` under `use-cases/` is one test, driven through a real pty.
//!
//! The TUI is only observable the way a user observes it — keys in, screen out,
//! file on disk afterwards. `vt100` turns the pty's bytes back into a screen so
//! `wait:` can poll for text instead of sleeping, and `screen:` says what the
//! finished screen must show. See `use-cases/README.md`.
//!
//! Windows is left out for now: under a `ConPTY` a run that was tried once reported the child
//! either dying at startup (`STATUS_DLL_INIT_FAILED`, 0xC0000142) or drawing nothing the parser
//! could read. What is *proven* on every platform is smaller: `tui/tests/tui.rs` drives the binary
//! through a pty, reads the frame, and parses it with `vt100` — the two things these cases need.
//! So the next step is one line: when that test is green on `windows-latest`, take the gate below
//! off and let these run there. `TODOs.md` carries the follow-up.

// The cases below are unix-only for now. A `harness = false` target still needs a
// `main` where the harness is compiled out, and the helpers it used read as dead code.
#![cfg_attr(not(unix), allow(dead_code))]

use std::error::Error;
use std::fs;
use std::io::{Read, Write};
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use portable_pty::{native_pty_system, CommandBuilder, PtySize};
use testkit::cases::{eventually, expect, expect_contains, Case, CaseResult, Tui};
use vt100::Parser;

// `harness!` generates `main`, so it belongs at module level.
// one root, because a case may live in `core/` or in `tui/`: the pattern is what
// decides which interface it runs on, so a folder with no `tui.txt` is simply not
// collected
#[cfg(unix)]
datatest_stable::harness! {
    { test = run, root = concat!(env!("CARGO_MANIFEST_DIR"), "/../use-cases"), pattern = r"tui\.txt$" },
}

#[cfg(not(unix))]
fn main() {}

const ROWS: u16 = 24;
const COLS: u16 = 80;

fn rows() -> std::num::NonZeroU16 {
    std::num::NonZeroU16::new(ROWS).unwrap_or(std::num::NonZeroU16::MIN)
}

fn cols() -> std::num::NonZeroU16 {
    std::num::NonZeroU16::new(COLS).unwrap_or(std::num::NonZeroU16::MIN)
}
// generous on purpose: a case that polls the screen must not turn into a flake on a loaded
// machine, and the whole suite still runs in under a second when the machine is quiet
const WAIT: Duration = Duration::from_secs(10);

/// One case folder, driven through the TUI binary under a pty.
fn run(driver: &Path) -> CaseResult {
    let case = Case::open(driver)?;
    let tui = Tui::read(driver)?;
    let opened = match (&tui.open_file, &tui.open_path) {
        (true, Some(name)) => case.scratch.path().join(name),
        (true, None) => case.target().to_path_buf(),
        _ => case.scratch.path().to_path_buf(),
    };
    let mut terminal = Terminal::spawn(&opened)?;
    let outcome = play(&mut terminal, &tui, &case);
    // a screen with nothing on it is the child's answer too: say whether it is still
    // running, so a pty that draws nothing is not reported as a wrong todo file
    let outcome =
        outcome.map_err(|error| format!("{error}\n  the child: {}", terminal.status()).into());
    terminal.stop();
    outcome
}

/// The steps, then the file, then the screen: a case proves what a person would
/// check — the document they were editing, and the screen they were looking at.
fn play(terminal: &mut Terminal, tui: &Tui, case: &Case) -> CaseResult {
    for (step, line) in tui.steps.iter().enumerate() {
        let Some((verb, value)) = line.split_once(':') else {
            return Err(format!("expected `verb: value`, got {line:?}").into());
        };
        let step = step + 1;
        let failed = |error: Box<dyn Error>| -> Box<dyn Error> {
            format!("step {step} (`{line}`): {error}").into()
        };
        match verb.trim() {
            // one space after the colon is the separator; the rest is typed as is
            "wait" => terminal.wait_for(value.trim(), case).map_err(failed)?,
            // the opposite: a word that has to leave, so a case can wait for the walk that owns
            // the list to hand it over before a key that needs it
            "wait-gone" => terminal.wait_gone(value.trim(), case).map_err(failed)?,
            "key" => terminal.send(&key(value.trim())?)?,
            "text" => terminal.send(value.strip_prefix(' ').unwrap_or(value).as_bytes())?,
            // a file that arrives in the folder while the session is open: what another
            // program does, and what only a read asked for can find
            "write" => {
                let (name, content) = value
                    .split_once('=')
                    .ok_or("expected `write: <path> = <text>`")?;
                let path = case.scratch.path().join(name.trim());
                if let Some(parent) = path.parent() {
                    fs::create_dir_all(parent)?;
                }
                fs::write(&path, content.trim_start().replace("\\n", "\n"))?;
            }
            // the window changing size under the session
            "resize" => {
                let (cols, rows) = value
                    .trim()
                    .split_once('x')
                    .ok_or("expected `resize: <cols>x<rows>`")?;
                terminal.resize(cols.trim().parse()?, rows.trim().parse()?)?;
            }
            // a paste arrives between the bracketed-paste markers, which is what
            // tells the app it is one string and not a hundred key presses
            "paste" => terminal.send(
                format!(
                    "\u{1b}[200~{}\u{1b}[201~",
                    value.strip_prefix(' ').unwrap_or(value)
                )
                .as_bytes(),
            )?,
            other => return Err(format!("unknown step: {other}").into()),
        }
    }
    terminal.settle();

    // the write lands when the app gets to it, so the file is polled
    let expected = case.expect.clone();
    let input = case.target().to_path_buf();
    let screen = terminal.screen();
    eventually(
        || match &expected {
            Some(text) => expect(
                &fs::read_to_string(&input).ok(),
                &Some(text.clone()),
                &format!("TODOs.md\n  screen:\n{screen}"),
            ),
            None => expect(
                &fs::read_to_string(&input).ok().map(String::into_bytes),
                &case.before.clone(),
                &format!("TODOs.md unchanged\n  screen:\n{screen}"),
            ),
        },
        WAIT,
    )?;

    for (name, wanted) in &case.others {
        let path = case.scratch.path().join(name);
        eventually(
            || {
                expect(
                    &fs::read_to_string(&path).ok(),
                    &Some(wanted.clone()),
                    &format!("{name}\n  screen:\n{}", terminal.screen()),
                )
            },
            WAIT,
        )?;
    }

    for name in &tui.gone {
        let path = case.scratch.path().join(name);
        if path.exists() {
            return Err(format!("{name} is still there\n  screen:\n{}", terminal.screen()).into());
        }
    }
    for wanted in &tui.screens {
        expect_contains(&terminal.screen(), wanted, "the finished screen")?;
    }
    Ok(())
}

/// The bytes a named key sends. Anything one character long is itself.
fn key(name: &str) -> Result<Vec<u8>, Box<dyn Error>> {
    let bytes = match name {
        "tab" => "\t",
        "backtab" => "\u{1b}[Z",
        "up" => "\u{1b}[A",
        "down" => "\u{1b}[B",
        "right" => "\u{1b}[C",
        "left" => "\u{1b}[D",
        "home" => "\u{1b}[H",
        "end" => "\u{1b}[F",
        "delete" => "\u{1b}[3~",
        "space" => " ",
        "enter" => "\r",
        "esc" => "\u{1b}",
        "ctrl-c" => "\u{3}",
        "ctrl-f" => "\u{6}",
        // a command key, as the kitty keyboard protocol encodes it: CSI 102 ; 9 u
        // (modifier 9 is 1 + the SUPER bit)
        "cmd-f" => "\u{1b}[102;9u",
        "ctrl-u" => "\u{15}",
        // what a terminal sends for opt+arrow: the modifier is in the sequence
        "alt-up" => "\u{1b}[1;3A",
        "alt-down" => "\u{1b}[1;3B",
        // the same key with other modifiers: which one a terminal sends for
        // opt+arrow depends on the terminal
        "meta-down" => "\u{1b}[1;9B",
        "shift-down" => "\u{1b}[1;2B",
        "ctrl-down" => "\u{1b}[1;5B",
        "ctrl-left" => "\u{1b}[1;5D",
        "ctrl-right" => "\u{1b}[1;5C",
        "ctrl-home" => "\u{1b}[1;5H",
        "ctrl-end" => "\u{1b}[1;5F",
        "alt-left" => "\u{1b}[1;3D",
        "alt-right" => "\u{1b}[1;3C",
        // the pair a Mac keyboard can send without the window manager taking it
        "shift-left" => "\u{1b}[1;2D",
        "shift-right" => "\u{1b}[1;2C",
        single => {
            if single.chars().count() == 1 {
                single
            } else {
                return Err(format!("unknown key: {single}").into());
            }
        }
    };
    Ok(bytes.as_bytes().to_vec())
}

/// A live pty, its child, and the screen the child has drawn so far.
struct Terminal {
    writer: Box<dyn Write + Send>,
    // kept so a case can change the window size under the session
    master: Box<dyn portable_pty::MasterPty + Send>,
    screen: Arc<Mutex<Parser>>,
    child: Box<dyn portable_pty::Child + Send + Sync>,
}

impl Terminal {
    fn spawn(directory: &Path) -> Result<Self, Box<dyn Error>> {
        let pair = native_pty_system().openpty(PtySize {
            rows: ROWS,
            cols: COLS,
            pixel_width: 0,
            pixel_height: 0,
        })?;
        let mut command = CommandBuilder::new(env!("CARGO_BIN_EXE_lazytodo"));
        command.arg(directory);
        command.env("TERM", "xterm-256color");
        let child = pair.slave.spawn_command(command)?;
        drop(pair.slave);

        let mut reader = pair.master.try_clone_reader()?;
        let writer = pair.master.take_writer()?;
        let screen = Arc::new(Mutex::new(Parser::new(rows(), cols(), 0)));
        let shared = Arc::clone(&screen);
        std::thread::spawn(move || {
            let mut buffer = [0_u8; 4096];
            while let Ok(read) = reader.read(&mut buffer) {
                if read == 0 {
                    break;
                }
                if let Ok(mut parser) = shared.lock() {
                    parser.process(&buffer[..read]);
                }
            }
        });
        Ok(Self {
            writer,
            master: pair.master,
            screen,
            child,
        })
    }

    /// The window changing size under the session, as a person would drag it.
    fn resize(&mut self, cols: u16, rows: u16) -> Result<(), Box<dyn Error>> {
        self.master.resize(PtySize {
            rows,
            cols,
            pixel_width: 0,
            pixel_height: 0,
        })?;
        if let Ok(mut parser) = self.screen.lock() {
            if let (Some(rows), Some(cols)) = (
                std::num::NonZeroU16::new(rows),
                std::num::NonZeroU16::new(cols),
            ) {
                parser.set_size(rows, cols);
            }
        }
        Ok(())
    }

    fn send(&mut self, bytes: &[u8]) -> Result<(), Box<dyn Error>> {
        self.writer.write_all(bytes)?;
        self.writer.flush()?;
        Ok(())
    }

    /// The auto-wait: poll the emulated screen until the text is on it.
    fn wait_for(&self, text: &str, case: &Case) -> CaseResult {
        let _ = case;
        eventually(
            || {
                if self.screen().contains(text) {
                    Ok(())
                } else {
                    Err(format!("waiting for {text:?} on screen:\n{}", self.screen()).into())
                }
            },
            WAIT,
        )
    }

    /// Wait until the text is off the screen: the walk owns the list while it reads, so a case
    /// that makes or deletes a file has to see it go before its key means anything.
    fn wait_gone(&self, text: &str, case: &Case) -> CaseResult {
        let _ = case;
        eventually(
            || {
                if self.screen().contains(text) {
                    Err(format!("waiting for {text:?} to go, screen:\n{}", self.screen()).into())
                } else {
                    Ok(())
                }
            },
            WAIT,
        )
    }

    /// Wait until the screen stops changing, so a write that lands after the
    /// last redraw cannot be missed.
    fn settle(&self) {
        let mut last = self.screen();
        for _ in 0..50 {
            std::thread::sleep(Duration::from_millis(20));
            let now = self.screen();
            if now == last {
                return;
            }
            last = now;
        }
    }

    fn screen(&self) -> String {
        self.screen
            .lock()
            .map(|parser| parser.screen().contents())
            .unwrap_or_default()
    }

    fn status(&mut self) -> String {
        match self.child.try_wait() {
            Ok(None) => "still running".to_owned(),
            Ok(Some(status)) => format!("exited: {status}"),
            Err(error) => format!("unknown: {error}"),
        }
    }

    fn stop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}
