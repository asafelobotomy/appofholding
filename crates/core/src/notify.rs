//! Desktop notifications for the background updater.

use std::process::Command;

pub trait Notifier {
    fn notify(&self, title: &str, body: &str);
}

/// Uses `notify-send` when present; silently does nothing otherwise.
pub struct NotifySend;

impl Notifier for NotifySend {
    fn notify(&self, title: &str, body: &str) {
        let _ = Command::new("notify-send")
            .args([
                "--app-name=appofholding",
                "--icon=system-software-update",
                // Every notification here is about updates: the sound theme's update sound.
                "--hint=string:sound-name:software-update-available",
                "--",
                title,
                body,
            ])
            .status();
    }
}

/// Records notifications; for tests.
#[cfg(any(test, feature = "fixtures"))]
#[derive(Default)]
pub struct Recorder(pub std::cell::RefCell<Vec<(String, String)>>);

#[cfg(any(test, feature = "fixtures"))]
impl Notifier for Recorder {
    fn notify(&self, title: &str, body: &str) {
        self.0
            .borrow_mut()
            .push((title.to_string(), body.to_string()));
    }
}
