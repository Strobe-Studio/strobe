//! What a game's code can ask of the world. js/strobe.js calls this, in whichever engine it runs.
use crate::input::Input;
use crate::node::{Node, Prop};
use crate::world::{From, How, Id, News, World};
use serde::Deserialize;
use serde_json::{Value, json};
use strobe_player::Action;

/// The library that is `"strobe"` for a game's code. It exports `strobe(host)`.
pub const LIBRARY: &str = include_str!("../js/strobe.js");

/// Where to play from: a label, a frame, or neither for where it is.
#[derive(Deserialize)]
struct Where { label: Option<String>, frame: Option<f64> }

impl Where {
    fn from(self) -> From {
        match self { Where { label: Some(l), .. } => From::Label(l), Where { frame: Some(f), .. } => From::Frame(f.clamp(1.0, u32::MAX as f64) as u32), _ => From::Here }
    }
}

#[derive(Deserialize)]
#[serde(tag = "do", rename_all = "snake_case")]
enum Ask {
    Play { id: Id, #[serde(flatten)] from: Where, #[serde(default)] once: bool, then: Option<String> },
    Stop { id: Id },
    /// Of the scene, a label or another scene's name.
    Goto { id: Id, #[serde(flatten)] to: Where },
    Child { id: Id, name: String },
    Children { id: Id },
    Value { id: Id, name: String },
    SetValue { id: Id, name: String, #[serde(default)] value: Value },
    /// A number, when `set_num` has refused it: this says why.
    Set { id: Id, prop: u32, value: f64 },
    About { id: Id },
    /// The label it is in.
    Part { id: Id },
    /// All that its getters answer with after it has gone.
    Last { id: Id },
    /// What has come and gone since the news, or since this was last asked.
    Changes,
    /// Whether the pointer counts on it although it is no button.
    Listen { id: Id, on: bool },
    /// Where a call comes from that nobody answers.
    Caller { id: Id, name: String },
    /// Steps in a second.
    Rate,
    /// Opens another scene if one was asked for. If it did, answers with the "last" of the one before.
    Turn,
}

/// Answers a question in JSON: `{"ok":…}`, or `{"error":"…"}` with what to tell the person. "stirred" is there when
/// something has come to the stage or gone from it, for "changes" to tell.
pub fn ask(world: &mut World, text: &str) -> String {
    let answer = serde_json::from_str::<Ask>(text).map_err(|e| format!("The game cannot do this: {e}")).and_then(|a| answer(world, a));
    let mut out = match answer { Ok(v) => json!({ "ok": v }), Err(e) => json!({ "error": e }) };
    if world.is_stirred() { out["stirred"] = true.into(); }
    out.to_string()
}

fn answer(world: &mut World, ask: Ask) -> Result<Value, String> {
    // What is told to one that has gone does nothing.
    let gone = |world: &World, id: Id| !world.stage.0.contains_key(&id);
    match ask {
        Ask::Play { id, .. } | Ask::Stop { id } | Ask::Goto { id, .. } | Ask::SetValue { id, .. } | Ask::Set { id, .. } if gone(world, id) => {}
        Ask::Play { id, from, once, then } => world.play(id, from.from(), How { run: true, once, then })?,
        Ask::Stop { id } => world.stop(id),
        Ask::Goto { id: 0, to: Where { label: Some(name), .. } } => world.act(0, Action::Goto(name), None),
        Ask::Goto { id, to } => world.play(id, to.from(), How::default())?,
        Ask::Child { id, name } => return Ok(json!(world.child(id, &name))),
        Ask::Children { id } => return Ok(json!(world.children(id))),
        Ask::Value { id, name } => return Ok(world.recall(id).and_then(|n| n.values.get(&name)).cloned().unwrap_or(Value::Null)),
        Ask::SetValue { id, name, value } => world.set_value(id, &name, value)?,
        Ask::Set { id, prop, value } => world.set(id, prop_of(prop).ok_or("There is no such number.")?, value)?,
        Ask::About { id } => return Ok(world.stage.0.get(&id).map_or(Value::Null, |n| about(world, id, n))),
        Ask::Part { id } => return Ok(json!(world.recall(id).and_then(part))),
        Ask::Last { id } => return Ok(last(world, id)),
        Ask::Changes => { let (went, came) = world.changes(); return Ok(json!({ "went": went, "came": came })) }
        Ask::Listen { id, on } => world.listen(id, on),
        Ask::Caller { id, name } => return Ok(json!(world.recall(id).map(|n| caller(n, &name)))),
        Ask::Rate => return Ok(world.rate().into()),
        Ask::Turn => { let was = if world.wanted.is_some() { last(world, 0) } else { Value::Null }; return Ok(if world.turn() { was } else { Value::Null }) }
    }
    Ok(Value::Null)
}

fn about(world: &World, id: Id, n: &Node) -> Value {
    let names: Vec<&String> = world.children(id).iter().filter_map(|c| world.recall(*c)?.shape.name.as_ref()).collect();
    json!({
        "name": n.shape.name, "file": n.file, "holder": (id != 0).then_some(n.holder), "names": names, "settings": n.values,
        "labels": n.clip.scene.labels.iter().map(|l| &l.name).collect::<Vec<_>>(),
    })
}

fn last(world: &World, id: Id) -> Value {
    world.recall(id).map_or(Value::Null, |n| json!({ "nums": Prop::ALL.map(|p| world.last(id, p)), "values": n.values, "part": part(n) }))
}

/// The label that its frame is in.
fn part(n: &Node) -> Option<&str> {
    let now = n.beat.now.frame;
    n.clip.scene.labels.iter().filter(|l| l.at <= now).max_by_key(|l| l.at).map(|l| l.name.as_str())
}

/// "Frame 13 of library/Ball.clip.json", or the button in it that is pressed for it.
fn caller(n: &Node, name: &str) -> String {
    let is = |a: &Action| matches!(a, Action::Call(c) if c == name);
    match n.clip.scene.calls.iter().find(|c| is(&c.action)) {
        Some(c) => format!("Frame {} of {}", c.at, n.file),
        None => format!("A press in {}", n.file),
    }
}

fn prop_of(n: u32) -> Option<Prop> { Prop::ALL.get(n as usize).copied() }

/// A number of an instance, or of one that has just gone.
pub fn num(world: &World, id: Id, prop: u32) -> f64 { prop_of(prop).map_or(0.0, |p| world.last(id, p)) }

/// Sets a number. 0: done. 1: done, and something has come or gone. 2: refused, and `{"do":"set"}` says why.
pub fn set_num(world: &mut World, id: Id, prop: u32, to: f64) -> u32 {
    if !world.stage.0.contains_key(&id) { return 0 }
    match prop_of(prop).map(|p| world.set(id, p, to)) { Some(Ok(())) => world.is_stirred() as u32, _ => 2 }
}

/// Moves the world on by one step, but for its end: the library asks for that with "turn" when all code has run. Gives
/// what the library wants to know, `{"news":[…],"order":[…]}`, and the rest of the news for the player.
/// "order" has the numbers of all instances, and is there when it has changed.
pub fn step(world: &mut World, input: &Input) -> (String, Vec<News>) {
    world.go(input);
    let (rest, news): (Vec<_>, Vec<_>) = world.news().into_iter().partition(|n| matches!(n, News::Scene(_) | News::Sound { .. } | News::Link(_) | News::Trouble(_)));
    let mut out = json!({ "news": news });
    if let Some(order) = world.order() { out["order"] = json!(order); }
    (out.to_string(), rest)
}

/// The place in the project that a stack of calls leads to: the first of the game's own files in it, whose modules are
/// called `strobe:library/Ball`. A place without line and column is 0.
pub fn place(stack: &str) -> Option<(String, u32, u32)> {
    stack.lines().find_map(|line| {
        let (_, at) = line.split_once("strobe:")?;
        let at = at.trim_end().trim_end_matches(')');
        let mut parts = at.rsplitn(3, ':');
        let (column, line) = (parts.next()?.parse().ok()?, parts.next()?.parse().ok()?);
        Some((format!("{}.ts", parts.next()?), line, column))
    })
}
