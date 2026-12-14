//! Opening the page: one browser, one page, and the first frame waited for.
//!
//! The browser is launched per scenario, so a scenario that changed a todo cannot be seen by the
//! next one: the page's host starts from its fixture again, because the fixture is the session's
//! and not the browser's (RFC-075).

use std::path::PathBuf;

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
fn page_url() -> String {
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

/// Open the page and wait for its first frame.
///
/// The screen is drawn synchronously while the wasm loads, so the wait is for the browser, not
/// for the screen: as soon as the page answers with a row, it is ready.
pub fn open() -> Session {
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .worker_threads(2)
        .build()
        .expect("a runtime");
    let (playwright, browser, page) = runtime.block_on(async {
        let playwright = Playwright::launch().await.unwrap_or_else(|error| {
            panic!(
                "the playwright driver is not installed ({error}): run `npm install --global playwright` and `npx playwright install chromium` first"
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
    for _ in 0..100 {
        if !crate::helpers::selectors::screen(&session)
            .trim()
            .is_empty()
        {
            return session;
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    panic!("the page never drew a screen");
}
