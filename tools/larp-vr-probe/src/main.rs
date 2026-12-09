//! Read-only probe: which interfaces does this LarpCity runner build offer for stereo VR?
//!
//! It reads files beside `larp.exe`: BUILD.txt, export tables, the last `logs/play.log`, mods,
//! VISE plugins and the strings inside `larp.exe`. It never starts, injects into or changes the
//! runner. Usage: `larp-vr-probe [RUNNER_ROOT] [--out FILE]`.

mod pe;
mod runlog;
mod sha256;

use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};

/// Words whose presence in `larp.exe` would suggest a stereo or VR path. Lower case.
pub const STEREO_MARKERS: &[&str] = &[
    "openxr",
    "xrcreatesession",
    "openvr",
    "stereo",
    "multiview",
    "viewinstanc",
    "left eye",
    "right eye",
    "per-eye",
    "larp_vr",
];

/// Known unrelated hits: (marker, longer string that contains it). The Opus audio decoder's
/// `silk\stereo.rs` source path is compiled into larp.exe 1.2.4 and is not a video path.
pub const FALSE_POSITIVES: &[(&str, &str)] = &[("stereo", r"silk\stereo")];

/// Words for interfaces the runner already has internally. Lower case.
pub const CAMERA_MARKERS: &[&str] = &[
    "viewport record",
    "dlssg.cameraviewtoclip",
    "camera selector",
    "larp_capture",
    "larp_no_mods",
    "dllmain",
];

pub fn count(haystack_lower: &[u8], needle: &str) -> usize {
    let n = needle.as_bytes();
    if n.is_empty() || haystack_lower.len() < n.len() {
        return 0;
    }
    let first = n[0];
    let mut hits = 0;
    let mut i = 0;
    while i + n.len() <= haystack_lower.len() {
        if haystack_lower[i] == first && &haystack_lower[i..i + n.len()] == n {
            hits += 1;
            i += n.len();
        } else {
            i += 1;
        }
    }
    hits
}

fn default_root() -> PathBuf {
    let base = std::env::var_os("LOCALAPPDATA").map(PathBuf::from).unwrap_or_default();
    base.join("CNF-Larp-Community")
}

fn build_field(build_txt: &str, key: &str) -> Option<String> {
    build_txt
        .lines()
        .find_map(|l| l.strip_prefix(key).map(|v| v.trim_start_matches(':').trim().to_string()))
}

fn list(dir: &Path, ext: &[&str]) -> Vec<PathBuf> {
    let mut v: Vec<PathBuf> = fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| {
            p.extension()
                .and_then(|e| e.to_str())
                .is_some_and(|e| ext.iter().any(|x| x.eq_ignore_ascii_case(e)))
        })
        .collect();
    v.sort();
    v
}

fn exports_line(path: &Path) -> String {
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    match fs::read(path).ok().as_deref().and_then(pe::exports) {
        Some(e) if e.is_empty() => format!("{name}: no named exports"),
        Some(e) if e.len() > 12 => {
            let vise: Vec<&str> = e.iter().filter(|x| x.starts_with("vise_")).map(String::as_str).collect();
            format!("{name}: {} exports (a forwarding proxy DLL); VISE entry points: {}", e.len(), vise.join(", "))
        }
        Some(e) => format!("{name}: {}", e.join(", ")),
        None => format!("{name}: not a readable PE image"),
    }
}

