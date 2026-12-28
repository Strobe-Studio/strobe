//! One sound that plays. The only place that knows trim, fades, volume, pitch and variation.
use crate::take::Take;
use serde_json::{Map, Value};
use std::sync::Arc;

/// What is set for a sound, in the file beside it. The original is never changed.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tuning {
    /// Seconds of the file. No end: the file's.
    pub start: f64,
    pub end: Option<f64>,
    /// Seconds, as heard.
    pub fade_in: f64,
    pub fade_out: f64,
    pub volume: f64,
    /// In half steps. Higher is also shorter, as on a tape.
    pub pitch: f64,
    /// How much speed and volume differ each time, as a part of 1.
    pub vary: f64,
}

impl Default for Tuning { fn default() -> Self { Tuning { start: 0.0, end: None, fade_in: 0.0, fade_out: 0.0, volume: 1.0, pitch: 0.0, vary: 0.0 } } }

/// What is wrong, and with which field. Empty: with all of it.
#[derive(Clone, Debug, PartialEq)]
pub struct Wrong { pub field: String, pub says: String }
fn wrong<T>(field: &str, says: impl Into<String>) -> Result<T, Wrong> { Err(Wrong { field: field.into(), says: says.into() }) }

/// The fields with the least and the most they can be.
const FIELDS: [(&str, f64, f64); 7] = [("start", 0.0, f64::MAX), ("end", 0.0, f64::MAX), ("fadeIn", 0.0, f64::MAX), ("fadeOut", 0.0, f64::MAX), ("volume", 0.0, 4.0), ("pitch", -24.0, 24.0), ("vary", 0.0, 0.5)];

/// What a sound comes to once everything is taken together. Places are seconds in the file, fades seconds as heard.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Part { pub start: f64, pub end: Option<f64>, pub speed: f64, pub gain: f64, pub fade_in: f64, pub fade_out: f64 }

impl Tuning {
    pub fn from_value(value: &Value) -> Result<Tuning, Wrong> {
        let Value::Object(all) = value else { return wrong("", "This file has no names with a colon and a value, such as volume: 0.8.") };
        let mut t = Tuning::default();
        for (name, v) in all {
            if name == "strobe" {
                if v.as_f64() != Some(1.0) { return wrong(name, format!("strobe is {v}. This version of Strobe reads 1.")) }
                continue
            }
            let Some((_, least, most)) = FIELDS.iter().find(|f| f.0 == name) else { return wrong(name, format!("{name} is not a setting of a sound. There are {}.", FIELDS.map(|f| f.0).join(", "))) };
            let takes = if *most == f64::MAX { "seconds, from 0".into() } else { format!("a number from {least} to {most}") };
            if v.is_null() { return wrong(name, format!("{name} is empty. It takes {takes}.")) }
            let Some(n) = v.as_f64().filter(|n| (*least..=*most).contains(n)) else { return wrong(name, format!("{name} is {v}. It takes {takes}.")) };
            match name.as_str() { "start" => t.start = n, "end" => t.end = Some(n), "fadeIn" => t.fade_in = n, "fadeOut" => t.fade_out = n, "volume" => t.volume = n, "pitch" => t.pitch = n, _ => t.vary = n }
        }
        if let Some(end) = t.end {
            if t.start >= end { return wrong(if all.contains_key("start") { "start" } else { "end" }, format!("start is {} and end is {end}. The start has to come before the end.", t.start)) }
            t.fades_fit(end)?;
        }
        Ok(t)
    }

    /// Only what differs from the original.
    pub fn to_value(&self) -> Value {
        let plain = Tuning::default();
        let mut out = Map::from_iter([("strobe".to_owned(), Value::from(1))]);
        for (name, is, was) in [("start", Some(self.start), Some(plain.start)), ("end", self.end, None), ("fadeIn", Some(self.fade_in), Some(plain.fade_in)), ("fadeOut", Some(self.fade_out), Some(plain.fade_out)), ("volume", Some(self.volume), Some(plain.volume)), ("pitch", Some(self.pitch), Some(plain.pitch)), ("vary", Some(self.vary), Some(plain.vary))] {
            let Some(n) = is.filter(|_| is != was) else { continue };
            // 5.0 is written as 5.
            out.insert(name.into(), if n.fract() == 0.0 && n.abs() < 1e15 { (n as i64).into() } else { n.into() });
        }
        Value::Object(out)
    }

