//! Makes a picture or a video of a scene. A picture needs nothing else; a video needs FFmpeg.
mod camera;

use camera::Camera;
use serde::Serialize;
use std::collections::HashMap;
use std::io::{BufWriter, ErrorKind, Read, Write};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering::Relaxed};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use strobe_core::{Project, project::library};
use strobe_player::{Kind, Library, Painter, Scene, Shape};
use strobe_sound::{Mix, Take, take};

/// Draws a small red picture and looks whether it is red. An error says what is wrong with the graphics card.
pub fn try_card() -> Result<(), String> {
    let pixels = Camera::new((64, 64))?.take("#ff0000", |_| {})?;
    if pixels.chunks(4).all(|p| p == [255, 0, 0, 255]) { Ok(()) } else { Err("The graphics card draws something else than it is told to".into()) }
}

/// What to make. It owns its scene, so the original can change meanwhile.
pub struct Job {
    pub project: Project,
    pub scene: Scene,
    /// The scene's drawings. None: they are read when the work begins.
    pub art: Option<Library>,
    /// A name ending in .png is a picture of the first frame, anything else a video.
    pub out: PathBuf,
    pub from: u32,
    /// The last frame. None: the scene's.
    pub to: Option<u32>,
    /// None: as wide as the scene.
    pub width: Option<u32>,
    /// Leaves the computer free for other things first.
    pub gentle: bool,
}

struct Plan { first: u32, last: u32, size: (u32, u32), video: bool }

impl Job {
    /// How many frames it will make, or what cannot be done about it.
    pub fn frames(&self) -> Result<u32, String> { self.plan().map(|p| p.last - p.first + 1) }

    /// Works out the frames and the size, and says at once what cannot be done.
    fn plan(&self) -> Result<Plan, String> {
        let video = !self.out.extension().is_some_and(|e| e.eq_ignore_ascii_case("png"));
        let first = self.from.max(1);
        if first > self.scene.length { return Err(format!("The scene has {} frames.", self.scene.length)) }
        let last = if video { self.to.unwrap_or(u32::MAX).min(self.scene.length) } else { first };
        if first > last { return Err("The last frame comes before the first.".into()) }
        Ok(Plan { first, last, size: fit(self.scene.size, self.width, &self.out)?, video })
    }
}

/// The size of a picture in pixels, once it is clear that it can be made.
fn fit(scene: [f32; 2], width: Option<u32>, out: &Path) -> Result<(u32, u32), String> {
    let w = width.unwrap_or(scene[0] as u32);
    if !(1..=LARGEST).contains(&w) { return Err(format!("The width goes from 1 to {LARGEST}.")) }
    let w = w.next_multiple_of(2);
    let h = ((w as f32 * scene[1] / scene[0]).round() as u32).max(1).next_multiple_of(2);
    if h > LARGEST { return Err(format!("That would be {h} high, and {LARGEST} is the most. Make it narrower.")) }
    if out.exists() && !out.is_file() { return Err(format!("{} is not a file.", out.display())) }
    if !folder(out).is_dir() { return Err(format!("There is no folder {}.", folder(out).display())) }
    Ok((w, h))
}

/// Makes a picture of something else than a scene's frame, such as a running game. "size" and "back" are those of its
/// scene, and "paint" gets the size of the picture.
pub fn still(size: [f32; 2], back: &str, out: &Path, paint: impl FnOnce(&mut Painter, f32, f32)) -> Result<(), String> {
    let size = fit(size, None, out)?;
    let pixels = Camera::new(size)?.take(back, |p| paint(p, size.0 as f32, size.1 as f32))?;
    let draft = Draft::new(out);
    picture(&draft.temp, size, &pixels).map_err(|e| format!("{} could not be saved: {e}", out.display()))?;
    draft.finish()
}

