//! End-to-end: scan a real second process for its cameras, move them, follow them.
#![cfg(windows)]

use larp_camscan::{keep_near, reread, scan, win, ScanOptions};
use std::io::{BufRead, BufReader, Write};
use std::process::{Command, Stdio};

#[test]
fn scan_then_follow_keeps_only_the_moving_cameras() {
    let mut child = Command::new(env!("CARGO_BIN_EXE_larp-camscan"))
        .arg("fixture")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .expect("start fixture");
    let mut out = BufReader::new(child.stdout.take().unwrap());
    let mut stdin = child.stdin.take().unwrap();
    let mut addr = std::collections::HashMap::new();
    loop {
        let mut line = String::new();
        out.read_line(&mut line).unwrap();
        let f: Vec<&str> = line.split_whitespace().collect();
        if f == ["ready"] {
            break;
        }
        addr.insert(f[0].to_string(), usize::from_str_radix(f[1].trim_start_matches("0x"), 16).unwrap());
    }

    let proc_ = win::Process::open_read_only(child.id()).expect("open fixture read-only");
    let opt = ScanOptions { tolerance: 0.05, vectors: false, all_memory: false, max_hits: 10_000 };
    let (found, stats) = scan(&proc_, [512.5, -1024.25, 40.0], &opt);
    assert!(stats.bytes > 0);
    let at = |name: &str| found.iter().find(|c| c.address == addr[name]).map(|c| c.what.name());
    assert_eq!(at("row4x4-camera"), Some("row4x4-camera"));
    assert_eq!(at("col3x4-view"), Some("col3x4-view"));
    assert_eq!(at("decoy"), Some("row4x4-camera"));

    writeln!(stdin, "move 530 -1000 42.5").unwrap();
    let mut line = String::new();
    out.read_line(&mut line).unwrap();
    assert_eq!(line.trim(), "moved");

    let kept = keep_near(reread(&proc_, &found), [530.0, -1000.0, 42.5], 0.05);
    let kept_at = |name: &str| kept.iter().any(|c| c.address == addr[name]);
    assert!(kept_at("row4x4-camera"), "moving camera kept");
    assert!(kept_at("col3x4-view"), "moving view matrix kept");
    assert!(!kept_at("decoy"), "static copy dropped");

    drop(stdin);
    child.wait().unwrap();
}
