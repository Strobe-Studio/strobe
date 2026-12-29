//! What a game's code can ask of the world. js/strobe.js calls this, in whichever engine it runs.
use crate::input::{Input, Key};
use crate::node::{Node, Prop};
use crate::maps;
use crate::saves;
use crate::sounds::Wish;
use crate::tables;
use crate::world::{From, How, Id, News, World};
use serde::Deserialize;
use serde_json::{Value, json};
use std::cell::RefCell;
use std::collections::BTreeMap;
use strobe_player::{Action, Kind, Shape};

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
    /// Every instance inside at every depth, or only those of one clip.
    All { id: Id, clip: Option<String> },
    /// A new instance of a clip, whose name has no folder and ending. "nums" are numbers of Prop with what they are to
    /// be. Answers with it and all that is in it, outer before inner.
    Add { id: Id, clip: String, name: Option<String>, pivot: Option<[f32; 2]>, #[serde(default)] set: BTreeMap<String, Value>, #[serde(default)] nums: Vec<(u32, f64)>,
        /// On a map: column, row and steps above the ground.
        at: Option<[f64; 3]> },
    /// Answers with all that went, inner before outer.
    Remove { id: Id },
    /// Among those that were added, in front of the others or behind them.
    Restack { id: Id, front: bool },
    ClearDepth { id: Id },
    /// What a map knows.
    Map { id: Id, #[serde(flatten)] ask: maps::Ask },
    /// Puts it on a map, or takes it off, which answers with who holds it then.
    Stand { id: Id, map: Id, col: f64, row: f64 },
    Leave { id: Id, map: Id },
    /// Sends it along tiles of a map, so many of them in a second. Answers with the number of the walk.
    Walk { id: Id, map: Id, way: Vec<[i32; 2]>, speed: f64 },
    /// Ends its walk on the next tile, or now.
    Halt { id: Id, now: bool },
    /// The way from its own coordinates to the scene's as six numbers, and its middle.
    Way { id: Id },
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
    /// Begins a sound at the end of the step and answers with its number. "place" is where it is in the scene, from the
    /// left, for its pan. "clip" is the one with which it ends when it goes round. "seed" is for its variation.
    Sound { name: String, volume: f64, #[serde(default)] pan: f64, place: Option<f64>, speed: f64, #[serde(rename = "loop")] repeat: bool, clip: Option<Id>, seed: u32 },
    /// Another piece of music, or none without a name. What played before goes away in "fade" seconds.
    Music { name: Option<String>, #[serde(default = "one")] volume: f64, #[serde(default = "one")] speed: f64, #[serde(default, rename = "loop")] repeat: bool, fade: f64, #[serde(default)] seed: u32 },
    SoundVolume { number: u32, volume: f64 },
    EndSound { number: u32, fade: f64 },
    /// Whether it plays still.
    SoundPlays { number: u32 },
    /// How loud all are, and the music besides.
    Volumes { all: f64, music: f64 },
    /// Ends all, the music too.
    EndSounds,
    /// The names of all keys.
    Keys,
    /// The cells of a table, as tables.rs gives them.
    Table { name: String },
    /// The text of a file with JSON in it.
    Data { name: String },
    /// Keeps a value, which is JSON already. Answers with why that could not be done, or nothing.
    Keep { name: String, text: String },
    /// Forgets it, with the same answer.
    Forget { name: String },
    /// Its text, or nothing.
    Kept { name: String },
    KeptNames,
    /// Why there is no key with this name.
    NoKey { name: String },
    /// The numbers of all instances, outer before inner. Nothing when they are those it was last asked for, but with "again".
    Order { #[serde(default)] again: bool },
    /// What is in the open menu, with the menu itself, in the same order.
    Menu,
    Pause { on: bool },
    /// The name of the scene that is open.
    Scene,
    /// The same scene from its beginning, at the end of the step.
    Restart,
    /// Opens another scene if one was asked for: "to". "skipped" are those asked for before it. If it did open,
    /// "was" is the "last" of the one before and "went" what went with it, inner before outer.
    Turn,
}

fn one() -> f64 { 1.0 }

/// Answers a question in JSON: `{"ok":…}`, or `{"error":"…"}` with what to tell the person. "stirred" is there when
/// something has come to the stage or gone from it, for "changes" to tell.
pub fn ask(world: &mut World, text: &str) -> String {
    let answer = serde_json::from_str::<Ask>(text).map_err(|e| format!("The game cannot do this: {e}")).and_then(|a| answer(world, a));
    let mut out = match answer { Ok(v) => json!({ "ok": v }), Err(e) => json!({ "error": e }) };
    if world.is_stirred() { out["stirred"] = true.into(); }
    out.to_string()
}

/// Answers what the game's own rule can decide of a map, in the same JSON: a way, what can be reached and what can be seen.
/// What `own` is given and gives stands at `search` in maps.rs. It may ask the world meanwhile, but not change the map. Its
/// first error is given back at once.
pub fn search<E>(world: &RefCell<World>, text: &str, own: Option<&mut dyn FnMut([f64; 5]) -> Result<f64, E>>) -> Result<String, E> {
    #[derive(Deserialize)]
    struct Of { id: Id, #[serde(flatten)] ask: maps::Search }
    let answer = match serde_json::from_str::<Of>(text) { Ok(of) => maps::search(world, of.id, of.ask, own)?, Err(e) => Err(format!("The game cannot do this: {e}")) };
    Ok(match answer { Ok(v) => json!({ "ok": v }), Err(e) => json!({ "error": e }) }.to_string())
}

/// Whether it changes a map, or who stands on one.
fn changes_map(world: &World, ask: &Ask) -> bool {
    match ask {
        Ask::Add { at, .. } => at.is_some(),
        Ask::Stand { .. } | Ask::Leave { .. } => true,
        Ask::Map { ask, .. } => ask.changes(),
        Ask::Remove { id } => world.stage.0.get(id).is_some_and(|n| n.ground.is_some() || n.stand.is_some()),
        _ => false,
    }
}

fn answer(world: &mut World, ask: Ask) -> Result<Value, String> {
    if world.asking > 0 && changes_map(world, &ask) { return Err("A rule only answers. It cannot change the map: do that after path, reach or sees.".into()) }
    // What is told to one that has gone does nothing.
    let gone = |world: &World, id: Id| !world.stage.0.contains_key(&id);
    match ask {
        Ask::Play { id, .. } | Ask::Stop { id } | Ask::Goto { id, .. } | Ask::SetValue { id, .. } | Ask::Set { id, .. } | Ask::Restack { id, .. } if gone(world, id) => {}
        Ask::Play { id, from, once, then } => world.play(id, from.from(), How { run: true, once, then })?,
        Ask::Stop { id } => world.stop(id),
        // Whether it is another scene and no label of this one.
        Ask::Goto { id: 0, to: Where { label: Some(name), .. } } => { let is = !world.has_label(&name); world.act(0, Action::Goto(name), None); return Ok(is.into()) }
        Ask::Goto { id, to } => world.play(id, to.from(), How::default())?,
        Ask::Child { id, name } => return Ok(json!(world.child(id, &name))),
        Ask::Children { id } => return Ok(json!(world.children(id))),
        Ask::All { id, clip } => { let file = clip.map(|c| world.path_of(&c, "clip")); return Ok(json!(world.all(id, file.as_deref()))) }
        Ask::Add { id, clip, name, pivot, set, nums, at } => {
            let file = world.path_of(&clip, "clip");
            let shape = Shape { name, pivot, set, ..Shape::new("", Kind::Clip, 0.0, 0.0, 0.0, 0.0) };
            let new = match at { None => world.add(id, &file, shape), Some(at) => world.add_on(id, &file, shape, at) }?;
            for (prop, value) in nums { world.set(new, prop_of(prop).ok_or("There is no such number.")?, value)?; }
            return Ok(json!(world.tree(new)))
        }
        Ask::Remove { id } => return Ok(json!(world.remove(id)?)),
        Ask::Restack { id, front } => world.restack(id, front)?,
        Ask::ClearDepth { id } => world.clear_depth(id),
        Ask::Map { id, ask } => return maps::answer(world, id, ask),
        Ask::Stand { id, map, .. } | Ask::Leave { id, map } | Ask::Walk { id, map, .. } if gone(world, id) || gone(world, map) => {}
        Ask::Stand { id, map, col, row } => world.stand(id, map, [col, row])?,
        Ask::Leave { id, map } => return Ok(world.leave(id, map)?.into()),
        Ask::Walk { id, map, way, speed } => return Ok(world.walk_along(id, map, way, speed)?.into()),
        Ask::Halt { id, now } => world.halt(id, now),
        Ask::Way { id } => return Ok(way(world, id)),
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
        Ask::Sound { name, volume, pan, place, speed, repeat, clip, seed } => {
            let pan = place.map_or(pan, |x| x / world.scene().size[0] as f64 * 2.0 - 1.0);
            return Ok(world.sound(Wish { name, volume, pan, speed, repeat, seed, clip })?.into())
        }
        Ask::Music { name, volume, speed, repeat, fade, seed } => return Ok(world.music(name.map(|name| Wish { name, volume, pan: 0.0, speed, repeat, seed, clip: None }), fade)?.into()),
        Ask::SoundVolume { number, volume } => world.sounds.turn(number, volume),
        Ask::EndSound { number, fade } => world.sounds.end(number, fade),
        Ask::SoundPlays { number } => return Ok(world.sounds.plays(number).into()),
        Ask::Volumes { all, music } => world.sounds.turn_all(all, music),
        Ask::EndSounds => world.sounds.end_all(),
        Ask::Keys => return Ok(Key::ALL.iter().map(|k| k.word()).collect()),
        Ask::Table { name } => return tables::table(&mut *world.files, &name),
        Ask::Keep { name, text } => return saves::keep(&mut *world.files, &name, &text).map(|why| json!(why)),
        Ask::Forget { name } => return Ok(json!(world.files.keep(&name, None).err())),
        Ask::Kept { name } => return Ok(json!(world.files.kept(&name))),
        Ask::KeptNames => return Ok(json!(world.files.kept_names())),
        Ask::Data { name } => return Ok(tables::data(&mut *world.files, &name)?.into()),
        Ask::NoKey { name } => return Err(Key::missing(&name)),
        Ask::Order { again } => return Ok(world.order().or_else(|| again.then(|| world.tree(0))).map_or(Value::Null, |o| json!(o))),
        Ask::Menu => return Ok(world.menu().map_or(json!([]), |m| json!(world.tree(m)))),
        Ask::Pause { on } => world.pause(on),
        Ask::Scene => return Ok(world.name().into()),
        Ask::Restart => { let name = world.name().to_owned(); world.want(name) }
        Ask::Turn => {
            let Some(to) = world.wanted.clone() else { return Ok(Value::Null) };
            let (was, skipped) = (last(world, 0), std::mem::take(&mut world.skipped));
            let mut out = json!({ "to": to, "skipped": skipped });
            if world.turn() { (out["was"], out["went"]) = (was, json!(world.changes().0)); }
            return Ok(out)
        }
    }
    Ok(Value::Null)
}

/// Two numbers with their names.
pub(crate) fn numbers(names: [&str; 2], [a, b]: [f64; 2]) -> Value { json!({ names[0]: a, names[1]: b }) }

fn way(world: &World, id: Id) -> Value {
    let middle = world.recall(id).map_or([0.0; 2], |n| n.inner().map(|v| v / 2.0));
    json!({ "way": world.matrix(id).to_array(), "middle": middle })
}

fn about(world: &World, id: Id, n: &Node) -> Value {
    let names: Vec<&String> = world.children(id).iter().filter_map(|c| world.recall(*c)?.shape.name.as_ref()).collect();
    json!({
        "name": n.shape.name, "file": n.file, "holder": (id != 0).then_some(n.holder), "names": names, "settings": n.values,
        "labels": n.clip.scene.labels.iter().map(|l| &l.name).collect::<Vec<_>>(),
        "map": n.ground.is_some(), "stands": n.stand.is_some(), "data": n.stand.as_ref().and_then(|s| s.data.as_ref()),
    })
}

fn last(world: &World, id: Id) -> Value {
    world.recall(id).map_or(Value::Null, |n| json!({ "nums": Prop::ALL.map(|p| world.last(id, p)), "values": n.values, "part": part(n), "place": way(world, id) }))
}

/// The label that its frame is in.
fn part(n: &Node) -> Option<&str> {
    let now = n.beat.now.frame;
    n.clip.scene.labels.iter().filter(|l| l.at <= now).max_by_key(|l| l.at).map(|l| l.name.as_str())
}

/// "Frame 13 of library/Ball.clip.yaml", or the button in it that is pressed for it.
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
/// what the library wants to know, `{"news":[…],"points":[…],"input":{…}}`, and the rest of the news for the player.
/// "points" says where each press and release was, in the coordinates of what it was on. "input" is `down`, `up`, `typed`
/// and `wheel` as in Input, and `fingers`, each with "on": the instance that it went down on just now, or null.
pub fn step(world: &mut World, input: &Input) -> (String, Vec<News>) {
    world.go(input);
    let points = std::mem::take(&mut world.points);
    let (rest, news): (Vec<_>, Vec<_>) = world.news().into_iter().partition(|n| matches!(n, News::Scene(_) | News::Link(_) | News::Trouble(_)));
    let words = |keys: &[Key]| keys.iter().map(|k| k.word()).collect::<Vec<_>>();
    let fingers: Vec<_> = input.fingers.iter().zip(std::mem::take(&mut world.taken))
        .map(|(f, on)| json!({ "id": f.id, "x": f.x, "y": f.y, "down": f.down, "touch": f.touch, "here": f.here, "on": on })).collect();
    let input = json!({ "down": words(&input.keys_down), "up": words(&input.keys_up), "typed": input.typed, "wheel": input.wheel, "fingers": fingers });
    (json!({ "news": news, "points": points, "input": input }).to_string(), rest)
}

/// The place in the project that a stack of calls leads to: the first of the game's own files in it, whose modules are
/// called `strobe:library/Ball`. A place without line and column is 0.
pub fn place(stack: &str) -> Option<(String, u32, u32)> { places(stack).next() }

/// All places in the project that a stack goes through, the last call first.
pub fn places(stack: &str) -> impl Iterator<Item = (String, u32, u32)> {
    stack.lines().filter_map(|line| {
        let (_, at) = line.split_once("strobe:")?;
        let at = at.trim_end().trim_end_matches(')');
        let mut parts = at.rsplitn(3, ':');
        let (column, line) = (parts.next()?.parse().ok()?, parts.next()?.parse().ok()?);
        Some((format!("{}.ts", parts.next()?), line, column))
    })
}
