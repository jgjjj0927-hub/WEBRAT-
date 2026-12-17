// src/modules/live.rs
use serde_json::{json, Value};

pub fn screen_start(_args: Value) -> Value { json!({"ok": true}) }
pub fn screen_stop() -> Value { json!({"ok": true}) }
pub fn camera_start(_args: Value) -> Value { json!({"ok": true}) }
pub fn camera_stop() -> Value { json!({"ok": true}) }
pub fn keylog_start() -> Value { json!({"ok": true}) }
pub fn keylog_stop() -> Value { json!({"ok": true}) }
pub fn clipboard_start() -> Value { json!({"ok": true}) }
pub fn clipboard_stop() -> Value { json!({"ok": true}) }
pub fn audio_start(_args: Value) -> Value { json!({"ok": true}) }
pub fn audio_stop() -> Value { json!({"ok": true}) }
