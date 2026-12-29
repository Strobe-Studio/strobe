//! Everything on the stage of a running game, and how it moves on.
//!
//! Whatever walks the tree goes from the outside in, layers and shapes back to front.
use crate::actions::{Due, Ear};
use crate::buttons::Hand;
use crate::input::Input;
use crate::maps::Stand;
use crate::node::{Clip, Clock, Node, Prop, Shelf, listed};
use crate::sounds::Sounds;
use crate::words::hint;
use serde::Serialize;
use serde_json::Value;
use std::borrow::Cow;
use std::collections::{BTreeSet, HashMap, HashSet, VecDeque};
use std::sync::Arc;
use strobe_player::play::{self, DEPTH, Since};
use strobe_player::strobe_map::Reach;
use strobe_player::{Kind, Layer, Library, Living, Mark, Painter, Placed, Play, Resize, Scene, Setting, Shape, Shown, Transform, Values, names, point, settings};

/// An instance that is on the stage. 0 is the scene itself. Numbers are not used again while a scene is open.
pub type Id = u32;

/// Where files come from: a project, or a packed game.
pub trait Files {
    /// A scene or clip, read and checked. Err says why not.
    fn scene(&mut self, path: &str) -> Result<Arc<Scene>, String>;
    /// The file that a name stands for. `stem` is its path without the ending, and `what` is "scene" or "clip". When there
    /// are two, it is the first of `names::both`.
    fn find(&mut self, stem: &str, what: &str) -> Option<String>;
    /// What is needed to draw it, now or as soon as it is there.
    fn library(&mut self, path: &str) -> &Library;
    /// The files of all clips there are, to say which one somebody may have meant. None: nobody knows.
    fn clips(&mut self) -> Option<Vec<String>> { None }
    /// The text of a table or of other data. Err says why there is none.
    fn text(&mut self, path: &str) -> Result<String, String>;
    /// The files of all tables and data there are, as for the clips.
    fn tables(&mut self) -> Option<Vec<String>> { None }
    /// The files of all sounds there are.
    fn sounds(&mut self) -> Vec<String> { vec![] }
    /// For how many seconds a sound is heard, as it is set beside its file and varied by this seed. Err says why it cannot be.
    fn sound(&mut self, path: &str, _seed: u32) -> Result<f64, String> { Err(format!("{path} cannot be played here.")) }
    /// Keeps a text under a name, or forgets it. Err says why it could not be kept.
    fn keep(&mut self, _name: &str, _text: Option<&str>) -> Result<(), String> { Err("Nothing can be kept here.".into()) }
    /// The text that was kept under a name, as JSON. One that is broken is given as it is, and is told then.
    fn kept(&mut self, _name: &str) -> Option<String> { None }
    /// The names under which something is kept, sorted.
    fn kept_names(&mut self) -> Vec<String> { vec![] }
}

/// Where to play from.
#[derive(Clone, Debug, PartialEq)]
pub enum From { Here, Frame(u32), Label(String) }

/// How to play. "then" is a label to go on with, round and round, after playing once.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct How {
    /// False: go there and stand.
    pub run: bool,
    pub once: bool,
    pub then: Option<String> }

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum News {
    New { id: Id, file: String, holder: Id, name: Option<String> },
    Gone(Id),
    /// What plays once is over. The label is the part that code played.
    End { id: Id, label: Option<String> },
    /// The mouse has come to an instance that reacts, or has left it.
    Over(Id), Out(Id),
    /// Something that was held down on an instance was let go: on it, which comes before its press, or beside it.
    Release(Id),
    /// It went down and was let go on the same instance.
    Press(Id),
    /// An action asks for a method of an instance. "by" is the button that was pressed.
    Call { id: Id, name: String, by: Option<Id> },
    /// It came to the middle of a tile on its walk.
    Step { id: Id, col: i32, row: i32 },
    /// Its walk with this number is over: it is there, or it was to halt before.
    Arrive { id: Id, number: u32 }, Halted { id: Id, number: u32 },
    /// Another scene, without folder and ending, opens at the end of the step.
    Scene(String),
    /// A frame or a button asks for a sound, by its file's name without folder and ending, in audio/ or else in music/. With
    /// code the library takes it, and it comes out of `sounds`.
    Sound { name: String, volume: f32 },
    /// An address for the system or the browser to open.
    Link(String),
    Trouble(String),
}

