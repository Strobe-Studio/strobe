//! Plays a script: a game as fast as the computer can, without a screen and without sound. The same script gives the same
//! report every time, so nothing in it comes from the clock, but for a game that is stopped because it takes too long.
use crate::{Wrong, open_with};
use serde::Serialize;
use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};
use strobe_core::script::{self, Is, Script, Step, Term, Test, What};
use strobe_core::{Live, Project};
use strobe_game::quick::{Game, Halt, Kind, Out, Start};
use strobe_game::{Files, Finger, Input, Key, News, Sound, Value, World};

/// What happened. It went well when nothing failed and no code had an error.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Report {
    pub ok: bool,
    /// Steps of the game, and the seconds that these are for the player.
    pub steps: u32, pub seconds: f64,
    pub failed: Vec<Failed>,
    /// Mistakes in the code. The first one ends the play.
    pub errors: Vec<Wrong>,
    pub console: Vec<Line>, pub said: Vec<Said>, pub pictures: Vec<String>,
    /// Nobody hears them. They are only written down.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub sounds: Vec<Heard>,
    /// The tiles that are coloured at the end.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub marks: Vec<Marked>,
    /// The game could be opened.
    #[serde(skip)]
    pub started: bool }

/// A step of the script, from 1, that did not go as it should, with its line.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Failed { pub step: u32, pub line: u32, pub says: String }

/// What a `say` in the script gave.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Said { pub step: u32, pub line: u32, pub what: String, pub value: Value }

/// A line of the console, with the step of the game in which it came.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Line { pub step: u32, pub kind: &'static str, pub path: String, pub line: u32, pub column: u32, pub says: String }

/// A sound that would be heard: its file, the step in which it began, and how. `ended` is the step in which it was ended
/// before its time.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Heard { pub step: u32, pub path: String, pub volume: f32, pub pan: f32, pub speed: f64,
    #[serde(rename = "loop")]
    pub repeat: bool,
    pub music: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ended: Option<u32>,
    #[serde(skip)]
    number: u32 }

/// Tiles that code has coloured: the map, the name of the mark and how many cells it has.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Marked { pub map: String, pub name: String, pub cells: usize }

/// Draws what is seen into a .png.
pub type Draw<'a> = &'a mut dyn FnMut(&mut World, &Path) -> Result<(), String>;

/// What a play needs besides the script.
pub struct With<'a> {
    pub draw: Draw<'a>,
    /// The folder of the script, where its pictures go when their path does not say another place.
    pub beside: &'a Path,
    /// How long it may take in real time.
    pub most: Duration,
    /// Where chance begins, whatever the script says. It is 1 when that says nothing either.
    pub seed: Option<u32>,
    /// Another thread may stop it with this.
    pub halt: Halt }

/// Numbers are the same when they are this near.
const NEAR: f64 = 0.001;

/// Reads a script and plays it. `path` is what to call it, and is empty for one that is no file. Gives the scene as well.
pub fn play_text(project: &Project, path: &str, text: Result<String, String>, with: With) -> (String, Report) {
    let wrong = |line, says| Wrong { path: path.into(), line, column: 0, says };
    let read = text.map_err(|e| vec![wrong(0, e)]).and_then(|t| script::read(&t, &project.list(usize::MAX)).map_err(|f| f.into_iter().map(|f| wrong(if path.is_empty() { 0 } else { f.line }, f.says)).collect()));
    match read {
        Ok(s) => { let r = play(project, &s, with); (s.scene, r) }
        Err(errors) => (String::new(), Report { errors, ..Report::default() }),
    }
}