/// Several frames in one picture, in rows, each `width` wide with a band above it. "band" draws what stands there, such
/// as the frame's number, with the band's height in pixels. Gives how many are in a row, and how many rows there are.
pub fn sheet(scene: &Scene, art: &Library, frames: &[u32], width: u32, out: &Path, band: &dyn Fn(u32, f32) -> Vec<Shape>) -> Result<(u32, u32), String> {
    const BAND: u32 = 26;
    const GAP: u32 = 4;
    if let Some(f) = frames.iter().find(|f| !(1..=scene.length).contains(*f)) { return Err(format!("There is no frame {f}. The scene has {} frames.", scene.length)) }
    let across = (1..).find(|n| n * n >= frames.len() as u32).unwrap_or(1).max(1);
    let down = (frames.len() as u32).div_ceil(across);
    let (w, _) = fit(scene.size, Some(width), out)?;
    // Only a video needs an even height. Here it would leave a line below the scene.
    let h = ((w as f32 * scene.size[1] / scene.size[0]).round() as u32).max(1);
    let cell = (w, h + BAND);
    let size = (across * (w + GAP) - GAP, down * (cell.1 + GAP) - GAP);
    if size.0.max(size.1) > LARGEST { return Err(format!("That would be {} by {}, and {LARGEST} is the most. Make it narrower, or take fewer frames.", size.0, size.1)) }
    let mut all = [0x3f, 0x3f, 0x46, 0xff].repeat(size.0 as usize * size.1 as usize);
    let mut camera = Camera::new(cell)?;
    for (i, frame) in frames.iter().enumerate() {
        let k = w as f32 / scene.size[0];
        let pixels = camera.take(&scene.background, |p| {
            p.begin([0.0, BAND as f32], k);
            p.scene(scene, *frame, art);
            // Over what the scene has above its edge.
            let high = BAND as f32 / k;
            p.fill(&Shape::new("", Kind::Rect, 0.0, -high, scene.size[0], high).path(), [0.12, 0.14, 0.19, 1.0]);
            for mut s in band(*frame, BAND as f32) {
                s.set_box(s.x / k, s.y / k - high, s.w / k, s.h / k);
                s.width /= k;
                p.shape(&s, art);
            }
        })?;
        let (x, y) = (i as u32 % across * (w + GAP), i as u32 / across * (cell.1 + GAP));
        for (r, row) in pixels.chunks(w as usize * 4).enumerate() { let at = ((y as usize + r) * size.0 as usize + x as usize) * 4; all[at..at + row.len()].copy_from_slice(row); }
    }
    let draft = Draft::new(out);
    picture(&draft.temp, size, &all).map_err(|e| format!("{} could not be saved: {e}", out.display()))?;
    draft.finish()?;
    Ok((across, down))
}

const LARGEST: u32 = 8192;
const CANCELLED: &str = "cancelled";

/// How far an export is, and how to stop it. A copy is the same export.
#[derive(Clone)]
pub struct Export(Arc<Inner>);
struct Inner { out: String, total: u32, done: AtomicU32, cancel: AtomicBool, end: Mutex<Option<Result<(), String>>> }

/// What the window shows. Nothing was exported yet: all empty.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct State {
    pub busy: bool,
    /// Frames drawn, of this many. A video is busy a little longer after the last one.
    pub done: u32,
    pub total: u32,
    /// The file. None after a cancel, because there is none.
    pub out: Option<String>,
    pub error: Option<String>,
}

impl Export {
    /// Starts in the background. Fails at once when the frames, the size or the folder are wrong.
    pub fn start(job: Job) -> Result<Export, String> {
        let plan = job.plan()?;
        let e = Export(Arc::new(Inner { out: job.out.to_string_lossy().into_owned(), total: plan.last - plan.first + 1, done: AtomicU32::new(0), cancel: AtomicBool::new(false), end: Mutex::new(None) }));
        let inner = e.0.clone();
        std::thread::Builder::new().name("strobe-export".into()).spawn(move || {
            if job.gentle { step_back(); }
            let r = catch_unwind(AssertUnwindSafe(|| make(&job, &plan, &inner.done, &inner.cancel))).unwrap_or(Err("The export stopped because of a mistake in Strobe or the graphics card's driver.".into()));
            *inner.end.lock().unwrap_or_else(|e| e.into_inner()) = Some(r);
        }).map_err(|e| format!("The export could not start: {e}"))?;
        Ok(e)
    }

