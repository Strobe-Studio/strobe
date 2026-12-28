//! Pictures and videos: strobe render, and the tools picture and export.
use serde_json::{Value, json};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};
use strobe_core::{Project, project::library, scene_text};
use strobe_export::{Export, Job, export, sheet};
use strobe_player::Scene;
use crate::tools::{Answer, Wrong};

/// Draws frames first to last (from 1) into a video or picture. The name's ending decides which.
pub fn render(path: &str, out: &str, from: u32, to: Option<u32>, width: Option<u32>) -> Result<Answer, String> {
    let project = crate::around(Path::new(path))?;
    let scene = scene_text::read(path, &std::fs::read_to_string(path).map_err(|e| format!("{path}: {e}"))?)?;
    let (art, problems) = library(&project, &scene);
    for p in problems { crate::out::complain(&p); }
    let started = Instant::now();
    let frames = export(&Job { project, scene, art: Some(art), out: out.into(), from, to, width, gentle: false })?;
    // A picture has nothing to tell, as always.
    let text = if is_picture(Path::new(out)) { String::new() } else { format!("{frames} frames in {:.1}s", started.elapsed().as_secs_f32()) };
    Ok(Answer { text, ..done(frames, Path::new(out), started, &[]) })
}

fn is_picture(out: &Path) -> bool { out.extension().is_some_and(|e| e.eq_ignore_ascii_case("png")) }

/// What to say about a file that is there now.
fn done(frames: u32, out: &Path, started: Instant, problems: &[String]) -> Answer {
    let seconds = started.elapsed().as_secs_f32();
    let mut text = if is_picture(out) { format!("The picture is {}.", out.display()) } else { format!("{frames} frames in {seconds:.1}s: {}", out.display()) };
    for p in problems { text += &format!("\nLeft out: {p}"); }
    Answer { text, data: Some(json!({ "out": out, "frames": frames, "seconds": seconds, "problems": problems })), pictures: if is_picture(out) { vec![out.into()] } else { vec![] }, ..Answer::default() }
}

/// "11-16", "1, 5, 9" or both, as numbers.
fn frames(text: &str) -> Result<Vec<u32>, Wrong> {
    let bad = || Wrong::written(format!("frames is \"{text}\"."), "Write one, 13, or several, 11-16 or 1,5,9.");
    let number = |t: &str| t.trim().parse::<u32>().ok().filter(|n| *n > 0).ok_or_else(bad);
    let mut out = vec![];
    for part in text.split(',') {
        match part.split_once('-') {
            None => out.push(number(part)?),
            Some((a, b)) => { let (a, b) = (number(a)?, number(b)?); if a > b { return Err(bad()) } if b - a >= MOST { return Err(too_many()) } out.extend(a..=b); }
        }
    }
    if out.len() > MOST as usize { Err(too_many()) } else { Ok(out) }
}
const MOST: u32 = 100;
fn too_many() -> Wrong { Wrong::written(format!("A picture shows at most {MOST} frames."), "Take every second or third one, such as 1,3,5.") }

/// Where a picture goes that nobody gave a place: the system's folder for things that need not stay.
fn somewhere(scene: &Scene, what: &str) -> PathBuf {
    let name = strobe_core::project::slug(&scene.name).unwrap_or("scene".into());
    let what: String = what.chars().map(|c| if c.is_ascii_digit() { c } else { '-' }).take(40).collect();
    std::env::temp_dir().join(format!("strobe-{name}-{what}-{}.png", std::process::id()))
}

/// One frame, or several in rows with their numbers.
pub fn picture(project: &Project, scene: Scene, which: &str, width: Option<u32>, out: Option<&str>) -> Result<Answer, Wrong> {
    let list = frames(which)?;
    if let Some(f) = list.iter().find(|f| **f > scene.length) { return Err(Wrong::new("no-frame", format!("There is no frame {f}. The scene has {}.", scene.length), None)) }
    let out = out.map_or_else(|| somewhere(&scene, which), PathBuf::from);
    if !is_picture(&out) { return Err(Wrong::written(format!("{} is not the name of a picture.", out.display()), "It has to end in .png. strobe export makes videos.")) }
    let (art, problems) = library(project, &scene);
    let mut says = scene.name.clone();
    if let [one] = list[..] {
        let width = width.unwrap_or(scene.size[0].clamp(1.0, 1280.0) as u32);
        export(&Job { project: project.clone(), scene, art: Some(art), out: out.clone(), from: one, to: None, width: Some(width), gentle: false })?;
        says = format!("Frame {one} of {says}: {}", out.display());
    } else {
        let number = |f: u32, high: f32| { let mut s = vec![]; crate::flash::letters(&f.to_string(), [8.0, (high - 12.0) / 2.0], 2.0, "#ffffff", "number", &mut s); s };
        let (across, down) = sheet(&scene, &art, &list, width.unwrap_or(320), &out, &number)?;
        says = format!("Frames {which} of {says}, {across} in a row and {down} down: {}", out.display());
    }
    for p in &problems { says += &format!("\nLeft out: {p}"); }
    Ok(Answer { text: says, data: Some(json!({ "out": out, "frames": list, "problems": problems })), pictures: vec![out], ..Answer::default() })
}

