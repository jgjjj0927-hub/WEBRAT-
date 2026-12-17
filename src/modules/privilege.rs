// src/modules/privilege.rs
use serde_json::{json, Value};

pub fn whoami() -> Value {
    let out = std::process::Command::new("whoami").output();
    match out {
        Ok(o) => json!({"stdout": String::from_utf8_lossy(&o.stdout)}),
        Err(e) => json!({"error": e.to_string()}),
    }
}

pub fn is_admin() -> Value {
    let out = std::process::Command::new("net").args(["session"]).output();
    match out {
        Ok(o) => json!({"admin": o.status.success()}),
        Err(_) => json!({"admin": false}),
    }
}

pub fn uac_bypass() -> Value { json!({"error": "not implemented"}) }
pub fn elevate() -> Value { json!({"error": "not implemented"}) }
pub fn token_steal(_args: Value) -> Value { json!({"error": "not implemented"}) }
pub fn impersonate(_args: Value) -> Value { json!({"error": "not implemented"}) }
