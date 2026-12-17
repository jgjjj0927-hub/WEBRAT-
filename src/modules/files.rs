// src/modules/files.rs
use crate::utils::{b64, unb64};
use serde_json::{json, Value};
use std::fs;
use std::process::Command;

pub fn shell(args: Value) -> Value {
    let cmd = args.get("command").and_then(|v| v.as_str()).unwrap_or("");
    if cmd.is_empty() { return json!({"error": "empty command"}); }
    match Command::new("cmd").args(["/C", cmd]).output() {
        Ok(out) => json!({
            "stdout": String::from_utf8_lossy(&out.stdout),
            "stderr": String::from_utf8_lossy(&out.stderr),
            "code": out.status.code(),
        }),
        Err(e) => json!({"error": e.to_string()}),
    }
}

pub fn list(args: Value) -> Value {
    let path = args.get("path").and_then(|v| v.as_str()).unwrap_or(".");
    match fs::read_dir(path) {
        Ok(rd) => {
            let mut items = vec![];
            for entry in rd.flatten() {
                let meta = entry.metadata().ok();
                items.push(json!({
                    "name": entry.file_name().to_string_lossy(),
                    "dir": meta.as_ref().map(|m| m.is_dir()).unwrap_or(false),
                    "size": meta.as_ref().map(|m| m.len()).unwrap_or(0),
                }));
            }
            json!({"items": items})
        }
        Err(e) => json!({"error": e.to_string()}),
    }
}

pub fn read(args: Value) -> Value {
    let path = args.get("path").and_then(|v| v.as_str()).unwrap_or("");
    match fs::read(path) {
        Ok(data) => json!({"data": b64(&data), "size": data.len()}),
        Err(e) => json!({"error": e.to_string()}),
    }
}

pub fn write(args: Value) -> Value {
    let path = args.get("path").and_then(|v| v.as_str()).unwrap_or("");
    let data = args.get("data").and_then(|v| v.as_str()).unwrap_or("");
    let bytes = unb64(data);
    match fs::write(path, &bytes) {
        Ok(_) => json!({"ok": true, "size": bytes.len()}),
        Err(e) => json!({"error": e.to_string()}),
    }
}

pub fn delete(args: Value) -> Value {
    let path = args.get("path").and_then(|v| v.as_str()).unwrap_or("");
    match fs::remove_file(path) {
        Ok(_) => json!({"ok": true}),
        Err(e) => json!({"error": e.to_string()}),
    }
}

pub fn copy(args: Value) -> Value {
    let from = args.get("from").and_then(|v| v.as_str()).unwrap_or("");
    let to = args.get("to").and_then(|v| v.as_str()).unwrap_or("");
    match fs::copy(from, to) {
        Ok(n) => json!({"ok": true, "size": n}),
        Err(e) => json!({"error": e.to_string()}),
    }
}

pub fn move_file(args: Value) -> Value {
    let from = args.get("from").and_then(|v| v.as_str()).unwrap_or("");
    let to = args.get("to").and_then(|v| v.as_str()).unwrap_or("");
    match fs::rename(from, to) {
        Ok(_) => json!({"ok": true}),
        Err(e) => json!({"error": e.to_string()}),
    }
}

pub fn search(args: Value) -> Value {
    let root = args.get("root").and_then(|v| v.as_str()).unwrap_or(".");
    let pattern = args.get("pattern").and_then(|v| v.as_str()).unwrap_or("");
    if pattern.is_empty() { return json!({"error": "empty pattern"}); }
    let mut hits = vec![];
    fn walk(dir: &std::path::Path, pat: &str, hits: &mut Vec<String>) {
        if let Ok(rd) = fs::read_dir(dir) {
            for e in rd.flatten() {
                let p = e.path();
                if p.is_dir() {
                    walk(&p, pat, hits);
                } else if let Some(name) = p.file_name().and_then(|s| s.to_str()) {
                    if name.to_lowercase().contains(&pat.to_lowercase()) {
                        hits.push(p.to_string_lossy().to_string());
                    }
                }
            }
        }
    }
    walk(std::path::Path::new(root), pattern, &mut hits);
    json!({"hits": hits})
}

pub fn clipboard_get() -> Value {
    let out = Command::new("powershell").args(["-NoProfile", "-Command", "Get-Clipboard"]).output();
    match out {
        Ok(o) => json!({"text": String::from_utf8_lossy(&o.stdout)}),
        Err(e) => json!({"error": e.to_string()}),
    }
}

pub fn clipboard_set(args: Value) -> Value {
    let text = args.get("text").and_then(|v| v.as_str()).unwrap_or("");
    let ps = format!("Set-Clipboard -Value '{}'", text.replace('\'', "''"));
    let out = Command::new("powershell").args(["-NoProfile", "-Command", &ps]).output();
    match out {
        Ok(_) => json!({"ok": true}),
        Err(e) => json!({"error": e.to_string()}),
    }
}

pub fn download(args: Value) -> Value {
    let url = args.get("url").and_then(|v| v.as_str()).unwrap_or("");
    let path = args.get("path").and_then(|v| v.as_str()).unwrap_or("download.bin");
    if url.is_empty() { return json!({"error": "empty url"}); }
    match reqwest::blocking::get(url) {
        Ok(resp) => match resp.bytes() {
            Ok(b) => match fs::write(path, &b) {
                Ok(_) => json!({"ok": true, "size": b.len()}),
                Err(e) => json!({"error": e.to_string()}),
            },
            Err(e) => json!({"error": e.to_string()}),
        },
        Err(e) => json!({"error": e.to_string()}),
    }
}