    /// Whether the sound plays as it is.
    pub fn is_plain(&self) -> bool { *self == Tuning::default() }

    /// Whether it goes with a file of this length. The words follow the name of the sound.
    pub fn fits(&self, seconds: f64) -> Result<(), String> {
        if self.start > 0.0 && self.start >= seconds { return Err(format!("start is {}, but the sound is only {seconds:.2} seconds long.", self.start)) }
        self.fades_fit(self.end.unwrap_or(seconds).min(seconds)).map_err(|w| w.says)
    }

    fn fades_fit(&self, end: f64) -> Result<(), Wrong> {
        let (long, fades) = ((end - self.start) / self.rate(), self.fade_in + self.fade_out);
        // A file whose fade is as long as it is, to the hundredth, is meant so.
        if fades > 0.0 && fades > long + 0.01 { return wrong(if self.fade_out > 0.0 { "fadeOut" } else { "fadeIn" }, format!("fadeIn and fadeOut are {fades} seconds together, but only {long:.2} are heard. Make them shorter.")) }
        Ok(())
    }

    fn rate(&self) -> f64 { (self.pitch / 12.0).exp2() }

    /// What speed and volume are multiplied by this time. The same seed gives the same.
    pub fn varied(&self, seed: u64) -> (f64, f32) {
        if self.vary == 0.0 { return (1.0, 1.0) }
        let mut n = Random::new(seed);
        (1.0 - self.vary + 2.0 * self.vary * n.next(), (1.0 - self.vary * n.next()) as f32)
    }

    /// How many seconds are heard of a file that is `file` seconds long, varied by this seed.
    pub fn heard(&self, seed: u64, file: f64) -> f64 {
        let p = self.part(1.0, self.varied(seed).0, 0.0, Some(file));
        (p.end.unwrap_or(file) - p.start).max(0.0) / p.speed
    }

    /// Together with what one use of the sound adds. `skip` is more to leave out at the start, in seconds as heard.
    pub(crate) fn part(&self, volume: f32, speed: f64, skip: f64, file: Option<f64>) -> Part {
        let speed = self.rate() * speed;
        let start = self.start + skip * speed;
        let end = match (self.end, file) { (Some(a), Some(b)) => Some(a.min(b)), (a, b) => a.or(b) };
        // What is left out or varied can make the sound shorter than its fades.
        let less = end.map_or(1.0, |end| ((end - start).max(0.0) / speed / (self.fade_in + self.fade_out).max(f64::MIN_POSITIVE)).min(1.0));
        Part { start, end, speed, gain: self.volume * volume as f64, fade_in: self.fade_in * less, fade_out: self.fade_out * less }
    }
}

/// The shortest time in which a volume changes, in seconds.
const QUICK: f32 = 0.01;

/// How loud the left and the right are. In the middle both are as recorded, and together they are always as loud.
fn sides(pan: f32) -> [f32; 2] {
    if pan == 0.0 { return [1.0; 2] }
    let (right, left) = ((pan.clamp(-1.0, 1.0) + 1.0) * std::f32::consts::FRAC_PI_4).sin_cos();
    [left, right].map(|s| s * std::f32::consts::SQRT_2)
}

/// How a game's code wants one sound. The variation of its tuning comes from `seed`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct How { pub tuning: Tuning, pub volume: f32, pub speed: f64, pub pan: f32, pub repeat: bool, pub seed: u64 }

impl How {
    pub fn voice(self, take: Arc<Take>) -> Voice {
        let (speed, volume) = self.tuning.varied(self.seed);
        // The volume of the voice stays the one that the code knows.
        let tuning = Tuning { volume: self.tuning.volume * volume as f64, ..self.tuning };
        Voice { volume: self.volume, speed: self.speed * speed, pan: self.pan, repeat: self.repeat, ..Voice::new(take, tuning) }
    }
}

