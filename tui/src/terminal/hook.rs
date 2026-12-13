pub fn install() {
    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |panic_info| {
        super::enhanced::pop();
        ratatui::restore();
        previous(panic_info);
    }));
}
