//! One small interface for every app: send a JSON command, get JSON back.
//! Apps start work with a command and then poll `status`.

mod app;
#[cfg(target_os = "android")]
mod android;
#[cfg(any(target_vendor = "apple", windows))]
mod c;

use std::panic::{AssertUnwindSafe, catch_unwind};

/// Run a command. Never panics, because the callers are not Rust.
/// Returns `{"ok": ...}` or `{"error": "..."}`.
pub fn call(command: &str) -> String {
    let result = catch_unwind(AssertUnwindSafe(|| app::run(command)))
        .unwrap_or_else(|_| Err(anyhow::anyhow!("internal error")));
    match result {
        Ok(value) => serde_json::json!({ "ok": value }),
        Err(error) => serde_json::json!({ "error": app::explain(&format!("{error:#}")) }),
    }
    .to_string()
}