/// Plays a script from its beginning. A failed `expect` is noted and the play goes on. Any other failure ends it, since
/// what follows would only tell of the same thing again.
pub fn play(project: &Project, script: &Script, with: With) -> Report {
    let mut out = Report::default();
    let mut files = Live::new(project.clone());
    let kept = files.again();
    let start = Start { data: script.data.clone(), seed: with.seed.or(script.seed).or(Some(1)), halt: with.halt.clone() };
    let stem = format!("scenes/{}", script.scene);
    let scene = files.find(&stem, "scene").unwrap_or(stem);
    let mut game = match open_with(project, files, &scene, start) {
        Ok(g) => g,
        Err(wrong) => { out.errors = wrong; return out }
    };
    out.started = true;
    let mut p = Player { game: &mut game, out, held: vec![], at: [0.0; 2], began: Instant::now(), most: with.most, halt: with.halt };
    for (n, step) in (1..).zip(&script.steps) {
        let says = match p.run(step, with.draw, with.beside, n) { Ok(()) => continue, Err(End::Code) => break, Err(End::Says(says)) => says };
        p.out.failed.push(Failed { step: n, line: step.line, says });
        if !matches!(step.what, What::Expect(_)) || p.is_late() { break }
    }
    let Player { mut out, .. } = p;
    // What the last step brought up is told only in the next one.
    let last = game.world().news().into_iter().filter_map(|n| if let News::Trouble(says) = n { Some(Wrong { path: String::new(), line: 0, column: 0, says }) } else { None });
    out.errors.extend(last);
    out.marks = game.world().marks().into_iter().map(|(map, name, cells)| Marked { map, name, cells }).collect();
    // What could not be drawn is no mistake of the code.
    if !out.pictures.is_empty() { out.console.extend(kept.problems().into_iter().map(|says| Line { step: out.steps, kind: "warn", path: String::new(), line: 0, column: 0, says })); }
    out.seconds = seconds(out.steps);
    out.ok = out.failed.is_empty() && out.errors.is_empty();
    out
}

fn seconds(steps: u32) -> f64 { steps as f64 / crate::open::RATE as f64 }

/// Why a step of the script did not end well: an error in the game's code, or what to say.
enum End { Code, Says(String) }

struct Player<'a> { game: &'a mut Game, out: Report,
    /// The keys that are down.
    held: Vec<Key>,
    /// Where the mouse is.
    at: [f32; 2],
    began: Instant, most: Duration, halt: Halt }