pub struct World { pub(crate) files: Box<dyn Files>, pub(crate) shelf: Shelf, pub(crate) stage: Stage, pub(crate) sounds: Sounds, step: u32, pub(crate) news: Vec<News>, next: Id,
    /// Counts how often layers were looked at, to tell which instances are still there.
    looks: u64,
    /// The mouse and the fingers that are down.
    pub(crate) hands: Vec<Hand>,
    /// What frames asked for, until all timelines have moved on, and the trouble with it that was told.
    pub(crate) due: Vec<Due>, pub(crate) told: HashSet<String>,
    /// The scene to open at the end of the step.
    pub(crate) wanted: Option<String>,
    /// Those that were asked for in the same step before it.
    pub(crate) skipped: Vec<String>,
    /// Only an open menu moves and reacts.
    pub(crate) paused: bool,
    /// Where each press and release in the news was, in the coordinates of what it was on.
    pub(crate) points: Vec<[f32; 2]>,
    /// For each finger of the last input: what it went down on, if it did.
    pub(crate) taken: Vec<Option<Id>>,
    /// Those that went since the news was taken, and those that this news told of. Code may still ask how they were.
    gone: HashMap<Id, Box<Node>>, told_gone: HashMap<Id, Box<Node>>,
    /// For code that asks in the middle of a step.
    went: Vec<Id>, pub(crate) came: Vec<(Id, String)>,
    /// Other instances are there than when it was last asked, or in another order.
    pub(crate) mixed: bool,
    /// What could be reached when code asked, by number, the oldest first.
    pub(crate) areas: VecDeque<(u32, Reach)>,
    /// How many questions of maps are being answered by the game's own rule, one inside the other.
    pub(crate) asking: u32 }

/// The instances by number. Never walked in the order of the map.
pub(crate) struct Stage(pub HashMap<Id, Box<Node>>);

impl Stage {
    /// Whether an instance is another one, or inside it at any depth.
    pub fn is_in(&self, mut id: Id, other: Id) -> bool {
        loop { if id == other { return true } if id == 0 { return false } id = self.0.get(&id).map_or(0, |n| n.holder); }
    }
}

/// How many instances there may be in a scene.
const MOST: usize = 20_000;
pub(crate) const GONE: &str = "This clip is gone. It is not on the stage any more.";
static NONE: Values = Values::new();

/// An instance found on a layer of its holder.
struct Found<'a> { shape: Shape, layer: &'a Layer, key: usize, list: u32, way: Transform }

/// Finds the instances in shapes that lie beside each other, also those in groups. "way" leads from there to the holder.
fn gather<'a>(s: Cow<Shape>, layer: &'a Layer, key: usize, list: u32, way: Transform, lists: &mut u32, values: &Values, out: &mut Vec<Found<'a>>) {
    if matches!(s.kind, Kind::Clip | Kind::Map) { out.push(Found { shape: s.into_owned(), layer, key, list, way }); return }
    if s.inside.is_empty() { return }
    *lists += 1;
    let (list, way) = (*lists, s.content().then(&way));
    for s in s.inside.iter().filter_map(|s| settings::tied(s, values)) { gather(s, layer, key, list, way, lists, values, out); }
}

/// A file's name without its folder and ending.
fn stem(file: &str) -> &str { let name = file.rsplit('/').next().unwrap_or(file); name.split('.').next().unwrap_or(name) }

/// What code calls a clip: its path in library/ without its ending.
pub(crate) fn called(file: &str) -> &str { names::stem(file.strip_prefix("library/").unwrap_or(file)) }

/// What is wrong with a value for one of these settings.
fn refused(clip: &str, all: &[Setting], name: &str, to: &Value) -> Result<(), String> {
    let Some(s) = all.iter().find(|s| s.name == name) else { return Err(format!("{clip} has no setting \"{name}\". It has {}.", listed(all.iter().map(|s| s.name.as_str())))) };
    if s.takes(to) { return Ok(()) }
    let same = s.value.is_string() && to.is_string() || s.value.is_number() && to.is_number();
    let given = match to { v if same => v.to_string(), Value::Null => "nothing".into(), Value::Bool(b) => b.to_string(), Value::Number(_) => "a number".into(), Value::String(_) => "text".into(), Value::Array(_) => "a list".into(), Value::Object(_) => "an object".into() };
    Err(format!("{name} takes {}, not {given}.", s.wants()))
}

impl World {
    /// Opens a scene. "step" is how many steps there are in a second.
    pub fn open(mut files: Box<dyn Files>, scene: &str, step: u32) -> Result<World, String> {
        let mut shelf = Shelf::default();
        let clip = shelf.get(&mut *files, scene).map_err(|e| e.unwrap_or_default())?;
        let mut world = World { files, shelf, stage: Stage(HashMap::new()), sounds: Sounds::default(), step: step.max(1), news: vec![], next: 1, looks: 0, hands: vec![], due: vec![], told: HashSet::new(), wanted: None, skipped: vec![], paused: false, points: vec![], taken: vec![], gone: HashMap::new(), told_gone: HashMap::new(), went: vec![], came: vec![], mixed: true, areas: VecDeque::new(), asking: 0 };
        world.begin(scene, clip);
        Ok(world)
    }