/// Numbers from 0 to 1 that look like chance and are the same for the same seed (xorshift).
struct Random(u64);
impl Random {
    fn new(seed: u64) -> Self {
        // Spread first, so that seeds next to each other have nothing in common. Zero would stay zero.
        let x = (seed ^ (seed >> 30)).wrapping_add(0x9e37_79b9_7f4a_7c15).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        Random((x ^ (x >> 27)).max(1))
    }
    fn next(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
}

/// A sound that plays. `volume` and `speed` are multiplied with those of its tuning.
#[derive(Clone, Debug)]
pub struct Voice { pub take: Arc<Take>, pub tuning: Tuning, pub volume: f32, pub speed: f64,
    /// Seconds more to leave out at the start, as heard.
    pub skip: f64,
    /// From -1 for the left to 1 for the right. Whatever it is, the sound is equally loud.
    pub pan: f32,
    /// Round and round until it is told to end. It fades in once, and not out.
    pub repeat: bool,
    /// The volume that it is on its way to.
    aim: Option<f32>,
    /// It was told to end: how much is left, from 1 to 0, and how much of that goes in a second.
    left: Option<(f32, f32)>,
    /// Where it is, in seconds as heard. Once there is a rate, `passed` counts instead.
    from: f64,
    /// How many samples have passed, at this rate. Places are worked out from it and never added up, so it makes no
    /// difference in which pieces it is asked for.
    passed: u64, rate: u32 }

impl Voice {
    pub fn new(take: Arc<Take>, tuning: Tuning) -> Voice { Voice { take, tuning, volume: 1.0, speed: 1.0, skip: 0.0, pan: 0.0, repeat: false, aim: None, left: None, from: 0.0, passed: 0, rate: 0 } }

    /// Goes to another volume, in at most 10 ms, so that it does not click.
    pub fn turn(&mut self, volume: f32) { self.aim = Some(volume); }

    /// Ends in so many seconds, or in 10 ms, so that it does not click. One that is ending already never takes longer for it.
    pub fn end(&mut self, seconds: f32) {
        let (left, goes) = self.left.unwrap_or((1.0, 0.0));
        self.left = Some((left, goes.max(1.0 / seconds.max(QUICK))));
    }

    /// Goes to a place, in seconds as heard from the start of its part.
    pub fn seek(&mut self, seconds: f64) { (self.from, self.passed, self.rate) = (seconds.max(0.0), 0, 0); }

    /// How long it has been heard.
    pub fn heard(&self) -> f64 { if self.rate == 0 { self.from } else { self.passed as f64 / self.rate as f64 } }

    /// Where it is in its file, in seconds.
    pub fn place(&self) -> f64 { let p = self.part(); p.start + self.heard() * p.speed }

    fn part(&self) -> Part { self.tuning.part(self.volume, self.speed, self.skip, Some(self.take.seconds())) }

    /// The first sample of the file that is heard, the one after the last, and how many go by for one at this rate.
    fn span(&self, p: &Part, rate: u32) -> (f64, f64, f64) {
        let own = self.take.rate as f64;
        ((p.start * own).round(), (p.end.unwrap_or(0.0) * own).round(), p.speed * own / rate as f64)
    }