pub fn report(root: &Path) -> Result<String, String> {
    let bin = root.join("bin");
    let exe = bin.join("larp.exe");
    let exe_bytes = fs::read(&exe).map_err(|e| format!("cannot read {}: {e}", exe.display()))?;
    let mut r = String::new();
    let w = &mut r;
    let _ = writeln!(w, "LarpCity VR interface probe {}", env!("CARGO_PKG_VERSION"));
    let _ = writeln!(w, "Read-only. Nothing was started, injected or changed.\n");

    // Runner build
    let build = fs::read_to_string(root.join("BUILD.txt")).unwrap_or_default();
    let first = build.lines().next().unwrap_or("BUILD.txt missing");
    let sha = sha256::hex(&exe_bytes);
    let expected = build_field(&build, "larp.exe SHA-256");
    let _ = writeln!(w, "[runner]");
    let _ = writeln!(w, "  build: {first}");
    if let Some(c) = build_field(&build, "Commit") {
        let _ = writeln!(w, "  commit: {c}");
    }
    let verdict = match &expected {
        Some(e) if e.eq_ignore_ascii_case(&sha) => "matches BUILD.txt",
        Some(_) => "DIFFERS from BUILD.txt",
        None => "no hash in BUILD.txt",
    };
    let _ = writeln!(w, "  larp.exe SHA-256: {sha} ({verdict})");
    let exports = pe::exports(&exe_bytes).unwrap_or_default();
    let d3d12 = exports.iter().any(|e| e == "D3D12SDKVersion");
    let _ = writeln!(w, "  larp.exe exports: {}", if exports.is_empty() { "none".into() } else { exports.join(", ") });
    let _ = writeln!(
        w,
        "  host graphics: {}",
        if d3d12 && bin.join("D3D12").join("D3D12Core.dll").exists() {
            "Direct3D 12 (Agility SDK exports and bin\\D3D12\\D3D12Core.dll)"
        } else if d3d12 {
            "Direct3D 12 (Agility SDK exports)"
        } else {
            "not identified from exports"
        }
    );

    // Last session log
    let log = fs::read_to_string(root.join("logs").join("play.log")).unwrap_or_default();
    let f = runlog::parse(&log);
    let _ = writeln!(w, "\n[last session: logs\\play.log]");
    if log.is_empty() {
        let _ = writeln!(w, "  no log found; run the game once, then probe again");
    }
    let opt = |o: &Option<String>| o.clone().unwrap_or_else(|| "not logged".into());
    let _ = writeln!(w, "  console profile: {}", opt(&f.console));
    let _ = writeln!(w, "  adapter: {}", opt(&f.adapter));
    let _ = writeln!(w, "  host swap chain: {}", opt(&f.swap_chain));
    let _ = writeln!(w, "  frame generation: {}", opt(&f.frame_generation));
    let _ = writeln!(w, "  median time between presents: {} ms", opt(&f.present_median_ms));
    let _ = writeln!(w, "  mouse camera hook: {}", if f.mouse_camera_hook { "installed" } else { "not logged" });
    let _ = writeln!(
        w,
        "  first-person camera selector hook: {}",
        match f.first_person_hook {
            Some(true) => "found",
            Some(false) => "none for this build",
            None => "not logged",
        }
    );
    let _ = writeln!(w, "  native mods loaded: {}", if f.mods_loaded.is_empty() { "none".into() } else { f.mods_loaded.join(", ") });

    // Extension points
    let _ = writeln!(w, "\n[extension points]");
    for p in list(&root.join("mods"), &["dll"]) {
        let _ = writeln!(w, "  mods\\{}", exports_line(&p));
    }
    for p in list(&bin.join("plugins"), &["asi"]) {
        let _ = writeln!(w, "  bin\\plugins\\{}", exports_line(&p));
    }
    if let Ok(v) = fs::read_to_string(bin.join("vise-bundle.json")) {
        let ver = v.split("\"version\"").nth(1).and_then(|s| s.split('"').nth(1)).unwrap_or("?");
        let target = v.split("\"target_build\"").nth(1).and_then(|s| s.split('"').nth(1)).unwrap_or("?");
        let _ = writeln!(w, "  VISE bundle {ver} for game profile {target}");
    }

    // Strings
    let lower: Vec<u8> = exe_bytes.iter().map(|b| b.to_ascii_lowercase()).collect();
    let _ = writeln!(w, "\n[larp.exe strings]");
    let mut stereo_hits = 0;
    for m in STEREO_MARKERS {
        let raw = count(&lower, m);
        let ignored: usize = FALSE_POSITIVES.iter().filter(|(k, _)| k == m).map(|(_, c)| count(&lower, c)).sum();
        let n = raw.saturating_sub(ignored);
        stereo_hits += n;
        if ignored > 0 {
            let _ = writeln!(w, "  stereo/VR marker {m:?}: {n} ({ignored} audio-codec hit ignored)");
        } else {
            let _ = writeln!(w, "  stereo/VR marker {m:?}: {n}");
        }
    }
    for m in CAMERA_MARKERS {
        let _ = writeln!(w, "  runner marker {m:?}: {}", count(&lower, m));
    }

    // Verdict
    let _ = writeln!(w, "\n[interfaces needed for a genuine stereo pair]");
    let _ = writeln!(w, "  final desktop image (host swap chain): owned by larp.exe; reachable only by hooking D3D12/DXGI");
    let _ = writeln!(
        w,
        "  title camera (viewport record): {}",
        match f.camera_record {
            Some(true) => "read internally by larp_gpu for frame generation; not exported",
            Some(false) => "the runner reports no hook for this build",
            None => "unknown until frame generation runs",
        }
    );
    if let Some(n) = &f.camera_record_note {
        let _ = writeln!(w, "    note: {n}");
    }
    let _ = writeln!(w, "  set a per-eye view and projection before the title renders: no runner or VISE interface found");
    let _ = writeln!(w, "  render the scene twice for one simulation tick: no runner or VISE interface found");
    let _ = writeln!(
        w,
        "\nVERDICT: {}",
        if stereo_hits == 0 {
            "this runner build exposes no stereo render path. A genuine stereo pair needs a change inside the runner (larp_gpu) or the title's renderer."
        } else {
            "larp.exe contains stereo/VR markers. Inspect them before concluding."
        }
    );
    Ok(r)
}