    /// Puts a scene on the empty stage.
    fn begin(&mut self, scene: &str, clip: Clip) {
        let [w, h] = clip.scene.size;
        let shape = Shape { src: Some(scene.into()), ..Shape::new("", Kind::Clip, 0.0, 0.0, w, h) };
        let mut node = Node::new(scene.into(), 0, clip, 0, shape);
        node.clock = Clock::Free { steps: 0, had: 0.0 };
        node.fill(&NONE);
        self.mixed = true;
        node.arrive(&mut Ear { id: 0, news: &mut self.news, due: &mut self.due, jumps: 0 });
        self.stage.0.insert(0, Box::new(node));
        self.news.push(News::New { id: 0, file: scene.into(), holder: 0, name: None });
        self.walk(0, false);
        if let Some(n) = self.stage.0.get_mut(&0) { n.fresh = false; }
    }

    /// Opens another scene in place of this one, which stays when the other cannot be read. Whether it did.
    fn change(&mut self, name: &str) -> bool {
        let path = self.path_of(name, "scene");
        let mut shelf = Shelf::default();
        match shelf.get(&mut *self.files, &path) {
            Err(e) => { self.news.extend(e.map(News::Trouble)); false }
            Ok(clip) => {
                self.take_away(0);
                self.shelf = shelf;
                self.told.clear();
                self.areas.clear();
                self.paused = false;
                for h in &mut self.hands { h.forget_all(); }
                self.begin(&path, clip);
                true
            }
        }
    }

    /// The file of a "scene" or "clip", as code calls it. When there is none, a path that says so when it is read.
    pub fn path_of(&mut self, name: &str, what: &str) -> String {
        let stem = format!("{}/{name}", if what == "clip" { "library" } else { "scenes" });
        self.files.find(&stem, what).unwrap_or_else(|| { let [_, json] = names::both(&stem, what); json })
    }

    /// The scene that is open, for its size and background.
    pub fn scene(&self) -> &Scene { &self.stage.0[&0].clip.scene }

    /// The file of the scene that is open.
    pub fn file(&self) -> &str { &self.stage.0[&0].file }

    /// One step: the pointer is taken in, timelines move on, instances come and go, calls on frames run, and another scene
    /// opens if one was asked for.
    pub fn step(&mut self, input: &Input) {
        self.go(input);
        self.turn();
    }

    /// A step without its end, where another scene may open. Code runs in between.
    pub(crate) fn go(&mut self, input: &Input) {
        self.sounds.tick();
        self.point(&input.fingers);
        match if self.paused { self.menu() } else { Some(0) } {
            None => {}
            Some(0) => {
                if let Some(n) = self.stage.0.get_mut(&0) { n.tick(None, true, self.step, &mut Ear { id: 0, news: &mut self.news, due: &mut self.due, jumps: 0 }); }
                self.walk(0, true);
            }
            Some(menu) => {
                if let Some(n) = self.stage.0.get_mut(&menu) { n.set_free(); }
                self.beside(menu, true);
            }
        }
        self.tell_due();
    }

    /// Opens another scene if one was asked for. Whether it did.
    pub(crate) fn turn(&mut self) -> bool { self.wanted.take().is_some_and(|name| self.change(&name)) }

    /// Another scene is to open at the end of the step. The last one asked for counts.
    pub fn want(&mut self, name: String) {
        self.news.push(News::Scene(name.clone()));
        self.skipped.extend(self.wanted.replace(name));
    }

    /// Whether the scene has this label.
    pub(crate) fn has_label(&self, name: &str) -> bool { self.scene().labels.iter().any(|l| l.name == name) }

    /// What code calls the scene that is open: its path in scenes/ without its ending.
    pub fn name(&self) -> &str { let f = self.file(); names::stem(f.strip_prefix("scenes/").unwrap_or(f)) }

    /// Paused, nothing moves or reacts but an open menu and what is in it. Another scene is never paused.
    pub fn pause(&mut self, on: bool) {
        if on && !self.paused {
            self.paused = true;
            let menu = self.menu();
            self.let_go_beside(menu);
        }
        self.paused = on;
    }

    /// What happened since the last call, in order.
    pub fn news(&mut self) -> Vec<News> {
        self.points.clear();
        self.told_gone = std::mem::take(&mut self.gone);
        self.went.clear();
        self.came.clear();
        std::mem::take(&mut self.news)
    }

    /// Whether there is something in "changes".
    pub(crate) fn is_stirred(&self) -> bool { !self.went.is_empty() || !self.came.is_empty() }

    /// What has gone, and the names that have come with what holds them, since the news was taken or this was last asked.
    pub(crate) fn changes(&mut self) -> (Vec<Id>, Vec<(Id, String)>) { (std::mem::take(&mut self.went), std::mem::take(&mut self.came)) }

    /// An instance on the stage, or one that has just gone.
    pub(crate) fn recall(&self, id: Id) -> Option<&Node> { self.stage.0.get(&id).or_else(|| self.gone.get(&id)).or_else(|| self.told_gone.get(&id)).map(|n| &**n) }

    /// All that is on the stage. None: as when it was last asked.
    pub(crate) fn order(&mut self) -> Option<Vec<Id>> { std::mem::take(&mut self.mixed).then(|| self.tree(0)) }

