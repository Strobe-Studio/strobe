//! A scene's sounds together, worked out from its frames. The same for the speaker, a video and a finished game.
use crate::take::Take;
use crate::voice::{Tuning, Voice};
use std::sync::Arc;
use strobe_player::Scene;

/// One sound of a scene as finished numbers, for whoever plays files without a `Mix`, such as a browser. Places are
/// seconds in the file, all else is seconds as heard.
#[derive(Clone, Debug, PartialEq)]
pub struct Cue { pub src: String,
    /// How long until it starts. 0: it is heard from the beginning, or is in its middle already.
    pub wait: f64,
    /// Where in the file to begin. It is behind `start` when the sound is in its middle.
    pub place: f64,
    /// The part of the file that plays. No end: the file's, whose length was not known.
    pub start: f64,
    pub end: Option<f64>,
    pub speed: f64,
    pub gain: f32,
    /// The gain is t * t, with t from 0 to 1 at `start`, and back to 0 at `end`.
    pub fade_in: f64,
    pub fade_out: f64,
}

/// How a scene uses one of its sounds, seen from a frame.
struct Use { wait: f64, into: f64, skip: f64, speed: f64, volume: f32 }

impl Use {
    /// The variation comes from the file, the place among the scene's sounds and the frame, so two renders are equal.
    fn of(scene: &Scene, i: usize, frame: u32, tuning: &Tuning) -> Use {
        let s = &scene.audio[i];
        let into = (frame.max(1) as f64 - s.at.max(1) as f64) / scene.fps as f64;
        // FNV, which stays the same in every version.
        let seed = s.src.bytes().chain((i as u32).to_le_bytes()).chain(s.at.to_le_bytes()).fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ b as u64).wrapping_mul(0x100_0000_01b3));
        let (speed, volume) = tuning.varied(seed);
        Use { wait: (-into).max(0.0), into: into.max(0.0), skip: s.skip as f64, speed, volume }
    }
}

/// What is to be heard of a scene from this frame on. `about` gives what is set for a file, and its length in seconds
/// if that is known. A file it has no answer for is left out. So are sounds that are over, when their end is known.
pub fn cues(scene: &Scene, frame: u32, about: &mut dyn FnMut(&str) -> Option<(Tuning, Option<f64>)>) -> Vec<Cue> {
    scene.audio.iter().enumerate().filter_map(|(i, s)| {
        let (tuning, long) = about(&s.src)?;
        let u = Use::of(scene, i, frame, &tuning);
        let p = tuning.part(u.volume, u.speed, u.skip, long);
        let place = p.start + u.into * p.speed;
        if p.end.is_some_and(|end| place >= end) { return None }
        Some(Cue { src: s.src.clone(), wait: u.wait, place, start: p.start, end: p.end, speed: p.speed, gain: p.gain as f32, fade_in: p.fade_in, fade_out: p.fade_out })
    }).collect()
}

/// A voice that starts so many seconds after its mix began.
pub(crate) struct Placed { wait: f64, voice: Voice,
    /// Its number when a game began it, or 0.
    #[cfg_attr(not(any(test, feature = "cpal")), allow(dead_code))]
    id: u64 }

/// A sound of a scene, ready to be mixed. None when it is over already.
pub(crate) fn placed(scene: &Scene, i: usize, frame: u32, take: Arc<Take>, tuning: Tuning) -> Result<Option<Placed>, String> {
    tuning.fits(take.seconds()).map_err(|e| format!("{}: {e}", scene.audio[i].src))?;
    let u = Use::of(scene, i, frame, &tuning);
    let mut voice = Voice::new(take, tuning);
    (voice.volume, voice.speed, voice.skip) = (u.volume, u.speed, u.skip);
    voice.seek(u.into);
    Ok((!voice.done()).then_some(Placed { wait: u.wait, voice, id: 0 }))
}

/// Sounds that play together. It is asked for one piece after the other.
#[derive(Default)]
pub struct Mix { voices: Vec<Placed>,
    /// How many samples have passed, at this rate.
    passed: u64, rate: u32 }

impl Mix {
    /// A scene's sounds from this frame. `load` gives a file, or says what is wrong and with which. The rest still plays.
    pub fn new(scene: &Scene, frame: u32, load: &mut dyn FnMut(&str) -> Result<(Arc<Take>, Tuning), String>) -> (Mix, Vec<String>) {
        let (mut mix, mut wrong) = (Mix::default(), vec![]);
        for (i, s) in scene.audio.iter().enumerate() {
            match load(&s.src).and_then(|(take, tuning)| placed(scene, i, frame, take, tuning)) { Ok(p) => mix.voices.extend(p), Err(e) => wrong.push(e) }
        }
        (mix, wrong)
    }