    /// Asks it to stop. It is still busy for a moment, while it cleans up.
    pub fn cancel(&self) { self.0.cancel.store(true, Relaxed); }

    pub fn state(&self) -> State {
        let end = self.0.end.lock().unwrap_or_else(|e| e.into_inner());
        let error = end.as_ref().and_then(|r| r.clone().err());
        let stopped = error.as_deref() == Some(CANCELLED);
        State { busy: end.is_none(), done: self.0.done.load(Relaxed), total: self.0.total, out: (!stopped).then(|| self.0.out.clone()), error: error.filter(|_| !stopped) }
    }
}

/// Does a job and waits for it. Answers with the number of frames.
pub fn export(job: &Job) -> Result<u32, String> {
    let plan = job.plan()?;
    make(job, &plan, &AtomicU32::new(0), &AtomicBool::new(false))?;
    Ok(plan.last - plan.first + 1)
}

fn folder(of: &Path) -> &Path { of.parent().filter(|p| !p.as_os_str().is_empty()).unwrap_or(Path::new(".")) }

/// A file that is still being made, beside its place and hidden. Gone unless it is finished.
struct Draft { temp: PathBuf, out: PathBuf }
impl Draft {
    fn new(out: &Path) -> Self {
        // Through a link, so the file it leads to is replaced and not the link. The ending says the kind of video.
        let out = out.canonicalize().unwrap_or(out.into());
        let part = |p: Option<&std::ffi::OsStr>| p.unwrap_or_default().to_string_lossy().into_owned();
        Draft { temp: folder(&out).join(format!(".{}.{}.tmp.{}", part(out.file_stem()), std::process::id(), part(out.extension()))), out }
    }
    fn finish(&self) -> Result<(), String> { std::fs::rename(&self.temp, &self.out).map_err(|e| format!("{} could not be saved: {e}", self.out.display())) }
}
impl Drop for Draft { fn drop(&mut self) { let _ = std::fs::remove_file(&self.temp); } }

/// FFmpeg, which never outlives the work.
struct Running(Child);
impl Drop for Running { fn drop(&mut self) { let _ = self.0.kill(); let _ = self.0.wait(); } }

fn make(job: &Job, plan: &Plan, done: &AtomicU32, cancel: &AtomicBool) -> Result<(), String> {
    let scene = &job.scene;
    let read;
    let art = match &job.art { Some(a) => a, None => { read = library(&job.project, scene).0; &read } };
    let go = || if cancel.load(Relaxed) { Err(CANCELLED.to_owned()) } else { Ok(()) };
    go()?;
    let draft = Draft::new(&job.out);
    if !plan.video {
        let pixels = Camera::new(plan.size)?.shoot(scene, art, plan.first)?;
        go()?;
        picture(&draft.temp, plan.size, &pixels).map_err(|e| format!("{} could not be saved: {e}", job.out.display()))?;
        draft.finish()?;
        done.store(1, Relaxed);
        return Ok(())
    }
    let words = subtitles(scene, plan.first, plan.last);
    // Captions go beside the video, for sites that take a file, and into it, for players that can turn them on.
    let beside = (!words.is_empty()).then(|| Draft::new(&job.out.with_extension("srt")));
    if let Some(b) = &beside { std::fs::write(&b.temp, words).map_err(|e| format!("{} could not be saved: {e}", b.out.display()))?; }
    let sound = if scene.audio.is_empty() { None } else { Some(Sound::make(job, plan, &go)?) };
    let mut command = ffmpeg(scene, plan, &draft.temp, sound.as_ref().map(|s| s.0.as_path()), beside.as_ref().map(|b| b.temp.as_path()));
    if job.gentle { step_back_too(&mut command); }
    let mut child = Running(command.spawn().map_err(|e| if e.kind() == ErrorKind::NotFound { MISSING.into() } else { format!("FFmpeg could not start: {e}") })?);
    let (mut pipe, mut says) = (child.0.stdin.take().ok_or("FFmpeg takes no pictures.")?, child.0.stderr.take().ok_or("FFmpeg says nothing.")?);
    // Read all along, or FFmpeg would wait for us.
    let says = std::thread::spawn(move || { let mut t = vec![]; let _ = says.read_to_end(&mut t); String::from_utf8_lossy(&t).trim().to_owned() });
    let mut camera = Camera::new(plan.size)?;
    for f in plan.first..=plan.last {
        go()?;
        // FFmpeg says itself what went wrong when it stops early.
        if pipe.write_all(&camera.shoot(scene, art, f)?).is_err() { break }
        done.fetch_add(1, Relaxed);
    }
    drop(pipe);
    let end = loop {
        go()?;
        match child.0.try_wait().map_err(|e| e.to_string())? { Some(end) => break end, None => std::thread::sleep(Duration::from_millis(10)) }
    };
    if !end.success() { return Err(format!("FFmpeg could not make the video. {}", says.join().unwrap_or_default().replace(&*draft.temp.to_string_lossy(), &job.out.to_string_lossy()))) }
    draft.finish()?;
    if let Some(b) = &beside { b.finish()?; }
    Ok(())
}

