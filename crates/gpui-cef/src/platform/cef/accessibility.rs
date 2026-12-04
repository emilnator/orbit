//! Browser accessibility state shared with macOS assistive clients.
//!
//! CEF does not turn the platform accessibility tree on by itself: the client
//! has to notice an assistive reader and call `BrowserHost::set_accessibility_state`.
//! Orbit's signal is an `AXRole` read on the application object (installed in
//! `nsapp`), matching the lightweight activation used by other Chromium browsers.
//! Once requested, the state applies to every current browser and to browsers
//! created afterwards. The browser process does not expose an end-of-use signal
//! for this activation path, so it stays on for the rest of the session.

use std::cell::{Cell, RefCell};

use cef::{Browser, BrowserHost, ImplBrowser, ImplBrowserHost, State};

thread_local! {
    static HOSTS: RefCell<Vec<(i32, BrowserHost)>> = const { RefCell::new(Vec::new()) };
    static ENABLED: Cell<bool> = const { Cell::new(false) };
}

pub(crate) fn browser_created(browser: &Browser) {
    let Some(host) = browser.host() else {
        return;
    };
    if ENABLED.with(Cell::get) {
        host.set_accessibility_state(State::ENABLED);
    }
    let identifier = browser.identifier();
    HOSTS.with_borrow_mut(|hosts| {
        if !hosts.iter().any(|(existing, _)| *existing == identifier) {
            hosts.push((identifier, host));
        }
    });
}

pub(crate) fn browser_closed(browser: &Browser) {
    let identifier = browser.identifier();
    HOSTS.with_borrow_mut(|hosts| hosts.retain(|(existing, _)| *existing != identifier));
}

pub(crate) fn enable() {
    if ENABLED.with(|enabled| enabled.replace(true)) {
        return;
    }
    HOSTS.with_borrow(|hosts| {
        for (_, host) in hosts.iter() {
            host.set_accessibility_state(State::ENABLED);
        }
    });
}