    /// Room for voices that join later, so that nothing has to be asked of the system while it plays.
    #[cfg(any(test, feature = "cpal"))]
    pub(crate) fn with_room(voices: usize) -> Mix { Mix { voices: Vec::with_capacity(voices), ..Mix::default() } }

    /// Lets a voice join, also one that should have begun already: it comes in where it would be by now.
    #[cfg(any(test, feature = "cpal"))]
    pub(crate) fn join(&mut self, mut p: Placed) {
        let late = self.seconds() - p.wait;
        if late > 0.0 { p.voice.seek(p.voice.heard() + late); }
        self.voices.push(p);
    }

    /// A voice begins now.
    #[cfg(any(test, feature = "cpal"))]
    pub(crate) fn begin(&mut self, id: u64, voice: Voice) { self.voices.push(Placed { wait: self.seconds(), voice, id }); }

    /// One that was begun with this number and is not over.
    #[cfg(any(test, feature = "cpal"))]
    pub(crate) fn voice(&mut self, id: u64) -> Option<&mut Voice> { self.voices.iter_mut().find(|p| p.id == id).map(|p| &mut p.voice) }

    /// Lets go of the voices that are over, and says how many are left.
    #[cfg(any(test, feature = "cpal"))]
    pub(crate) fn sweep(&mut self) -> usize { self.voices.retain(|p| !p.voice.done()); self.voices.len() }

    /// How long it has played.
    pub fn seconds(&self) -> f64 { if self.rate == 0 { 0.0 } else { self.passed as f64 / self.rate as f64 } }

    /// Writes the next samples, over whatever is there.
    pub fn fill(&mut self, out: &mut [[f32; 2]], rate: u32) {
        out.fill([0.0; 2]);
        if rate == 0 { return }
        if self.rate != rate { (self.passed, self.rate) = ((self.seconds() * rate as f64).round() as u64, rate); }
        for p in &mut self.voices {
            let starts = (p.wait * rate as f64).round() as u64;
            let from = starts.saturating_sub(self.passed).min(out.len() as u64) as usize;
            if from < out.len() { p.voice.add(&mut out[from..], rate); }
        }
        for x in out.iter_mut().flatten() { *x = soft(*x); }
        self.passed += out.len() as u64;
    }

    /// Whether there is nothing more to hear.
    pub fn done(&self) -> bool { self.voices.iter().all(|p| p.voice.done()) }

    /// Where each sound is in its file, in seconds. One that has not begun is at its start.
    pub fn positions(&self) -> Vec<f64> { self.voices.iter().map(|p| p.voice.place()).collect() }
}