    /// Adds its next samples to what is there.
    pub fn add(&mut self, out: &mut [[f32; 2]], rate: u32) {
        if rate == 0 { return }
        if self.rate != rate { (self.passed, self.rate) = ((self.heard() * rate as f64).round() as u64, rate); }
        let p = self.part();
        let (first, end, step) = self.span(&p, rate);
        let (long, fade_in, fade_out) = ((end - first) / step, p.fade_in * rate as f64, p.fade_out * rate as f64);
        let around = (self.repeat && end > first).then_some((first as usize, end as usize));
        let sides = sides(self.pan);
        for o in out {
            let n = self.passed as f64;
            let mut at = first + n * step;
            if self.left.is_some_and(|l| l.0 <= 0.0) || (at >= end && around.is_none()) { break }
            if at >= end { at = first + (at - first) % (end - first); }
            let mut gain = self.tuning.volume * self.volume as f64;
            // Straight in loudness as people hear it.
            if n < fade_in { gain *= (n / fade_in).powi(2); }
            if !self.repeat && long - n < fade_out { gain *= ((long - n) / fade_out).max(0.0).powi(2); }
            if let Some((left, goes)) = &mut self.left { gain *= (*left as f64).powi(2); *left -= *goes / rate as f32; }
            if let Some(aim) = self.aim {
                let most = 1.0 / QUICK / rate as f32;
                self.volume += (aim - self.volume).clamp(-most, most);
                if self.volume == aim { self.aim = None; }
            }
            let s = self.between(at, around);
            for ((o, s), side) in o.iter_mut().zip(s).zip(sides) { *o += s * side * gain as f32; }
            self.passed += 1;
        }
    }

    /// The sound between two samples: on the cubic curve through the 4 around the place. In one that goes round, `around`
    /// is its part, and behind the end comes the start.
    fn between(&self, at: f64, around: Option<(usize, usize)>) -> [f32; 2] {
        let (i, t) = (at.floor() as usize, at.fract() as f32);
        let f = &self.take.frames;
        let get = |i: usize| f.get(match around { Some((first, end)) if i >= end => first + (i - end) % (end - first), _ => i }).or(f.get(i.min(f.len().saturating_sub(1)))).map_or([0.0; 2], |s| s.map(|x| x as f32 / 32768.0));
        if t == 0.0 { return get(i) }
        let (a, b, c, d) = (get(i.saturating_sub(1)), get(i), get(i + 1), get(i + 2));
        let w = [-t * (t - 1.0) * (t - 2.0) / 6.0, (t + 1.0) * (t - 1.0) * (t - 2.0) / 2.0, -(t + 1.0) * t * (t - 2.0) / 2.0, (t + 1.0) * t * (t - 1.0) / 6.0];
        std::array::from_fn(|k| a[k] * w[0] + b[k] * w[1] + c[k] * w[2] + d[k] * w[3])
    }