/// Tells the process that makes an export for another one where to write how far it is.
const LOG: &str = "STROBE_EXPORT_LOG";

/// A picture or a video, at once or in a process of its own.
pub fn export_scene(project: &Project, path: &str, input: &Value) -> Result<Answer, Wrong> {
    let log = std::env::var_os(LOG).map(PathBuf::from);
    let result = export_now(project, path, input, log.as_deref());
    // Whoever started this process hears of it only there.
    if let (Some(log), Err(e)) = (&log, &result) { note(log, &e.to_string()); }
    result
}

fn note(log: &Path, line: &str) { let _ = std::fs::OpenOptions::new().create(true).append(true).open(log).and_then(|mut f| writeln!(f, "{line}")); }

fn export_now(project: &Project, path: &str, input: &Value, log: Option<&Path>) -> Result<Answer, Wrong> {
    let number = |n: &str| input[n].as_u64().map(|n| n as u32);
    let (scene, _) = project.scene(path)?;
    let out = std::path::absolute(input["out"].as_str().unwrap_or_default()).map_err(|e| e.to_string())?;
    let usual = || strobe_core::Settings::open(&strobe_core::settings::Home::here(), Some(project)).get("export.width").ok().and_then(|g| g.value.as_u64()).map(|n| n as u32);
    let mut job = Job { project: project.clone(), scene, art: None, out: out.clone(), from: number("from").unwrap_or(1), to: number("to"), width: number("width").or_else(usual), gentle: log.is_some() };
    let total = job.frames()?;
    if input["wait"] == false && log.is_none() { return start(project, path, input, &out, total, job.width) }
    let started = Instant::now();
    let (art, problems) = library(project, &job.scene);
    job.art = Some(art);
    let Some(log) = log else { let frames = export(&job)?; return Ok(done(frames, &out, started, &problems)) };
    for p in &problems { note(log, &format!("Left out: {p}")); }
    let (work, mut told) = (Export::start(job)?, 0);
    loop {
        let s = work.state();
        if !s.busy { if let Some(e) = s.error { return Err(e.into()) } break }
        // At most a line for each hundredth, however long it takes.
        if s.done * 100 / total.max(1) > told { told = s.done * 100 / total.max(1); note(log, &format!("{} of {total} frames", s.done)); }
        std::thread::sleep(Duration::from_millis(250));
    }
    note(log, "done");
    Ok(done(total, &out, started, &problems))
}

/// Starts this same command again, to do the work after we have answered.
fn start(project: &Project, path: &str, input: &Value, out: &Path, total: u32, width: Option<u32>) -> Result<Answer, Wrong> {
    let mut log = out.as_os_str().to_owned();
    log.push(".log");
    let log = PathBuf::from(log);
    let why = |e: std::io::Error| Wrong::from(format!("The export could not start: {e}"));
    // What an earlier one said must not be taken for this one's.
    std::fs::write(&log, format!("0 of {total} frames\n")).map_err(why)?;
    let mut task = input.clone();
    (task["path"], task["out"], task["wait"], task["width"]) = (path.into(), json!(out), true.into(), json!(width));
    let mut c = Command::new(std::env::current_exe().map_err(why)?);
    c.args(["do", "export", &task.to_string(), "--project"]).arg(project.root()).env(LOG, &log).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
    // It goes on when the terminal that asked for it is closed.
    #[cfg(unix)] { use std::os::unix::process::CommandExt; c.process_group(0); }
    #[cfg(windows)] { use std::os::windows::process::CommandExt; c.creation_flags(0x0800_0000); }
    let mut child = c.spawn().map_err(why)?;
    // Where we go on running, somebody has to take note of its end.
    std::thread::spawn(move || child.wait());
    Ok(Answer { text: format!("Started: {total} frames into {}. How far it is stands in the last line of {}, and at the end \"done\".", out.display(), log.display()), data: Some(json!({ "out": out, "log": log, "frames": total, "started": true })), ..Answer::default() })
}
