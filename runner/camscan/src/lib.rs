//! Read-only search of a running LarpCity runner (`larp.exe`) for the game's scene camera.
//!
//! `scan` lists every rigid camera or view matrix (and, optionally, bare float triples) whose
//! camera position is within a tolerance of a position sampled in game by the VISE camera
//! sampler. `follow` re-reads only those addresses after the camera has moved and keeps the
//! ones that moved with it. Addresses are only valid for the game session they were found in.

pub mod matrix;
#[cfg(windows)]
pub mod win;

use matrix::{Form, Vec3};
use std::fmt::Write as _;
use std::path::Path;

/// What sits at a candidate address.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum What {
    Matrix(Form),
    /// Three consecutive floats equal to the camera position.
    Vector,
}

impl What {
    pub fn name(self) -> &'static str {
        match self {
            What::Matrix(f) => f.name(),
            What::Vector => "vec3",
        }
    }
    pub fn parse(s: &str) -> Option<What> {
        if s == "vec3" {
            Some(What::Vector)
        } else {
            Form::parse(s).map(What::Matrix)
        }
    }
    pub fn bytes(self) -> usize {
        match self {
            What::Matrix(f) => f.bytes(),
            What::Vector => 12,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Candidate {
    pub address: usize,
    pub what: What,
    /// Camera position read at this address.
    pub position: Vec3,
    /// Camera axes in world space (matrices only).
    pub axes: Option<[Vec3; 3]>,
    /// Region the address was found in: allocation base and kind (image/mapped/private).
    pub allocation_base: usize,
    pub region_kind: &'static str,
}

/// Reads the camera position (and axes) that `what` describes from raw floats.
pub fn interpret(floats: &[f32], what: What) -> Option<(Vec3, Option<[Vec3; 3]>)> {
    match what {
        What::Matrix(form) => matrix::camera(floats, form).map(|(p, a)| (p, Some(a))),
        What::Vector => {
            let v = [*floats.first()?, *floats.get(1)?, *floats.get(2)?];
            v.iter().all(|x| x.is_finite()).then_some((v, None))
        }
    }
}

/// Searches `floats` (the target's memory starting at `base`) for candidates near `target`.
/// Only start indices below `limit` are tested, so overlapping chunks are not counted twice.
pub fn search_floats(floats: &[f32], base: usize, limit: usize, target: Vec3, tol: f32, vectors: bool, out: &mut Vec<(usize, What)>) {
    let end = limit.min(floats.len());
    for i in 0..end {
        let rest = &floats[i..];
        if vectors && rest.len() >= 3 && matrix::distance([rest[0], rest[1], rest[2]], target) <= tol {
            out.push((base + i * 4, What::Vector));
        }
        if rest.len() < 12 || !matrix::first_row_is_unit(rest) {
            continue;
        }
        for form in Form::ALL {
            if rest.len() * 4 < form.bytes() {
                continue;
            }
            if let Some((p, _)) = matrix::camera(rest, form) {
                if matrix::distance(p, target) <= tol {
                    out.push((base + i * 4, What::Matrix(form)));
                }
            }
        }
    }
}

pub struct ScanOptions {
    pub tolerance: f32,
    pub vectors: bool,
    /// Also read write-combined and uncached regions (GPU upload heaps). Slow.
    pub all_memory: bool,
    /// Stop after this many hits.
    pub max_hits: usize,
}

#[derive(Default, Debug)]
pub struct ScanStats {
    pub regions: usize,
    pub bytes: u64,
    pub skipped_regions: usize,
    pub truncated: bool,
}

#[cfg(windows)]
pub fn scan(proc_: &win::Process, target: Vec3, opt: &ScanOptions) -> (Vec<Candidate>, ScanStats) {
    const CHUNK: usize = 16 << 20;
    const OVERLAP: usize = 64;
    let mut stats = ScanStats::default();
    let mut found = Vec::new();
    let mut buf: Vec<f32> = vec![0.0; (CHUNK + OVERLAP) / 4];
    for r in proc_.regions() {
        let unreadable = r.protect & (win::PAGE_NOACCESS | win::PAGE_GUARD) != 0 || r.protect == 0;
        let slow = r.protect & (win::PAGE_NOCACHE | win::PAGE_WRITECOMBINE) != 0;
        if unreadable || (slow && !opt.all_memory) {
            stats.skipped_regions += 1;
            continue;
        }
        stats.regions += 1;
        let mut off = 0usize;
        while off < r.size {
            let want = (r.size - off).min(CHUNK + OVERLAP);
            let bytes = unsafe { std::slice::from_raw_parts_mut(buf.as_mut_ptr() as *mut u8, want) };
            let got = proc_.read(r.base + off, bytes);
            if got >= 12 {
                stats.bytes += got.min(CHUNK) as u64;
                let floats = &buf[..got / 4];
                let mut hits = Vec::new();
                search_floats(floats, r.base + off, CHUNK / 4, target, opt.tolerance, opt.vectors, &mut hits);
                for (address, what) in hits {
                    let i = (address - (r.base + off)) / 4;
                    if let Some((position, axes)) = interpret(&floats[i..], what) {
                        found.push(Candidate { address, what, position, axes, allocation_base: r.allocation_base, region_kind: r.kind_name() });
                    }
                }
                if found.len() >= opt.max_hits {
                    stats.truncated = true;
                    return (found, stats);
                }
            }
            off += CHUNK;
        }
    }
    (found, stats)
}

/// Re-reads each candidate and returns the ones still describing a camera, with fresh values.
#[cfg(windows)]
pub fn reread(proc_: &win::Process, candidates: &[Candidate]) -> Vec<Candidate> {
    let mut out = Vec::new();
    let mut buf = [0f32; 16];
    for c in candidates {
        let bytes = unsafe { std::slice::from_raw_parts_mut(buf.as_mut_ptr() as *mut u8, c.what.bytes()) };
        if proc_.read(c.address, bytes) != c.what.bytes() {
            continue;
        }
        if let Some((position, axes)) = interpret(&buf[..c.what.bytes() / 4], c.what) {
            out.push(Candidate { position, axes, ..c.clone() });
        }
    }
    out
}

/// Keeps candidates within `tol` of `target`.
pub fn keep_near(candidates: Vec<Candidate>, target: Vec3, tol: f32) -> Vec<Candidate> {
    candidates.into_iter().filter(|c| matrix::distance(c.position, target) <= tol).collect()
}

// ---- Candidate files ----

pub fn save(path: &Path, pid: u32, candidates: &[Candidate]) -> std::io::Result<()> {
    let mut s = format!("# larp-camscan candidates; addresses are valid only for this game session\npid {pid}\n");
    for c in candidates {
        let _ = writeln!(s, "{:#x} {} {:#x} {}", c.address, c.what.name(), c.allocation_base, c.region_kind);
    }
    std::fs::write(path, s)
}

pub fn load(path: &Path) -> Result<(u32, Vec<Candidate>), String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let mut pid = None;
    let mut out = Vec::new();
    for line in text.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#')) {
        let f: Vec<&str> = line.split_whitespace().collect();
        if f[0] == "pid" {
            pid = f.get(1).and_then(|p| p.parse().ok());
            continue;
        }
        let hex = |s: &str| usize::from_str_radix(s.trim_start_matches("0x"), 16).ok();
        let (Some(address), Some(what)) = (hex(f[0]), f.get(1).and_then(|w| What::parse(w))) else {
            return Err(format!("bad line in {}: {line}", path.display()));
        };
        let allocation_base = f.get(2).and_then(|s| hex(s)).unwrap_or(0);
        let region_kind = match f.get(3).copied() {
            Some("image") => "image",
            Some("mapped") => "mapped",
            _ => "private",
        };
        out.push(Candidate { address, what, position: [0.0; 3], axes: None, allocation_base, region_kind });
    }
    Ok((pid.ok_or("candidate file has no pid line")?, out))
}

