//! Facts read from a LarpCity `logs/play.log`. Only lines the runner itself writes are used.

#[derive(Debug, Default, PartialEq)]
pub struct LogFacts {
    pub console: Option<String>,
    pub adapter: Option<String>,
    pub swap_chain: Option<String>,
    pub frame_generation: Option<String>,
    /// `Some(true)` once frame generation ran without the runner saying it lacks the title's camera.
    pub camera_record: Option<bool>,
    pub camera_record_note: Option<String>,
    pub mouse_camera_hook: bool,
    pub first_person_hook: Option<bool>,
    pub mods_loaded: Vec<String>,
    pub present_median_ms: Option<String>,
}

pub fn strip_ansi(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut chars = s.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\u{1b}' && chars.peek() == Some(&'[') {
            chars.next();
            for d in chars.by_ref() {
                if d.is_ascii_alphabetic() {
                    break;
                }
            }
        } else {
            out.push(c);
        }
    }
    out
}

fn after<'a>(line: &'a str, key: &str) -> Option<&'a str> {
    line.find(key).map(|i| line[i + key.len()..].trim())
}

/// Value of `key=` up to the next ` word=` field (values such as adapter names contain spaces).
fn field(line: &str, key: &str) -> Option<String> {
    let start = line.find(&format!("{key}="))? + key.len() + 1;
    let rest = &line[start..];
    let mut end = rest.len();
    for (i, _) in rest.match_indices(' ') {
        let next = &rest[i + 1..];
        if let Some(eq) = next.find('=') {
            if !next[..eq].contains(' ') && next[..eq].chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
                end = i;
                break;
            }
        }
    }
    Some(rest[..end].trim_matches('"').to_string())
}

pub fn parse(text: &str) -> LogFacts {
    let mut f = LogFacts::default();
    let mut fg_on = false;
    for raw in text.lines() {
        let line = strip_ansi(raw);
        let l = line.as_str();
        if let Some(v) = l.strip_prefix("console ") {
            f.console = Some(v.trim().to_string());
        }
        if l.contains("host device: selected") {
            f.adapter = field(l, "adapter");
        }
        if l.contains("swap chain: presenting") {
            f.swap_chain = Some(format!(
                "{}x{} DXGI format {}",
                field(l, "width").unwrap_or_default(),
                field(l, "height").unwrap_or_default(),
                field(l, "format").unwrap_or_default()
            ));
        }
        if l.contains("frame generation: feature made") || l.contains("frame generation: context made") {
            fg_on = true;
            f.frame_generation = after(l, "larp_gpu::").map(|s| s.to_string());
        }
        if l.contains("(the title's viewport records): no camera") {
            f.camera_record = Some(false);
            f.camera_record_note = Some("runner: no hook for this build's viewport records".into());
        }
        if l.contains("viewport record is not the camera of its upscaler dispatch") {
            f.camera_record_note = Some("runner: some frames' viewport record did not match the upscaler camera".into());
        }
        if l.contains("mouse camera:") && l.contains("hook installed") {
            f.mouse_camera_hook = true;
        }
        if l.contains("hook: none for this build (camera selector)") {
            f.first_person_hook = Some(false);
        } else if l.contains("hook: the camera selector at") {
            f.first_person_hook = Some(true);
        }
        if l.contains("mod loaded") {
            if let Some(name) = field(l, "mod_name") {
                if !f.mods_loaded.contains(&name) {
                    f.mods_loaded.push(name);
                }
            }
        }
        if let Some(v) = after(l, "times between presents over ") {
            if let Some(m) = v.split("median ").nth(1) {
                f.present_median_ms = m.split(',').next().map(|s| s.trim().to_string());
            }
        }
    }
    if fg_on && f.camera_record.is_none() {
        f.camera_record = Some(true);
    }
    f
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "console        Xbox Series X\n\
\x1b[2m2026-12-09T14:18:30Z\x1b[0m \x1b[32m INFO\x1b[0m larp::mods: mod loaded \x1b[3mmod_name\x1b[0m=worldsmith path=C:\\x\\worldsmith.dll\n\
2026 INFO larp_gpu::host: host device: selected high-performance adapter adapter=NVIDIA GeForce RTX 5090 vendor=0x10de vram_mb=32187\n\
2026 INFO larp_gpu::host: swap chain: presenting to a window width=3840 height=2160 format=28 tearing=false\n\
2026 INFO larp_gpu::dlssfg: DLSS frame generation: feature made picture=3840x2160 format 28 render=1920x1088 generated_each=2\n\
2026 INFO larp_hle::mousehook: mouse camera: direct 1:1 camera hook installed (LARP_MOUSE_CAMERA=direct)\n\
2026 INFO larp_gpu::host: times between presents over 237 frames: shortest 2.7 ms, median 19.6, 95th percentile 33.6\n";

    #[test]
    fn reads_runner_facts() {
        let f = parse(SAMPLE);
        assert_eq!(f.console.as_deref(), Some("Xbox Series X"));
        assert_eq!(f.adapter.as_deref(), Some("NVIDIA GeForce RTX 5090"));
        assert_eq!(f.swap_chain.as_deref(), Some("3840x2160 DXGI format 28"));
        assert_eq!(f.camera_record, Some(true));
        assert!(f.mouse_camera_hook);
        assert_eq!(f.first_person_hook, None);
        assert_eq!(f.mods_loaded, vec!["worldsmith".to_string()]);
        assert_eq!(f.present_median_ms.as_deref(), Some("19.6"));
    }

    #[test]
    fn missing_camera_record_wins() {
        let text = format!("{SAMPLE}x MVFG: no hook for this build (the title's viewport records): no camera\n");
        let f = parse(&text);
        assert_eq!(f.camera_record, Some(false));
    }

    #[test]
    fn strips_escape_sequences() {
        assert_eq!(strip_ansi("\x1b[2mA\x1b[0mB"), "AB");
    }
}
