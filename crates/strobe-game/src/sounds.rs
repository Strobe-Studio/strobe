//! The sounds that code and frames ask for: which file is meant, how many there may be at once, and when one is over. It
//! counts in steps and never asks a speaker, so the same game always has the same sounds. Who plays them hears of it at the
//! end of each step.
use crate::words::hint;
use crate::world::{Files, Id, World};
use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use strobe_player::{Action, Scene};

/// How many there are at once, and of one file begun within NEAR seconds.
const MOST: usize = 32;
const SAME: usize = 4;
const NEAR: f64 = 0.05;
/// As loud as a sound can be made.
const LOUD: f64 = 4.0;
const ENDINGS: [&str; 4] = [".wav", ".mp3", ".ogg", ".flac"];

/// What whoever plays the sounds has to do, in this order.
#[derive(Clone, Debug, PartialEq)]
pub enum Sound {
    /// One begins. `path` is its file, and `seed` is where the variation comes from that is set for it.
    Start { number: u32, path: String, volume: f32, pan: f32, speed: f64, repeat: bool, music: bool, seed: u32 },
    Volume { number: u32, volume: f32 },
    /// One ends before its time, in so many seconds. One that has played to its end is not told of.
    End { number: u32, fade: f32 },
}

/// What is asked for.
pub(crate) struct Wish { pub name: String, pub volume: f64, pub pan: f64, pub speed: f64, pub repeat: bool, pub seed: u32,
    /// The clip with which it ends, if it goes round.
    pub clip: Option<Id> }

/// One that plays. `until` is the step in which it is over.
struct One { number: u32, path: String, clip: Option<Id>, music: bool, volume: f64, begun: u64, until: Option<u64> }

pub(crate) struct Sounds {
    /// The file of each name. Looked for once.
    names: Option<HashMap<String, String>>,
    on: Vec<One>, news: Vec<Sound>, last: u32, step: u64,
    /// How loud all are, and the music besides.
    volume: f64, music: f64 }

impl Default for Sounds { fn default() -> Self { Sounds { names: None, on: vec![], news: vec![], last: 0, step: 0, volume: 1.0, music: 1.0 } } }

/// A file's name without its ending, if it is one of a sound.
fn bare(name: &str) -> Option<&str> { ENDINGS.iter().find_map(|e| { let at = name.len().checked_sub(e.len())?; name.get(at..)?.eq_ignore_ascii_case(e).then(|| &name[..at]) }) }

impl Sounds {
    /// What code calls each file: its path in audio/, or else in music/, without its ending.
    fn names(&mut self, files: &mut dyn Files) -> &HashMap<String, String> {
        self.names.get_or_insert_with(|| {
            let (all, mut out) = (files.sounds(), HashMap::new());
            for folder in ["audio/", "music/"] {
                for path in &all { if let Some(name) = path.strip_prefix(folder).and_then(bare) { out.entry(name.to_owned()).or_insert_with(|| path.clone()); } }
            }
            out
        })
    }

    fn find(&mut self, files: &mut dyn Files, name: &str) -> Result<String, String> {
        let names = self.names(files);
        if let Some(path) = names.get(name) { return Ok(path.clone()) }
        // The folder and the ending are no part of its name.
        let word = name.strip_prefix("audio/").or(name.strip_prefix("music/")).unwrap_or(name);
        let word = bare(word).unwrap_or(word);
        let near = if names.contains_key(word) { format!(" Write only \"{word}\".") } else { hint(word, names.keys().map(String::as_str)) };
        Err(format!("There is no sound {name} in audio/ or music/.{near}"))
    }

    fn loud(&self, one: &One) -> f32 { (one.volume * self.volume * if one.music { self.music } else { 1.0 }) as f32 }

    /// A step begins.
    pub fn tick(&mut self) {
        self.step += 1;
        let now = self.step;
        self.on.retain(|o| o.until.is_none_or(|u| u > now));
    }

    fn start(&mut self, files: &mut dyn Files, rate: u32, wish: Wish, music: bool) -> Result<u32, String> {
        let path = self.find(files, &wish.name)?;
        // At another speed, as on a tape.
        let seconds = files.sound(&path, wish.seed)? / wish.speed;
        self.last += 1;
        let one = One { number: self.last, clip: wish.clip.filter(|_| wish.repeat), music, volume: wish.volume.clamp(0.0, LOUD), begun: self.step, until: (!wish.repeat).then(|| self.step + (seconds * rate as f64).ceil().max(1.0) as u64), path: path.clone() };
        // The music is what everybody would miss.
        let near = |o: &&One| !o.music && o.path == path && (self.step - o.begun) as f64 / rate as f64 <= NEAR;
        let mut over = vec![];
        if !music && self.on.iter().filter(near).count() >= SAME { over.extend(self.on.iter().find(near).map(|o| o.number)); }
        if self.on.len() - over.len() >= MOST { over.extend(self.on.iter().find(|o| !o.music && !over.contains(&o.number)).map(|o| o.number)); }
        for number in over { self.end(number, 0.0); }
        self.news.push(Sound::Start { number: one.number, path, volume: self.loud(&one), pan: wish.pan.clamp(-1.0, 1.0) as f32, speed: wish.speed, repeat: wish.repeat, music, seed: wish.seed });
        self.on.push(one);
        Ok(self.last)
    }

