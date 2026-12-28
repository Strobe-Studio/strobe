//! Plays a scene's sound files along with its picture, and the sounds that a running game asks for.
use crate::mix::{Mix, Placed, placed};
use crate::take::{self, Take, Takes};
use crate::voice::{How, Tuning, Voice};
use kira::backend::Backend;
use kira::backend::cpal::cpal;
use kira::info::Info;
use kira::sound::{Sound, SoundData};
use kira::{AudioManager, AudioManagerSettings, Decibels, Frame, Tween};
use std::collections::{HashMap, VecDeque};
use std::convert::Infallible;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering::Relaxed};
use std::sync::mpsc::{Receiver, Sender, TryRecvError, channel};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;
use strobe_player::Scene;

/// A sound file as it is now. The stamp changes whenever the file does.
pub struct File { pub path: PathBuf, pub stamp: String, pub tuning: Tuning }

#[cfg(target_os = "linux")]
type Way = crate::out::Out;
#[cfg(not(target_os = "linux"))]
type Way = kira::backend::cpal::CpalBackend;

/// The way out for sound. It is opened when something first plays, and tried again if that fails.
pub struct Speaker<B: Backend = Way> { out: Option<AudioManager<B>>, playing: Option<Handle>, shelf: Shelf, pub muted: bool,
    /// The sounds of a game, beside those of a scene. It is there from the first of them on.
    live: Option<Live>,
    /// The game stands still, and so do its sounds.
    still: bool,
    /// The number of the last sound of a game.
    last: u64,
    /// How many sounds of games there are now, those too that are just fading out.
    voices: Arc<AtomicUsize> }

struct Live { asks: Sender<Ask>, handle: Handle }

/// What a game wants of its sounds.
enum Ask { Start(u64, Voice), Turn(u64, f32), End(u64, f32) }

impl<B: Backend> Default for Speaker<B> {
    fn default() -> Self { Speaker { out: None, playing: None, shelf: Shelf::default(), muted: false, live: None, still: false, last: 0, voices: Arc::default() } }
}

impl Speaker {
    /// Plays the scene's sounds from this frame. "find" says where a file is and what is set for it, or names it and says
    /// what is wrong. What could not play is in the answer; the rest plays. It does not wait for files: one that is not
    /// read yet comes in later, where it would be by then.
    pub fn play(&mut self, find: impl Fn(&str) -> Result<File, String>, scene: &Scene, frame: u32) -> Result<(), String> {
        self.stop();
        if scene.audio.is_empty() { return Ok(()); }
        self.open()?;
        self.start(find, scene, frame)
    }

    /// Opens the way out, if it is not open. Until then a game's sounds go nowhere.
    pub fn open(&mut self) -> Result<(), String> { if self.out.is_none() { self.out = Some(open()?); } Ok(()) }
}

/// The usual output, or else the first one that works.
fn open() -> Result<AudioManager<Way>, String> {
    let why = match AudioManager::<Way>::new(AudioManagerSettings::default()) { Ok(m) => return Ok(m), Err(e) => e };
    for id in cpal::available_hosts() {
        #[cfg(target_os = "linux")]
        let to = Some(id);
        #[cfg(not(target_os = "linux"))]
        let to = {
            use cpal::traits::HostTrait;
            let Some(device) = cpal::host_from_id(id).ok().and_then(|h| h.default_output_device()) else { continue };
            kira::backend::cpal::CpalBackendSettings { device: Some(device), config: None }
        };
        let settings = AudioManagerSettings { backend_settings: to, ..Default::default() };
        if let Ok(m) = AudioManager::new(settings) { return Ok(m); }
    }
    Err(format!("There is no sound: no speakers or headphones could be opened ({why})."))
}

fn volume(muted: bool) -> Decibels { if muted { Decibels::SILENCE } else { Decibels::IDENTITY } }