    /// An instance and all in it, outer before inner, back to front as the files have it.
    pub(crate) fn tree(&self, id: Id) -> Vec<Id> {
        fn add(stage: &Stage, id: Id, out: &mut Vec<Id>) { out.push(id); for c in stage.0.get(&id).iter().flat_map(|n| &n.children) { add(stage, *c, out); } }
        let mut out = vec![];
        add(&self.stage, id, &mut out);
        out
    }

    /// Every instance in another one, at every depth, as drawn. With a file, only those of that clip.
    pub fn all(&self, id: Id, file: Option<&str>) -> Vec<Id> {
        fn add(world: &World, id: Id, file: Option<&str>, out: &mut Vec<Id>) {
            for c in world.children(id) {
                if file.is_none_or(|f| world.stage.0.get(&c).is_some_and(|n| n.file == f)) { out.push(c); }
                add(world, c, file, out);
            }
        }
        let mut out = vec![];
        add(self, id, file, &mut out);
        out
    }

    /// From an instance's own coordinates to those of the scene, through all that holds it.
    pub fn matrix(&self, mut id: Id) -> Transform {
        let mut m = Transform::identity();
        while id != 0 && let Some(n) = self.recall(id) { m = m.then(&n.placing()); id = n.holder; }
        m
    }

    /// The way back: where a point in an instance's own coordinates is in the scene.
    pub fn to_scene(&self, id: Id, [x, y]: [f32; 2]) -> [f32; 2] { self.matrix(id).transform_point(point(x, y)).to_array() }

    /// Where a point of the scene is in an instance's own coordinates. In one that is squeezed to nothing: its middle.
    pub fn from_scene(&self, id: Id, [x, y]: [f32; 2]) -> [f32; 2] {
        let back = self.matrix(id).inverse().map(|m| m.transform_point(point(x, y)).to_array()).filter(|p| p.iter().all(|v| v.is_finite()));
        back.unwrap_or_else(|| self.recall(id).map_or([0.0; 2], |n| n.inner().map(|v| v as f32 / 2.0)))
    }

    /// The name that an instance has in what holds it, if it has one.
    pub fn instance(&self, id: Id) -> Option<&str> { self.stage.0.get(&id)?.shape.name.as_deref() }

    /// What to call an instance in a sentence: its name, or else that of its clip.
    pub fn called(&self, id: Id) -> String { self.recall(id).map_or("Something".into(), |n| n.shape.name.clone().unwrap_or_else(|| stem(&n.file).into())) }

    /// The same at the beginning of a sentence.
    pub(crate) fn sentence(&self, id: Id) -> String { match self.recall(id).and_then(|n| n.shape.name.as_ref()) { Some(name) => format!("The {name}"), None => self.called(id) } }

    pub(crate) fn rate(&self) -> u32 { self.step }

    /// Draws the scene as large as fits into w by h, in the middle, without its background.
    pub fn paint(&mut self, p: &mut Painter, w: f32, h: f32) {
        let root = &self.stage.0[&0];
        let scene = &root.clip.scene;
        let scale = (w / scene.size[0]).min(h / scene.size[1]).max(0.0);
        p.begin([(w - scene.size[0] * scale) / 2.0, (h - scene.size[1] * scale) / 2.0], scale);
        if !root.visible() { return }
        let library = &*self.shelf.library(&mut *self.files, &root.file);
        let alpha = root.kept(Prop::Alpha).unwrap_or(1.0) as f32;
        if alpha < 1.0 { p.push(alpha, Default::default()); }
        p.living(&self.stage, scene, root.beat.now, &root.values, library);
        if alpha < 1.0 { p.pop(); }
    }

    /// A number of an instance. 0 when it is gone. Visible, Playing and Off are 1 or 0. Depth is no number (NaN) while it has none.
    pub fn get(&self, id: Id, what: Prop) -> f64 { if self.stage.0.contains_key(&id) { self.last(id, what) } else { 0.0 } }

    /// The same, also of one that has just gone.
    pub(crate) fn last(&self, id: Id, what: Prop) -> f64 {
        let Some(n) = self.recall(id) else { return 0.0 };
        if let Some(on) = &n.stand {
            match what {
                Prop::X => return on.foot[0] as f64 + n.size()[0] * (n.shape.pivot.unwrap_or([0.5; 2])[0] as f64 - 0.5),
                Prop::Y => return on.foot[1] as f64 + n.size()[1] * (n.shape.pivot.unwrap_or([0.5; 2])[1] as f64 - 1.0),
                Prop::Col => return on.at[0],
                Prop::Row => return on.at[1],
                Prop::High => return on.at[2],
                Prop::Facing => return on.facing as f64,
                Prop::Walking => return on.walk.is_some() as u8 as f64,
                _ => {}
            }
        }
        if let Some(v) = n.kept(what) { return v }
        let (s, yes) = (&n.shape, |b: bool| if b { 1.0 } else { 0.0 });
        let [px, py] = s.pivot.unwrap_or([0.5; 2]).map(f64::from);
        match what {
            Prop::X | Prop::Y if id == 0 => 0.0,
            Prop::X => s.x as f64 + s.w as f64 * px,
            Prop::Y => s.y as f64 + s.h as f64 * py,
            Prop::W => s.w as f64,
            Prop::H => s.h as f64,
            Prop::Scale => n.size()[0] / n.clip.scene.size[0] as f64,
            Prop::Turn => s.rot as f64,
            Prop::Alpha => s.opacity as f64,
            Prop::Visible => yes(n.visible()),
            Prop::Depth => f64::NAN,
            Prop::Off => yes(n.off()),
            Prop::Frame => n.beat.now.frame as f64,
            Prop::Playing => yes(self.plays(id)),
            Prop::Col | Prop::Row | Prop::High | Prop::Facing | Prop::Walking => 0.0,
        }
    }

