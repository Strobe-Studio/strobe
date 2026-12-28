//! Play scripts: `tests/name.play.yaml`, a game played step by step without a screen. Here they are read, and what is
//! wrong is said with its line. `strobe-code` plays them.
use crate::project::Entry;
use crate::yaml;
use serde_json::{Map, Value};
use strobe_game::{Key, hint};
use strobe_player::names;

/// How the name of a play script ends.
pub const END: &str = ".play.yaml";
/// How it ended before they were YAML. Those are still found and played.
pub const OLD: &str = ".play.json";
/// How it begins when a picture cannot be drawn because this computer has nothing to draw with.
pub const NO_CARD: &str = "No graphics card to draw with";

#[derive(Clone, Debug, PartialEq)]
pub struct Script {
    /// The name of the scene to begin in, without folder and ending.
    pub scene: String,
    /// What the scene is given in start(data).
    pub data: Option<Value>,
    /// Where chance begins.
    pub seed: Option<u32>,
    pub steps: Vec<Step> }

#[derive(Clone, Debug, PartialEq)]
pub struct Step {
    /// The line of the file on which it begins, from 1.
    pub line: u32,
    pub what: What }

/// Numbers of steps are steps of the game.
#[derive(Clone, Debug, PartialEq)]
pub enum What {
    Wait(u32),
    Hold(Vec<Key>, u32),
    /// An instance, by the names that lead to it.
    Press(Vec<String>),
    PressAt([f32; 2]),
    Drag([[f32; 2]; 2], u32),
    Tap(Key),
    Type(String),
    Until(Test, u32),
    Expect(Test),
    /// The value as it was written, and what it means.
    Say(String, Term),
    /// The path of a .png.
    Picture(String),
    Goto(String),
}

/// `<value> <comparison> <value>`, as it was written and what it means.
#[derive(Clone, Debug, PartialEq)]
pub struct Test { pub text: String, pub left: Term, pub is: Is, pub right: Term }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Is { Same, Other, Less, Most, More, Least }

#[derive(Clone, Debug, PartialEq)]
pub enum Term {
    /// A number, a word, yes or no, or nothing.
    Value(Value),
    /// The name of the scene that is open.
    Scene,
    /// Seconds and steps played so far.
    Time, Step,
    /// How many instances of a clip there are.
    Count(String),
    /// Names from the scene on.
    Path(Vec<String>),
}

/// Something wrong in a script, with its line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Flaw { pub line: u32, pub says: String }

/// What a script has.
const NAMES: [&str; 4] = ["scene", "data", "seed", "steps"];
const KINDS: [&str; 11] = ["wait", "hold", "press", "drag", "tap", "type", "until", "expect", "say", "picture", "goto"];
/// How long `until` waits when it does not say.
const MOST: u32 = 600;

/// Whether a file is a play script, by its name.
pub fn is(path: &str) -> bool { path.ends_with(END) || path.ends_with(OLD) }