impl<B: Backend> Speaker<B> {
    fn start(&mut self, find: impl Fn(&str) -> Result<File, String>, scene: &Scene, frame: u32) -> Result<(), String> {
        let Some(out) = &mut self.out else { return Ok(()) };
        out.main_track().set_volume(volume(self.muted), Tween { duration: Duration::ZERO, ..Default::default() });
        let (mut wrong, mut mix, whole) = (vec![], Mix::with_room(scene.audio.len()), Arc::new(scene.clone()));
        let (send, late) = channel();
        for (i, s) in scene.audio.iter().enumerate() {
            let ready = find(&s.src).and_then(|f| {
                let (send, copy, tuning) = (send.clone(), whole.clone(), f.tuning);
                let then = move |take: Arc<Take>| if let Ok(Some(p)) = placed(&copy, i, frame, take, tuning) { let _ = send.send(p); };
                match self.shelf.ask(f.path, f.stamp, Some(Box::new(then))).map_err(|e| format!("{}: {e}", s.src))? { Some(take) => placed(scene, i, frame, take, f.tuning), None => Ok(None) }
            });
            match ready { Ok(p) => p.into_iter().for_each(|p| mix.join(p)), Err(e) => wrong.push(e) }
        }
        // Once whoever reads lets go of its end too, nobody else can come.
        drop(send);
        let mut playing = Playing::new(mix);
        playing.late = Some(late);
        match out.play(playing) { Ok(h) => self.playing = Some(h), Err(e) => wrong.push(e.to_string()) }
        if wrong.is_empty() { Ok(()) } else { Err(format!("Some sound could not play. {}.", wrong.iter().map(|w| w.trim_end_matches('.')).collect::<Vec<_>>().join(". "))) }
    }

    /// Reads files in the background, by path and stamp, so that they are there when they are to play.
    pub fn prepare(&self, files: impl IntoIterator<Item = (PathBuf, String)>) { for (path, stamp) in files { let _ = self.shelf.ask(path, stamp, None); } }

    /// Whether what plays is heard, now and from now on.
    pub fn mute(&mut self, on: bool) {
        self.muted = on;
        if let Some(out) = &mut self.out { out.main_track().set_volume(volume(on), Tween::default()); }
    }

    pub fn stop(&mut self) { if let Some(h) = self.playing.take() { h.stop.store(true, Relaxed); } }

    /// A file if it was read already. If not, it is read now, in the background.
    pub fn take(&self, path: PathBuf, stamp: String) -> Result<Option<Arc<Take>>, String> { self.shelf.ask(path, stamp, None) }

    /// Begins a sound of a game, and gives the number by which it can be changed and ended.
    pub fn start_one(&mut self, take: Arc<Take>, how: How) -> u64 {
        self.last += 1;
        if self.live.is_none() && let Some(out) = &mut self.out {
            out.main_track().set_volume(volume(self.muted), Tween { duration: Duration::ZERO, ..Default::default() });
            let (send, asks) = channel();
            let mut playing = Playing::new(Mix::with_room(64));
            (playing.asks, playing.voices) = (Some(asks), self.voices.clone());
            playing.handle.still.store(self.still, Relaxed);
            if let Ok(handle) = out.play(playing) { self.live = Some(Live { asks: send, handle }); }
        }
        self.ask(Ask::Start(self.last, how.voice(take)));
        self.last
    }

    /// Changes how loud a sound of a game is. Nothing happens to one that is over.
    pub fn change(&mut self, id: u64, volume: f32) { self.ask(Ask::Turn(id, volume)); }

    /// Ends a sound of a game in so many seconds.
    pub fn end(&mut self, id: u64, fade: f32) { self.ask(Ask::End(id, fade)); }

    fn ask(&self, what: Ask) { if let Some(l) = &self.live { let _ = l.asks.send(what); } }

    /// Lets the sounds of a game stand still, or go on from there.
    pub fn pause(&mut self, on: bool) { self.still = on; if let Some(l) = &self.live { l.handle.still.store(on, Relaxed); } }

    /// Ends all sounds of a game.
    pub fn end_all(&mut self) { if let Some(l) = self.live.take() { l.handle.stop.store(true, Relaxed); } }

    /// How many sounds of games there are now, counted where they are played.
    pub fn voices(&self) -> usize { self.voices.load(Relaxed) }

    /// How long the scene's sound has played, in seconds.
    pub fn seconds(&self) -> Option<f64> { self.playing.as_ref().map(|h| f64::from_bits(h.seconds.load(Relaxed))) }
}

// ---- What plays ----

/// How the speaker reaches what plays on the sound's own thread.
#[derive(Clone, Default)]
struct Handle { stop: Arc<AtomicBool>, still: Arc<AtomicBool>,
    /// An f64 as bits.
    seconds: Arc<AtomicU64> }

