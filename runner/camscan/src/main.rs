//! larp-camscan: read-only search of the running LarpCity runner for the live scene camera.
//!
//! Usage:
//!   larp-camscan samples                       list camera samples in vise.log
//!   larp-camscan scan   [TARGET] [options]     find matrices at the sampled camera position
//!   larp-camscan follow [TARGET] [options]     keep only candidates that moved to a new sample
//!   larp-camscan show   [options]              print what each saved candidate holds now
//!
//! TARGET is `--sample N` (a `[Rift S] #N` line in vise.log; default: the newest) or
//! `--pos X,Y,Z`. Options: `--tol METRES` (default 0.15), `--vectors` (also bare float triples),
//! `--all-memory` (also GPU upload heaps; slow), `--pid PID` (default: the one larp.exe),
//! `--file PATH` (candidates; default camscan-candidates.txt), `--vise-log PATH`, `--top N`.
//!
//! The game is opened with query and read rights only. Nothing in it is changed.

use larp_camscan::{matrix, Candidate, Sample, ScanOptions};
use std::path::PathBuf;
use std::process::ExitCode;

struct Args {
    command: String,
    sample: Option<u32>,
    pos: Option<matrix::Vec3>,
    tol: f32,
    vectors: bool,
    all_memory: bool,
    pid: Option<u32>,
    file: PathBuf,
    vise_log: PathBuf,
    top: usize,
}

fn default_vise_log() -> PathBuf {
    let base = std::env::var_os("LOCALAPPDATA").map(PathBuf::from).unwrap_or_default();
    base.join("CNF-Larp-Community").join("bin").join("vise.log")
}

fn parse_args() -> Result<Args, String> {
    let mut it = std::env::args().skip(1);
    let mut a = Args {
        command: it.next().unwrap_or_else(|| "help".into()),
        sample: None,
        pos: None,
        tol: 0.15,
        vectors: false,
        all_memory: false,
        pid: None,
        file: PathBuf::from("camscan-candidates.txt"),
        vise_log: default_vise_log(),
        top: 40,
    };
    while let Some(flag) = it.next() {
        let mut value = || it.next().ok_or(format!("{flag} needs a value"));
        match flag.as_str() {
            "--sample" => a.sample = Some(value()?.parse().map_err(|_| "--sample needs a number")?),
            "--pos" => {
                let v: Vec<f32> = value()?.split(',').filter_map(|x| x.trim().parse().ok()).collect();
                if v.len() != 3 {
                    return Err("--pos needs X,Y,Z".into());
                }
                a.pos = Some([v[0], v[1], v[2]]);
            }
            "--tol" => a.tol = value()?.parse().map_err(|_| "--tol needs metres")?,
            "--vectors" => a.vectors = true,
            "--all-memory" => a.all_memory = true,
            "--pid" => a.pid = Some(value()?.parse().map_err(|_| "--pid needs a number")?),
            "--file" => a.file = value()?.into(),
            "--vise-log" => a.vise_log = value()?.into(),
            "--top" => a.top = value()?.parse().map_err(|_| "--top needs a number")?,
            other => return Err(format!("unknown option {other}")),
        }
    }
    Ok(a)
}

fn samples(a: &Args) -> Result<Vec<Sample>, String> {
    let text = std::fs::read_to_string(&a.vise_log).map_err(|e| format!("{}: {e}", a.vise_log.display()))?;
    Ok(larp_camscan::parse_samples(&text))
}

/// The camera position to look for, and the sample it came from (for the forward direction).
fn target(a: &Args) -> Result<(matrix::Vec3, Option<Sample>), String> {
    if let Some(p) = a.pos {
        return Ok((p, None));
    }
    let all = samples(a)?;
    let s = match a.sample {
        Some(n) => all.iter().rev().find(|s| s.number == n).copied().ok_or(format!("no sample #{n} in vise.log"))?,
        None => *all.last().ok_or("no camera samples in vise.log yet: use Rift S VR 0.2 -> Sample game camera")?,
    };
    Ok((s.position, Some(s)))
}

