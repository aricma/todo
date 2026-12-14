//! The Playwright version this crate runs, so a workflow can install the browser that matches it.
//!
//! A browser build number belongs to a Playwright version: `chromium_headless_shell-1255` is
//! what 1.65.2 drives, and a newer Playwright's 1259 is not it. Installing the browser with any
//! version but this one gives a suite that fails with "Executable doesn't exist".

fn main() {
    println!("{}", playwright_rs::PLAYWRIGHT_VERSION);
}