/// A mix as one sound of kira's.
struct Playing { mix: Mix,
    /// Those whose files were not read yet. None when no more can come.
    late: Option<Receiver<Placed>>,
    /// Where a game asks. With it, this goes on until it is told to stop.
    asks: Option<Receiver<Ask>>,
    /// How many voices it has, as `counted` in the number for all.
    voices: Arc<AtomicUsize>, counted: usize,
    /// From 1 to 0 when it is to stand still, and back.
    flow: f32,
    /// How much is left of a short fade, from 1 to 0, once it is to stop.
    left: Option<f32>,
    handle: Handle }

impl Playing {
    fn new(mix: Mix) -> Playing { Playing { mix, late: None, asks: None, voices: Arc::default(), counted: 0, flow: 1.0, left: None, handle: Handle::default() } }

    fn count(&mut self, now: usize) {
        self.voices.fetch_add(now, Relaxed);
        self.voices.fetch_sub(std::mem::replace(&mut self.counted, now), Relaxed);
    }
}

impl Drop for Playing { fn drop(&mut self) { self.count(0); } }

impl SoundData for Playing {
    type Error = Infallible;
    type Handle = Handle;
    fn into_sound(self) -> Result<(Box<dyn Sound>, Handle), Infallible> { let h = self.handle.clone(); Ok((Box::new(self), h)) }
}

impl Sound for Playing {
    fn on_start_processing(&mut self) {
        if let Some(asks) = &self.asks {
            for ask in asks.try_iter() {
                match ask {
                    Ask::Start(id, voice) => self.mix.begin(id, voice),
                    Ask::Turn(id, volume) => if let Some(v) = self.mix.voice(id) { v.turn(volume); }
                    Ask::End(id, fade) => if let Some(v) = self.mix.voice(id) { v.end(fade); }
                }
            }
            let now = self.mix.sweep();
            self.count(now);
        }
        while let Some(late) = &self.late { match late.try_recv() { Ok(p) => self.mix.join(p), Err(TryRecvError::Empty) => break, Err(TryRecvError::Disconnected) => self.late = None } }
        if self.left.is_none() && self.handle.stop.load(Relaxed) { self.left = Some(1.0); }
        self.handle.seconds.store(self.mix.seconds().to_bits(), Relaxed);
    }

    fn process(&mut self, out: &mut [Frame], dt: f64, _: &Info) {
        let rate = (1.0 / dt).round() as u32;
        let still = self.handle.still.load(Relaxed);
        let mut part = [[0.0; 2]; 128];
        for out in out.chunks_mut(part.len()) {
            if still && self.flow == 0.0 {
                out.fill(Frame::ZERO);
                if self.left.is_some() { self.left = Some(0.0); }
                continue
            }
            let part = &mut part[..out.len()];
            self.mix.fill(part, rate);
            for (o, [l, r]) in out.iter_mut().zip(part) {
                let gain = self.left.map_or(1.0, |g| g * g) * self.flow * self.flow;
                *o = Frame::new(*l * gain, *r * gain);
                // In 10 ms, so that it does not click.
                if let Some(g) = &mut self.left { *g = (*g - 100.0 / rate as f32).max(0.0); }
                self.flow = (self.flow + if still { -100.0 } else { 100.0 } / rate as f32).clamp(0.0, 1.0);
            }
        }
        if self.left == Some(0.0) { self.count(0); }
    }

    fn finished(&self) -> bool { self.left == Some(0.0) || (self.asks.is_none() && self.late.is_none() && self.mix.done()) }
}

// ---- Files ----

type Source = (PathBuf, String);
type Then = Box<dyn FnOnce(Arc<Take>) + Send>;

/// The files that were read, and those that wait for it. A copy is the same shelf.
#[derive(Clone, Default)]
struct Shelf(Arc<Mutex<Files>>);
#[derive(Default)]
struct Files { takes: Takes,
    /// What could not be read, with its stamp then, so that it is not tried again until it changes.
    broken: HashMap<PathBuf, (String, String)>,
    waiting: VecDeque<(Source, Vec<Then>)>, busy: bool }

impl Shelf {
    fn lock(&self) -> MutexGuard<'_, Files> { self.0.lock().unwrap_or_else(|e| e.into_inner()) }