    fn plays(&self, id: Id) -> bool {
        let Some(n) = self.recall(id) else { return false };
        match &n.clock {
            Clock::Code(run) => run.on,
            _ if id == 0 => true,
            _ => !n.beat.over && match n.shape.play { Play::Own => true, Play::Follow => self.plays(n.holder), Play::Hold => false },
        }
    }

    /// Sets a number. It stays so until the instance goes, whatever the timeline does.
    pub fn set(&mut self, id: Id, what: Prop, to: f64) -> Result<(), String> {
        if !to.is_finite() { return Err(format!("{} has to be a number.", what.word())) }
        let playing = self.plays(id);
        let n = self.stage.0.get_mut(&id).ok_or(GONE)?;
        if id == 0 && matches!(what, Prop::X | Prop::Y | Prop::W | Prop::H | Prop::Scale | Prop::Turn | Prop::Depth) { return Err("A scene cannot be moved. Put the things in a clip and move that.".into()) }
        let holder = n.holder;
        if n.stand.is_some() {
            match what {
                Prop::X | Prop::Y => return Err(format!("{} stands on a map. Set col and row.", self.sentence(id))),
                Prop::Depth => return Err(format!("{} stands on a map, where its place says what is in front.", self.sentence(id))),
                _ => {}
            }
        }
        match what {
            Prop::Col | Prop::Row | Prop::High | Prop::Facing | Prop::Walking => {
                let Some(on) = &mut n.stand else { return Err(format!("{} stands on no map, so it has no {}.", self.sentence(id), what.word())) };
                match what {
                    Prop::Facing => on.facing = to.clamp(0.0, 7.0) as u8,
                    Prop::Walking => return Err("walking only tells. Use walk and halt.".into()),
                    _ => { on.at[what as usize - Prop::Col as usize] = to; self.settle_on_map(id); }
                }
                return Ok(())
            }
            Prop::Frame => return self.play(id, From::Frame(to.clamp(1.0, u32::MAX as f64) as u32), How { run: playing, ..Default::default() }),
            Prop::Playing if to == 0.0 => { self.stop(id); return Ok(()) }
            Prop::Playing => return if playing { Ok(()) } else { self.play(id, From::Here, How { run: true, ..Default::default() }) },
            Prop::W | Prop::H => { n.keep(what, to.max(0.0)); self.resized(id); }
            Prop::Scale => {
                let [w, h] = n.clip.scene.size.map(|s| s as f64 * to.max(0.0));
                n.keep(Prop::W, w);
                n.keep(Prop::H, h);
                self.resized(id);
            }
            Prop::Alpha => n.keep(what, to.clamp(0.0, 1.0)),
            Prop::Visible => n.keep(what, if to != 0.0 { 1.0 } else { 0.0 }),
            Prop::Off => { n.keep(what, if to != 0.0 { 1.0 } else { 0.0 }); if self.switched(id) { self.redo(id); } }
            Prop::X | Prop::Y | Prop::Turn | Prop::Depth => n.keep(what, to),
        }
        if matches!(what, Prop::Visible | Prop::Depth) && id != 0 && let Some(h) = self.stage.0.get_mut(&holder) { h.arranged = true; }
        Ok(())
    }

    /// Takes its depth away, so it goes back into its place among the others.
    pub fn clear_depth(&mut self, id: Id) { if let Some(n) = self.stage.0.get_mut(&id) { n.let_be(Prop::Depth); } }

    /// Puts a new instance of a clip into another one or the scene, in front of all layers, where it stays whatever the
    /// timeline does. "shape" says its place, size, name and settings. A size of 0 is the clip's own.
    pub fn add(&mut self, holder: Id, file: &str, shape: Shape) -> Result<Id, String> {
        if self.stage.0.get(&holder).is_some_and(|h| h.ground.is_some()) { return Err(format!("What stands on a map has a column and a row: add(\"{}\", {{ col, row }}).", called(file))) }
        self.put(holder, file, shape, None)
    }

    /// The same on a map: at a column and a row, and so many steps above the ground.
    pub fn add_on(&mut self, map: Id, file: &str, shape: Shape, at: [f64; 3]) -> Result<Id, String> { let stand = self.stand_on(map, at)?; self.put(map, file, shape, Some(stand)) }