#[cfg(windows)]
fn open(a: &Args) -> Result<larp_camscan::win::Process, String> {
    let pid = match a.pid {
        Some(p) => p,
        None => match larp_camscan::win::find_processes("larp.exe").as_slice() {
            [p] => *p,
            [] => return Err("larp.exe is not running: start the game first".into()),
            many => return Err(format!("several larp.exe processes ({many:?}): pick one with --pid")),
        },
    };
    larp_camscan::win::Process::open_read_only(pid)
}

fn report(list: &[Candidate], target: matrix::Vec3, sample: Option<Sample>, top: usize) {
    let mut sorted: Vec<&Candidate> = list.iter().collect();
    sorted.sort_by(|x, y| matrix::distance(x.position, target).total_cmp(&matrix::distance(y.position, target)));
    println!("{:<18} {:<17} {:>8}  {:<34} {:<13} region", "address", "form", "off (m)", "camera position", "forward");
    for c in sorted.iter().take(top) {
        let p = c.position;
        let fwd = match (c.axes, sample) {
            (Some(ax), Some(s)) => {
                let (axis, deg) = matrix::best_axis(ax, s.forward());
                format!("{axis} {deg:>4.1}°")
            }
            _ => String::new(),
        };
        println!(
            "{:#018x} {:<17} {:>8.3}  ({:>9.3}, {:>9.3}, {:>8.3})  {:<13} {} {:#x}+{:#x}",
            c.address,
            c.what.name(),
            matrix::distance(p, target),
            p[0],
            p[1],
            p[2],
            fwd,
            c.region_kind,
            c.allocation_base,
            c.address - c.allocation_base
        );
    }
    if sorted.len() > top {
        println!("... {} more (use --top)", sorted.len() - top);
    }
}

fn describe(s: &Sample) -> String {
    format!(
        "sample #{} at ({:.3}, {:.3}, {:.3}), yaw {:.1}°, pitch {:.1}°, FOV {:.1}°",
        s.number,
        s.position[0],
        s.position[1],
        s.position[2],
        s.rotation[2].to_degrees(),
        s.rotation[0].to_degrees(),
        s.fov_deg
    )
}

#[cfg(windows)]
fn run(a: &Args) -> Result<(), String> {
    match a.command.as_str() {
        "samples" => {
            let all = samples(a)?;
            if all.is_empty() {
                println!("No camera samples in {} yet.", a.vise_log.display());
            }
            for s in all {
                println!("{}", describe(&s));
            }
        }
        "scan" => {
            let (t, s) = target(a)?;
            let p = open(a)?;
            println!("Scanning larp.exe (pid {}) for cameras within {} m of {}", p.pid, a.tol, s.map(|s| describe(&s)).unwrap_or(format!("{t:?}")));
            let started = std::time::Instant::now();
            let opt = ScanOptions { tolerance: a.tol, vectors: a.vectors, all_memory: a.all_memory, max_hits: 200_000 };
            let (found, stats) = larp_camscan::scan(&p, t, &opt);
            println!(
                "Read {:.2} GB in {} regions ({} skipped) in {:.1} s: {} candidates{}",
                stats.bytes as f64 / 1e9,
                stats.regions,
                stats.skipped_regions,
                started.elapsed().as_secs_f32(),
                found.len(),
                if stats.truncated { " (stopped at the hit limit)" } else { "" }
            );
            report(&found, t, s, a.top);
            larp_camscan::save(&a.file, p.pid, &found).map_err(|e| e.to_string())?;
            println!("Saved to {}. Move the camera, sample again, then run `follow`.", a.file.display());
        }
        "follow" | "show" => {
            let (pid, saved) = larp_camscan::load(&a.file)?;
            let p = larp_camscan::win::Process::open_read_only(a.pid.unwrap_or(pid))
                .map_err(|e| format!("{e}; the candidates are from game session pid {pid}, so scan again if the game restarted"))?;
            let now = larp_camscan::reread(&p, &saved);
            if a.command == "show" {
                let (t, s) = target(a).unwrap_or(([0.0; 3], None));
                println!("{} of {} candidates still hold a camera:", now.len(), saved.len());
                report(&now, t, s, a.top);
                return Ok(());
            }
            let (t, s) = target(a)?;
            let kept = larp_camscan::keep_near(now, t, a.tol);
            println!("{} of {} candidates moved to {}", kept.len(), saved.len(), s.map(|s| describe(&s)).unwrap_or(format!("{t:?}")));
            report(&kept, t, s, a.top);
            larp_camscan::save(&a.file, pid, &kept).map_err(|e| e.to_string())?;
        }
        "fixture" => fixture(),
        _ => {
            println!("{}", include_str!("main.rs").lines().take_while(|l| l.starts_with("//!")).map(|l| l.trim_start_matches("//!").strip_prefix(' ').unwrap_or("")).collect::<Vec<_>>().join("\n"));
        }
    }
    Ok(())
}

