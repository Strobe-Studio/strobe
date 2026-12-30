//! Every symbol of a .swf as a clip of its own, for a game that is made again. Nothing is opened up: a clip names
//! the clips in it, so a part that is drawn anew is new in every movement.
use super::*;
use super::media;
use super::names::{Said, newer, said};
use super::words;
use std::collections::HashSet;
use strobe_player::{Blend, Kind, Letters, Play, format::Label, settings::{Type, reserved, reachable, Setting}};
use serde_json::Value as Json;
use swf::avm1::{read::Reader, types::{Action, Value}};

/// How far a corner may be from where Flash had it, in pixels, when frames are left to a tween.
pub const NEAR: f32 = 0.08;

/// What a frame's script does, when it is one of the few things a timeline can do by itself.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Act { Stop, Remove, Other }

/// Reads the actions of a frame. None when there are none.
fn act(data: &[u8]) -> Option<Act> {
    let (mut r, mut pool, mut said) = (Reader::new(data), vec![], vec![]);
    while !r.get_ref().is_empty() {
        said.push(match r.read_action() {
            Ok(Action::End) => break,
            Ok(Action::ConstantPool(p)) => { pool = p.map(|s| s.map(words).unwrap_or_default()).collect(); continue }
            Ok(Action::Push(values)) => {
                said.extend(values.map(|v| match v {
                    Ok(Value::Str(s)) => format!("'{}'", words(s)),
                    Ok(Value::ConstantPool(i)) => format!("'{}'", pool.get(i as usize).map_or("", String::as_str)),
                    Ok(Value::Int(0)) => "0".into(),
                    Ok(Value::Double(0.0) | Value::Float(0.0)) => "0".into(),
                    _ => "?".into(),
                }));
                continue
            }
            Ok(Action::GetVariable) => "get", Ok(Action::RemoveSprite) => "remove", Ok(Action::CallMethod) => "call", Ok(Action::Pop) => "pop", Ok(Action::Stop) => "stop",
            _ => "?",
        }.to_owned());
    }
    Some(match said.join(" ").as_str() {
        "" => return None,
        "stop" | "0 'this' get 'stop' call pop" => Act::Stop,
        "'this' get remove" | "0 'this' get 'removeMovieClip' call pop" => Act::Remove,
        _ => Act::Other,
    })
}

/// What a frame's script does by itself, when it is simple enough to become calls. Plan 594.
#[derive(Clone, Debug, PartialEq)]
pub enum Script {
    /// Each simple action in the order it is written. Several in a row are several calls.
    Simple(Vec<Simple>),
    /// Anything else: it is noted for the maker, and nothing is guessed.
    Complex,
}

/// One simple action a frame can do by itself.
#[derive(Clone, Debug, PartialEq)]
pub enum Simple {
    Stop,
    Play,
    /// `gotoAndStop` or `gotoAndPlay`, to a fixed label or frame number. `play` says it was a `gotoAndPlay`.
    Goto { label: Option<String>, frame: Option<u32>, play: bool },
    /// One call without arguments, by its name.
    Call(String),
}

/// Reads the actions of a frame into the script they become. None when there are none.
///
/// Only the few things a timeline can do by itself are read: stop, play, goto to a fixed label or number, and one
/// call without arguments. Anything else is `Script::Complex`, noted instead of guessed.
fn script(data: &[u8]) -> Option<Script> {
    let (mut r, mut pool) = (Reader::new(data), vec![]);
    let mut actions: Vec<Action> = vec![];
    while !r.get_ref().is_empty() {
        match r.read_action() {
            Err(_) => return Some(Script::Complex),
            Ok(Action::End) => break,
            Ok(Action::ConstantPool(p)) => { pool = p.map(|s| s.map(words).unwrap_or_default()).collect(); }
            Ok(Action::Unknown { .. }) => return Some(Script::Complex),
            Ok(a) => actions.push(a),
        }
    }
    if actions.is_empty() { return None }
    let mut out: Vec<Simple> = vec![];
    let mut i = 0;
    while i < actions.len() {
        match &actions[i] {
            Action::Stop => { out.push(Simple::Stop); i += 1; }
            Action::Play => { out.push(Simple::Play); i += 1; }
            Action::GotoFrame(g) => {
                let play = matches!(actions.get(i + 1), Some(Action::Play));
                out.push(Simple::Goto { label: None, frame: Some(g.frame as u32), play });
                i += if play { 2 } else { 1 };
            }
            Action::GotoLabel(l) => {
                let play = matches!(actions.get(i + 1), Some(Action::Play));
                out.push(Simple::Goto { label: Some(words(l.label)), frame: None, play });
                i += if play { 2 } else { 1 };
            }
            Action::Push(_) => match no_arg_call(&actions, i, &pool) {
                Some(name) => { out.push(Simple::Call(name)); i += 5; }
                None => return Some(Script::Complex),
            },
            _ => return Some(Script::Complex),
        }
    }
    Some(Script::Simple(out))
}

