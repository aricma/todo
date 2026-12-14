//! Opening the page: one browser, one page, and the first frame waited for.
//!
//! The browser is launched per scenario, so a scenario that changed a todo cannot be seen by the
//! next one: the page's host starts from its fixture again, because the fixture is the session's
//! and not the browser's (RFC-075).

use std::path::PathBuf;

use playwright_rs::protocol::WaitForFunctionOptions;
use playwright_rs::{Browser, Page, Playwright};
use tokio::runtime::Runtime;

/// A session in a page, and the browser it runs in.
pub struct Session {
    pub(super) runtime: Runtime,
    pub(super) _playwright: Playwright,
    pub(super) browser: Browser,
    pub(super) page: Page,
}

/// The page, as a `file://` URL: opened exactly as a person opens it.
pub fn page_url() -> String {
    let page = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("browser-tests sits in the repository")
        .join("tui-web/www/index.html");
    assert!(
        page.is_file(),
        "the page is not built: run `node tui-web/www/build.mjs` first ({})",
        page.display()
    );
    format!("file://{}", page.display())
}

/// Open the page and wait until its script says the screen is drawn.
///
/// The page sets `window.lazytodo` once the wasm is instantiated and the first frame is on the
/// page, so waiting for it is waiting for the screen: a driver-enforced wait, and an error that
/// carries the driver's own words when the page never gets there.
pub fn open() -> Session {
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .worker_threads(2)
        .build()
        .expect("a runtime");
    let (playwright, browser, page) = runtime.block_on(async {
        let playwright = Playwright::launch().await.unwrap_or_else(|error| {
            panic!(
                "no browser to drive ({error}): run `mask test browser`, which installs the one this crate expects"
            )
        });
        let browser = playwright
            .chromium()
            .launch()
            .await
            .expect("a browser launches");
        let page = browser.new_page().await.expect("a page");
        page.goto(&page_url(), None).await.expect("the page loads");
        (playwright, browser, page)
    });
    let session = Session {
        runtime,
        _playwright: playwright,
        browser,
        page,
    };
    let drew = session.runtime.block_on(session.page.wait_for_function(
        "() => window.lazytodo !== undefined",
        WaitForFunctionOptions::default().timeout(15_000.0),
    ));
    if let Err(error) = drew {
        let title = session
            .runtime
            .block_on(session.page.title())
            .unwrap_or_default();
        // What a blank page looks like: the api the script sets, the rows it drew, and the
        // failure it recorded, if it got that far.
        let why = session
            .runtime
            .block_on(session.page.evaluate_value(
                "'lazytodo is ' + typeof window.lazytodo + ', rows ' + document.querySelectorAll('#screen .row').length + ', ' + (window.lazytodoFailure ?? 'the script recorded no failure')",
            ))
            .unwrap_or_else(|error| format!("the page could not be asked why: {error}"));
        panic!(
            "the page never drew a screen ({error}): it is at {:?}, titled {title:?}, asked for \
             {:?}, and says: {why}",
            session.page.url(),
            page_url()
        );
    }
    session
}