fn main() {
    let mut args = std::env::args().skip(1);
    let mut root = None;
    let mut out = None;
    while let Some(a) = args.next() {
        match a.as_str() {
            "--out" => out = args.next().map(PathBuf::from),
            "-h" | "--help" => {
                println!("usage: larp-vr-probe [RUNNER_ROOT] [--out FILE]\nRUNNER_ROOT defaults to %LOCALAPPDATA%\\CNF-Larp-Community");
                return;
            }
            _ => root = Some(PathBuf::from(a)),
        }
    }
    let mut root = root.unwrap_or_else(default_root);
    if root.file_name().is_some_and(|n| n.eq_ignore_ascii_case("bin")) {
        root.pop();
    }
    match report(&root) {
        Ok(text) => {
            print!("{text}");
            if let Some(p) = out {
                if let Err(e) = fs::write(&p, &text) {
                    eprintln!("could not write {}: {e}", p.display());
                    std::process::exit(2);
                }
            }
        }
        Err(e) => {
            eprintln!("{e}");
            std::process::exit(1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_non_overlapping_hits() {
        assert_eq!(count(b"openxr and openxr", "openxr"), 2);
        assert_eq!(count(b"aaaa", "aa"), 2);
        assert_eq!(count(b"x", "openxr"), 0);
    }

    #[test]
    fn reads_build_fields() {
        let b = "LarpCity v1.2.4\nCommit: abc\nlarp.exe SHA-256: 81C9\n";
        assert_eq!(build_field(b, "Commit").as_deref(), Some("abc"));
        assert_eq!(build_field(b, "larp.exe SHA-256").as_deref(), Some("81C9"));
    }

    #[test]
    fn reports_on_a_fake_runner() {
        let root = std::env::temp_dir().join(format!("larp-vr-probe-test-{}", std::process::id()));
        let bin = root.join("bin");
        fs::create_dir_all(&bin).unwrap();
        fs::create_dir_all(root.join("logs")).unwrap();
        let exe = b"MZ not really a pe but has viewport record inside and src\\silk\\stereo.rs";
        fs::write(bin.join("larp.exe"), exe).unwrap();
        fs::write(root.join("BUILD.txt"), format!("Test runner\nlarp.exe SHA-256: {}\n", sha256::hex(exe))).unwrap();
        fs::write(root.join("logs").join("play.log"), "console        Xbox Series X\n").unwrap();
        let r = report(&root).unwrap();
        fs::remove_dir_all(&root).ok();
        assert!(r.contains("(matches BUILD.txt)"));
        assert!(r.contains("runner marker \"viewport record\": 1"));
        assert!(r.contains("\"stereo\": 0 (1 audio-codec hit ignored)"));
        assert!(r.contains("VERDICT: this runner build exposes no stereo render path"));
    }
}
