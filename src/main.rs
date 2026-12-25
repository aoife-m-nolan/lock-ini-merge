use std::collections::BTreeMap;
use std::{env, fs, process};

fn main() {
    let text = fs::read_to_string(env::args().nth(1).unwrap()).unwrap();
    let mut merged = BTreeMap::new();
    for line in text.lines().filter(|l| l.contains(':')) {
        let (k, v) = line.split_once(':').unwrap();
        if merged.insert(k.trim().to_string(), v.trim().to_string()).is_some() {
            eprintln!("duplicate key: {}", k.trim());
            process::exit(1);
        }
    }
}
#[allow(dead_code)]
fn trim_newlines(s: &str) -> &str { s.trim_end_matches(['\r', '\n']) }