impl Player<'_> {
    fn is_late(&self) -> bool { self.began.elapsed() >= self.most || self.halt.load(Ordering::Relaxed) }

    fn run(&mut self, step: &Step, draw: Draw, beside: &Path, number: u32) -> Result<(), End> {
        match &step.what {
            What::Wait(n) => for _ in 0..*n { self.hold(&[])?; },
            What::Hold(keys, n) => for _ in 0..*n { self.hold(keys)?; },
            What::Press(names) => return self.press(names),
            What::PressAt(p) => { self.mouse(&[(*p, false), (*p, true)])?; self.mouse(&[])?; self.mouse(&[(*p, false)])?; }
            What::Drag([a, b], n) => {
                self.mouse(&[(*a, false), (*a, true)])?;
                for i in 1..=*n { let part = i as f32 / *n as f32; self.mouse(&[([0, 1].map(|k| a[k] + (b[k] - a[k]) * part), true)])?; }
                self.mouse(&[(*b, false)])?;
            }
            What::Tap(key) => {
                // One that is still held has to be let go first.
                if self.held.contains(key) { self.hold(&[])?; }
                for _ in 0..2 { self.hold(&[*key])?; }
                self.hold(&[])?;
            }
            What::Type(text) => for c in text.chars() {
                // Down and up within the step, so the same letter can follow.
                let name = if c == ' ' { "space".into() } else { c.to_lowercase().to_string() };
                let key: Vec<Key> = Key::parse(&name).into_iter().collect();
                let mut keys_up = std::mem::take(&mut self.held);
                for k in &key { if !keys_up.contains(k) { keys_up.push(*k); } }
                self.step(Input { keys_down: key, keys_up, typed: c.into(), ..Default::default() })?;
            },
            What::Until(test, most) => return self.until(test, *most),
            What::Expect(test) => if let Some(is) = self.compare(test).map_err(|e| End::Says(format!("expect {}   {e}", test.text)))? { return Err(End::Says(format!("expect {}   {is}", test.text))) },
            What::Say(what, term) => {
                let value = self.value(term).map_err(|e| End::Says(format!("say {what}   {e}")))?;
                self.out.said.push(Said { step: number, line: step.line, what: what.clone(), value });
            }
            What::Picture(path) => {
                let place: PathBuf = beside.join(path);
                draw(&mut self.game.world(), &place).map_err(|e| End::Says(format!("picture {path}   {e}")))?;
                self.out.pictures.push(place.to_string_lossy().into_owned());
            }
            What::Goto(scene) => {
                // The scene opens at the end of the first step and starts in the second.
                self.game.world().want(scene.clone());
                for _ in 0..2 { self.hold(&[])?; }
            }
        }
        Ok(())
    }

    /// A step with only these keys down.
    fn hold(&mut self, keys: &[Key]) -> Result<(), End> {
        let mut keys_down: Vec<Key> = vec![];
        for k in keys { if !self.held.contains(k) && !keys_down.contains(k) { keys_down.push(*k); } }
        let keys_up = self.held.iter().filter(|k| !keys.contains(k)).copied().collect();
        self.held = keys.to_vec();
        self.step(Input { keys_down, keys_up, ..Default::default() })
    }

    /// A step without keys in which the mouse goes to these places, down or not.
    fn mouse(&mut self, way: &[([f32; 2], bool)]) -> Result<(), End> {
        if let Some((at, _)) = way.last() { self.at = *at; }
        let fingers = way.iter().map(|([x, y], down)| Finger { x: *x, y: *y, down: *down, here: true, ..Default::default() }).collect();
        let keys_up = std::mem::take(&mut self.held);
        self.step(Input { fingers, keys_up, ..Default::default() })
    }

    fn step(&mut self, input: Input) -> Result<(), End> {
        if self.is_late() { return Err(End::Says(format!("The play was stopped after {} seconds of real time.", self.most.as_secs_f32()))) }
        self.out.steps += 1;
        let step = self.out.steps;
        for o in self.game.step(input) {
            match o {
                Out::Trouble(t) => self.out.errors.push(Wrong { path: t.path, line: t.line, column: t.column, says: t.says }),
                Out::Line { kind, at } => self.out.console.push(Line { step, kind: match kind { Kind::Log => "log", Kind::Warn => "warn", Kind::Error => "error" }, path: at.path, line: at.line, column: at.column, says: at.says }),
                Out::Sound(Sound::Start { number, path, volume, pan, speed, repeat, music, .. }) => self.out.sounds.push(Heard { step, path, volume, pan, speed, repeat, music, ended: None, number }),
                Out::Sound(Sound::End { number, .. }) => if let Some(s) = self.out.sounds.iter_mut().rev().find(|s| s.number == number) { s.ended = Some(step); }
                // How loud it is meanwhile may change in every step.
                Out::Sound(Sound::Volume { .. }) | Out::Link(_) => {}
            }
        }
        if self.out.errors.is_empty() { Ok(()) } else { Err(End::Code) }
    }

    fn press(&mut self, names: &[String]) -> Result<(), End> {
        let name = names.join(".");
        let not = |why: String| End::Says(format!("press {name}   {name} was not pressed: {why}"));
        let id = self.find(names).map_err(not)?;
        let own = self.game.world().aim(id).map_err(not)?;
        let p = self.game.world().to_scene(id, own);
        self.mouse(&[(p, false), (p, true)])?;
        self.mouse(&[])?;
        // One that moves is followed.
        let there = self.game.world().aim(id).is_ok();
        let p = if there { self.game.world().to_scene(id, own) } else { self.at };
        self.mouse(&[(p, false)])
    }

    /// The instance that names lead to, one inside the other.
    fn find(&mut self, names: &[String]) -> Result<u32, String> {
        let world = self.game.world();
        let mut id = 0;
        for name in names {
            id = world.child(id, name).ok_or_else(|| {
                let there: Vec<String> = world.children(id).into_iter().filter_map(|c| world.instance(c).map(str::to_owned)).collect();
                let holder = if id == 0 { world.name().to_owned() } else { world.called(id) };
                format!("there is no {name} in {holder} now.{}", strobe_game::hint(name, there.iter().map(String::as_str)))
            })?;
        }
        Ok(id)
    }

    fn until(&mut self, test: &Test, most: u32) -> Result<(), End> {
        for played in 0.. {
            // A name may lead somewhere only later, when a dialog has opened.
            let is = match self.compare(test) { Ok(None) => return Ok(()), Ok(Some(is)) => is, Err(e) => e };
            if played == most { return Err(End::Says(format!("until {}   not true after {most} steps: {is}", test.text))) }
            self.hold(&[])?;
        }
        Ok(())
    }

    /// Nothing when it is true, or else what the values are.
    fn compare(&mut self, t: &Test) -> Result<Option<String>, String> {
        let (a, b) = (self.value(&t.left)?, self.value(&t.right)?);
        if holds(&a, t.is, &b)? { return Ok(None) }
        let known = |t: &Term| matches!(t, Term::Value(_));
        let right = |t: &Term| match t { Term::Path(p) => p.join("."), Term::Scene => "scene".into(), Term::Time => "time".into(), Term::Step => "step".into(), Term::Count(c) => format!("count({c})"), Term::Value(_) => String::new() };
        Ok(Some(match (known(&t.left), known(&t.right)) {
            (true, true) => "it is never true".into(),
            (false, true) => format!("it is {}", shown(&a)),
            (true, false) => format!("{} is {}", right(&t.right), shown(&b)),
            (false, false) => format!("it is {}, and {} is {}", shown(&a), right(&t.right), shown(&b)),
        }))
    }

    fn value(&mut self, t: &Term) -> Result<Value, String> {
        Ok(match t {
            Term::Value(v) => v.clone(),
            Term::Scene => self.game.world().name().into(),
            Term::Time => seconds(self.out.steps).into(),
            Term::Step => self.out.steps.into(),
            Term::Count(clip) => { let mut world = self.game.world(); let file = world.path_of(clip, "clip"); world.all(0, Some(&file)).len().into() }
            Term::Path(names) => self.game.look(names)?,
        })
    }
}