/// Reads a script for a project with these files, or says all that is wrong with it. JSON is YAML too.
pub fn read(text: &str, files: &[Entry]) -> Result<Script, Vec<Flaw>> {
    let text = &*yaml::ended(text.strip_prefix('\u{feff}').unwrap_or(text));
    let tree = yaml::tree(text).map_err(|w| vec![outside(text, w.line).map(|says| Flaw { line: w.line as u32, says }).or_else(|| bare(text, w.line)).unwrap_or(Flaw { line: w.line as u32, says: w.says })])?;
    let line = |path: &[&str]| yaml::line_in(text, &tree, path).unwrap_or(1) as u32;
    let Value::Object(all) = yaml::value(&tree, false) else { return Err(vec![Flaw { line: 1, says: "A play script is an object: { \"scene\": \"level-1\", \"steps\": [ … ] }.".into() }]) };
    let mut flaws = vec![];
    let mut say = |line, says| flaws.push(Flaw { line, says });
    for name in all.keys().filter(|n| !NAMES.contains(&n.as_str())) {
        let line = line(&[name]);
        say(line, outside(text, line as usize).unwrap_or_else(|| format!("The script has \"{name}\". It takes scene, data, seed and steps.{}", hint(name, NAMES.into_iter()))));
    }
    let named = |v: &Value| match v { Value::String(s) => scene(s, files), v => Err(format!("scene takes the name of a scene, not {v}.")) };
    let scene = match all.get("scene") {
        None => { say(1, "The script does not say in which scene it begins. Add \"scene\": \"level-1\".".into()); String::new() }
        Some(v) => named(v).unwrap_or_else(|e| { say(line(&["scene"]), e); String::new() }),
    };
    let seed = all.get("seed").and_then(|v| {
        let seed = v.as_u64().and_then(|n| u32::try_from(n).ok());
        if seed.is_none() { say(line(&["seed"]), format!("seed takes a whole number from 0 to {}, not {v}.", u32::MAX)); }
        seed
    });
    let mut steps = vec![];
    match all.get("steps") {
        None => say(1, "The script has no steps. Add \"steps\": [ … ].".into()),
        Some(Value::Array(list)) => for (i, v) in list.iter().enumerate() {
            let line = line(&["steps", &i.to_string()]);
            match step(v, files) { Ok(what) => steps.push(Step { line, what }), Err(e) => say(line, format!("Step {} {e}", i + 1)) }
        }
        Some(_) => say(line(&["steps"]), "steps takes a list: [ { \"wait\": 30 }, … ].".into()),
    }
    if !flaws.is_empty() { return Err(flaws) }
    Ok(Script { scene, data: all.get("data").cloned(), seed, steps })
}

/// What is wrong when `for` or `most` stands right below the dash of its step, and so is no part of it.
fn outside(text: &str, line: usize) -> Option<String> {
    let lines: Vec<&str> = text.lines().take(line).collect();
    let (last, before) = lines.split_last()?;
    let far = |l: &str| l.len() - l.trim_start().len();
    let name = last.trim_start().split_once(':').map(|(n, _)| n.trim_end()).filter(|n| ["for", "most"].contains(n))?;
    // The step may have more lines, which stand further in.
    let step = before.iter().rev().find(|l| !l.trim().is_empty() && !l.trim_start().starts_with('#') && far(l) <= far(last))?;
    (far(step) == far(last) && step.trim_start().starts_with("- ")).then(|| format!("{name} belongs to the step above it. Put two more spaces before it, so that it does not stand below the dash."))
}

/// What is wrong with `press playButton` and `press:playButton`. Goes on after "Step 4 ".
fn joint(text: &str) -> Option<String> {
    let (kind, rest) = text.split_once(|c: char| c == ':' || c.is_whitespace())?;
    let needs = if text[kind.len()..].starts_with(':') { "space after the colon" } else { "colon" };
    // With a space after the colon there is nothing wrong.
    (KINDS.contains(&kind) && !text[kind.len()..].starts_with(": ") && !rest.trim().is_empty()).then(|| format!("needs a {needs}: {kind}: {}", rest.trim()))
}

/// The same when a line below it, such as `for: 60`, keeps the whole text from being read.
fn bare(text: &str, line: usize) -> Option<Flaw> {
    let lines: Vec<&str> = text.lines().take(line).collect();
    let dash = |l: &str| l.trim_start().starts_with("- ");
    let at = lines.iter().rposition(|l| dash(l))?;
    let far = |l: &str| l.len() - l.trim_start().len();
    let step = lines[..=at].iter().filter(|l| dash(l) && far(l) == far(lines[at])).count();
    joint(lines[at].trim_start()[2..].trim()).map(|says| Flaw { line: at as u32 + 1, says: format!("Step {step} {says}") })
}

