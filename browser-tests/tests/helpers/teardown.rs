//! Closing the page: the browser goes with the session, whether the scenario passed or not.
//!
//! `Drop` is the teardown. A scenario that panics on an expectation still closes its browser,
//! so the next one starts clean and no chromium is left behind on a failed run.

use super::setup::Session;

impl Drop for Session {
    fn drop(&mut self) {
        let _ = self.runtime.block_on(self.browser.close());
    }
}