/// A value for a person. Numbers without the last digits, which are only rounding.
pub fn shown(v: &Value) -> String {
    match v {
        Value::Number(n) => { let n = (n.as_f64().unwrap_or(0.0) * 1e4).round() / 1e4; format!("{}", if n == 0.0 { 0.0 } else { n }) }
        Value::String(s) if s.is_empty() => "empty text".into(),
        Value::String(s) => s.clone(),
        Value::Null => "nothing".into(),
        v => v.to_string(),
    }
}

fn holds(a: &Value, is: Is, b: &Value) -> Result<bool, String> {
    let same = match (a, b) {
        (Value::Number(a), Value::Number(b)) => {
            let (a, b) = (a.as_f64().unwrap_or(0.0), b.as_f64().unwrap_or(0.0));
            let same = (a - b).abs() <= NEAR;
            match is { Is::Less => return Ok(a < b && !same), Is::More => return Ok(a > b && !same), Is::Most => return Ok(a < b || same), Is::Least => return Ok(a > b || same), _ => same }
        }
        // Nothing is not the same as anything else.
        (Value::Null, _) | (_, Value::Null) if matches!(is, Is::Same | Is::Other) => a == b,
        (Value::String(_), Value::String(_)) | (Value::Bool(_), Value::Bool(_)) if matches!(is, Is::Same | Is::Other) => a == b,
        _ => {
            let kind = |v: &Value| match v { Value::Number(_) => format!("the number {}", shown(v)), Value::String(_) => format!("the text \"{}\"", v.as_str().unwrap_or("")), Value::Bool(b) => b.to_string(), _ => "nothing".into() };
            return Err(if matches!(is, Is::Same | Is::Other) { format!("it cannot be compared: {} and {}", kind(a), kind(b)) } else { format!("only numbers are smaller or larger, not {} and {}", kind(a), kind(b)) })
        }
    };
    Ok(same == (is == Is::Same))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn values_are_compared() {
        use Is::*;
        let near = json!(4.0005);
        for (a, is, b, want) in [
            (json!(4), Same, near.clone(), true), (json!(4), Less, near.clone(), false), (json!(4), Least, near.clone(), true), (json!(4), Other, near, false),
            (json!(-2), Less, json!(1.5), true), (json!(2), Most, json!(1.5), false), (json!(4), More, json!(3.998), true),
            (json!("a b"), Same, json!("a b"), true), (json!("a"), Other, json!("b"), true), (json!(true), Same, json!(false), false),
            (Value::Null, Same, json!(3), false), (Value::Null, Other, json!("a"), true), (Value::Null, Same, Value::Null, true),
        ] { assert_eq!(holds(&a, is, &b), Ok(want), "{a} {is:?} {b}"); }
        assert_eq!(holds(&json!("400"), Same, &json!(400)).unwrap_err(), "it cannot be compared: the text \"400\" and the number 400");
        assert!(holds(&json!("a"), Less, &json!("b")).is_err() && holds(&Value::Null, More, &json!(1)).is_err());
        assert_eq!([json!(312.5), json!(0.1 + 0.2), json!(-0.00001), json!(""), Value::Null, json!(true)].map(|v| shown(&v)), ["312.5", "0.3", "0", "empty text", "nothing", "true"]);
    }
}