/// The name of a scene that is there.
fn scene(name: &str, files: &[Entry]) -> Result<String, String> {
    let names = || files.iter().filter(|f| f.kind == "scene").filter_map(|f| f.path.strip_prefix("scenes/")).map(names::stem);
    if names().any(|n| n == name) { Ok(name.into()) } else { Err(format!("There is no scene {name} in scenes/.{}", hint(name, names()))) }
}

/// What a step does. Errors go on after "Step 4 ".
fn step(v: &Value, files: &[Entry]) -> Result<What, String> {
    if let Value::String(t) = v && let Some(says) = joint(t) { return Err(says) }
    let Value::Object(all) = v else { return Err(format!("is {v}. A step is an object, such as {{ \"wait\": 30 }}.")) };
    let kinds: Vec<&str> = KINDS.into_iter().filter(|k| all.contains_key(*k)).collect();
    let more: &[&str] = match kinds.as_slice() { ["hold" | "drag"] => &["for"], ["until"] => &["most"], _ => &[] };
    let known = |n: &str| kinds.contains(&n) || more.contains(&n);
    if let Some(n) = all.keys().find(|n| !known(n) && !(kinds.is_empty() && ["for", "most"].contains(&n.as_str()))) {
        let near = hint(n, KINDS.into_iter().filter(|_| kinds.is_empty()).chain(more.iter().copied()));
        return Err(format!("has \"{n}\".{}", if near.is_empty() { format!(" It can have {}.", if kinds.is_empty() { KINDS.join(", ") } else if more.is_empty() { format!("only {}", kinds[0]) } else { format!("{} and {}", kinds[0], more[0]) }) } else { near }))
    }
    let kind = match kinds.as_slice() { [one] => *one, [] => return Err(format!("does nothing. It needs one of {}.", KINDS.join(", "))), [a, b, ..] => return Err(format!("has {a} and {b}. Make two steps of them.")) };
    let it = &all[kind];
    let takes = |what: &str| format!("has {kind}, which takes {what}, not {it}.");
    let text = |what: &str| it.as_str().filter(|t| !t.is_empty()).ok_or_else(|| takes(what));
    let key = |v: &Value| match v { Value::String(k) => Key::parse(k).ok_or_else(|| format!("has {kind}. {}", Key::missing(k))), _ => Err(takes(if kind == "tap" { "a key, such as \"space\"" } else { "a list of keys, such as [\"right\"]" })) };
    Ok(match kind {
        "wait" => What::Wait(steps(all, "wait", None)?),
        "hold" => {
            let keys = it.as_array().filter(|l| !l.is_empty()).ok_or_else(|| takes("a list of keys, such as [\"right\"]"))?.iter().map(key).collect::<Result<Vec<_>, _>>()?;
            What::Hold(keys, steps(all, "for", None)?)
        }
        "press" if it.is_array() => What::PressAt(place(it).ok_or_else(|| takes("a name, or a place such as [640, 360]"))?),
        "press" => What::Press(path(text("a name, or a place such as [640, 360]")?).ok_or_else(|| takes("names with a dot between them, such as \"dialog.okButton\""))?),
        "drag" => {
            let two = it.as_array().and_then(|l| if let [a, b] = l.as_slice() { Some([place(a)?, place(b)?]) } else { None });
            What::Drag(two.ok_or_else(|| takes("two places, such as [[100, 100], [400, 100]]"))?, steps(all, "for", None)?)
        }
        "tap" => What::Tap(key(it)?),
        "type" => What::Type(text("text")?.into()),
        "until" => What::Until(test(text("a comparison, such as \"scene == level-2\"")?, files).map_err(|e| format!("has until. {e}"))?, steps(all, "most", Some(MOST))?),
        "expect" => What::Expect(test(text("a comparison, such as \"hero.x > 400\"")?, files).map_err(|e| format!("has expect. {e}"))?),
        "say" => { let t = text("a value, such as \"hero.x\"")?; What::Say(t.into(), term_only(t, files).map_err(|e| format!("has say. {e}"))?) }
        "picture" => What::Picture(text("the path of a .png")?.to_owned()).png().ok_or_else(|| takes("the path of a .png"))?,
        _ => What::Goto(scene(text("the name of a scene")?, files).map_err(|e| format!("has goto. {e}"))?),
    })
}

