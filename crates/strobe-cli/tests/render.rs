//! The sound of a video, through the real command. Without a graphics card or FFmpeg these say so and pass.
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const EXAMPLE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../examples/first-bounce");
const RATE: usize = 48000;

struct Temp(PathBuf);
impl Drop for Temp { fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); } }

/// Renders the example's scene, and says what the command said.
fn render(dir: &Path, more: &[&str]) -> Result<PathBuf, String> {
    let out = dir.join("out.mp4");
    let r = Command::new(env!("CARGO_BIN_EXE_strobe")).arg("render").arg(dir.join("scenes/first-bounce.scene.yaml")).arg(&out).args(["--width", "64"]).args(more).output().unwrap();
    if r.status.success() { Ok(out) } else { Err(String::from_utf8(r.stderr).unwrap()) }
}

/// The loudest of each hundredth of a second.
fn loud(video: &Path) -> Vec<f32> {
    let r = Command::new("ffmpeg").args(["-v", "error", "-i"]).arg(video).args(["-vn", "-ac", "1", "-ar", "48000", "-f", "f32le", "-"]).output().unwrap();
    let all: Vec<f32> = r.stdout.chunks_exact(4).map(|b| f32::from_le_bytes(b.try_into().unwrap())).collect();
    all.chunks(RATE / 100).map(|c| c.iter().fold(0.0, |a, x| x.abs().max(a))).collect()
}

#[test]
fn the_sound_is_as_long_as_the_picture_and_starts_on_its_frame() {
    let dir = Temp(std::env::temp_dir().join(format!("strobe-render-{}", std::process::id())));
    for f in ["strobe.yaml", "scenes/first-bounce.scene.yaml", "audio/bounce.wav"] {
        let to = dir.0.join(f);
        fs::create_dir_all(to.parent().unwrap()).unwrap();
        fs::copy(Path::new(EXAMPLE).join(f), to).unwrap();
    }
    let scene = strobe_core::Project::open(dir.0.to_str().unwrap()).unwrap().scene("scenes/first-bounce.scene.yaml").unwrap().0;
    let video = match render(&dir.0, &[]) {
        Ok(v) => v,
        Err(e) if e.contains("graphics card") || e.contains("needs FFmpeg") => { eprintln!("skipped: {e}"); return }
        Err(e) => panic!("{e}"),
    };
    let all = loud(&video);
    // Frame 13 of 24 a second is half a second in. AAC blurs an edge by a few hundredths.
    let long = scene.length as f32 / scene.fps * 100.0;
    assert!((all.len() as f32 - long).abs() <= 3.0, "{} for {long}", all.len());
    assert!(all[..46].iter().all(|x| *x < 0.01) && all[50..60].iter().all(|x| *x > 0.02), "{all:?}");
    // From the middle of it, and only its start, by the file beside it.
    fs::write(dir.0.join("audio/bounce.wav.yaml"), "strobe: 1\nend: 0.2\n").unwrap();
    let all = loud(&render(&dir.0, &["--from", "14"]).unwrap());
    assert!(all[..14].iter().all(|x| *x > 0.02) && all[20..].iter().all(|x| *x < 0.01), "{all:?}");
    fs::write(dir.0.join("audio/bounce.wav.yaml"), "strobe: 1\nvolume: 9\n").unwrap();
    assert!(render(&dir.0, &[]).unwrap_err().contains("audio/bounce.wav.yaml:2: volume is 9"));
}
