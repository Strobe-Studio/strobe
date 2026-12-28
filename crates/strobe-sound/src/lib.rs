//! Plays a scene's sound files along with its picture.
//!
//! The readers for MP3, OGG, FLAC and WAV are part of the program: nothing has to be installed on the system.
use kira::backend::cpal::{CpalBackend, CpalBackendSettings, cpal};
use kira::backend::Backend;
use kira::sound::streaming::{StreamingSoundData, StreamingSoundHandle};
use kira::sound::FromFileError;
use kira::{AudioManager, AudioManagerSettings, Decibels, StartTime, Tween};
use std::path::PathBuf;
use std::time::Duration;
use strobe_player::Scene;

/// The way out for sound. It is opened when something first plays, and tried again if that fails.
pub struct Speaker<B: Backend = CpalBackend> { out: Option<AudioManager<B>>, playing: Vec<StreamingSoundHandle<FromFileError>>, pub muted: bool }

impl<B: Backend> Default for Speaker<B> {
    fn default() -> Self { Speaker { out: None, playing: vec![], muted: false } }
}

impl Speaker {
    /// Plays the scene's sounds from this frame. "find" says where a file is. What could not play is in the answer; the rest plays.
    pub fn play(&mut self, find: impl Fn(&str) -> Result<PathBuf, String>, scene: &Scene, frame: u32) -> Result<(), String> {
        self.stop();
        if scene.audio.is_empty() { return Ok(()); }
        if self.out.is_none() { self.out = Some(open()?); }
        self.start(find, scene, frame)
    }
}

/// The usual output, or else the first one that works.
fn open() -> Result<AudioManager, String> {
    use cpal::traits::HostTrait;
    let why = match AudioManager::new(AudioManagerSettings::default()) { Ok(m) => return Ok(m), Err(e) => e };
    for id in cpal::available_hosts() {
        let Some(device) = cpal::host_from_id(id).ok().and_then(|h| h.default_output_device()) else { continue };
        let settings = AudioManagerSettings { backend_settings: CpalBackendSettings { device: Some(device), config: None }, ..Default::default() };
        if let Ok(m) = AudioManager::new(settings) { return Ok(m); }
    }
    Err(format!("There is no sound: no speakers or headphones could be opened ({why})."))
}

fn volume(muted: bool) -> Decibels { if muted { Decibels::SILENCE } else { Decibels::IDENTITY } }

impl<B: Backend> Speaker<B> {
    fn start(&mut self, find: impl Fn(&str) -> Result<PathBuf, String>, scene: &Scene, frame: u32) -> Result<(), String> {
        let Some(out) = &mut self.out else { return Ok(()) };
        out.main_track().set_volume(volume(self.muted), Tween { duration: Duration::ZERO, ..Default::default() });
        let mut wrong = vec![];
        for s in &scene.audio {
            // How far into the file the picture is. Below zero, the sound starts later.
            let into = (frame as f64 - s.at as f64) / scene.fps as f64;
            let sound = match find(&s.src).and_then(|p| StreamingSoundData::from_file(p).map_err(|e| e.to_string())) { Ok(d) => d, Err(e) => { wrong.push(format!("{}: {e}", s.src)); continue } };
            let from = into.max(0.0) + s.skip as f64;
            if from >= sound.duration().as_secs_f64() { continue; }
            let sound = sound.start_position(from).start_time(StartTime::Delayed(Duration::from_secs_f64((-into).max(0.0))));
            match out.play(sound) { Ok(h) => self.playing.push(h), Err(e) => wrong.push(format!("{}: {e}", s.src)) }
        }
        if wrong.is_empty() { Ok(()) } else { Err(format!("Some sound could not play. {}", wrong.join(". "))) }
    }

    /// Whether what plays is heard, now and from now on.
    pub fn mute(&mut self, on: bool) {
        self.muted = on;
        if let Some(out) = &mut self.out { out.main_track().set_volume(volume(on), Tween::default()); }
    }

    pub fn stop(&mut self) { for mut h in self.playing.drain(..) { h.stop(Tween::default()); } }

    /// Where each sound is in its file, in seconds.
    pub fn positions(&self) -> Vec<f64> { self.playing.iter().map(|h| h.position()).collect() }
}

#[cfg(test)]
mod tests {
    use super::*;
    use kira::backend::mock::MockBackend;

    /// Two seconds of silence.
    fn wav() -> Vec<u8> {
        let (rate, data) = (8000u32, vec![0u8; 32000]);
        let mut w = b"RIFF".to_vec();
        w.extend((36 + data.len() as u32).to_le_bytes());
        w.extend(b"WAVEfmt ");
        w.extend(16u32.to_le_bytes());
        w.extend([1, 0, 1, 0]);
        w.extend(rate.to_le_bytes());
        w.extend((rate * 2).to_le_bytes());
        w.extend([2, 0, 16, 0]);
        w.extend(b"data");
        w.extend((data.len() as u32).to_le_bytes());
        w.extend(data);
        w
    }

    /// Needs speakers, so it runs only when asked: cargo test -p strobe-sound -- --ignored --nocapture. Nothing is heard.
    #[test]
    #[ignore]
    fn keeps_time_on_real_speakers() {
        let dir = std::env::temp_dir().join(format!("strobe-speakers-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("a.wav"), wav()).unwrap();
        // Or another file, to try a format.
        let file = std::env::var("STROBE_SOUND").map_or(dir.join("a.wav"), PathBuf::from);
        let mut scene = Scene::new("Test");
        scene.audio = serde_json::from_str(r#"[{"src":"a.wav","at":1}]"#).unwrap();
        let mut s = Speaker { muted: true, ..Default::default() };
        for _ in 0..2 {
            let t = std::time::Instant::now();
            s.play(|_| Ok(file.clone()), &scene, 1).unwrap();
            let opened = t.elapsed();
            for _ in 0..3 {
                std::thread::sleep(Duration::from_millis(500));
                let (sound, clock) = (s.positions()[0], (t.elapsed() - opened).as_secs_f64());
                println!("opened in {opened:?}, sound {sound:.3}, clock {clock:.3}");
                assert!((sound - clock).abs() < 0.15);
            }
        }
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn starts_where_the_picture_is_and_names_what_is_missing() {
        let dir = std::env::temp_dir().join(format!("strobe-sound-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("a.wav"), wav()).unwrap();
        let mut scene = Scene::new("Test");
        scene.audio = serde_json::from_str(r#"[{"src":"a.wav","at":1,"skip":0.25},{"src":"a.wav","at":999},{"src":"gone.mp3","at":1}]"#).unwrap();
        let mut s = Speaker::<MockBackend> { out: Some(AudioManager::new(AudioManagerSettings::default()).unwrap()), ..Default::default() };
        let wrong = s.start(|p| Ok(dir.join(p)), &scene, 1 + scene.fps as u32).unwrap_err();
        assert!(wrong.contains("gone.mp3") && !wrong.contains("a.wav"), "{wrong}");
        // One second into the scene, past the part that is left out. The late one waits at its start.
        let at = s.positions();
        assert!((at[0] - 1.25).abs() < 0.01 && at[1] < 0.01, "{at:?}");
        s.stop();
        assert!(s.positions().is_empty());
        std::fs::remove_dir_all(dir).unwrap();
    }
}