    pub fn done(&self) -> bool {
        if self.left.is_some_and(|l| l.0 <= 0.0) { return true }
        let p = self.part();
        if self.repeat { let (first, end, _) = self.span(&p, self.rate.max(1)); return end <= first }
        if self.rate == 0 { return p.end.is_none_or(|end| p.start + self.from * p.speed >= end) }
        let (first, end, step) = self.span(&p, self.rate);
        first + self.passed as f64 * step >= end
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    /// A row of samples that rises by one.
    fn row(n: usize) -> Arc<Take> { Arc::new(Take { rate: 1000, frames: (0..n).map(|i| [i as i16, -(i as i16)]).collect() }) }
    /// Everything that is left of it, as the numbers of the row.
    fn all(v: &mut Voice) -> Vec<f32> {
        let mut out = vec![];
        while !v.done() {
            let mut part = [[0.0; 2]; 1];
            v.add(&mut part, 1000);
            assert_eq!(part[0][0], -part[0][1]);
            out.push(part[0][0] * 32768.0);
        }
        out
    }
    fn tuned(v: Value) -> Tuning { Tuning::from_value(&v).unwrap() }
    fn voice(n: usize, v: Value) -> Voice { Voice::new(row(n), tuned(v)) }

    #[test]
    fn settings_come_back_as_they_were() {
        let v = json!({"strobe": 1, "start": 0.02, "end": 0.58, "fadeIn": 0.1, "fadeOut": 0.12, "volume": 0.8, "pitch": -2, "vary": 0.05});
        assert_eq!(tuned(v.clone()).to_value(), v);
        let t = tuned(json!({"strobe": 1, "fadeIn": 0, "volume": 1.0, "pitch": 0}));
        assert!(t.is_plain() && t.to_value() == json!({"strobe": 1}));
        for (v, field, says) in [(json!({"volume": 4.1}), "volume", "0 to 4"), (json!({"pitch": -25}), "pitch", "-24 to 24"), (json!({"vary": 0.6}), "vary", "0 to 0.5"), (json!({"start": -1}), "start", "from 0"), (json!({"start": 2, "end": 1}), "start", "before the end"), (json!({"end": 0}), "end", "before the end"),
            (json!({"end": 1, "fadeIn": 0.5, "fadeOut": 0.6}), "fadeOut", "only 1.00"), (json!({"end": 1, "pitch": 12, "fadeIn": 0.6}), "fadeIn", "only 0.50"), (json!({"loud": 1}), "loud", "not a setting"), (json!({"volume": "loud"}), "volume", "\"loud\""), (json!({"volume": null}), "volume", "empty"), (json!({"strobe": 2}), "strobe", "reads 1"), (json!([]), "", "colon")] {
            let w = Tuning::from_value(&v).unwrap_err();
            assert!(w.field == field && w.says.contains(says), "{w:?}");
        }
        assert!(tuned(json!({"start": 3})).fits(2.0).is_err() && tuned(json!({"fadeOut": 3})).fits(2.0).is_err() && tuned(json!({"start": 1, "end": 9, "fadeOut": 1})).fits(2.0).is_ok());
    }

    #[test]
    fn a_plain_sound_is_not_changed_and_a_trimmed_one_has_the_right_ends() {
        assert_eq!(all(&mut voice(300, json!({}))), (0..300).map(|i| i as f32).collect::<Vec<_>>());
        let cut = all(&mut voice(300, json!({"start": 0.02, "end": 0.12})));
        assert_eq!((cut.len(), cut[0], cut[99]), (100, 20.0, 119.0));
        let half = all(&mut voice(300, json!({"start": 0.02, "volume": 0.5})));
        assert_eq!((half.len(), half[0]), (280, 10.0));
        let mut skipped = voice(300, json!({"start": 0.02, "pitch": 12}));
        skipped.skip = 0.01;
        assert_eq!(all(&mut skipped)[0], 40.0);
    }

    #[test]
    fn fades_are_square() {
        let flat = Arc::new(Take { rate: 1000, frames: vec![[16384; 2]; 1000] });
        let out = |v: &mut Voice| { let mut o = vec![[0.0; 2]; 1000]; v.add(&mut o, 1000); o.into_iter().map(|s| s[0] * 2.0).collect::<Vec<_>>() };
        let t = tuned(json!({"fadeIn": 0.2, "fadeOut": 0.4}));
        let o = out(&mut Voice::new(flat.clone(), t));
        assert_eq!((o[0], o[100], o[200], o[600], o[800]), (0.0, 0.25, 1.0, 1.0, 0.25));
        assert!(o[999] < 0.0001);
        // Starting inside a fade.
        let mut v = Voice::new(flat, t);
        v.seek(0.8);
        assert_eq!(out(&mut v)[0], 0.25);
    }

    #[test]
    fn higher_is_shorter() {
        let up = all(&mut voice(1000, json!({"pitch": 12})));
        assert_eq!((up.len(), up[0], up[499]), (500, 0.0, 998.0));
        // Between samples, a straight row stays straight.
        let down = all(&mut voice(100, json!({"pitch": -12})));
        assert!(down.len() == 200 && (2..190).all(|i| (down[i] - i as f32 / 2.0).abs() < 0.001), "{down:?}");
    }

    #[test]
    fn going_to_a_place_is_the_same_as_playing_up_to_it() {
        for speed in [1.0, 1.3] {
            let mut v = voice(1000, json!({"start": 0.1, "fadeIn": 0.3, "fadeOut": 0.2}));
            v.speed = speed;
            let whole = all(&mut v.clone());
            for n in [1, 137, 450, 600] {
                v.seek(n as f64 / 1000.0);
                assert_eq!(all(&mut v), whole[n..], "{speed} {n}");
            }
        }
    }

    #[test]
    fn variation_stays_within_its_range() {
        let t = tuned(json!({"vary": 0.2}));
        let all: Vec<_> = (0..500).map(|s| t.varied(s)).collect();
        assert!(all.iter().all(|(s, v)| (0.8..=1.2).contains(s) && (0.8..=1.0).contains(v)));
        assert!(all.iter().any(|a| a.0 < 0.85) && all.iter().any(|a| a.0 > 1.15) && all.iter().any(|a| a.1 < 0.85));
        assert!(all.windows(2).all(|w| w[0] != w[1]));
        assert_eq!(t.varied(7), t.varied(7));
        assert_eq!(Tuning::default().varied(7), (1.0, 1.0));
    }

    #[test]
    fn one_that_goes_round_has_no_seam() {
        let mut v = voice(300, json!({"start": 0.1, "end": 0.2, "fadeOut": 0.05}));
        v.repeat = true;
        let mut out = vec![[0.0; 2]; 250];
        v.add(&mut out, 1000);
        assert_eq!([0, 99, 100, 249].map(|i| (out[i][0] * 32768.0).round()), [100.0, 199.0, 100.0, 149.0]);
        assert!(!v.done());
        // Between the last sample and the first lies what is between them.
        let mut v = voice(100, json!({"pitch": -12}));
        v.repeat = true;
        let mut out = vec![[0.0; 2]; 200];
        v.add(&mut out, 1000);
        assert!((20.0..80.0).contains(&(out[199][0] * 32768.0)), "{}", out[199][0] * 32768.0);
        // Nothing to go round in.
        let mut v = voice(0, json!({}));
        v.repeat = true;
        assert!(v.done());
    }

    #[test]
    fn it_ends_and_turns_without_a_click() {
        let flat = Arc::new(Take { rate: 1000, frames: vec![[16384; 2]; 1000] });
        let how = How { tuning: Tuning::default(), volume: 1.0, speed: 1.0, pan: 0.0, repeat: true, seed: 0 };
        let mut v = how.voice(flat.clone());
        let out = |v: &mut Voice, n: usize| { let mut o = vec![[0.0; 2]; n]; v.add(&mut o, 1000); o.into_iter().map(|s| s[0] * 2.0).collect::<Vec<_>>() };
        v.turn(0.5);
        let o = out(&mut v, 20);
        assert!(o[0] == 1.0 && o[19] == 0.5 && o.windows(2).all(|w| (w[0] - w[1]).abs() < 0.11), "{o:?}");
        v.end(0.1);
        let o = out(&mut v, 200);
        assert!(o[0] == 0.5 && (o[50] - 0.125).abs() < 0.01 && o[110] == 0.0 && v.done(), "{o:?}");
        // Told to end at once while it still fades.
        let mut v = how.voice(flat);
        v.end(5.0);
        out(&mut v, 100);
        v.end(0.0);
        assert!(!v.done());
        out(&mut v, 20);
        assert!(v.done());
    }

    #[test]
    fn a_side_takes_nothing_of_the_loudness() {
        assert_eq!(sides(0.0), [1.0; 2]);
        for pan in [-1.0, -0.3, 0.5, 1.0] { let [l, r] = sides(pan); assert!((l * l + r * r - 2.0).abs() < 1e-5 && (l > r) == (pan < 0.0), "{pan} {l} {r}"); }
        assert!(sides(-1.0)[1].abs() < 1e-6);
    }

    #[test]
    fn a_varied_sound_is_heard_as_long_as_said() {
        let t = tuned(json!({"start": 0.1, "end": 0.9, "pitch": 5, "vary": 0.3}));
        for seed in 0..20 {
            let mut v = How { tuning: t, volume: 0.5, speed: 1.0, pan: 0.0, repeat: false, seed }.voice(row(2000));
            assert_eq!(v.volume, 0.5);
            assert!((all(&mut v).len() as f64 / 1000.0 - t.heard(seed, 2.0)).abs() < 0.002);
        }
    }
}