const MISSING: &str = if cfg!(target_os = "macos") { "Making a video needs FFmpeg, which is not on this computer. Install it with: brew install ffmpeg" }
    else if cfg!(windows) { "Making a video needs FFmpeg, which is not on this computer. Install it with: winget install ffmpeg. Then start Strobe again." }
    else { "Making a video needs FFmpeg, which is not on this computer. Install the package \"ffmpeg\" with your system's software manager." };

/// The scene's sound between two frames as a WAV file, as long as the picture. Gone when it is let go.
struct Sound(PathBuf);
impl Drop for Sound { fn drop(&mut self) { let _ = std::fs::remove_file(&self.0); } }

impl Sound {
    const RATE: u32 = 48_000;

    fn make(job: &Job, plan: &Plan, go: &dyn Fn() -> Result<(), String>) -> Result<Sound, String> {
        static NEXT: AtomicU32 = AtomicU32::new(0);
        // A scene may use a file often.
        let mut read: HashMap<String, Arc<Take>> = HashMap::new();
        let mut load = |src: &str| {
            go()?;
            let take = match read.get(src) {
                Some(t) => t.clone(),
                None => {
                    let bytes = std::fs::read(job.project.info(src)?.0).map_err(|e| format!("{src} could not be read: {e}"))?;
                    let t = Arc::new(take::read(bytes).map_err(|e| format!("{src}: {e}"))?);
                    read.insert(src.into(), t.clone());
                    t
                }
            };
            Ok((take, job.project.tuning(src)?))
        };
        let (mut mix, wrong) = Mix::new(&job.scene, plan.first, &mut load);
        go()?;
        if !wrong.is_empty() { return Err(wrong.join("\n")) }
        let sound = Sound(std::env::temp_dir().join(format!("strobe-{}-{}.wav", std::process::id(), NEXT.fetch_add(1, Relaxed))));
        let why = |e: std::io::Error| format!("The sound could not be saved in {}: {e}", std::env::temp_dir().display());
        let mut wav = take::Wav::new(BufWriter::new(std::fs::File::create(&sound.0).map_err(why)?), Self::RATE).map_err(why)?;
        let mut left = ((plan.last - plan.first + 1) as f64 / job.scene.fps as f64 * Self::RATE as f64).round() as usize;
        let mut part = vec![[0.0; 2]; Self::RATE as usize];
        while left > 0 {
            go()?;
            let n = left.min(part.len());
            mix.fill(&mut part[..n], Self::RATE);
            wav.add(&part[..n]).map_err(why)?;
            left -= n;
        }
        wav.finish().map_err(why)?;
        Ok(sound)
    }
}

