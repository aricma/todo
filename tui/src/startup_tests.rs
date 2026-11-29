//! How long the screen takes to be there, and how long the tree takes to arrive.
//!
//! The first test is part of `mask test`: it needs no checkout and it reads no clock, so
//! it proves on every push that the frame is drawn before the walk. The rest measure a
//! real tree — `LAZYTODO_PERF_ROOT`, or `tmp/linux`, a shallow clone of the kernel that
//! `mask test perf` makes if it is not there yet — and print what they measured.

use std::path::PathBuf;
use std::time::{Duration, Instant};

use crate::state::App;
use crate::testing::{HEIGHT, WIDTH};

/// How the promise is stated: a first frame, on the biggest tree there is, in under a
/// millisecond.
const FIRST_FRAME_BUDGET: Duration = Duration::from_millis(1);

/// The tree to measure: a real repository with tens of thousands of files.
fn root() -> PathBuf {
    match std::env::var_os("LAZYTODO_PERF_ROOT") {
        Some(path) => PathBuf::from(path),
        None => PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../tmp/linux"),
    }
}

fn millis(elapsed: Duration) -> String {
    format!("{:.3} ms", elapsed.as_secs_f64() * 1000.0)
}

/// The promise, without a clock: opening a tree does not walk it. A folder of many files
/// is opened and drawn with nothing read yet, which is the state that makes the frame
/// early — so this fails the moment a walk creeps back in front of the frame.
#[test]
fn open_a_large_tree_without_walking_it() {
    let scratch = tempfile::tempdir().unwrap();
    for n in 0..500 {
        let folder = scratch.path().join(format!("f{n:03}"));
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::write(folder.join("TODOs.md"), "- [ ] a\n").unwrap();
    }
    let app = App::open(scratch.path()).expect("a session on a folder");
    assert!(app.reading(), "the walk is not done");
    assert!(app.files.is_empty(), "the walk has not been waited for");
    assert!(app.rows.is_empty(), "and nothing is listed");
    // the first frame, with the screen saying so
    let text = crate::testing::screen(&app).join("\n");
    assert!(text.contains("[info] reading"), "{text}");

    // a session on one file knows which file it is before reading it
    let one = scratch.path().join("f000/TODOs.md");
    let app = App::open(&one).expect("a session on a file");
    assert!(app.single, "the argument said it is a file");
    assert!(app.reading());
}

/// How long the screen takes, measured: `open` and the first frame.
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
        let app = App::open(&root).expect("a session on a real tree");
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

/// What the whole session costs: every file read, downloaded onto the screen.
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
    println!(
        "the whole tree: {} ({} files, {} rows, opened on {})",
        millis(started.elapsed()),
        app.files.len(),
        app.rows.len(),
        app.shown_file(),
    );
}

/// What the lib alone costs on the same tree, so a change can be attributed.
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