    /// A number that nothing on the stage has.
    pub(crate) fn number(&mut self) -> Id { let n = self.next; self.next += 1; n }

    fn put(&mut self, holder: Id, file: &str, mut shape: Shape, stand: Option<Box<Stand>>) -> Result<Id, String> {
        let deep = self.stage.0.get(&holder).ok_or(GONE)?.deep + 1;
        if self.stage.0.len() > MOST { return Err("There are more than 20,000 clips in this scene. Is something added in every step?".into()) }
        if deep > DEPTH { return Err(format!("{} would be in more than {DEPTH} clips. Does it add itself?", called(file))) }
        if let Some(name) = &shape.name && self.child(holder, name).is_some() { return Err(format!("There is something called {name} already. Choose another name.")) }
        let clean = !file.split('/').any(|p| matches!(p, "" | "." | ".."));
        let Some(clip) = clean.then(|| self.shelf.get(&mut *self.files, file).ok()).flatten() else { return Err(self.missing(file)) };
        for (name, to) in &shape.set { refused(stem(file), &clip.scene.settings, name, to)?; }
        let id = self.number();
        // Of no layer, so it is never taken for a shape in a file.
        (shape.id, shape.kind, shape.src) = (format!("+{id}"), Kind::Clip, Some(file.into()));
        let [px, py] = shape.pivot.unwrap_or([0.5; 2]);
        for (at, long, own, p) in [(&mut shape.x, &mut shape.w, clip.scene.size[0], px), (&mut shape.y, &mut shape.h, clip.scene.size[1], py)] {
            if *long == 0.0 { *long = own; *at -= own * p; }
        }
        let mut n = Node::new(file.into(), holder, clip, deep, shape);
        // It counts from now on, by itself.
        (n.clock, n.since) = (Clock::Free { steps: 0, had: 0.0 }, Since::Always);
        n.fill(&NONE);
        n.stand = stand;
        if let Some(h) = self.stage.0.get_mut(&holder) {
            n.way = h.window().unwrap_or_default();
            h.children.push(id);
            h.added.push(id);
            h.by.insert(n.shape.id.clone(), vec![id]);
        }
        self.stage.0.insert(id, Box::new(n));
        self.mixed = true;
        self.beside(id, false);
        Ok(id)
    }

    /// Why a clip cannot be added.
    fn missing(&mut self, file: &str) -> String {
        let (all, why) = (self.files.clips(), self.shelf.why(file));
        match (all, why) {
            (Some(all), Some(why)) if all.iter().any(|f| f == file) => why.into(),
            (None, Some(why)) => why.into(),
            (all, _) => { let name = called(file); format!("There is no clip {name} in library/.{}", hint(name, all.iter().flatten().map(|f| called(f)))) }
        }
    }

    /// Takes an instance off the stage, whoever put it there. One that the timeline shows stays away until the timeline
    /// has taken it away and brings it again. Gives all that went, inner before outer.
    pub fn remove(&mut self, id: Id) -> Result<Vec<Id>, String> {
        if id == 0 { return Err("A scene cannot be removed. Use goto to leave a scene.".into()) }
        if !self.stage.0.contains_key(&id) { return Ok(vec![]) }
        self.unlink(id);
        let from = self.went.len();
        self.take_away(id);
        self.mixed = true;
        Ok(self.went[from..].to_vec())
    }

    /// Takes an instance out of the lists of its holder. A timeline that shows it goes without it from now on.
    pub(crate) fn unlink(&mut self, id: Id) {
        let Some(n) = self.stage.0.get(&id) else { return };
        let (holder, what) = (n.holder, [n.shape.id.clone(), n.layer.clone(), n.file.clone()]);
        if let Some(h) = self.stage.0.get_mut(&holder) {
            h.children.retain(|c| *c != id);
            if let Some(l) = h.by.get_mut(&what[0]) { l.retain(|c| *c != id); if l.is_empty() { h.by.remove(&what[0]); } }
            let count = h.added.len();
            h.added.retain(|c| *c != id);
            if h.added.len() == count { h.barred.push(what); }
        }
    }

    /// Puts one that code has added in front of all others that code has added to the same holder, or behind them.
    pub fn restack(&mut self, id: Id, front: bool) -> Result<(), String> {
        let holder = self.stage.0.get(&id).ok_or(GONE)?.holder;
        let Some(h) = self.stage.0.get_mut(&holder).filter(|h| h.added.contains(&id)) else { return Err("Only what code has added goes to the front or the back. Set depth for this one.".into()) };
        h.added.retain(|c| *c != id);
        h.added.insert(if front { h.added.len() } else { 0 }, id);
        h.children.truncate(h.children.len() - h.added.len());
        h.children.extend(&h.added);
        self.mixed = true;
        Ok(())
    }

    /// Only a clip with pins shows something else at another size.
    fn resized(&mut self, id: Id) { if self.stage.0.get(&id).is_some_and(|n| n.clip.scene.resize == Resize::Pins) { self.redo(id); } }

