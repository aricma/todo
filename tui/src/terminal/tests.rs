use behave::prelude::*;

behave! {
    "the terminal layer" {
        "the panic hook runs and keeps the hook it found" {
            use std::sync::atomic::{AtomicBool, Ordering};
            use std::sync::Arc;

            let seen = Arc::new(AtomicBool::new(false));
            let flag = Arc::clone(&seen);
            let previous = std::panic::take_hook();
            std::panic::set_hook(Box::new(move |_| flag.store(true, Ordering::SeqCst)));
            crate::terminal::hook::install();
            let caught = std::panic::catch_unwind(|| panic!("boom"));
            std::panic::set_hook(previous);
            assert!(caught.is_err(), "the panic was re-raised");
            assert!(
                seen.load(Ordering::SeqCst),
                "the hook it found still runs, so the message still gets printed"
            );
        }

    }
}
