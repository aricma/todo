use std::path::PathBuf;
use std::time::{Duration, Instant};

use crate::state::App;
use crate::testing::{HEIGHT, WIDTH};

const FIRST_FRAME_BUDGET: Duration = Duration::from_millis(1);

// One frame at sixty a second. The slowest single step gets a hundred: a loaded machine
// has one bad millisecond, a walk costs far more than that.
const TAB_STEP_BUDGET: Duration = Duration::from_millis(16);
const WORST_TAB_STEP: Duration = Duration::from_millis(100);

// Not a performance claim: the whole load is the tree's and the disk's business (8.1 s on a
// kernel checkout living on a host mount), and this is here to fail a *hang* — a walk that
// waits on something, or a message that never arrives. A minute is seven times the slowest
// measurement this plan has, and a hang is minutes, not seconds.
const WHOLE_TREE_FENCE: Duration = Duration::from_mins(1);

fn tab_steps(app: &mut App) -> Vec<Duration> {
    let _ = crate::testing::terminal(app, WIDTH, HEIGHT);
    let mut ran = Vec::new();
    for _ in 0..(2 * crate::state::Tab::ALL.len()) {
        let stepped = Instant::now();
        app.press(crate::keys::KeyCode::Char(']'));
        let _ = crate::testing::terminal(app, WIDTH, HEIGHT);
        ran.push(stepped.elapsed());
    }
    ran
}

fn slowest(ran: &[Duration]) -> Duration {
    ran.iter().copied().max().unwrap_or_default()
}

fn root() -> PathBuf {
    match std::env::var_os("LAZYTODO_PERF_ROOT") {
        Some(path) => PathBuf::from(path),
        None => PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../tmp/linux"),
    }
}

fn millis(elapsed: Duration) -> String {
    format!("{:.3} ms", elapsed.as_secs_f64() * 1000.0)
}

#[test]
fn open_a_large_tree_without_walking_it() {
    let scratch = crate::testing::scratch();
    for n in 0..500 {
        let folder = scratch.path().join(format!("f{n:03}"));
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::write(folder.join("TODOs.md"), "- [ ] a\n").unwrap();
    }
    let app = App::open(Box::new(crate::host::NativeHost), scratch.path())
        .expect("a session on a folder");
    assert!(app.reading(), "the walk is not done");
    assert!(app.files.is_empty(), "the walk has not been waited for");
    assert!(app.rows.is_empty(), "and nothing is listed");
    let text = crate::testing::screen(&app).join("\n");
    assert!(
        text.contains("reading files"),
        "the header says what it is doing: {text}"
    );

    let one = scratch.path().join("f000/TODOs.md");
    let app = App::open(Box::new(crate::host::NativeHost), &one).expect("a session on a file");
    assert!(app.single, "the argument said it is a file");
    assert!(app.reading());
}

#[test]
#[ignore = "needs a large checkout; `mask test perf` runs it"]
fn the_first_frame_is_under_a_millisecond() {
    let root = root();
    assert!(
        root.is_dir(),
        "{}: clone a large repo there first (`mask test perf` does)",
        root.display()
    );
    let mut ran = Vec::new();
    for _ in 0..5 {
        let opened = Instant::now();
        let app =
            App::open(Box::new(crate::host::NativeHost), &root).expect("a session on a real tree");
        let _ = crate::testing::terminal(&app, WIDTH, HEIGHT);
        ran.push(opened.elapsed());
    }
    ran.sort();
    println!(
        "first frame, five runs: {} (median {}, slowest {})",
        ran.iter()
            .map(|one| millis(*one))
            .collect::<Vec<_>>()
            .join(", "),
        millis(ran[2]),
        millis(ran[4]),
    );
    assert!(
        ran[2] < FIRST_FRAME_BUDGET,
        "the first frame waited for the tree: median {}",
        millis(ran[2])
    );
}

// What the whole session costs: every file read, downloaded onto the screen.
#[test]
#[ignore = "needs a large checkout; `mask test perf` runs it"]
fn the_whole_tree_arrives() {
    let root = root();
    assert!(
        root.is_dir(),
        "{}: clone a large repo there first (`mask test perf` does)",
        root.display()
    );
    let started = Instant::now();
    let app = App::loaded(&root).expect("a session on a real tree");
    let loaded = started.elapsed();
    println!(
        "the whole tree: {} ({} files, {} rows, opened on {})",
        millis(loaded),
        app.files.len(),
        app.rows.len(),
        app.shown_file(),
    );
    assert!(
        loaded < WHOLE_TREE_FENCE,
        "the walk did not finish: {} against a fence of {}",
        millis(loaded),
        millis(WHOLE_TREE_FENCE)
    );
}

// What the lib alone costs on the same tree, so a change can be attributed.
#[test]
#[ignore = "needs a large checkout; `mask test perf` runs it"]
fn the_scan_on_its_own() {
    let root = root();
    assert!(
        root.is_dir(),
        "{}: clone a large repo there first (`mask test perf` does)",
        root.display()
    );
    let scanned = Instant::now();
    let scan = aricma_todo_lib::discover::scan(&root).expect("a walk of a real tree");
    println!(
        "scan alone: {} ({} files worth showing)",
        millis(scanned.elapsed()),
        scan.entries.len()
    );
}

// A step reads nothing, so a step costs a redraw (RFC-061).
#[test]
fn a_tab_step_never_waits_for_a_file() {
    let scratch = crate::testing::scratch();
    for n in 0..400 {
        let folder = scratch.path().join(format!("f{n:03}"));
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::write(folder.join("TODOs.md"), "# t\n\n- [ ] a\n").unwrap();
    }
    let mut app = App::loaded(scratch.path()).expect("a session on a folder");
    assert_eq!(app.files.len(), 400);

    let ran = tab_steps(&mut app);
    println!(
        "400 files: slowest tab step {}, median {}",
        millis(slowest(&ran)),
        millis(ran[ran.len() / 2])
    );
    assert!(
        ran[ran.len() / 2] < TAB_STEP_BUDGET,
        "a tab step waited: median {}, slowest {}",
        millis(ran[ran.len() / 2]),
        millis(slowest(&ran))
    );
    assert!(
        slowest(&ran) < WORST_TAB_STEP,
        "one tab step waited for a file: {}",
        millis(slowest(&ran))
    );
}

#[test]
#[ignore = "needs a large checkout; `mask test perf` runs it"]
fn a_tab_step_on_a_real_tree_never_waits() {
    let root = root();
    assert!(
        root.is_dir(),
        "{}: clone a large repo there first (`mask test perf` does)",
        root.display()
    );
    let mut app = App::loaded(&root).expect("a session on a real tree");
    let ran = tab_steps(&mut app);
    println!(
        "{} files: slowest tab step {}, median {}",
        app.files.len(),
        millis(slowest(&ran)),
        millis(ran[ran.len() / 2])
    );
    assert!(
        ran[ran.len() / 2] < TAB_STEP_BUDGET,
        "a tab step waited: median {}, slowest {}",
        millis(ran[ran.len() / 2]),
        millis(slowest(&ran))
    );
    assert!(
        slowest(&ran) < WORST_TAB_STEP,
        "one tab step waited for a file: {}",
        millis(slowest(&ran))
    );
}