    /// Plays from somewhere, or goes there and stands.
    pub fn play(&mut self, id: Id, from: From, how: How) -> Result<(), String> {
        let n = self.stage.0.get_mut(&id).ok_or(GONE)?;
        n.land(from, how, &mut Ear { id, news: &mut self.news, due: &mut self.due, jumps: 0 })?;
        self.redo(id);
        Ok(())
    }

    /// Stands still on the frame it is on. What is inside plays on.
    pub fn stop(&mut self, id: Id) { let _ = self.play(id, From::Here, How::default()); }

    /// The instance with this name in another one, or one that went from there to a map. Of two, the one in front.
    pub fn child(&self, id: Id, name: &str) -> Option<Id> {
        let lent = self.stage.0.get(&id).into_iter().flat_map(|n| n.lent.iter().rev().copied());
        self.children(id).into_iter().rev().chain(lent).find(|c| self.stage.0.get(c).is_some_and(|n| n.shape.name.as_deref() == Some(name)))
    }

    /// The instances in another one, as drawn, back to front.
    pub fn children(&self, id: Id) -> Vec<Id> {
        let Some(n) = self.stage.0.get(&id) else { return vec![] };
        let mut out = n.children.clone();
        if !n.arranged { return out }
        let of = |c: &Id| self.stage.0.get(c).map(|n| (n.list, n.kept(Prop::Depth)));
        let lists: BTreeSet<u32> = out.iter().filter_map(|c| of(c).filter(|(_, d)| d.is_some()).map(|(l, _)| l)).collect();
        for list in lists {
            let depths: Vec<_> = out.iter().map(|c| of(c).filter(|(l, _)| *l == list).and_then(|(_, d)| d)).collect();
            out = play::order(&depths).into_iter().map(|i| out[i]).collect();
        }
        out
    }

    /// Its settings as they are now.
    pub fn values(&self, id: Id) -> &Values { self.stage.0.get(&id).map_or(&NONE, |n| &n.values) }

    /// Sets a setting. What is tied to it follows at once.
    pub fn set_value(&mut self, id: Id, name: &str, to: Value) -> Result<(), String> {
        let n = self.stage.0.get_mut(&id).ok_or(GONE)?;
        refused(stem(&n.file), &n.clip.scene.settings, name, &to)?;
        n.own.insert(name.into(), to.clone());
        n.values.insert(name.into(), to);
        self.redo(id);
        Ok(())
    }

    /// Looks again at what is in an instance, between two steps.
    pub(crate) fn redo(&mut self, id: Id) {
        if let Some(n) = self.stage.0.get_mut(&id) { (n.stale, n.moved, n.leapt) = (true, 0, false); }
        self.walk(id, false);
    }

    /// Brings everything in an instance up to date with its frame, size and settings. With "go", clocks move on by a step.
    fn walk(&mut self, id: Id, go: bool) {
        // It is out of the map meanwhile, so what is in it can be changed beside it.
        let Some(mut n) = self.stage.0.remove(&id) else { return };
        if !n.clip.holds && n.added.is_empty() && n.ground.is_none() { n.stale = false; self.stage.0.insert(id, n); return }
        if std::mem::take(&mut n.stale) { self.look(id, &mut n); }
        for &c in &n.children { self.visit(&n, c, go); }
        self.stage.0.insert(id, n);
    }

    /// Brings one instance in a holder up to date, and tells of it when it is new.
    fn visit(&mut self, holder: &Node, id: Id, go: bool) {
        let Some(n) = self.stage.0.get_mut(&id) else { return };
        n.tick(Some(holder), go, self.step, &mut Ear { id, news: &mut self.news, due: &mut self.due, jumps: 0 });
        if go { World::stroll(id, n, holder, &mut self.news); }
        if n.fresh {
            if let Some(name) = &n.shape.name { self.came.push((n.holder, name.clone())); }
            self.news.push(News::New { id, file: n.file.clone(), holder: n.holder, name: n.shape.name.clone() });
        }
        self.walk(id, go);
        if let Some(n) = self.stage.0.get_mut(&id) { n.fresh = false; }
    }

    /// The same for one alone, without what is beside it.
    fn beside(&mut self, id: Id, go: bool) {
        let Some(holder) = self.stage.0.get(&id).map(|n| n.holder) else { return };
        let Some(h) = self.stage.0.remove(&holder) else { return };
        self.visit(&h, id, go);
        self.stage.0.insert(holder, h);
    }