/// Bends what is too loud, so that it does not crackle. What is quiet stays as it is.
fn soft(x: f32) -> f32 { if x.abs() < 0.1 { x } else { x / (1.0 + x.abs().powi(8)).powf(0.125) } }

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{Value, json};

    fn scene(audio: Value) -> Scene { let mut s = Scene::new("Test"); s.audio = serde_json::from_value(audio).unwrap(); s }
    fn flat(rate: u32, n: usize) -> Arc<Take> { Arc::new(Take { rate, frames: vec![[3277; 2]; n] }) }
    fn play(mix: &mut Mix, n: usize, rate: u32) -> Vec<[f32; 2]> { let mut o = vec![[9.0; 2]; n]; mix.fill(&mut o, rate); o }
    const ONE: f32 = 3277.0 / 32768.0;

    #[test]
    fn sounds_start_on_their_sample_and_overlap() {
        let s = scene(json!([{"src":"a","at":1}, {"src":"b","at":13}]));
        let mut load = |_: &str| Ok((flat(48000, 36000), Tuning::default()));
        let (mut mix, wrong) = Mix::new(&s, 1, &mut load);
        assert!(wrong.is_empty());
        let o = play(&mut mix, 61000, 48000);
        assert_eq!([0, 23999, 24000, 35999, 36000, 59999, 60000].map(|i| (o[i][0] / ONE).round()), [1.0, 1.0, 2.0, 2.0, 1.0, 1.0, 0.0]);
        assert!(mix.done());
        // From a frame in the middle: the first is half a second on, and the other begins at once.
        let (mut mix, _) = Mix::new(&s, 13, &mut load);
        assert_eq!(mix.positions(), [0.5, 0.0]);
        assert_eq!([0, 11999, 12000].map(|i| (play(&mut mix, 1, 48000), i).1), [0, 11999, 12000]);
        let (mut mix, _) = Mix::new(&s, 13, &mut load);
        let o = play(&mut mix, 36001, 48000);
        assert_eq!([0, 11999, 12000, 35999, 36000].map(|i| (o[i][1] / ONE).round()), [2.0, 2.0, 1.0, 1.0, 0.0]);
    }

    #[test]
    fn any_pieces_give_the_same() {
        let s = scene(json!([{"src":"a","at":1,"skip":0.01}, {"src":"b","at":2}, {"src":"a","at":3}]));
        let noise = Arc::new(Take { rate: 44100, frames: (0..9000i32).map(|i| [(i * 7919 % 60000 - 30000) as i16, (i * 104729 % 60000 - 30000) as i16]).collect() });
        let t = Tuning { fade_in: 0.05, fade_out: 0.05, pitch: 3.0, vary: 0.1, ..Tuning::default() };
        let mut load = |_: &str| Ok((noise.clone(), t));
        let whole = play(&mut Mix::new(&s, 1, &mut load).0, 14000, 48000);
        for n in [1, 64, 1000] {
            let (mut mix, _) = Mix::new(&s, 1, &mut load);
            assert!((0..14000).step_by(n).flat_map(|at| play(&mut mix, n.min(14000 - at), 48000)).eq(whole.iter().copied()), "{n}");
        }
        assert!(whole.iter().flatten().all(|x| x.abs() <= 1.0) && whole.iter().flatten().any(|x| x.abs() > 0.8));
    }

    #[test]
    fn one_that_comes_late_comes_in_at_the_right_place() {
        let s = scene(json!([{"src":"a","at":1}, {"src":"a","at":3}]));
        let row = Arc::new(Take { rate: 1000, frames: (0..1000).map(|i| [i as i16; 2]).collect() });
        let whole = play(&mut Mix::new(&s, 1, &mut |_| Ok((row.clone(), Tuning::default()))).0, 900, 1000);
        let mut mix = Mix::with_room(2);
        assert!(play(&mut mix, 300, 1000).iter().all(|o| *o == [0.0; 2]));
        for i in 0..2 { mix.join(placed(&s, i, 1, row.clone(), Tuning::default()).unwrap().unwrap()); }
        assert_eq!(play(&mut mix, 600, 1000), whole[300..]);
    }

    #[test]
    fn what_is_wrong_is_said_and_the_rest_plays() {
        let s = scene(json!([{"src":"gone","at":1}, {"src":"short","at":1}, {"src":"a","at":1}]));
        let (mix, wrong) = Mix::new(&s, 1, &mut |src| if src == "gone" { Err("gone does not exist".into()) } else { Ok((flat(1000, 1000), Tuning { start: if src == "short" { 2.0 } else { 0.0 }, ..Tuning::default() })) });
        assert_eq!((mix.voices.len(), wrong.len()), (1, 2));
        assert!(wrong[0] == "gone does not exist" && wrong[1].starts_with("short: start is 2"), "{wrong:?}");
    }

    #[test]
    fn cues_have_the_numbers_of_the_mix() {
        let s = scene(json!([{"src":"a","at":1,"skip":0.1}, {"src":"b","at":25}, {"src":"over","at":1}, {"src":"open","at":1}]));
        let t = Tuning { start: 0.2, end: Some(3.0), fade_out: 0.5, volume: 0.5, pitch: 12.0, vary: 0.0, ..Tuning::default() };
        let got = cues(&s, 13, &mut |src| Some(match src { "over" => (Tuning::default(), Some(0.5)), "open" => (Tuning::default(), None), _ => (t, Some(9.0)) }));
        assert_eq!(got.iter().map(|c| c.src.as_str()).collect::<Vec<_>>(), ["a", "b", "open"]);
        let near = |a: f64, b: f64| (a - b).abs() < 1e-6;
        assert!(got[0].wait == 0.0 && near(got[0].start, 0.4) && near(got[0].place, 1.4) && got[0].end == Some(3.0) && got[0].speed == 2.0 && got[0].gain == 0.5 && got[0].fade_out == 0.5, "{:?}", got[0]);
        assert!(got[1].wait == 0.5 && got[1].place == 0.2 && got[2].end.is_none() && got[2].place == 0.5);
        let (mix, _) = Mix::new(&s, 13, &mut |_| Ok((flat(1000, 9000), t)));
        assert!(near(mix.positions()[0], got[0].place) && near(mix.positions()[1], got[1].place));
    }

    #[test]
    fn loud_places_are_bent_and_quiet_ones_are_not() {
        assert_eq!(soft(0.05), 0.05);
        assert!((soft(0.5) - 0.5).abs() < 0.001 && soft(0.7) > 0.7 * 0.9886 && soft(3.0) <= 1.0 && soft(-3.0) < -0.99);
    }
}