/// The name of the call without arguments that begins at `actions[at]`, when the actions from there are exactly one
/// such call: the object is pushed and got, the method's name is pushed, it is called, and the result is popped.
/// None for anything else, so a call with arguments or a deeper expression is not guessed.
fn no_arg_call(actions: &[Action], at: usize, pool: &[String]) -> Option<String> {
    let Action::Push(obj) = &actions[at] else { return None };
    let obj: Vec<Value> = obj.clone().collect::<Result<Vec<_>, _>>().ok()?;
    // The object may carry a zero before its name; every value must be a plain number or name.
    if obj.is_empty() || !obj.iter().all(|v| plain(v, pool)) { return None }
    if !matches!(actions.get(at + 1), Some(Action::GetVariable)) { return None }
    let Action::Push(name) = actions.get(at + 2)? else { return None };
    let name: Vec<Value> = name.clone().collect::<Result<Vec<_>, _>>().ok()?;
    if name.len() != 1 { return None }
    let s = match &name[0] { Value::Str(s) => *s, _ => return None };
    if !matches!(actions.get(at + 3), Some(Action::CallMethod)) { return None }
    if !matches!(actions.get(at + 4), Some(Action::Pop)) { return None }
    Some(words(s))
}

/// Whether a pushed value is a plain number or a name, and not something a script works out.
fn plain(v: &Value, pool: &[String]) -> bool {
    match v {
        Value::Int(_) | Value::Double(_) | Value::Float(_) | Value::Str(_) => true,
        Value::ConstantPool(i) => (*i as usize) < pool.len(),
        _ => false,
    }
}

/// The call one simple action becomes, or None when it has none. A bare `play()` goes on by itself, and a call whose
/// name is not a name is left out rather than guessed.
fn call_of(s: &Simple) -> Option<strobe_player::format::Action> {
    use strobe_player::format::Action as A;
    match s {
        Simple::Stop => Some(A::Stop(true)),
        Simple::Play => None,
        Simple::Goto { label: Some(l), play, .. } => Some(if *play { A::Play(l.clone()) } else { A::Goto(l.clone()) }),
        Simple::Goto { frame: Some(n), play, .. } => Some(if *play { A::Play(n.to_string()) } else { A::Goto(n.to_string()) }),
        Simple::Goto { .. } => None,
        Simple::Call(name) => reachable(name).then(|| A::Call(name.clone())),
    }
}

/// A sound that begins on a frame: which sound, and how it is told to play.
#[derive(Clone, Debug)]
pub struct SoundStart { pub at: u32, pub which: Which, pub info: swf::SoundInfo }

/// Which sound a frame names: by its number in the file, or by the name of its class.
#[derive(Clone, Debug)]
pub enum Which {
    Id(u16),
    Class(String),
}