/// The command that turns raw pictures into a video with the scene's sound and captions.
fn ffmpeg(scene: &Scene, plan: &Plan, out: &Path, sound: Option<&Path>, words: Option<&Path>) -> Command {
    let mut c = Command::new("ffmpeg");
    c.args(["-v", "error", "-y", "-f", "rawvideo", "-pix_fmt", "rgba", "-s", &format!("{}x{}", plan.size.0, plan.size.1), "-r", &scene.fps.to_string(), "-i", "-"]);
    if let Some(sound) = sound { c.arg("-i").arg(sound); }
    if let Some(words) = words { c.arg("-i").arg(words); }
    c.args(["-map", "0:v"]);
    if sound.is_some() { c.args(["-map", "1:a", "-c:a", "aac", "-b:a", "192k"]); }
    if words.is_some() { c.args(["-map", if sound.is_some() { "2:s" } else { "1:s" }, "-c:s", "mov_text"]); }
    c.args(["-t", &((plan.last - plan.first + 1) as f32 / scene.fps).to_string(), "-c:v", "libx264", "-crf", "16", "-preset", "medium", "-vf", "scale=out_color_matrix=bt709:out_range=tv", "-colorspace", "bt709", "-color_primaries", "bt709", "-color_trc", "bt709", "-pix_fmt", "yuv420p", "-movflags", "+faststart"]);
    c.arg(out).stdin(Stdio::piped()).stdout(Stdio::null()).stderr(Stdio::piped());
    c
}

fn picture(path: &Path, size: (u32, u32), pixels: &[u8]) -> Result<(), Box<dyn std::error::Error>> {
    let mut e = png::Encoder::new(std::io::BufWriter::new(std::fs::File::create(path)?), size.0, size.1);
    e.set_color(png::ColorType::Rgba);
    e.set_depth(png::BitDepth::Eight);
    let mut w = e.write_header()?;
    w.write_image_data(pixels)?;
    Ok(w.finish()?)
}

/// Lets the window go first when the processor is busy. On Linux this is for one thread; elsewhere it would be the whole app.
fn step_back() {
    #[cfg(target_os = "linux")]
    unsafe { libc::setpriority(libc::PRIO_PROCESS, 0, 10); }
}

/// The same for FFmpeg, which uses every core it gets.
fn step_back_too(_c: &mut Command) {
    #[cfg(unix)] {
        use std::os::unix::process::CommandExt;
        // Between fork and exec, where only simple system calls are allowed. This is one.
        unsafe { _c.pre_exec(|| { libc::setpriority(libc::PRIO_PROCESS, 0, 10); Ok(()) }); }
    }
    #[cfg(windows)] {
        use std::os::windows::process::CommandExt;
        // Below normal priority, and no console window.
        _c.creation_flags(0x4000 | 0x0800_0000);
    }
}

/// The captions between two frames as an SRT file, timed from the first.
fn subtitles(scene: &Scene, first: u32, last: u32) -> String {
    let clock = |f: u32| { let ms = ((f - first) as f64 / scene.fps as f64 * 1000.0).round() as u64; format!("{:02}:{:02}:{:02},{:03}", ms / 3_600_000, ms / 60_000 % 60, ms / 1000 % 60, ms % 1000) };
    let ends = scene.captions.iter().skip(1).map(|c| c.at).chain([last + 1]);
    scene.captions.iter().zip(ends).map(|(c, end)| (c.at.max(first), end.min(last + 1), &c.text)).filter(|(a, b, t)| a < b && !t.is_empty())
        .enumerate().map(|(i, (a, b, t))| format!("{}\n{} --> {}\n{t}\n\n", i + 1, clock(a), clock(b))).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use strobe_player::format::Caption;

    #[test]
    fn captions_are_cut_to_the_part_that_is_drawn() {
        let mut s = Scene::new("Test");
        s.captions = [(1, "One"), (25, ""), (37, "Two")].map(|(at, t)| Caption { at, text: t.into() }).to_vec();
        assert_eq!(subtitles(&s, 13, 48), "1\n00:00:00,000 --> 00:00:00,500\nOne\n\n2\n00:00:01,000 --> 00:00:01,500\nTwo\n\n");
    }
}
