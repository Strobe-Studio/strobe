//! Play scripts: `tests/name.play.json`, a game played step by step without a screen. Here they are read, and what is
//! wrong is said with its line. `strobe-code` plays them.
use crate::project::Entry;
use serde_json::value::RawValue;
use serde_json::{Map, Value};
use std::collections::BTreeMap;
use strobe_game::{Key, hint};
use strobe_player::names;

/// How the name of a play script ends.
pub const END: &str = ".play.json";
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

/// Reads a script for a project with these files, or says all that is wrong with it.
pub fn read(text: &str, files: &[Entry]) -> Result<Script, Vec<Flaw>> {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    // Both are parts of the same text.
    let line = |part: &RawValue| 1 + text[..part.get().as_ptr() as usize - text.as_ptr() as usize].matches('\n').count() as u32;
    let broken = |e: serde_json::Error| vec![Flaw { line: e.line().max(1) as u32, says: format!("This is not right JSON: {e}.") }];
    serde_json::from_str::<&RawValue>(text).map_err(broken)?;
    let Ok(all) = serde_json::from_str::<BTreeMap<String, &RawValue>>(text) else { return Err(vec![Flaw { line: 1, says: "A play script is an object: { \"scene\": \"level-1\", \"steps\": [ … ] }.".into() }]) };
    let mut flaws = vec![];
    let mut say = |line, says| flaws.push(Flaw { line, says });
    let value = |part: &RawValue| serde_json::from_str(part.get()).unwrap_or(Value::Null);
    for (name, part) in &all {
        if !NAMES.contains(&name.as_str()) { say(line(part), format!("The script has \"{name}\". It takes scene, data, seed and steps.{}", hint(name, NAMES.into_iter()))); }
    }
    let named = |v: &Value| match v { Value::String(s) => scene(s, files), v => Err(format!("scene takes the name of a scene, not {v}.")) };
    let scene = match all.get("scene") {
        None => { say(1, "The script does not say in which scene it begins. Add \"scene\": \"level-1\".".into()); String::new() }
        Some(part) => named(&value(part)).unwrap_or_else(|e| { say(line(part), e); String::new() }),
    };
    let seed = all.get("seed").and_then(|part| {
        let seed = value(part).as_u64().and_then(|n| u32::try_from(n).ok());
        if seed.is_none() { say(line(part), format!("seed takes a whole number from 0 to {}, not {}.", u32::MAX, part.get())); }
        seed
    });
    let mut steps = vec![];
    match all.get("steps").map(|part| (part, serde_json::from_str::<Vec<&RawValue>>(part.get()))) {
        None => say(1, "The script has no steps. Add \"steps\": [ … ].".into()),
        Some((part, Err(_))) => say(line(part), "steps takes a list: [ { \"wait\": 30 }, … ].".into()),
        Some((_, Ok(list))) => for (i, part) in list.into_iter().enumerate() {
            match step(&value(part), files) { Ok(what) => steps.push(Step { line: line(part), what }), Err(e) => say(line(part), format!("Step {} {e}", i + 1)) }
        }
    }
    if !flaws.is_empty() { return Err(flaws) }
    Ok(Script { scene, data: all.get("data").map(|p| value(p)), seed, steps })
}

/// The name of a scene that is there.
fn scene(name: &str, files: &[Entry]) -> Result<String, String> {
    let names = || files.iter().filter(|f| f.kind == "scene").filter_map(|f| f.path.strip_prefix("scenes/")).map(names::stem);
    if names().any(|n| n == name) { Ok(name.into()) } else { Err(format!("There is no scene {name} in scenes/.{}", hint(name, names()))) }
}