/// Test fixture: holds two cameras that follow `move X Y Z` commands on stdin and one decoy
/// that stays put, and prints their addresses. Used by tests/fixture.rs.
#[cfg(windows)]
fn fixture() {
    use std::io::BufRead;
    fn camera_at(p: matrix::Vec3, yaw: f32) -> ([f32; 16], [f32; 12]) {
        let (s, c) = yaw.sin_cos();
        let axes = [[c, s, 0.0], [0.0, 0.0, 1.0], [s, -c, 0.0]]; // right, up, back (Z up)
        let mut cam = [0f32; 16];
        for i in 0..3 {
            cam[i * 4..i * 4 + 3].copy_from_slice(&axes[i]);
        }
        cam[12..15].copy_from_slice(&p);
        cam[15] = 1.0;
        let mut view = [0f32; 12];
        for i in 0..3 {
            view[i * 4..i * 4 + 3].copy_from_slice(&axes[i]);
            view[i * 4 + 3] = -(axes[i][0] * p[0] + axes[i][1] * p[1] + axes[i][2] * p[2]);
        }
        (cam, view)
    }
    let mut mem = vec![0.25f32; 4096].into_boxed_slice();
    let start = [512.5f32, -1024.25, 40.0];
    let (cam, view) = camera_at(start, 0.4);
    mem[100..116].copy_from_slice(&cam);
    mem[200..212].copy_from_slice(&view);
    mem[300..316].copy_from_slice(&cam); // decoy: never updated
    let base = mem.as_ptr() as usize;
    println!("row4x4-camera {:#x}", base + 100 * 4);
    println!("col3x4-view {:#x}", base + 200 * 4);
    println!("decoy {:#x}", base + 300 * 4);
    println!("ready");
    for line in std::io::stdin().lock().lines().map_while(Result::ok) {
        let v: Vec<f32> = line.split_whitespace().skip(1).filter_map(|x| x.parse().ok()).collect();
        if line.starts_with("move") && v.len() == 3 {
            let (cam, view) = camera_at([v[0], v[1], v[2]], 1.1);
            mem[100..116].copy_from_slice(&cam);
            mem[200..212].copy_from_slice(&view);
            println!("moved");
        } else {
            break;
        }
        std::hint::black_box(&mem);
    }
    std::hint::black_box(&mem);
}

fn main() -> ExitCode {
    #[cfg(not(windows))]
    {
        eprintln!("larp-camscan reads a running larp.exe and only works on Windows.");
        return ExitCode::FAILURE;
    }
    #[cfg(windows)]
    {
        match parse_args().and_then(|a| run(&a)) {
            Ok(()) => ExitCode::SUCCESS,
            Err(e) => {
                eprintln!("error: {e}");
                ExitCode::FAILURE
            }
        }
    }
}
