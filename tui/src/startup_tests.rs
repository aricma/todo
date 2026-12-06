use std::path::PathBuf;
use std::time::{Duration, Instant};

use crate::state::App;
use crate::testing::{HEIGHT, WIDTH};

const FIRST_FRAME_BUDGET: Duration = Duration::from_millis(1);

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
    let text = crate::testing::screen(&app).join("\n");
    assert!(text.contains("[info] reading"), "{text}");

    let one = scratch.path().join("f000/TODOs.md");
    let app = App::open(&one).expect("a session on a file");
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
    println!(
        "the whole tree: {} ({} files, {} rows, opened on {})",
        millis(started.elapsed()),
        app.files.len(),
        app.rows.len(),
        app.shown_file(),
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