impl What {
    fn png(self) -> Option<What> { if let What::Picture(p) = &self && !p.to_lowercase().ends_with(".png") { None } else { Some(self) } }
}

fn steps(all: &Map<String, Value>, name: &str, or: Option<u32>) -> Result<u32, String> {
    let Some(v) = all.get(name) else { return or.ok_or_else(|| format!("does not say for how many steps. Add \"{name}\": 30.")) };
    v.as_u64().and_then(|n| u32::try_from(n).ok()).filter(|n| *n > 0).ok_or_else(|| format!("has {name}, which takes a whole number of steps from 1, not {v}."))
}

fn place(v: &Value) -> Option<[f32; 2]> {
    let [x, y] = v.as_array()?.as_slice() else { return None };
    Some([x.as_f64()? as f32, y.as_f64()? as f32])
}

/// Names with dots between them.
fn path(text: &str) -> Option<Vec<String>> { text.split('.').map(|p| (!p.is_empty() && p.trim() == p).then(|| p.to_owned())).collect() }

/// A part of a comparison as it was written.
enum Word { Quoted(String), Bare(String) }

/// Takes the next value from the front of a text. None: there is none.
fn word(rest: &mut &str) -> Result<Option<Word>, String> {
    *rest = rest.trim_start();
    let Some(first) = rest.chars().next() else { return Ok(None) };
    if matches!(first, '"' | '\'') {
        let Some((inside, after)) = rest[1..].split_once(first) else { return Err(format!("A quote is not closed: {rest}")) };
        *rest = after;
        return Ok(Some(Word::Quoted(inside.into())))
    }
    // The name of a clip may have spaces.
    let end = if rest.starts_with("count(") { rest.find(')').ok_or_else(|| format!("A bracket is not closed: {rest}"))? + 1 }
        else { rest.find(|c: char| c.is_whitespace() || "=!<>\"'".contains(c)).unwrap_or(rest.len()) };
    let bare;
    (bare, *rest) = rest.split_at(end);
    Ok((!bare.is_empty()).then(|| Word::Bare(bare.into())))
}

/// What a value means. On the right side a single word is only a word: `hero.part == idle`.
fn term(w: Word, left: bool, files: &[Entry]) -> Result<Term, String> {
    let w = match w { Word::Quoted(t) => return Ok(Term::Value(t.into())), Word::Bare(w) => w };
    if let Some(clip) = w.strip_prefix("count(") {
        let Some(clip) = clip.strip_suffix(')') else { return Err(format!("{w} is no value.")) };
        let clip = clip.trim().trim_matches(['"', '\'']);
        let clips = || files.iter().filter(|f| f.kind == "clip").filter_map(|f| f.path.strip_prefix("library/")).map(names::stem);
        return if clips().any(|c| c == clip) { Ok(Term::Count(clip.into())) } else { Err(format!("There is no clip {clip} in library/.{}", hint(clip, clips()))) }
    }
    if w.trim_start_matches(['-', '+']).starts_with(|c: char| c.is_ascii_digit() || c == '.') && let Ok(n) = w.parse::<f64>() && n.is_finite() { return Ok(Term::Value(n.into())) }
    Ok(match w.as_str() {
        "true" | "false" => Term::Value((w == "true").into()),
        "null" => Term::Value(Value::Null),
        "scene" => Term::Scene, "time" => Term::Time, "step" => Term::Step,
        _ if left || w.contains('.') => Term::Path(path(&w).ok_or_else(|| format!("{w} is no name. Put words into quotes."))?),
        _ => Term::Value(w.into()),
    })
}