/// A timeline: what stands on each frame, the names of frames, and what frames do.
#[derive(Default)]
pub struct Line { pub(super) frames: Vec<Stage>, pub labels: Vec<Label>, pub acts: BTreeMap<u32, Act>,
    /// The words of its frame scripts, and of those on what stands on it.
    pub tells: Vec<(u32, Said)>, pub handlers: Vec<Said>,
    /// The sounds that begin on its frames.
    pub sounds: Vec<SoundStart>,
    /// What each frame's script does by itself, by the frame it is on. Plan 594.
    pub scripts: BTreeMap<u32, Script>,
    /// What it has that is not brought in, with the frame.
    pub odd: Vec<(u32, &'static str)> }

fn timeline(tags: &[Tag]) -> Line {
    let mut l = Line { frames: play(tags, &mut BTreeSet::new()), ..Line::default() };
    if l.frames.is_empty() { l.frames.push(Stage::new()); }
    let (mut at, long) = (1, l.frames.len() as u32);
    for t in tags {
        // What comes after the last frame is never seen.
        if at > long { break }
        match t {
            Tag::ShowFrame => at += 1,
            Tag::FrameLabel(n) => {
                let name = words(n.label);
                if name.trim().is_empty() { continue }
                if l.labels.iter().any(|o| o.name == name) { l.odd.push((at, "A second frame with the same label: only the first has it.")); } else { l.labels.push(Label { at, name }); }
            }
            Tag::DoAction(data) => { if let Some(a) = act(data) { l.tells.push((at, said(data))); l.acts.entry(at).and_modify(|o| if *o != a { *o = Act::Other }).or_insert(a); } if let Some(s) = script(data) { l.scripts.insert(at, s); } },
            Tag::PlaceObject(p) if p.clip_actions.is_some() => l.handlers.extend(p.clip_actions.iter().flat_map(|c| &c.records).map(|r| said(r.action_data))),
            Tag::StartSound(s) => if s.sound_info.event == swf::SoundEvent::Stop { l.odd.push((at, "A frame stops a sound. Here nothing stops it.")) } else { l.sounds.push(SoundStart { at, which: Which::Id(s.id), info: s.sound_info.as_ref().clone() }) },
            Tag::StartSound2 { class_name, sound_info } => if sound_info.event == swf::SoundEvent::Stop { l.odd.push((at, "A frame stops a sound. Here nothing stops it.")) } else { l.sounds.push(SoundStart { at, which: Which::Class(words(class_name)), info: sound_info.as_ref().clone() }) },
            Tag::SoundStreamHead(_) | Tag::SoundStreamHead2(_) => l.odd.push((at, "A streamed sound begins here. Streamed sounds are left out for now.")),
            Tag::PlaceObject(p) if p.class_name.is_some() && matches!(p.action, PlaceObjectAction::None | PlaceObjectAction::Modify) => l.odd.push((at, "Something that is placed by the name of its class was left out.")),
            _ => {}
        }
    }
    l
}

/// A button's states are three frames. One that is missing looks like the one before it.
fn button(b: &swf::Button) -> Line {
    use swf::ButtonState as S;
    let mut l = Line::default();
    for (i, (name, state)) in [("up", S::UP), ("over", S::OVER), ("down", S::DOWN)].into_iter().enumerate() {
        let shown: Stage = b.records.iter().enumerate().filter(|(_, r)| r.states.contains(state)).map(|(n, r)| (r.depth, pressed(r, n as u32 + 1))).collect();
        l.frames.push(if shown.is_empty() { l.frames.last().cloned().unwrap_or_default() } else { shown });
        l.labels.push(Label { at: i as u32 + 1, name: name.into() });
    }
    if b.records.iter().any(|r| r.states.contains(S::HIT_TEST)) { l.odd.push((1, "The area that can be pressed is left out for now: the drawing itself is pressed.")); }
    l.handlers = b.actions.iter().map(|a| said(a.action_data)).collect();
    if !b.actions.is_empty() { l.odd.push((1, "A button has a script.")); }
    l
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Sort { Sprite, Button, Shape, Morph, Text }
impl Sort {
    pub fn word(self) -> &'static str { ["Sprite", "Button", "Shape", "Morph", "Text"][self as usize] }
}

/// Everything in the file that can stand on a stage, by its number. The main timeline is number 0.
pub struct Book { pub lines: BTreeMap<u16, Line>, pub sorts: BTreeMap<u16, Sort>, pub(super) movie: Movie,
    /// What cannot be shown yet, and why.
    pub others: BTreeMap<u16, &'static str>,
    /// Drawings filled with a picture.
    pub pictured: BTreeSet<u16>,
    /// What stands only in the area of a button that can be pressed.
    pub hit: BTreeSet<u16>,
    /// The sounds of the file, by their number in it.
    pub sounds: BTreeMap<u16, media::Sound>,
    /// The words of scripts that stand on no timeline: classes.
    pub classes: Vec<Said>,
    /// The edit texts, by their number in the file.
    pub texts: BTreeMap<u16, words::Text>,
    /// The words of each DefineText, which stays a drawing, by its number in the file.
    pub text_words: BTreeMap<u16, String>,
    /// The outline each DefineText's placement bakes into its drawing, by the character's number.
    /// Only DefineText characters are here, for a shape's glow is drawn nowhere.
    pub outlines: HashMap<u16, (Color, f32)> }

impl Book {
    pub fn read(tags: &[Tag]) -> Book {
        let mut art = HashMap::new();
        drawings(tags, &mut art, false);
        // The name of each font, by its number in the file, so an edit text can be given a style after it.
        let mut fonts = BTreeMap::new();
        for t in tags { match t { Tag::DefineFont2(f) => { fonts.insert(f.id, words(f.name)); }, Tag::DefineFontInfo(f) => { fonts.insert(f.id, words(f.name)); }, _ => {} } }
        // The codes of each font's glyphs, by its number in the file, so a DefineText's words can be read.
        let mut codes: BTreeMap<u16, Vec<u16>> = BTreeMap::new();
        for t in tags { if let Tag::DefineFont2(f) = t { codes.insert(f.id, f.glyphs.iter().map(|g| g.code).collect()); } }
        let mut b = Book { lines: BTreeMap::new(), sorts: BTreeMap::new(), movie: Movie { sprites: HashMap::new(), art }, others: BTreeMap::new(), pictured: BTreeSet::new(), hit: BTreeSet::new(), sounds: BTreeMap::new(), classes: vec![], texts: BTreeMap::new(), text_words: BTreeMap::new(), outlines: HashMap::new() };
        for t in tags {
            let (id, sort) = match t {
                Tag::DefineSprite(s) => { b.lines.insert(s.id, timeline(&s.tags)); (s.id, Sort::Sprite) }
                Tag::DefineButton(d) | Tag::DefineButton2(d) => {
                    b.hit.extend(d.records.iter().filter(|r| r.states.contains(swf::ButtonState::HIT_TEST)).map(|r| r.id));
                    b.lines.insert(d.id, button(d));
                    (d.id, Sort::Button)
                }
                Tag::DefineShape(s) => {
                    let later = s.shape.iter().filter_map(|r| match r { ShapeRecord::StyleChange(c) => c.new_styles.as_ref(), _ => None });
                    if later.chain([&s.styles]).flat_map(|s| &s.fill_styles).any(|f| matches!(f, FillStyle::Bitmap { .. })) { b.pictured.insert(s.id); }
                    (s.id, Sort::Shape)
                }
                Tag::DefineMorphShape(m) => (m.id, Sort::Morph),
                Tag::DefineText(t) | Tag::DefineText2(t) => { let w = words::define_text(t, &codes); if !w.trim().is_empty() { b.text_words.insert(t.id, w); } (t.id, Sort::Text) },
                Tag::DefineEditText(e) => { b.texts.insert(e.id(), words::read(e, &fonts)); continue }
                Tag::DefineBits { id, .. } | Tag::DefineBitsJpeg2 { id, .. } => { b.others.insert(*id, "A picture is left out for now."); continue }
                Tag::DefineBitsJpeg3(j) => { b.others.insert(j.id, "A picture is left out for now."); continue }
                Tag::DefineBitsLossless(l) => { b.others.insert(l.id, "A picture is left out for now."); continue }
                Tag::DefineVideoStream(v) => { b.others.insert(v.id, "A video is left out."); continue }
                Tag::DefineSound(s) => { b.sounds.insert(s.id, media::Sound { format: s.format.clone(), num_samples: s.num_samples, data: s.data.to_vec() }); continue }
                Tag::DoInitAction { action_data, .. } => { b.classes.push(said(action_data)); continue }
                _ => continue,
            };
            b.sorts.insert(id, sort);
        }
        b.sorts.remove(&0);
        b.lines.insert(0, timeline(tags));
        // The outlines baked into the drawings, as drawings() found them, for the DefineText characters only.
        outlines(tags, &mut b.outlines);
        b.outlines.retain(|id, _| b.sorts.get(id) == Some(&Sort::Text));
        // Scripts of ActionScript 3 are in classes, and frames are methods of the class of their sprite.
        let mut code: HashMap<String, Vec<(u32, Said)>> = HashMap::new();
        for data in tags.iter().filter_map(|t| match t { Tag::DoAbc(d) => Some(*d), Tag::DoAbc2(d) => Some(d.data), _ => None }) { code.extend(newer(data, &mut b.classes)); }
        for c in tags.iter().flat_map(|t| match t { Tag::SymbolClass(all) => all.as_slice(), _ => &[] }) {
            if let (Some(l), Some(t)) = (b.lines.get_mut(&c.id), code.remove(&words(c.class_name))) { l.tells = t; }
        }
        b
    }

    /// What a drawing covers, from its own zero point.
    pub fn ink(&self, id: u16, ratio: u16) -> Option<[f64; 4]> {
        let a = self.movie.art.get(&id)?;
        let b = a.covers(ratio);
        Some(boxed(a.turned, [b[0], b[1], b[0] + b[2], b[1] + b[3]]))
    }

    /// The clips and drawings on a timeline, once for each frame they are on.
    pub(super) fn on(&self, line: u16) -> impl Iterator<Item = &Thing> { self.lines.get(&line).into_iter().flat_map(|l| &l.frames).flat_map(|s| s.values()) }

    /// Every timeline, those inside others first. Also which clip would be inside itself through which other.
    pub fn inner_first(&self) -> (Vec<u16>, HashSet<(u16, u16)>) {
        fn go(b: &Book, id: u16, path: &mut Vec<u16>, done: &mut HashSet<u16>, out: &mut Vec<u16>, loops: &mut HashSet<(u16, u16)>) {
            if !done.insert(id) { return }
            path.push(id);
            for c in b.on(id).map(|t| t.what).filter(|c| b.lines.contains_key(c)).collect::<BTreeSet<_>>() {
                if path.contains(&c) { loops.insert((id, c)); } else { go(b, c, path, done, out, loops); }
            }
            path.pop();
            out.push(id);
        }
        let (mut out, mut loops, mut done) = (vec![], HashSet::new(), HashSet::new());
        for id in self.lines.keys() { go(self, *id, &mut vec![], &mut done, &mut out, &mut loops); }
        (out, loops)
    }

    /// How instances of a clip play: whether they are held on the first frame, and whether they play only once.
    fn plays(&self, id: u16) -> (Play, bool) {
        let Some(l) = self.lines.get(&id) else { return (Play::Own, false) };
        let (first, last) = (l.acts.get(&1), l.acts.get(&(l.frames.len() as u32)));
        // One frame has nothing to stop, and what is in it goes on moving.
        if l.frames.len() == 1 { return (Play::Own, last == Some(&Act::Remove)) }
        if first == Some(&Act::Stop) { (Play::Hold, false) } else { (Play::Own, matches!(last, Some(Act::Stop | Act::Remove))) }
    }
}

/// What to tell at the end: under which heading, in which words, and where.
#[derive(Default)]
pub struct Notes(pub BTreeMap<(&'static str, String), Vec<String>>);
impl Notes {
    pub fn add(&mut self, group: &'static str, says: impl Into<String>, place: impl Into<String>) { self.0.entry((group, says.into())).or_default().push(place.into()); }
}
pub const SCRIPTS: &str = "Scripts";
pub const LEFT: &str = "Left out";
pub const NAMES: &str = "Names";
pub const KEYS: &str = "Movements";
pub const TEXTS: &str = "Texts";

/// Adds the sounds that begin on a timeline to its scene as calls, and notes what is not brought along.
/// `files` are the files of the sounds that were imported, by their number in the file. `classes` say which
/// ActionScript 3 class is which sound. `called` is what the notes call this timeline.
pub fn sounds_on(scene: &mut Scene, line: &Line, files: &BTreeMap<u16, String>, classes: &BTreeMap<String, u16>, called: &str, notes: &mut Notes) {
    for s in &line.sounds {
        let id = match &s.which { Which::Id(id) => Some(*id), Which::Class(name) => classes.get(name).copied() };
        let Some(id) = id.filter(|id| files.contains_key(id)) else {
            let says = match &s.which {
                Which::Id(id) => format!("A sound begins here, but the sound it names ({id}) was not brought in."),
                Which::Class(name) => format!("A sound begins here, but the class {name} is not a sound that was brought in."),
            };
            notes.add(LEFT, says, format!("{called}, frame {}", s.at));
            continue
        };
        scene.calls.push(strobe_player::format::FrameCall { at: s.at, action: strobe_player::format::Action::Sound(files[&id].clone()) });
        if s.info.num_loops > 1 { notes.add(LEFT, format!("It is told to loop {} times. Here it plays once.", s.info.num_loops), format!("{called}, frame {}", s.at)); }
        if let Some(e) = &s.info.envelope && e.iter().any(|p| p.left_volume != 1.0 || p.right_volume != 1.0) { notes.add(LEFT, "Its volume is not the same all the way. Here it plays as loud as it is.", format!("{called}, frame {}", s.at)); }
    }
}

/// A clip's box: its size, and where Flash's zero point is in it, in pixels and as a part of it.
#[derive(Clone, Copy, Debug)]
pub struct Fit { pub zero: [f64; 2], pub size: [f64; 2], pivot: [f64; 2],
    /// Left, top, right and bottom of what can be seen, from the zero point.
    seen: Option<[f64; 4]> }

impl Fit {
    pub fn new(seen: Option<[f64; 4]>) -> Fit {
        let [l, t, r, b] = seen.unwrap_or([0.0; 4]);
        let ((x, w, px), (y, h, py)) = (side(l, r), side(t, b));
        Fit { zero: [x, y], size: [w, h], pivot: [px, py], seen }
    }
    pub fn stage(size: [f64; 2]) -> Fit { Fit { zero: [0.0; 2], size, pivot: [0.0; 2], seen: None } }
}

/// Where zero is, how long the side is, and which part of it zero is at. Files keep pivots as thousandths, so the side
/// may grow by as much as makes the zero point fall on one.
fn side(from: f64, to: f64) -> (f64, f64, f64) {
    let up = |n: f64| ((n * 100.0 - 1e-6).ceil() / 100.0).clamp(1.0, 8192.0);
    let at = |size: f64| { let p = -from / size * 1000.0; let p = if (p - p.round()).abs() < 1e-4 { p.round() } else { p.ceil() } / 1000.0; (p * size, size, p) };
    let (zero, size, p) = at(up(to - from));
    if zero + to <= size + 0.005 { (zero, size, p) } else { at(up((to - from) / 0.999)) }
}

fn around(a: Option<[f64; 4]>, b: [f64; 4]) -> Option<[f64; 4]> { Some(a.map_or(b, |a| [a[0].min(b[0]), a[1].min(b[1]), a[2].max(b[2]), a[3].max(b[3])])) }

/// The box round a box that is placed.
pub fn boxed(m: M, [l, t, r, b]: [f64; 4]) -> [f64; 4] {
    let at = [[l, t], [r, t], [l, b], [r, b]].map(|[x, y]| [m[0] * x + m[2] * y + m[4], m[1] * x + m[3] * y + m[5]]);
    let least = |i: usize| at.iter().map(|p| p[i]).fold(f64::MAX, f64::min);
    let most = |i: usize| at.iter().map(|p| p[i]).fold(f64::MIN, f64::max);
    [least(0), least(1), most(0), most(1)]
}

/// Makes the clips, once it is settled which symbols become one and what they are called.
/// The name a setting of an edit text takes: the variable it was tied to, such as "_root.score", or else the
/// instance's own name. None when neither can be a name code uses.
fn setting_name(t: &Thing, text: &words::Text) -> Option<String> {
    let from_variable = text.variable.as_ref().and_then(|v| v.rsplit(['.', '/']).next()).map(str::to_owned).filter(|n| reachable(n));
    let from_instance = t.name.as_ref().map(|n| n.trim()).filter(|n| reachable(n)).map(str::to_owned);
    from_variable.or(from_instance)
}

pub struct Maker<'a> { pub book: &'a Book,
    /// The file of each clip, and what notes call it.
    pub files: &'a BTreeMap<u16, String>, pub called: &'a dyn Fn(u16) -> String,
    pub out: &'a BTreeSet<u16>, pub loops: &'a HashSet<(u16, u16)>, pub fits: HashMap<u16, Fit>, pub fps: f32, pub far: f32 }

impl Maker<'_> {
    /// Whether a thing can be drawn on this timeline.
    pub(super) fn shows(&self, line: u16, t: &Thing) -> bool {
        !t.mask && !self.out.contains(&t.what) && !self.loops.contains(&(line, t.what)) && (self.files.contains_key(&t.what) || self.book.movie.art.contains_key(&t.what) || self.book.texts.contains_key(&t.what))
    }

    /// The setting of each edit text on a timeline that has a name to go by. Its text will show `{name}`, and the
    /// setting begins with the words the text had. A name every clip already has gets "Text" behind it.
    pub fn settings(&self, id: u16, notes: &mut Notes) -> BTreeMap<u32, Setting> {
        let mut out: BTreeMap<u32, Setting> = BTreeMap::new();
        let mut taken: BTreeSet<String> = BTreeSet::new();
        let me = (self.called)(id);
        for t in self.book.on(id).filter(|t| self.shows(id, t)) {
            let Some(text) = self.book.texts.get(&t.what) else { continue };
            let Some(base) = setting_name(t, text) else { continue };
            // A name every clip has already, or one another setting took, gets "Text" behind it; and if that
            // name is taken too, "Text" behind it again, until the name is free.
            let mut name = base.clone();
            let mut renamed = false;
            while reserved(&name) || taken.contains(&name) { name.push_str("Text"); renamed = true; }
            if renamed { notes.add(NAMES, "Every clip has something of this name already, so the setting got \"Text\" behind it.", format!("{base} in {me}")); }
            taken.insert(name.clone());
            out.insert(t.serial, Setting { name: name.clone(), kind: Type::Text, value: Json::String(text.initial.clone()), min: None, max: None, options: vec![] });
        }
        out
    }

    /// Settles the box of a clip. What is inside it has to have one already.
    pub fn fit(&mut self, id: u16) {
        let mut seen = self.book.ink(id, 0);
        for t in self.book.on(id).filter(|t| self.shows(id, t)) {
            let of = if self.files.contains_key(&t.what) { self.fits.get(&t.what).and_then(|f| f.seen) } else { self.book.ink(t.what, t.ratio) };
            if let Some(b) = of { seen = around(seen, boxed(t.place, b)); }
        }
        self.fits.insert(id, Fit::new(seen.filter(|b| b.iter().all(|n| n.abs() < 1e6))));
    }

    /// From the box of a clip or drawing, as parts of it, to the thing's own coordinates.
    fn frame(&self, what: u16) -> Option<M> {
        if let (Some(_), Some(f)) = (self.files.get(&what), self.fits.get(&what)) { return Some([f.size[0], 0.0, 0.0, f.size[1], -f.zero[0], -f.zero[1]]) }
        let a = self.book.movie.art.get(&what)?;
        let b = a.covers(0);
        Some(within(a.turned, [b[2], 0.0, 0.0, b[3], b[0], b[1]]))
    }

    /// A point of a thing as a part of its box, rounded as the file rounds a pivot.
    pub(super) fn turning(&self, t: &Thing, at: [f64; 2]) -> Option<[f64; 2]> {
        super::keys::inside(&self.frame(t.what)?, at).map(|p| p.map(|n| (n * 1000.0).round() / 1000.0)).filter(|p| p.iter().all(|n| n.abs() < 1e5))
    }

    /// Where a thing has such a point, on the timeline it is on.
    pub(super) fn turned(&self, t: &Thing, [u, v]: [f64; 2]) -> Option<[f64; 2]> {
        let m = within(t.place, self.frame(t.what)?);
        Some([m[0] * u + m[2] * v + m[4], m[1] * u + m[3] * v + m[5]])
    }

    /// A thing on a frame: an instance of its clip, the drawing itself when it has none, or the text of an edit text.
    /// It turns around `turn`, a part of its box. None: a clip's zero point, and the middle of a drawing.
    /// An edit text with a glow or shadow that acts as an outline becomes two texts, the outline behind.
    pub(super) fn shape(&self, t: &Thing, zero: [f64; 2], name: Option<&String>, turn: Option<[f64; 2]>, settings: &BTreeMap<u32, Setting>) -> Option<Vec<Shape>> {
        let place = within([1.0, 0.0, 0.0, 1.0, zero[0], zero[1]], t.place);
        if let Some(text) = self.book.texts.get(&t.what) { return self.text(t, text, place, name, settings) }
        let mut s = match (self.files.get(&t.what), self.fits.get(&t.what)) {
            (Some(file), Some(fit)) => {
                let mut s = Shape { src: Some(file.clone()), name: name.cloned(), ..Shape::new(format!("{}-{}", t.what, t.serial), Kind::Clip, 0.0, 0.0, 0.0, 0.0) };
                (s.play, s.once) = self.book.plays(t.what);
                // Mirrored, the zero point is as far from the other side.
                let [u, py] = turn.unwrap_or(fit.pivot);
                let px = if place[0] * place[3] - place[1] * place[2] < 0.0 { 1.0 - u } else { u };
                let at = turn.and_then(|q| self.turned(t, q)).map_or([place[4], place[5]], |p| [p[0] + zero[0], p[1] + zero[1]]);
                s.pivot = Some([px as f32, py as f32]).filter(|p| *p != [0.5; 2]);
                let corner = within(place, [1.0, 0.0, 0.0, 1.0, -fit.zero[0], -fit.zero[1]]);
                s.set_placing(&Transform::from_array(corner.map(|n| n as f32)), fit.size.map(|n| n as f32));
                colour(&mut s, t.tone);
                tidy(&mut s);
                // The place that counts is the pivot's.
                (s.x, s.y) = (cents(at[0] - px * s.w as f64), cents(at[1] - py * s.h as f64));
                s
            }
            _ => {
                let mut s = self.book.movie.shape(&Leaf { id: t.serial.to_string(), what: t.what, place, tone: t.tone, ratio: t.ratio }, 1.0)?;
                let at = turn.and_then(|q| Some((q, self.turned(t, q)?)));
                if let Some(([u, v], _)) = at { let m = s.placing([1.0; 2]); s.pivot = Some([if s.flip { 1.0 - u } else { u } as f32, v as f32]); s.set_placing(&m, [1.0; 2]); }
                tidy(&mut s);
                if let (Some([px, py]), Some((_, [x, y]))) = (s.pivot, at) { (s.x, s.y) = (cents(x + zero[0] - (px * s.w) as f64), cents(y + zero[1] - (py * s.h) as f64)); }
                s.pivot = s.pivot.filter(|p| *p != [0.5; 2]);
                s
            }
        };
        s.blend = blend(t.blend).unwrap_or_default();
        if t.hidden { s.opacity = 0.0; }
        // Things parked far away are not worth a file that cannot be read.
        [s.x, s.y, s.w, s.h].iter().chain(s.pivot.iter().flatten()).all(|n| n.is_finite() && n.abs() < 1e6).then_some(vec![s])
    }

    /// An edit text as a text shape, with an outline behind it when a glow or shadow acts as one. Both show the same words.
    fn text(&self, t: &Thing, text: &words::Text, place: M, name: Option<&String>, settings: &BTreeMap<u32, Setting>) -> Option<Vec<Shape>> {
        let [l, top, r, b] = boxed(place, text.bounds);
        let (w, h) = ((r - l) as f32, (b - top) as f32);
        if !(w.is_finite() && h.is_finite() && w.abs() < 1e6 && h.abs() < 1e6) || w <= 0.0 || h <= 0.0 { return None }
        let id = format!("{}-{}", t.what, t.serial);
        let outline_id = format!("{id}Outline");
        // The scale of the place, for the width of an outline.
        let scale = (place[0].hypot(place[1]) + place[2].hypot(place[3])) / 2.0;
        let outline = t.filters.iter().find_map(|f| words::outline(f, scale));
        let mut front = Shape::new(id, Kind::Text, cents(l as f64), cents(top as f64), cents(w as f64), cents(h as f64));
        // A text with a setting shows `{name}`; the setting begins with the words it had.
        front.text = Some(match settings.get(&t.serial) { Some(s) => format!("{{{}}}", s.name), None => text.initial.clone() });
        front.fill = text.color.clone();
        front.letters = Some(Box::new(Letters { size: text.size, align: text.align, valign: text.valign, ..Default::default() }));
        // A style named after the font, so the maker can put the real font file under it later.
        front.style = words::style(text);
        front.name = name.cloned();
        let mut out = vec![];
        if let Some((colour, width)) = outline {
            let mut behind = front.clone();
            behind.id = outline_id;
            behind.fill = Some(colour.clone());
            behind.stroke = Some(colour);
            behind.width = cents(width as f64).max(0.1);
            out.push(behind);
        }
        out.push(front);
        for s in &mut out { s.blend = blend(t.blend).unwrap_or_default(); if t.hidden { s.opacity = 0.0; } }
        out.iter().all(|s| [s.x, s.y, s.w, s.h].iter().all(|n| n.is_finite() && n.abs() < 1e6)).then_some(out)
    }

    /// The names of the instances on a timeline, by their serial number. No two on one frame have the same.
    pub fn names(&self, id: u16, notes: &mut Notes) -> BTreeMap<u32, String> {
        let me = (self.called)(id);
        let mut out: BTreeMap<u32, String> = BTreeMap::new();
        for t in self.book.on(id).filter(|t| self.shows(id, t) && self.files.contains_key(&t.what)) {
            let Some(n) = t.name.as_ref().filter(|n| !n.trim().is_empty() && !out.contains_key(&t.serial)) else { continue };
            let new = if reserved(n) { format!("{n}Clip") } else { n.clone() };
            if new != *n { notes.add(NAMES, "Every clip has something of this name already, so the instance got \"Clip\" behind it.", format!("{n} in {me}")); }
            out.insert(t.serial, new);
        }
        let mut taken: BTreeSet<String> = out.values().cloned().collect();
        for stage in &self.book.lines[&id].frames {
            let mut met: BTreeMap<String, u32> = BTreeMap::new();
            for t in stage.values() {
                let Some(n) = out.get(&t.serial).cloned() else { continue };
                if met.get(&n).is_none_or(|o| *o == t.serial) { met.insert(n, t.serial); continue }
                let new = (2..).map(|i| format!("{n}{i}")).find(|n| !taken.contains(n)).unwrap_or_default();
                notes.add(NAMES, "Two instances on one frame had the same name, so one got a number.", format!("{new} in {me}"));
                taken.insert(new.clone());
                met.insert(new.clone(), t.serial);
                out.insert(t.serial, new);
            }
        }
        out
    }

    /// The file of a clip, or of the main scene, which is number 0. `own` are the layers as the maker had them.
    pub fn scene(&self, id: u16, name: &str, own: Option<Vec<Layer>>, notes: &mut Notes) -> Scene {
        let fit = self.fits[&id];
        let mut scene = Scene { size: fit.size.map(|n| n as f32), fps: self.fps, length: 1, background: String::new(), layers: vec![], ..Scene::new(name) };
        match self.book.lines.get(&id) {
            Some(line) => { (scene.length, scene.labels) = (line.frames.len() as u32, line.labels.clone()); self.tell(id, line, notes); scene.calls = self.calls(id, line); let settings = self.settings(id, notes); scene.settings = settings.values().cloned().collect(); scene.layers = own.unwrap_or_else(|| self.layers(id, line, fit.zero, notes, &settings)); }
            None => {
                // A drawing on its own.
                let mut l = Layer::new("layer-1", "Layer 1");
                let place = [1.0, 0.0, 0.0, 1.0, fit.zero[0], fit.zero[1]];
                l.keys[0].shapes = self.book.movie.shape(&Leaf { id: "1".into(), what: id, place, tone: PLAIN, ratio: 0 }, 1.0).map(|mut s| { tidy(&mut s); s }).into_iter().collect();
                scene.layers.push(l);
            }
        }
        if scene.layers.is_empty() { scene.layers.push(Layer::new("layer-1", "Layer 1")); }
        scene
    }

    /// The calls a frame's script becomes. Plan 594. A frame too complicated gets no calls; `tell` notes it. A stop
    /// that 584 already made `hold` or `once` of stays, and gets no call.
    fn calls(&self, id: u16, line: &Line) -> Vec<strobe_player::format::FrameCall> {
        use strobe_player::format::FrameCall;
        let (play, once) = self.book.plays(id);
        let long = line.frames.len() as u32;
        let mut out = vec![];
        for (at, script) in &line.scripts {
            let Script::Simple(simple) = script else { continue };
            for s in simple {
                if matches!(s, Simple::Stop) && id != 0 && (long == 1 || play == Play::Hold && *at == 1 || once && *at == long) { continue }
                if let Some(action) = call_of(s) { out.push(FrameCall { at: *at, action }); }
            }
        }
        out
    }

    /// A layer for each depth, back to front, each with keys of its own.
    fn layers(&self, id: u16, line: &Line, zero: [f64; 2], notes: &mut Notes, settings: &BTreeMap<u32, Setting>) -> Vec<Layer> {
        let names = self.names(id, notes);
        let grain = Grain { finer: 1, far: self.far, near: Some(NEAR) };
        let mut out: Vec<Layer> = vec![];
        for depth in line.frames.iter().flat_map(|s| s.keys().copied()).collect::<BTreeSet<_>>() {
            let frames: Vec<Vec<Shape>> = line.frames.iter().map(|s| s.get(&depth).filter(|t| self.shows(id, t)).and_then(|t| self.shape(t, zero, names.get(&t.serial), None, settings)).unwrap_or_default()).collect();
            if frames.iter().all(Vec::is_empty) { continue }
            let n = out.len() + 1;
            out.push(Layer { keys: keys(frames, &grain), ..Layer::new(format!("layer-{n}"), format!("Layer {n}")) });
        }
        out
    }

    /// Notes what this timeline has that does not come along.
    fn tell(&self, id: u16, line: &Line, notes: &mut Notes) {
        let me = (self.called)(id);
        let long = line.frames.len() as u32;
        for (at, says) in &line.odd { notes.add(if says.ends_with("script.") { SCRIPTS } else { LEFT }, *says, format!("{me}, frame {at}")); }
        let (play, once) = self.book.plays(id);
        for (at, act) in &line.acts {
            // Plan 594: a frame simple enough becomes calls and is not noted; only a frame with anything more is
            // noted. What 584 already made hold or once of stays, and is not noted again.
            let done = id != 0 && match act { Act::Stop => long == 1 || play == Play::Hold && *at == 1 || once && *at == long, Act::Remove => once && *at == long, Act::Other => false };
            let complex = !matches!(line.scripts.get(at), Some(Script::Simple(_)));
            match (act, done, complex) {
                (Act::Remove, true, _) => notes.add(SCRIPTS, "Removes itself at its end. Here it plays once and stays on its last frame.", me.clone()),
                (_, true, _) => {}
                (_, _, false) => {}
                (Act::Stop, _, true) => notes.add(SCRIPTS, "Stops here. Here it plays on.", format!("{me}, frame {at}")),
                (Act::Remove, _, true) => notes.add(SCRIPTS, "Removes itself here. Here it plays on.", format!("{me}, frame {at}")),
                (Act::Other, _, true) => notes.add(SCRIPTS, "A frame has a script.", format!("{me}, frame {at}")),
            }
        }
        let mut told = HashSet::new();
        for (i, t) in line.frames.iter().enumerate().flat_map(|(i, s)| s.values().map(move |t| (i, t))) {
            let what = t.name.clone().unwrap_or_else(|| (self.called)(t.what));
            let mut say = |group, says: &str| if told.insert((t.serial, t.what, says.to_owned())) { notes.add(group, says, format!("{me}, frame {}: {what}", i + 1)); };
            if t.mask { say(LEFT, "A mask is not drawn, and what it covered is drawn whole."); continue }
            if t.scripted { say(SCRIPTS, "An instance has a script."); }
            if self.loops.contains(&(id, t.what)) { say(LEFT, "A clip that is inside itself was left out there."); }
            else if self.out.contains(&t.what) { say(LEFT, "One of Flash's own components stood here."); }
            else if let Some(why) = self.book.others.get(&t.what) { say(LEFT, why); }
            else if !self.shows(id, t) { say(LEFT, "Something that is not in this file was left out."); }
            // A glow or shadow that acts as an outline on text is drawn; every other filter is noted with its numbers.
            let is_text = self.book.texts.contains_key(&t.what) || self.book.outlines.contains_key(&t.what);
            let scale = (t.place[0].hypot(t.place[1]) + t.place[2].hypot(t.place[3])) / 2.0;
            for f in &t.filters {
                if is_text && words::outline(f, scale).is_some() { continue }
                say(LEFT, &format!("A filter is left out: {}.", words::says(f)));
            }
            if let Some(text) = self.book.texts.get(&t.what) && text.input { say(LEFT, "Typing is not possible here."); }
            if let Some(words) = self.book.text_words.get(&t.what) { say(TEXTS, &format!("A text that does not change is a drawing. Its words: {words}")); }
            if blend(t.blend).is_none() { say(LEFT, "Its way of mixing colours (invert, alpha or erase) does not exist here. It is drawn as it is."); }
        }
    }
}

fn cents(n: f64) -> f32 { ((n * 100.0).round() / 100.0 + 0.0) as f32 }

/// Rounds as the file does, so what is compared is what will be read.
fn tidy(s: &mut Shape) {
    // A thing pressed flat has no size, and may come out a hair below that.
    (s.w, s.h) = (s.w.max(0.0), s.h.max(0.0));
    for n in [&mut s.x, &mut s.y, &mut s.w, &mut s.h, &mut s.rot, &mut s.skew, &mut s.opacity] { *n = cents(*n as f64); }
    for n in [&mut s.mix, &mut s.tinted] { *n = (*n * 1000.0).round() / 1000.0; }
}

fn blend(b: swf::BlendMode) -> Option<Blend> {
    use swf::BlendMode as B;
    Some(match b {
        B::Normal | B::Layer => Blend::Normal, B::Multiply => Blend::Multiply, B::Screen => Blend::Screen, B::Lighten => Blend::Lighten, B::Darken => Blend::Darken,
        B::Difference => Blend::Difference, B::Add => Blend::Add, B::Subtract => Blend::Subtract, B::Overlay => Blend::Overlay, B::HardLight => Blend::Hard,
        B::Invert | B::Alpha | B::Erase => return None,
    })
}