    pub fn end(&mut self, number: u32, fade: f64) {
        let Some(at) = self.on.iter().position(|o| o.number == number) else { return };
        self.on.remove(at);
        // Begun in this step, it is never heard.
        if let Some(at) = self.news.iter().position(|n| matches!(n, Sound::Start { number: n, .. } if *n == number)) { self.news.remove(at); return }
        self.news.retain(|n| !matches!(n, Sound::Volume { number: n, .. } if *n == number));
        self.news.push(Sound::End { number, fade: fade as f32 });
    }

    pub fn end_all(&mut self) { while let Some(o) = self.on.first() { self.end(o.number, 0.0); } }

    /// A clip has gone, and what goes round for it ends.
    pub fn leave(&mut self, clip: Id) { while let Some(o) = self.on.iter().find(|o| o.clip == Some(clip)) { self.end(o.number, 0.0); } }

    pub fn turn(&mut self, number: u32, volume: f64) {
        let Some(at) = self.on.iter().position(|o| o.number == number) else { return };
        self.on[at].volume = volume.clamp(0.0, LOUD);
        self.tell(at);
    }

    /// Sets how loud all are, and the music besides.
    pub fn turn_all(&mut self, volume: f64, music: f64) {
        (self.volume, self.music) = (volume.clamp(0.0, LOUD), music.clamp(0.0, LOUD));
        for at in 0..self.on.len() { self.tell(at); }
    }

    /// Tells how loud one is now, once in a step.
    fn tell(&mut self, at: usize) {
        let (of, loud) = (self.on[at].number, self.loud(&self.on[at]));
        for n in &mut self.news { if let Sound::Start { number, volume, .. } | Sound::Volume { number, volume } = n && *number == of { *volume = loud; return } }
        self.news.push(Sound::Volume { number: of, volume: loud });
    }

    pub fn plays(&self, number: u32) -> bool { self.on.iter().any(|o| o.number == number) }
}

impl World {
    /// Begins a sound at the end of this step, and gives its number.
    pub(crate) fn sound(&mut self, wish: Wish) -> Result<u32, String> {
        // Of a clip that has gone, only what ends by itself is heard. The number is one that never plays.
        if wish.repeat && !wish.clip.is_some_and(|c| self.stage.0.contains_key(&c)) { return self.sounds.find(&mut *self.files, &wish.name).map(|_| 0) }
        let rate = self.rate();
        self.sounds.start(&mut *self.files, rate, wish, false)
    }

    /// Another piece of music, or none. The one that plays goes away in so many seconds.
    pub(crate) fn music(&mut self, wish: Option<Wish>, fade: f64) -> Result<u32, String> {
        let before: Vec<u32> = self.sounds.on.iter().filter(|o| o.music).map(|o| o.number).collect();
        let rate = self.rate();
        let new = match wish { Some(w) => self.sounds.start(&mut *self.files, rate, w, true)?, None => 0 };
        for number in before { self.sounds.end(number, fade); }
        Ok(new)
    }

    /// What there is to do for whoever plays the sounds. To be asked at the end of a step, after the last of its code.
    pub fn sounds(&mut self) -> Vec<Sound> { std::mem::take(&mut self.sounds.news) }

    /// The files of the sounds that this scene and the clips it may show ask for on frames and when pressed, and of those
    /// that `words` name, which are what stands as plain text in the code. So they can be read before they are needed.
    pub(crate) fn soon(&mut self, words: &HashSet<String>) -> Vec<String> {
        if self.sounds.names(&mut *self.files).is_empty() { return vec![] }
        let mut called: HashSet<String> = HashSet::new();
        let mut left = vec![self.file().to_owned()];
        left.extend(self.files.clips().into_iter().flatten().filter(|f| words.contains(crate::world::called(f))));
        let mut seen: HashSet<String> = left.iter().cloned().collect();
        while let Some(file) = left.pop() {
            let Ok(scene): Result<Arc<Scene>, _> = self.files.scene(&file) else { continue };
            called.extend(scene.calls.iter().map(|c| &c.action).chain(scene.instances().filter_map(|s| s.press.as_ref())).filter_map(|a| if let Action::Sound(n) = a { Some(n.clone()) } else { None }));
            let maps: Vec<String> = scene.maps().map(str::to_owned).collect();
            let library = (!maps.is_empty()).then(|| self.files.library(&file));
            // Those that stand on a map are not in the scene's file.
            let on_maps: Vec<String> = maps.iter().filter_map(|m| library?.maps.get(m)).flat_map(|m| m.objects.iter().filter_map(|o| o.clip.clone())).collect();
            for clip in scene.clips().chain(on_maps.iter().map(String::as_str)) { if seen.insert(clip.into()) { left.push(clip.into()); } }
        }
        let mut out: Vec<String> = self.sounds.names(&mut *self.files).iter().filter(|(name, _)| words.contains(*name) || called.contains(*name)).map(|(_, path)| path.clone()).collect();
        out.sort();
        // How long they are is asked for when they begin. What is wrong with one is said then.
        for path in &out { let _ = self.files.sound(path, 0); }
        out
    }
}

/// All that stands between two quotes on a line of code, and more.
#[cfg(feature = "quick")]
pub(crate) fn words(code: &str) -> impl Iterator<Item = &str> {
    code.lines().flat_map(|l| ['"', '\'', '`'].into_iter().flat_map(move |q| { let mut parts = l.split(q); parts.next(); let mut parts: Vec<&str> = parts.collect(); parts.pop(); parts }))
}