    /// A file if it is there already. If not, it is read on a thread, and then `then` gets it.
    fn ask(&self, path: PathBuf, stamp: String, then: Option<Then>) -> Result<Option<Arc<Take>>, String> {
        let mut f = self.lock();
        if let Some(t) = f.takes.get(&path, &stamp) { return Ok(Some(t)) }
        if let Some((_, says)) = f.broken.get(&path).filter(|b| b.0 == stamp) { return Err(says.clone()) }
        let of = (path, stamp);
        match f.waiting.iter_mut().find(|w| w.0 == of) { Some(w) => w.1.extend(then), None => f.waiting.push_back((of, then.into_iter().collect())) }
        if !f.busy {
            let shelf = self.clone();
            std::thread::Builder::new().name("strobe-sounds".into()).spawn(move || shelf.read()).map_err(|e| format!("this sound could not be read: {e}"))?;
            f.busy = true;
        }
        Ok(None)
    }

    /// Reads all that wait, one after the other. One stays in the row while it is read, so nobody asks for it twice.
    fn read(self) {
        loop {
            let of = { let mut f = self.lock(); match f.waiting.front() { Some(w) => w.0.clone(), None => { f.busy = false; return } } };
            // A reader of files must not take the rest down with it.
            let got = std::fs::read(&of.0).map_err(|e| format!("this sound could not be read: {e}")).and_then(|b| std::panic::catch_unwind(|| take::read(b)).unwrap_or(Err("this sound could not be read: the file is broken".into())));
            let mut f = self.lock();
            let then = f.waiting.pop_front().map(|w| w.1).unwrap_or_default();
            match got {
                Ok(t) => { let t = Arc::new(t); f.broken.remove(&of.0); f.takes.put(of.0, of.1, t.clone()); drop(f); for g in then { g(t.clone()); } }
                Err(e) => { f.broken.insert(of.0, (of.1, e)); }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use kira::backend::mock::{MockBackend, MockBackendSettings};
    use std::path::Path;
    use std::time::Instant;

    const RATE: u32 = 8000;

    /// Two seconds at one height.
    fn folder(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("strobe-{name}-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let mut w = take::Wav::new(std::io::Cursor::new(vec![]), RATE).unwrap();
        w.add(&vec![[0.05; 2]; 2 * RATE as usize]).unwrap();
        std::fs::write(dir.join("a.wav"), w.finish().unwrap().into_inner()).unwrap();
        dir
    }
    fn find(dir: &Path, name: &str) -> Result<File, String> {
        let path = dir.join(name);
        if path.exists() { Ok(File { path, stamp: "1".into(), tuning: Tuning::default() }) } else { Err(format!("{name} does not exist.")) }
    }
    fn mock() -> Speaker<MockBackend> { Speaker { out: Some(AudioManager::new(AudioManagerSettings { backend_settings: MockBackendSettings { sample_rate: RATE }, ..Default::default() }).unwrap()), ..Default::default() } }
    /// Lets the sound's own thread do one piece of its work.
    fn beat(s: &mut Speaker<MockBackend>) { let b = s.out.as_mut().unwrap().backend_mut(); b.on_start_processing(); b.process(); }
    fn wait(until: impl Fn() -> bool) { let t = Instant::now(); while !until() { assert!(t.elapsed() < Duration::from_secs(20)); std::thread::sleep(Duration::from_millis(2)); } }

    /// Needs speakers, so it runs only when asked: cargo test -p strobe-sound -- --ignored --nocapture. Nothing is heard.
    #[test]
    #[ignore]
    fn keeps_time_on_real_speakers() {
        let dir = folder("speakers");
        // Or another file, to try a format.
        let file = std::env::var("STROBE_SOUND").map_or(dir.join("a.wav"), PathBuf::from);
        let mut scene = Scene::new("Test");
        scene.audio = serde_json::from_str(r#"[{"src":"a.wav","at":1}]"#).unwrap();
        let mut s = Speaker { muted: true, ..Default::default() };
        for _ in 0..2 {
            let t = Instant::now();
            s.play(|_| find(Path::new(""), file.to_str().unwrap()), &scene, 1).unwrap();
            let opened = t.elapsed();
            for _ in 0..3 {
                std::thread::sleep(Duration::from_millis(500));
                let (sound, clock) = (s.seconds().unwrap(), (t.elapsed() - opened).as_secs_f64());
                println!("opened in {opened:?}, sound {sound:.3}, clock {clock:.3}");
                assert!((sound - clock).abs() < 0.15);
            }
        }
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn starts_where_the_picture_is_and_names_what_is_missing() {
        let dir = folder("sound");
        std::fs::write(dir.join("bad.wav"), "no sound").unwrap();
        let mut scene = Scene::new("Test");
        scene.audio = serde_json::from_str(r#"[{"src":"a.wav","at":1,"skip":0.25},{"src":"a.wav","at":999},{"src":"gone.mp3","at":1},{"src":"bad.wav","at":1}]"#).unwrap();
        let frame = 1 + scene.fps as u32;
        let mut s = mock();
        s.prepare(["a.wav", "bad.wav"].map(|n| (dir.join(n), "1".into())));
        wait(|| !s.shelf.lock().busy);
        let wrong = s.start(|p| find(&dir, p), &scene, frame).unwrap_err();
        assert!(wrong.contains("gone.mp3") && wrong.contains("bad.wav: this sound could not be read") && !wrong.contains("a.wav"), "{wrong}");
        // One second into the scene, past the part that is left out. The late one waits at its start.
        let (mix, _) = Mix::new(&scene, frame, &mut |p| { let f = find(&dir, p)?; Ok((s.shelf.ask(f.path, f.stamp, None)?.ok_or("not read")?, f.tuning)) });
        assert_eq!(mix.positions(), [1.25, 0.0]);
        for _ in 0..3 { beat(&mut s); }
        assert!(s.seconds().unwrap() > 0.0);
        s.stop();
        assert!(s.seconds().is_none());
        for _ in 0..4 { beat(&mut s); }
        assert_eq!(s.out.as_mut().unwrap().main_track().num_sounds(), 0);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn one_that_is_not_read_yet_comes_in_when_it_is() {
        let dir = folder("late");
        let mut scene = Scene::new("Test");
        scene.audio = serde_json::from_str(r#"[{"src":"a.wav","at":1}]"#).unwrap();
        let mut s = mock();
        // Held back until the picture is a second on.
        let shelf = s.shelf.clone();
        shelf.lock().busy = true;
        s.start(|p| find(&dir, p), &scene, 1).unwrap();
        while s.seconds().unwrap() < 1.0 { beat(&mut s); }
        shelf.clone().read();
        // What is left of its 2 seconds, and not all of them.
        let (from, mut end) = (s.seconds().unwrap(), 0.0);
        while s.out.as_mut().unwrap().main_track().num_sounds() > 0 { beat(&mut s); end = s.seconds().unwrap(); assert!(end < 3.0); }
        assert!(from >= 1.0 && (end - 2.0).abs() < 0.05, "{from} {end}");
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn sounds_of_a_game_begin_change_and_end() {
        let mut s = mock();
        let take = Arc::new(Take { rate: RATE, frames: vec![[3277; 2]; RATE as usize / 2] });
        let how = How { tuning: Tuning::default(), volume: 1.0, speed: 1.0, pan: 0.0, repeat: false, seed: 0 };
        let beats = |s: &mut Speaker<MockBackend>, seconds: f64| for _ in 0..(seconds * RATE as f64 / 128.0).ceil() as usize { beat(s) };
        let round = s.start_one(take.clone(), How { repeat: true, ..how });
        let short = s.start_one(take.clone(), how);
        assert!(round != short);
        beats(&mut s, 0.1);
        assert_eq!(s.voices(), 2);
        // Standing still, nothing passes, and what begins meanwhile waits.
        s.pause(true);
        beats(&mut s, 0.1);
        s.start_one(take.clone(), how);
        beats(&mut s, 3.0);
        assert_eq!(s.voices(), 3);
        s.pause(false);
        beats(&mut s, 1.0);
        assert_eq!(s.voices(), 1);
        s.change(round, 0.2);
        s.end(round, 0.2);
        beats(&mut s, 0.1);
        assert_eq!(s.voices(), 1);
        beats(&mut s, 0.2);
        // One that is over hears nothing more.
        (s.change(round, 1.0), s.end(short, 0.0));
        beats(&mut s, 0.1);
        assert_eq!(s.voices(), 0);
        // All of them, also while they stand still. Then another game begins.
        for still in [false, true] {
            for _ in 0..5 { s.start_one(take.clone(), How { repeat: true, ..how }); }
            beats(&mut s, 0.1);
            s.pause(still);
            beats(&mut s, 0.1);
            assert_eq!(s.voices(), 5);
            s.end_all();
            beats(&mut s, 0.2);
            assert_eq!((s.voices(), s.out.as_mut().unwrap().main_track().num_sounds()), (0, 0));
            s.pause(false);
        }
        // Without speakers there is a number, and nothing to hear.
        let mut none = Speaker::<MockBackend>::default();
        assert!(none.start_one(take, how) > 0 && none.voices() == 0);
    }
}