    /// Compares what the layers of a node show with the instances it has.
    fn look(&mut self, id: Id, n: &mut Node) {
        if n.ground.is_some() { return self.look_at_map(id, n) }
        self.looks += 1;
        let clip = n.clip.scene.clone();
        let mut found = vec![];
        if n.deep < DEPTH {
            let [w, h] = n.size().map(|v| v as f32);
            let mut lists = 0;
            let size = Shape { inside: vec![], ..Shape::new("", Kind::Clip, 0.0, 0.0, w, h) };
            for (s, place) in play::lay(&clip, &size, n.beat.now, n.deep, &n.values, true).1 {
                if let Some((layer, key)) = place.layer { gather(Cow::Owned(s), layer, key, 0, Transform::identity(), &mut lists, &n.values, &mut found); }
            }
        }
        let around = n.values.clone();
        let was = std::mem::take(&mut n.children);
        let barred = std::mem::take(&mut n.barred);
        for Found { shape, layer, key, list, way } in found {
            let Some(file) = shape.src.clone() else { continue };
            if let Some(b) = barred.iter().find(|[s, l, f]| *s == shape.id && *l == layer.id && *f == file) { if !n.barred.contains(b) { n.barred.push(b.clone()); } continue }
            let known = n.by.get(&shape.id).and_then(|l| l.iter().copied().find(|c| self.stage.0.get(c).is_some_and(|c| c.layer == layer.id && c.file == file)));
            if let Some(c) = known && let Some(child) = self.stage.0.get_mut(&c) {
                // While it fades from one group to another it is there twice, and is still one thing.
                if child.seen == self.looks { continue }
                let (size, off, window) = (child.size(), child.off(), child.window());
                if child.key != key { (child.key, child.since) = (key, Since::of(&shape, Some((layer, key)))); }
                (child.shape, child.list, child.seen, child.way) = (shape, list, self.looks, way);
                child.placed.set(None);
                if child.fill(&around) || child.clip.scene.resize == Resize::Pins && child.size() != size { child.stale = true; }
                // It looks at another place of the map, or from nearer.
                if child.window() != window { child.stale = true; }
                if child.off() != off { self.switched(c); }
                n.children.push(c);
                continue
            }
            let deep = n.deep + 1;
            if shape.kind == Kind::Map && self.told.contains(&file) { continue }
            let made = if shape.kind == Kind::Map { self.ground(&n.file, file.clone(), id, deep, shape).map_err(|e| self.told.insert(file).then_some(e)) }
                else { self.shelf.get(&mut *self.files, &file).map(|inner| Node::new(file, id, inner, deep, shape)) };
            let mut child = match made { Ok(c) => c, Err(e) => { self.news.extend(e.map(News::Trouble)); continue } };
            let c = self.number();
            child.since = Since::of(&child.shape, Some((layer, key)));
            (child.layer, child.hidden, child.key, child.list, child.seen, child.way) = (layer.id.clone(), layer.hidden, key, list, self.looks, way);
            child.fill(&around);
            n.by.entry(child.shape.id.clone()).or_default().push(c);
            n.children.push(c);
            let off = child.off();
            self.stage.0.insert(c, Box::new(child));
            if off { self.switched(c); }
        }
        for c in &n.added {
            n.children.push(*c);
            if let Some(c) = self.stage.0.get_mut(c) { c.seen = self.looks; }
        }
        self.mixed |= n.children != was;
        for c in was {
            let Some(child) = self.stage.0.get(&c).filter(|c| c.seen != self.looks) else { continue };
            if let Some(l) = n.by.get_mut(&child.shape.id) { l.retain(|o| *o != c); if l.is_empty() { n.by.remove(&child.shape.id); } }
            self.take_away(c);
        }
    }

    /// Takes an instance off the stage, after what is in it.
    fn take_away(&mut self, id: Id) {
        let Some(n) = self.stage.0.remove(&id) else { return };
        for c in &n.children { self.take_away(*c); }
        if let Some(l) = n.stand.as_ref().and_then(|s| s.lender).and_then(|l| self.stage.0.get_mut(&l)) { l.lent.retain(|c| *c != id); }
        self.sounds.leave(id);
        self.gone.insert(id, n);
        self.went.push(id);
        self.news.push(News::Gone(id));
    }
}

impl Living for Stage {
    fn node(&self, holder: u32, layer: &str, shape: &Shape) -> Option<Shown<'_>> {
        let file = shape.src.as_ref()?;
        let (id, n) = self.0.get(&holder)?.by.get(&shape.id)?.iter().find_map(|c| self.0.get(c).filter(|n| n.layer == layer && n.file == *file).map(|n| (*c, n)))?;
        n.visible().then(|| Shown { id, now: n.beat.now, shape: n.dress(shape), depth: n.kept(Prop::Depth), clip: &n.clip.scene, values: &n.values })
    }

    fn arranged(&self, holder: u32) -> bool { self.0.get(&holder).is_some_and(|n| n.arranged) }

    fn added(&self, holder: u32) -> Vec<Shape> { self.0.get(&holder).iter().flat_map(|n| &n.added).filter_map(|c| Some(self.0.get(c)?.shape.clone())).collect() }

    fn placed(&self, map: u32) -> Vec<Placed> { self.0.get(&map).map_or(vec![], |m| m.placed(m.children.iter().filter_map(|c| self.0.get(c).map(|n| &**n)))) }

    fn marks(&self, map: u32) -> &[Mark] { self.0.get(&map).and_then(|m| m.ground.as_ref()).map_or(&[], |g| &g.marks) }
}