// ---- VISE camera samples ----

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sample {
    pub number: u32,
    pub position: Vec3,
    /// Pitch, roll, yaw in radians, as `GET_GAMEPLAY_CAM_ROT` returns them on build 1.0.2.1.
    pub rotation: Vec3,
    pub fov_deg: f32,
}

impl Sample {
    pub fn forward(&self) -> Vec3 {
        matrix::forward_from_rotation(self.rotation[0], self.rotation[2])
    }
}

fn triple(s: &str, key: &str) -> Option<Vec3> {
    let start = s.find(key)? + key.len();
    let inner = &s[start..s[start..].find(')')? + start];
    let v: Vec<f32> = inner.split(',').filter_map(|x| x.trim().parse().ok()).collect();
    (v.len() == 3).then(|| [v[0], v[1], v[2]])
}

/// Camera samples written by `vise/rifts_camera.luau`, oldest first.
pub fn parse_samples(log: &str) -> Vec<Sample> {
    log.lines()
        .filter_map(|l| {
            let at = l.find("[Rift S] #")?;
            let s = &l[at + "[Rift S] #".len()..];
            let number = s.split_whitespace().next()?.parse().ok()?;
            let fov_deg = s.split("fov_deg=").nth(1)?.trim().parse().ok()?;
            Some(Sample { number, position: triple(s, "position=(")?, rotation: triple(s, "rotation_rad=(")?, fov_deg })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_sampler_lines() {
        let log = "[INFO] hello-asi tick\n[INFO] [Rift S] camera sample requested #1\n\
                   [INFO] [Rift S] #1 position=(-1201.250, 834.500, 31.750) rotation_rad=(-0.100, 0.000, 1.571) fov_deg=50.0\n\
                   [INFO] [Rift S] Yaw 90.0 deg | FOV 50.0 deg\n";
        let s = parse_samples(log);
        assert_eq!(s.len(), 1);
        assert_eq!(s[0].number, 1);
        assert_eq!(s[0].position, [-1201.25, 834.5, 31.75]);
        let f = s[0].forward();
        assert!(f[0] < -0.98 && f[1].abs() < 0.01, "yaw +90 deg faces -X: {f:?}");
    }

    #[test]
    fn finds_each_form_once_and_vectors_on_request() {
        let p = [10.0f32, -20.0, 3.0];
        let mut mem = vec![0.5f32; 64];
        let cam = [1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1., 0., p[0], p[1], p[2], 1.];
        mem[8..24].copy_from_slice(&cam);
        let mut hits = Vec::new();
        search_floats(&mem, 0x1000, mem.len(), p, 0.01, false, &mut hits);
        assert_eq!(hits, vec![(0x1000 + 8 * 4, What::Matrix(Form::parse("row4x4-camera").unwrap()))]);
        hits.clear();
        search_floats(&mem, 0x1000, mem.len(), p, 0.01, true, &mut hits);
        assert!(hits.contains(&(0x1000 + 20 * 4, What::Vector)));
        hits.clear();
        search_floats(&mem, 0x1000, 8, p, 0.01, true, &mut hits);
        assert!(hits.is_empty(), "limit stops before the matrix");
    }
}