/// What a step does. Errors go on after "Step 4 ".
fn step(v: &Value, files: &[Entry]) -> Result<What, String> {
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
    fn one(step: &str) -> Result<What, String> { read(&format!("{{\"scene\":\"level-1\",\"steps\":[{step}]}}"), &files()).map(|mut s| s.steps.remove(0).what).map_err(|e| e[0].says.clone()) }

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
            (r#"{"wait":30}"#, What::Wait(30)),
            (r#"{"for":60,"hold":["right","a"]}"#, What::Hold(vec![Key::Right, Key::A], 60)),
            (r#"{"press":"dialog.okButton"}"#, What::Press(vec!["dialog".into(), "okButton".into()])),
            (r#"{"press":[640,360.5]}"#, What::PressAt([640.0, 360.5])),
            (r#"{"drag":[[1,2],[3,4]],"for":20}"#, What::Drag([[1.0, 2.0], [3.0, 4.0]], 20)),
            (r#"{"tap":"space"}"#, What::Tap(Key::Space)),
            (r#"{"type":"Ada"}"#, What::Type("Ada".into())),
            (r#"{"say":"hero.x"}"#, What::Say("hero.x".into(), way("hero.x"))),
            (r#"{"picture":"/tmp/end.PNG"}"#, What::Picture("/tmp/end.PNG".into())),
            (r#"{"goto":"world/two"}"#, What::Goto("world/two".into())),
        ] { assert_eq!(one(step), Ok(want), "{step}"); }
        for (step, most) in [(r#"{"until":"step > 3"}"#, 600), (r#"{"until":"step > 3","most":5}"#, 5)] { assert!(matches!(one(step), Ok(What::Until(_, m)) if m == most)); }
    }

    #[test]
    fn what_does_not_fit_is_said() {
        for (step, says) in [
            (r#"{"pres":"a"}"#, "Step 1 has \"pres\". Did you mean press?"),
            (r#"{"jump":1}"#, "Step 1 has \"jump\". It can have wait, hold,"),
            (r#"{"wait":1,"for":2}"#, "Step 1 has \"for\". It can have only wait."),
            (r#"{"hold":["a"],"fro":2}"#, "Step 1 has \"fro\". Did you mean for?"),
            (r#"{"wait":1,"tap":"a"}"#, "Step 1 has wait and tap. Make two steps of them."),
            ("{}", "Step 1 does nothing."), ("7", "Step 1 is 7."),
            (r#"{"wait":0}"#, "whole number of steps from 1, not 0"), (r#"{"wait":1.5}"#, "not 1.5"), (r#"{"hold":["a"]}"#, "Add \"for\": 30"),
            (r#"{"hold":["rigt"],"for":2}"#, "There is no key rigt. Did you mean right?"), (r#"{"hold":"right","for":2}"#, "a list of keys"), (r#"{"hold":[],"for":2}"#, "a list of keys"),
            (r#"{"tap":["a"]}"#, "a key, such as"), (r#"{"press":[1]}"#, "a place such as"), (r#"{"press":"a..b"}"#, "names with a dot"), (r#"{"drag":[[1,2]],"for":2}"#, "two places"),
            (r#"{"picture":"a.jpg"}"#, "the path of a .png"), (r#"{"goto":"levl-1"}"#, "There is no scene levl-1 in scenes/. Did you mean level-1?"), (r#"{"say":"a b"}"#, "more than one value"),
        ] { let e = one(step).unwrap_err(); assert!(e.contains(says), "{step}: {e}"); }
    }

    #[test]
    fn every_flaw_has_its_line() {
        let text = "{ \"scene\": \"levl-1\",\n  \"seed\": -7,\n  \"steps\": [\n    { \"wait\": 1 },\n    {\n      \"press\": \"a\"\n    }, { \"pres\": 1 },\n\n    { \"tap\":\n \"spcae\" } ] }";
        let lines: Vec<u32> = read(text, &files()).unwrap_err().iter().map(|f| f.line).collect();
        assert_eq!(lines, [1, 2, 6 + 1, 9]);
        let good = text.replace("levl", "level").replace("-7", "7").replace("pres\"", "press\"").replace("\": 1 },\n\n", "\": \"b\" },\n\n").replace("\"wait\": \"b\"", "\"wait\": 1").replace("spcae", "space");
        assert_eq!(read(&good, &files()).unwrap().seed, Some(7));
        assert_eq!(read(&good, &files()).unwrap().steps.iter().map(|s| s.line).collect::<Vec<_>>(), [4, 5, 7, 9]);
        let flaw = |text: &str| { let f = read(text, &files()).unwrap_err().remove(0); (f.line, f.says) };
        for (seed, says) in [("1.5", "seed takes a whole number from 0 to 4294967295, not 1.5."), ("4294967296", "not 4294967296."), ("\"7\"", "not \"7\".")] { let f = flaw(&good.replace(": 7", &format!(": {seed}"))); assert!(f.0 == 2 && f.1.ends_with(says), "{f:?}"); }
        assert_eq!(flaw(&good.replace("seed", "sed")), (2, "The script has \"sed\". It takes scene, data, seed and steps. Did you mean seed?".into()));
        let (line, says) = flaw("{\n\"scene\": \"level-1\",\n\"steps\": [,]}");
        assert!(line == 3 && says.starts_with("This is not right JSON"), "{says}");
        assert!(flaw("[]").1.contains("is an object") && flaw("{\"steps\":[]}").1.contains("does not say in which scene") && flaw("{\"scene\":\"level-1\"}").1.contains("has no steps"));
    }
}