fn term_only(text: &str, files: &[Entry]) -> Result<Term, String> {
    let mut rest = text;
    let w = word(&mut rest)?.ok_or_else(|| format!("\"{text}\" is no value."))?;
    if !rest.trim().is_empty() { return Err(format!("\"{text}\" is more than one value.")) }
    term(w, true, files)
}

fn test(text: &str, files: &[Entry]) -> Result<Test, String> {
    const SIGNS: [(&str, Is); 6] = [("==", Is::Same), ("!=", Is::Other), ("<=", Is::Most), (">=", Is::Least), ("<", Is::Less), (">", Is::More)];
    let needs = || format!("\"{text}\" is no comparison. Write <value> == <value>, or != < <= > >=.");
    let mut rest = text;
    let left = word(&mut rest)?.ok_or_else(needs)?;
    rest = rest.trim_start();
    let (sign, is) = SIGNS.into_iter().find(|(s, _)| rest.starts_with(s)).ok_or_else(|| if rest.starts_with('=') { format!("\"{text}\" has one =. Write == to compare.") } else { needs() })?;
    rest = &rest[sign.len()..];
    let right = word(&mut rest)?.ok_or_else(needs)?;
    if !rest.trim().is_empty() { return Err(format!("\"{text}\" goes on after the second value. Put words with spaces into quotes, and make a step for each comparison.")) }
    Ok(Test { text: text.trim().into(), left: term(left, true, files)?, is, right: term(right, false, files)? })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn files() -> Vec<Entry> { [("scenes/level-1.scene.json", "scene"), ("scenes/world/two.scene.json", "scene"), ("library/Enemy.clip.json", "clip"), ("library/play button.clip.json", "clip")].map(|(p, kind)| Entry { path: p.into(), kind }).to_vec() }
    fn cut(text: &str) -> Result<(Term, Is, Term), String> { test(text, &files()).map(|t| (t.left, t.is, t.right)) }
    fn way(names: &str) -> Term { Term::Path(names.split('.').map(str::to_owned).collect()) }
    fn one(step: &str) -> Result<What, String> { read(&format!("scene: level-1\nsteps:\n  - {step}\n"), &files()).map(|mut s| s.steps.remove(0).what).map_err(|e| e[0].says.clone()) }

    #[test]
    fn comparisons_are_read() {
        let v = |v: Value| Term::Value(v);
        for (text, want) in [
            ("hero.x > 400", (way("hero.x"), Is::More, v(json!(400.0)))),
            ("hero.x>=-12.5", (way("hero.x"), Is::Least, v(json!(-12.5)))),
            ("  -3 < step ", (v(json!(-3.0)), Is::Less, Term::Step)),
            ("scene == level-2", (Term::Scene, Is::Same, v(json!("level-2")))),
            ("dialog.title.label != \"Well done, Ada\"", (way("dialog.title.label"), Is::Other, v(json!("Well done, Ada")))),
            ("dialog.label == 'a \"b\" == c'", (way("dialog.label"), Is::Same, v(json!("a \"b\" == c")))),
            ("lives <= hero.most", (way("lives"), Is::Most, way("hero.most"))),
            ("hero.part == idle", (way("hero.part"), Is::Same, v(json!("idle")))),
            ("hero.visible == true", (way("hero.visible"), Is::Same, v(json!(true)))),
            ("hero.target == null", (way("hero.target"), Is::Same, v(Value::Null))),
            ("count( play button )==0", (Term::Count("play button".into()), Is::Same, v(json!(0.0)))),
            ("time < 1.5", (Term::Time, Is::Less, v(json!(1.5)))),
            ("hero.name == \"\"", (way("hero.name"), Is::Same, v(json!("")))),
            // These are words, not numbers.
            ("hero.name == inf", (way("hero.name"), Is::Same, v(json!("inf")))),
            ("hero.name == 3rd", (way("hero.name"), Is::Same, v(json!("3rd")))),
        ] { assert_eq!(cut(text), Ok(want), "{text}"); }
    }

    #[test]
    fn rubbish_is_refused() {
        for (text, says) in [
            ("", "is no comparison"), ("hero.x", "is no comparison"), ("hero.x >", "is no comparison"), ("> 4", "is no comparison"), ("hero x > 4", "is no comparison"), ("a ! b", "is no comparison"),
            ("hero.x = 4", "Write == to compare"), ("hero.x === 4", "is no comparison"), ("scene == level 2", "goes on after"), ("a.b == 1 && c.d == 2", "goes on after"), ("a < b < c", "goes on after"),
            ("a.b == \"x", "not closed"), ("count(Enemy == 1", "not closed"), ("count(Enmy) == 1", "There is no clip Enmy in library/. Did you mean Enemy?"),
            ("a..b == 1", "is no name"), (".a == 1", "is no name"), ("a.b == c.", "is no name"),
        ] { let e = cut(text).unwrap_err(); assert!(e.contains(says), "{text}: {e}"); }
    }

    #[test]
    fn every_step_is_read() {
        for (step, want) in [
            ("wait: 30", What::Wait(30)),
            ("for: 60\n    hold: [right, a]", What::Hold(vec![Key::Right, Key::A], 60)),
            ("press: dialog.okButton", What::Press(vec!["dialog".into(), "okButton".into()])),
            ("press: [640, 360.5]", What::PressAt([640.0, 360.5])),
            ("drag: [[1, 2], [3, 4]]\n    for: 20", What::Drag([[1.0, 2.0], [3.0, 4.0]], 20)),
            ("tap: space", What::Tap(Key::Space)),
            ("type: Ada", What::Type("Ada".into())),
            ("say: hero.x", What::Say("hero.x".into(), way("hero.x"))),
            ("picture: /tmp/end.PNG", What::Picture("/tmp/end.PNG".into())),
            ("goto: world/two", What::Goto("world/two".into())),
        ] { assert_eq!(one(step), Ok(want), "{step}"); }
        for (step, most) in [("until: step > 3", 600), ("until: step > 3\n    most: 5", 5)] { assert!(matches!(one(step), Ok(What::Until(_, m)) if m == most)); }
    }

    #[test]
    fn what_does_not_fit_is_said() {
        for (step, says) in [
            ("pres: a", "Step 1 has \"pres\". Did you mean press?"),
            ("jump: 1", "Step 1 has \"jump\". It can have wait, hold,"),
            ("wait: 1\n    for: 2", "Step 1 has \"for\". It can have only wait."),
            ("hold: [a]\n    fro: 2", "Step 1 has \"fro\". Did you mean for?"),
            ("wait: 1\n    tap: a", "Step 1 has wait and tap. Make two steps of them."),
            ("{}", "Step 1 does nothing."), ("7", "Step 1 is 7."),
            ("wait: 0", "whole number of steps from 1, not 0"), ("wait: 1.5", "not 1.5"), ("hold: [a]", "Add \"for\": 30"),
            ("hold: [rigt]\n    for: 2", "There is no key rigt. Did you mean right?"), ("hold: right\n    for: 2", "a list of keys"), ("hold: []\n    for: 2", "a list of keys"),
            ("tap: [a]", "a key, such as"), ("press: [1]", "a place such as"), ("press: a..b", "names with a dot"), ("drag: [[1, 2]]\n    for: 2", "two places"),
            ("picture: a.jpg", "the path of a .png"), ("goto: levl-1", "There is no scene levl-1 in scenes/. Did you mean level-1?"), ("say: a b", "more than one value"),
        ] { let e = one(step).unwrap_err(); assert!(e.contains(says), "{step}: {e}"); }
    }

    #[test]
    fn every_flaw_has_its_line() {
        let text = "# A walk\nscene: levl-1\nseed: -7\nsteps:\n  - wait: 1\n  -\n    press: a\n  # a comment\n  - pres: b\n\n  - tap:\n      spcae";
        let lines: Vec<u32> = read(text, &files()).unwrap_err().iter().map(|f| f.line).collect();
        assert_eq!(lines, [2, 3, 9, 11]);
        let good = text.replace("levl", "level").replace("-7", "7").replace("pres:", "press:").replace("spcae", "space");
        for good in [good.clone(), good.replace('\n', "\r\n"), format!("\u{feff}{good}")] {
            let s = read(&good, &files()).unwrap();
            assert_eq!((s.seed, s.steps.iter().map(|s| s.line).collect::<Vec<_>>()), (Some(7), vec![5, 6, 9, 11]));
        }
        for (seed, says) in [("1.5", "seed takes a whole number from 0 to 4294967295, not 1.5."), ("4294967296", "not 4294967296."), ("\"7\"", "not \"7\".")] { let f = flaw(&good.replace(": 7", &format!(": {seed}"))); assert!(f.0 == 3 && f.1.ends_with(says), "{f:?}"); }
        assert_eq!(flaw(&good.replace("seed", "sed")), (3, "The script has \"sed\". It takes scene, data, seed and steps. Did you mean seed?".into()));
        assert!(flaw("- wait: 1").1.contains("is an object") && flaw("steps: []").1.contains("does not say in which scene") && flaw("scene: level-1").1.contains("has no steps") && flaw("scene: level-1\nsteps: 3").1.contains("takes a list"));
    }

    fn flaw(text: &str) -> (u32, String) { let f = read(text, &files()).unwrap_err().remove(0); (f.line, f.says) }

    #[test]
    fn json_is_read_too() {
        let text = "{ \"scene\": \"level-1\", \"data\": {\"lives\":3},\n\t\"steps\": [\n\t\t{ \"wait\": 1 },\n\t\t{\n\t\t\t\"press\": \"a\"\n\t\t}, { \"hold\": [\"right\"], \"for\": 2 } ] }";
        let s = read(text, &files()).unwrap();
        assert_eq!((s.data, s.steps.iter().map(|s| s.line).collect::<Vec<_>>()), (Some(json!({ "lives": 3 })), vec![3, 4, 6]));
        assert_eq!(flaw(&text.replace("press", "pres")), (4, "Step 2 has \"pres\". Did you mean press?".into()));
        assert_eq!(flaw("{\n\"scene\": \"level-1\",\n\"steps\": [ { \"wait\": 1 } }"), (3, "A ] or a comma is missing.".into()));
    }

    #[test]
    fn common_slips_have_their_own_sentence() {
        let script = |steps: &str| flaw(&format!("scene: level-1\nsteps:\n{steps}"));
        assert_eq!(script("  - wait: 1\n  - wait: 2\n  - press playButton\n"), (5, "Step 3 needs a colon: press: playButton".into()));
        assert_eq!(script("  - press:playButton\n"), (3, "Step 1 needs a space after the colon: press: playButton".into()));
        // What stands below it keeps the text from being read.
        assert_eq!(script("  - wait: 1\n  - hold [right]\n    for: 60\n"), (4, "Step 2 needs a colon: hold: [right]".into()));
        let below = |name: &str| format!("{name} belongs to the step above it. Put two more spaces before it, so that it does not stand below the dash.");
        assert_eq!(script("  - hold: [right]\n  for: 60\n  - wait: 1\n"), (4, below("for")));
        assert_eq!(script("- hold: [right]\nfor: 60\n"), (4, below("for")));
        assert_eq!(script("  - until: step == 3\n  # not long\n\n  most: 60\n"), (6, below("most")));
        for steps in ["\t- wait: 1\n", "  - hold: [right]\n\tfor: 60\n"] { let f = script(steps); assert_eq!((f.0, f.1.as_str()), (2 + steps.lines().count() as u32, "There is a tab before the first word. Use spaces.")); }
        // This is no such slip.
        assert!(script("  - press\n").1.starts_with("Step 1 is \"press\". A step is an object"));
        assert!(flaw("for: 60\nscene: level-1\nsteps: []\n").1.starts_with("The script has \"for\"."));
    }
}
