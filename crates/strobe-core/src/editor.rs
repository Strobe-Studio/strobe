//! Editing one scene. Every change is a command, and undo takes it back.
use crate::scene_text::{self, Notes};
use crate::settings::Settings;
use crate::pins::{self, Shift};
use crate::project::{CHANGED, Project, Shelf, gather};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::sync::Arc;
use strobe_player::format::{color, every};
use strobe_player::hit::{far, hits, off_line};
use strobe_player::play::{Now, Place};
use strobe_player::settings::{self, tied};
use strobe_player::tween::shapes_at;
use strobe_player::{Library, Ease, Key, Kind, Layer, Painter, Scene, Shape, Values};

type P = [f32; 2];
const UNDO: usize = 200;
/// How near the pointer must be, in view points.
const GRAB: f32 = 9.0;
const TURN: f32 = 26.0;
const NOTHING: &str = "There is no drawing on this frame.";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Tool { Select, Rect, Ellipse, Line, Pencil }

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Phase { Down, Move, Up }

/// What can be asked of the editor, as JSON: {"do": "set_frame", "frame": 12}.
#[derive(Clone, Debug, Deserialize)]
#[serde(tag = "do", rename_all = "snake_case", deny_unknown_fields)]
pub enum Command {
    State {},
    /// Pointer input, in the view's points, with the view's size.
    Pointer { phase: Phase, x: f32, y: f32, w: f32, h: f32, #[serde(default)] shift: bool },
    Tool { tool: Tool },
    SetFrame { frame: u32 },
    SetLength { length: u32 },
    SetFps { fps: f32 },
    SetBackground { color: String },
    SetLayer { layer: String },
    AddLayer {},
    RemoveLayer { layer: String },
    RenameLayer { layer: String, name: String },
    /// Shown or hidden, locked or not: what is left out stays.
    LayerFlags { layer: String, hidden: Option<bool>, locked: Option<bool> },
    /// Makes the current frame a drawn frame, starting from what it shows (or empty).
    AddKey { #[serde(default)] empty: bool },
    RemoveKey {},
    /// Holds the drawing under the playhead longer. Later keys on its layer move along.
    AddFrames { #[serde(default = "one")] count: u32 },
    /// Holds it shorter, down to one frame. No drawing is lost.
    RemoveFrames { #[serde(default = "one")] count: u32 },
    /// How the drawing before this frame turns into the next one. None: it holds.
    SetTween { tween: Option<Ease> },
    AddShape { shape: Shape },
    Select { ids: Vec<String> },
    /// Changes the selection and what is drawn next. "none" for no fill or outline.
    Style { fill: Option<String>, stroke: Option<String>, width: Option<f32>, opacity: Option<f32> },
    /// Places the one selected shape.
    Place { x: Option<f32>, y: Option<f32>, w: Option<f32>, h: Option<f32>, rot: Option<f32> },
    Order { front: bool },
    Delete {},
    Undo {},
    Redo {},
    Save {},
    /// Takes the file's version, dropping ours.
    Reload {},
    /// Writes ours over the file's version.
    Overwrite {},
}

fn one() -> u32 { 1 }

/// An example of every command, and what it does. People and agents learn them from here: "strobe commands place".
pub const EXAMPLES: &[(&str, &str)] = &[
    (r#"{"do":"state"}"#, "Changes nothing. The window asks with it how things stand."),
    (r#"{"do":"pointer","phase":"down","x":100,"y":80,"w":1280,"h":720}"#, "What the pointer does on the stage, in the window's points."),
    (r#"{"do":"tool","tool":"rect"}"#, "Takes a tool: select, rect, ellipse, line or pencil."),
    (r#"{"do":"set_frame","frame":13}"#, "Goes to a frame. What follows happens there."),
    (r#"{"do":"set_length","length":72}"#, "Makes the scene this many frames long."),
    (r#"{"do":"set_fps","fps":24}"#, "Sets how many frames are shown in a second."),
    (r##"{"do":"set_background","color":"#fde7c3"}"##, "Gives the scene another background color."),
    (r#"{"do":"set_layer","layer":"layer-2"}"#, "Goes to a layer, by its id. What follows happens there. At first it is the one in front."),
    (r#"{"do":"add_layer"}"#, "Adds an empty layer in front of the current one, and goes to it."),
    (r#"{"do":"remove_layer","layer":"layer-2"}"#, "Takes a layer away, with its drawings."),
    (r#"{"do":"rename_layer","layer":"layer-2","name":"Sun"}"#, "Gives a layer another name. Its id stays."),
    (r#"{"do":"layer_flags","layer":"layer-2","hidden":false,"locked":true}"#, "Hides, shows, locks or unlocks a layer. What is left out stays."),
    (r#"{"do":"add_key"}"#, "Makes this frame a key, a drawing of its own, from what it shows. With \"empty\": true it is empty."),
    (r#"{"do":"remove_key"}"#, "Takes the key on this frame away, so that it shows the one before."),
    (r#"{"do":"add_frames","count":5}"#, "Holds the drawing on this frame longer. Later keys of the layer move along."),
    (r#"{"do":"remove_frames","count":2}"#, "Holds the drawing on this frame shorter, down to one frame."),
    (r#"{"do":"set_tween","tween":"smooth"}"#, "How the drawing turns into the next key: linear, in, out, smooth, or null to hold it."),
    (r##"{"do":"add_shape","shape":{"id":"box","kind":"rect","x":100,"y":80,"w":200,"h":120,"fill":"#3b82f6"}}"##, "Draws a shape on this frame, in front, and selects it. The fields are those of a scene file."),
    (r#"{"do":"select","ids":["ball"]}"#, "Selects shapes on this frame of the current layer, by their ids."),
    (r##"{"do":"style","fill":"#ef4444","stroke":"none","width":4,"opacity":1}"##, "Changes colors, outline and opacity of what is selected. What is left out stays."),
    (r#"{"do":"place","x":480,"y":490,"w":160,"h":84,"rot":0}"#, "Moves, sizes and turns the one selected shape. What is left out stays."),
    (r#"{"do":"order","front":true}"#, "Brings what is selected to the front of its layer, or with false to the back."),
    (r#"{"do":"delete"}"#, "Takes what is selected away from this frame."),
    (r#"{"do":"undo"}"#, "Takes the last change back, in the window."),
    (r#"{"do":"redo"}"#, "Makes a change again that was taken back, in the window."),
    (r#"{"do":"save"}"#, "Saves the scene, in the window."),
    (r#"{"do":"reload"}"#, "Takes the file as it is on disk, and drops the window's changes."),
    (r#"{"do":"overwrite"}"#, "Writes the window's scene over what is on disk."),
];

/// The name of the command in an example, or in whatever else is to be one.
pub fn command_name(json: &str) -> String { serde_json::from_str::<Value>(json).ok().and_then(|v| v["do"].as_str().map(str::to_owned)).unwrap_or_default() }

#[derive(Clone, Copy, Debug, PartialEq)]
enum Handle { Size(i8, i8), Turn }

enum Drag {
    /// Moves or sizes these shapes from where they were.
    Move { from: P, was: Vec<Shape>, moved: bool },
    Handle { handle: Handle, was: Shape, moved: bool },
    Draw { from: P, points: Vec<P> },
}

/// A scene to go back to with its comments, and the frames that were put in or taken out between it and the next one.
struct Step { scene: Scene, notes: Arc<Notes>, shift: Option<Shift> }

pub struct Editor {
    pub scene: Scene,
    pub art: Library,
    shelf: Shelf,
    pub path: String,
    project: Project,
    stamp: String,
    saved: Scene,
    conflict: bool,
    /// The comments in the file, as they belong to the scene now.
    notes: Arc<Notes>,
    undo: Vec<Step>,
    redo: Vec<Step>,
    /// The frames that the command under way puts in or takes out.
    shift: Option<Shift>,
    /// Those since the file was last written. The notes pinned to frames move with the next save.
    moved: Vec<Shift>,
    /// The files of the notes that moved, until somebody asks.
    followed: Vec<String>,
    frame: u32,
    layer: String,
    selected: Vec<String>,
    tool: Tool,
    fill: Option<String>,
    stroke: Option<String>,
    width: f32,
    opacity: f32,
    drag: Option<Drag>,
    draft: Option<Shape>,
}

/// Where the scene sits in a view: its corner and how large a scene unit is.
pub fn fit(size: P, w: f32, h: f32, margin: f32) -> (P, f32) {
    let k = ((w - margin * 2.0) / size[0]).min((h - margin * 2.0) / size[1]).max(0.01);
    ([(w - size[0] * k) / 2.0, (h - size[1] * k) / 2.0], k)
}
pub const MARGIN: f32 = 28.0;

fn turn(p: P, around: P, deg: f32) -> P {
    let (s, c) = deg.to_radians().sin_cos();
    let d = [p[0] - around[0], p[1] - around[1]];
    [around[0] + d[0] * c - d[1] * s, around[1] + d[0] * s + d[1] * c]
}
/// Drops the points a line does not need (Ramer-Douglas-Peucker).
fn simplify(p: &[P], by: f32) -> Vec<P> {
    if p.len() < 3 { return p.to_vec() }
    let (a, b) = (p[0], p[p.len() - 1]);
    let (i, d) = (1..p.len() - 1).map(|i| (i, off_line(p[i], a, b))).fold((0, 0.0), |m, x| if x.1 > m.1 { x } else { m });
    if d <= by { return vec![a, b] }
    let mut l = simplify(&p[..=i], by);
    l.pop();
    l.extend(simplify(&p[i..], by));
    l
}
/// The places to grab a shape by, turned with it.
fn handles(s: &Shape, unit: f32) -> Vec<(Handle, P)> {
    let c = s.center();
    let mut out = vec![(Handle::Turn, turn([c[0], s.y - TURN * unit], c, s.rot))];
    for (i, j) in [(-1, -1), (1, -1), (1, 1), (-1, 1), (0, -1), (1, 0), (0, 1), (-1, 0)] {
        out.push((Handle::Size(i, j), turn([c[0] + i as f32 * s.w / 2.0, c[1] + j as f32 * s.h / 2.0], c, s.rot)));
    }
    out
}

/// What new shapes look like, until something else is chosen.
#[derive(Clone, Debug, PartialEq)]
pub struct Drawing { pub fill: Option<String>, pub outline: Option<String>, pub width: f32, pub opacity: f32 }

impl Default for Drawing {
    fn default() -> Self { Drawing { fill: Some("#3b82f6".into()), outline: None, width: 4.0, opacity: 1.0 } }
}

impl Drawing {
    pub fn of(settings: &Settings) -> Drawing {
        let get = |n: &str| settings.get(&format!("drawing.{n}")).map(|g| g.value).unwrap_or_default();
        let color = |n| get(n).as_str().filter(|c| *c != "none").map(str::to_owned);
        let number = |n, or: f32| get(n).as_f64().map_or(or, |n| n as f32);
        Drawing { fill: color("fill"), outline: color("outline"), width: number("width", 4.0), opacity: number("opacity", 1.0) }
    }
}

impl Editor {
    pub fn open(project: Project, path: &str, drawing: Drawing) -> Result<Self, String> {
        let (scene, notes, stamp) = project.noted(path)?;
        let layer = scene.layers.last().map(|l| l.id.clone()).unwrap_or_default();
        let mut e = Editor { saved: scene.clone(), scene, art: Library::default(), shelf: Shelf::default(), path: path.into(), project, stamp, conflict: false, notes: Arc::new(notes), undo: vec![], redo: vec![], shift: None, moved: vec![], followed: vec![], frame: 1, layer, selected: vec![], tool: Tool::Select, fill: drawing.fill, stroke: drawing.outline, width: drawing.width, opacity: drawing.opacity, drag: None, draft: None };
        e.read_art();
        Ok(e)
    }

    /// Reads the files of the scene and its clips that are new or have changed. True when there were any.
    fn read_art(&mut self) -> bool { gather(&self.project, &self.scene, &mut self.shelf, &mut self.art).changed }

    /// Another scene comes in front. A drag that was going on ends where it is.
    pub fn leave(&mut self) { self.drag = None; self.draft = None; }

    /// This scene comes in front again: picks up what others changed meanwhile, art included.
    pub fn back(&mut self) -> Result<bool, String> { self.refresh() }

    pub fn frame(&self) -> u32 { self.frame }
    /// The id of the current layer.
    pub fn layer(&self) -> &str { &self.layer }
    pub fn selected(&self) -> &[String] { &self.selected }
    /// The same with the names that people gave them, when they did.
    pub fn selected_names(&self) -> Vec<(String, Option<String>)> {
        if self.selected.is_empty() { return vec![] }
        let here = self.shapes();
        self.selected.iter().map(|id| (id.clone(), here.iter().find(|s| s.id == *id).and_then(|s| s.name.clone()))).collect()
    }
    /// Whether the file is not as it was read, so that saving did not write.
    pub fn conflict(&self) -> bool { self.conflict }
    fn now(&self) -> Now { Now { frame: self.frame, passed: self.frame - 1, fps: self.scene.fps } }

    pub fn run(&mut self, c: Command) -> Result<(), String> {
        let before = self.scene.clone();
        let step = !matches!(c, Command::Pointer { .. } | Command::Undo {} | Command::Redo {} | Command::Save {} | Command::Reload {} | Command::Overwrite {});
        // These bring the comments that go with their scene.
        let whole = matches!(c, Command::Undo {} | Command::Redo {} | Command::Reload {});
        let notes = self.notes.clone();
        let result = self.apply(c).and_then(|()| self.scene.check());
        let shift = self.shift.take();
        if result.is_err() { (self.scene, self.notes) = (before, notes); self.tidy(); return result }
        if self.scene != before {
            let after = (!whole).then(|| Arc::new(notes.follow(&before, &self.scene)));
            if let Some(s) = &shift { self.shifted(s.clone()); }
            if step { self.remember(before, shift); }
            if let Some(n) = after { self.notes = n; }
        }
        self.tidy();
        result
    }

    /// Two that take each other back are none.
    fn shifted(&mut self, s: Shift) { if self.moved.last() == Some(&s.back()) { self.moved.pop(); } else { self.moved.push(s); } }

    /// The files of notes that moved along with frames since this was last asked.
    pub fn followed(&mut self) -> Vec<String> { std::mem::take(&mut self.followed) }

    fn remember(&mut self, before: Scene, shift: Option<Shift>) {
        self.undo.push(Step { scene: before, notes: self.notes.clone(), shift });
        if self.undo.len() > UNDO { self.undo.remove(0); }
        self.redo.clear();
    }

    /// Keeps the frame, the layer and the selection on things that exist.
    fn tidy(&mut self) {
        self.frame = self.frame.clamp(1, self.scene.length);
        if !self.scene.layers.iter().any(|l| l.id == self.layer) { self.layer = self.scene.layers.last().map(|l| l.id.clone()).unwrap_or_default(); }
        let here = self.shapes();
        self.selected.retain(|id| here.iter().any(|s| s.id == *id));
    }

    fn at(&self) -> usize { self.scene.layers.iter().position(|l| l.id == self.layer).unwrap_or(0) }
    fn shapes(&self) -> Vec<Shape> { self.scene.layers.get(self.at()).map_or(vec![], |l| shapes_at(l, self.frame)) }
    fn find(&mut self, id: &str) -> Result<&mut Layer, String> { self.scene.layers.iter_mut().find(|l| l.id == id).ok_or(format!("There is no layer \"{id}\".")) }

    fn open_layer(&self) -> Result<(), String> {
        let l = &self.scene.layers[self.at()];
        if l.locked { Err(format!("\"{}\" is locked. Unlock it to draw on it.", l.name)) } else if l.hidden { Err(format!("\"{}\" is hidden. Show it to draw on it.", l.name)) } else { Ok(()) }
    }

    /// The drawing on the current frame, to change. A frame between two drawings
    /// becomes a drawing of its own first, starting from what it shows.
    fn drawing(&mut self) -> Result<&mut Vec<Shape>, String> {
        self.open_layer()?;
        let (frame, i, shapes) = (self.frame, self.at(), self.shapes());
        let l = &mut self.scene.layers[i];
        let k = match l.keys.iter().position(|k| k.at == frame) {
            Some(k) => k,
            None => {
                let k = l.key_index(frame).map_or(0, |k| k + 1);
                // The second half of a tween keeps going the way the whole one did.
                let tween = if k > 0 && k < l.keys.len() { l.keys[k - 1].tween } else { None };
                l.keys.insert(k, Key { at: frame, tween, shapes });
                k
            }
        };
        Ok(&mut l.keys[k].shapes)
    }

    /// An id no shape in the scene has, so two drawings never match by accident.
    fn new_id(&self) -> String {
        let used = self.scene.layers.iter().flat_map(|l| &l.keys).flat_map(|k| every(&k.shapes)).filter_map(|s| s.id.strip_prefix("shape-")?.parse::<u32>().ok()).max();
        format!("shape-{}", used.unwrap_or(0) + 1)
    }

    fn each(&mut self, change: impl Fn(&mut Shape)) -> Result<(), String> {
        if self.selected.is_empty() { return Ok(()) }
        let ids = self.selected.clone();
        self.drawing()?.iter_mut().filter(|s| ids.contains(&s.id)).for_each(change);
        Ok(())
    }

    fn apply(&mut self, c: Command) -> Result<(), String> {
        match c {
            Command::State {} => {}
            Command::Pointer { phase, x, y, w, h, shift } => {
                let (o, k) = fit(self.scene.size, w, h, MARGIN);
                return self.pointer(phase, [(x - o[0]) / k, (y - o[1]) / k], 1.0 / k, shift);
            }
            Command::Tool { tool } => { self.tool = tool; self.drag = None; self.draft = None; if tool != Tool::Select { self.selected.clear(); } }
            Command::SetFrame { frame } => self.frame = frame,
            Command::SetLength { length } => self.scene.length = length,
            Command::SetFps { fps } => self.scene.fps = fps,
            Command::SetBackground { color } => self.scene.background = color,
            Command::SetLayer { layer } => { self.find(&layer)?; if layer != self.layer { self.layer = layer; self.selected.clear(); } }
            Command::AddLayer {} => {
                let n = self.scene.layers.iter().filter_map(|l| l.id.strip_prefix("layer-")?.parse::<u32>().ok()).max().unwrap_or(0) + 1;
                let at = self.at() + 1;
                self.scene.layers.insert(at, Layer::new(format!("layer-{n}"), format!("Layer {n}")));
                self.layer = format!("layer-{n}");
                self.selected.clear();
            }
            Command::RemoveLayer { layer } => {
                self.find(&layer)?;
                if self.scene.layers.len() == 1 { return Err("A scene needs at least one layer.".into()) }
                self.scene.layers.retain(|l| l.id != layer);
            }
            Command::RenameLayer { layer, name } => { let name = name.trim().to_owned(); if name.is_empty() { return Err("A layer needs a name.".into()) } self.find(&layer)?.name = name; }
            Command::LayerFlags { layer, hidden, locked } => {
                let l = self.find(&layer)?;
                l.hidden = hidden.unwrap_or(l.hidden);
                l.locked = locked.unwrap_or(l.locked);
                if (l.hidden || l.locked) && layer == self.layer { self.selected.clear(); }
            }
            Command::AddKey { empty } => { let d = self.drawing()?; if empty { d.clear(); } }
            Command::RemoveKey {} => {
                self.open_layer()?;
                let (frame, i) = (self.frame, self.at());
                let l = &mut self.scene.layers[i];
                let Some(k) = l.keys.iter().position(|k| k.at == frame) else { return Err("This frame is not a drawn frame.".into()) };
                if l.keys.len() == 1 { l.keys[0].shapes.clear(); } else { l.keys.remove(k); }
            }
            Command::AddFrames { count } => {
                self.open_layer()?;
                let i = self.at();
                let l = &mut self.scene.layers[i];
                let Some(k) = l.key_index(self.frame) else { return Err(NOTHING.into()) };
                self.shift = Some(Shift { layer: l.id.clone(), at: self.frame.saturating_add(1), by: count.into() });
                l.keys[k + 1..].iter_mut().for_each(|k| k.at = k.at.saturating_add(count));
                // The last drawing lasts until the scene ends.
                let end = if k + 1 == l.keys.len() { self.scene.length.saturating_add(count) } else { l.keys[l.keys.len() - 1].at };
                self.scene.length = self.scene.length.max(end);
            }
            Command::RemoveFrames { count } => {
                self.open_layer()?;
                let i = self.at();
                let ends = self.scene.layers.iter().flat_map(|l| &l.keys).map(|k| k.at).max().unwrap_or(1);
                let l = &mut self.scene.layers[i];
                let Some(k) = l.key_index(self.frame) else { return Err(NOTHING.into()) };
                let (at, next) = (l.keys[k].at, l.keys.get(k + 1).map(|k| k.at));
                let spare = next.map_or(self.scene.length.saturating_sub(ends), |n| n - at - 1);
                if spare == 0 { return Err(if next.is_none() && ends > at { "The scene cannot get shorter: another layer has a drawing on its last frame." } else { "This drawing lasts one frame already." }.into()) }
                let count = count.min(spare);
                // The same ones that adding would put in.
                self.shift = Some(Shift { layer: l.id.clone(), at: (next.unwrap_or(self.scene.length + 1) - count).min(self.frame + 1), by: -i64::from(count) });
                l.keys[k + 1..].iter_mut().for_each(|k| k.at -= count);
                if next.is_none() { self.scene.length -= count; }
                // The playhead stays on the same drawing.
                if let Some(n) = next { self.frame = self.frame.min(n - count - 1); }
            }
            Command::SetTween { tween } => {
                self.open_layer()?;
                let (frame, i) = (self.frame, self.at());
                let l = &mut self.scene.layers[i];
                // On the last drawing, people mean the stretch that leads up to it.
                let k = l.key_index(frame).map(|k| if k + 1 == l.keys.len() && k > 0 { k - 1 } else { k });
                match k { Some(k) if k + 1 < l.keys.len() => l.keys[k].tween = tween, _ => return Err("Draw an end frame first: go to a later frame and change the drawing.".into()) }
            }
            Command::AddShape { mut shape } => {
                if shape.id.is_empty() { shape.id = self.new_id(); }
                let id = shape.id.clone();
                self.drawing()?.push(shape);
                self.selected = vec![id];
            }
            Command::Select { ids } => self.selected = ids,
            Command::Style { fill, stroke, width, opacity } => {
                let read = |c: Option<String>| c.map(|c| if c == "none" { Ok(None) } else if color(&c).is_some() { Ok(Some(c)) } else { Err(format!("\"{c}\" is not a colour. Use one like #ff8800.")) }).transpose();
                let (fill, stroke) = (read(fill)?, read(stroke)?);
                if let Some(o) = opacity && !(0.0..=1.0).contains(&o) { return Err("Opacity goes from 0 to 100%.".into()) }
                if let Some(w) = width && !(0.0..=500.0).contains(&w) { return Err("Outline width goes from 0 to 500.".into()) }
                self.each(|s| {
                    if let Some(f) = &fill { s.fill = f.clone(); }
                    if let Some(c) = &stroke { s.stroke = c.clone(); }
                    if let Some(w) = width { s.width = w; }
                    if let Some(o) = opacity { s.opacity = o; }
                })?;
                if let Some(f) = fill { self.fill = f; }
                if let Some(c) = stroke { self.stroke = c; }
                self.width = width.unwrap_or(self.width);
                self.opacity = opacity.unwrap_or(self.opacity);
            }
            Command::Place { x, y, w, h, rot } => {
                if self.selected.len() != 1 { return Err("Select one shape first.".into()) }
                self.each(|s| {
                    s.set_box(x.unwrap_or(s.x), y.unwrap_or(s.y), w.unwrap_or(s.w), h.unwrap_or(s.h));
                    s.rot = rot.unwrap_or(s.rot);
                })?;
            }
            Command::Order { front } => {
                if self.selected.is_empty() { return Ok(()) }
                let ids = self.selected.clone();
                let d = self.drawing()?;
                let (picked, rest): (Vec<_>, Vec<_>) = d.drain(..).partition(|s| ids.contains(&s.id));
                let (back, top) = if front { (rest, picked) } else { (picked, rest) };
                d.extend(back.into_iter().chain(top));
            }
            Command::Delete {} => {
                if self.selected.is_empty() { return Ok(()) }
                let ids = std::mem::take(&mut self.selected);
                self.drawing()?.retain(|s| !ids.contains(&s.id));
            }
            Command::Undo {} => { self.cancel(); if let Some(s) = self.undo.pop() { if let Some(m) = &s.shift { self.shifted(m.back()); } let now = self.swap(s); self.redo.push(now); self.read_art(); } }
            Command::Redo {} => { self.cancel(); if let Some(s) = self.redo.pop() { if let Some(m) = &s.shift { self.shifted(m.clone()); } let now = self.swap(s); self.undo.push(now); self.read_art(); } }
            Command::Save {} => return self.save(false),
            Command::Overwrite {} => return self.save(true),
            Command::Reload {} => return self.reload(),
        }
        Ok(())
    }

    /// Ends a drag that has not finished, as if it had never begun.
    fn cancel(&mut self) {
        let moved = matches!(&self.drag, Some(Drag::Move { moved: true, .. } | Drag::Handle { moved: true, .. }));
        self.drag = None;
        self.draft = None;
        if moved && let Some(s) = self.undo.pop() { self.swap(s); }
    }

    /// Puts another scene with its comments in the place of this one, and gives this one.
    fn swap(&mut self, s: Step) -> Step { Step { scene: std::mem::replace(&mut self.scene, s.scene), notes: std::mem::replace(&mut self.notes, s.notes), shift: s.shift } }

    fn save(&mut self, over: bool) -> Result<(), String> {
        if !over && !self.dirty() { self.moved.clear(); return Ok(()) }
        match self.project.write(&self.path, &scene_text::write(&self.path, &self.scene, &self.notes), (!over).then_some(self.stamp.as_str())) {
            Ok(stamp) => { self.stamp = stamp; self.saved = self.scene.clone(); self.conflict = false; let moved = std::mem::take(&mut self.moved); if !moved.is_empty() { self.followed.extend(pins::follow(&self.project, &self.path, &moved)); } Ok(()) }
            Err(e) if e == CHANGED => { self.conflict = true; Ok(()) }
            Err(e) => Err(e),
        }
    }

    fn reload(&mut self) -> Result<(), String> {
        let (scene, notes, stamp) = self.project.noted(&self.path)?;
        self.cancel();
        if scene != self.scene { let before = std::mem::replace(&mut self.scene, scene.clone()); self.remember(before, None); }
        // Only comments are new. That is no step, so undo must not bring the old ones back.
        else if notes != *self.notes { for s in self.undo.iter_mut().chain(&mut self.redo) { s.notes = Arc::new(s.notes.renew(&s.scene, &scene, &notes)); } }
        self.notes = Arc::new(notes);
        self.moved.clear();
        self.read_art();
        (self.saved, self.stamp, self.conflict) = (scene, stamp, false);
        Ok(())
    }

    /// Picks up what someone else wrote to the scene's file or to a drawing, picture or clip it uses. True when
    /// something changed. With unsaved changes of ours to the scene it only notes the conflict.
    pub fn refresh(&mut self) -> Result<bool, String> {
        let scene = self.refresh_scene();
        let art = self.read_art();
        scene.map(|s| s || art)
    }

    fn refresh_scene(&mut self) -> Result<bool, String> {
        let now = self.project.stamp(&self.path)?;
        if now == self.stamp || now.is_empty() || self.conflict { return Ok(false) }
        if self.dirty() || self.drag.is_some() { self.conflict = true; return Ok(true) }
        match self.reload() {
            Ok(()) => { self.tidy(); Ok(true) }
            // Said once: the same broken file is not read again.
            Err(e) => { self.stamp = now; Err(e) }
        }
    }

    pub fn dirty(&self) -> bool { self.scene != self.saved }

    /// The pointer at p in the scene; unit is a view point's size there.
    fn pointer(&mut self, phase: Phase, p: P, unit: f32, shift: bool) -> Result<(), String> {
        match phase {
            Phase::Down => self.down(p, unit, shift),
            Phase::Move => self.drag_to(p, unit, shift),
            Phase::Up => { let r = self.drag_to(p, unit, shift); self.up(unit).and(r) }
        }
    }

    fn down(&mut self, p: P, unit: f32, shift: bool) -> Result<(), String> {
        self.drag = None;
        if self.tool != Tool::Select {
            self.open_layer()?;
            self.selected.clear();
            self.drag = Some(Drag::Draw { from: p, points: vec![p] });
            return Ok(());
        }
        if let [id] = self.selected.as_slice() && let Some(s) = self.shapes().into_iter().find(|s| s.id == *id)
            && let Some((handle, _)) = handles(&s, unit).into_iter().find(|h| far(h.1, p) <= GRAB * unit) {
            self.open_layer()?;
            self.drag = Some(Drag::Handle { handle, was: s, moved: false });
            return Ok(());
        }
        // As it is drawn: what a tie hides cannot be pressed.
        let values = settings::of(&self.scene, &Values::new());
        let hit = self.scene.layers.iter().rev().filter(|l| !l.hidden && !l.locked)
            .find_map(|l| {
                let place = Place { now: self.now(), layer: l.key_index(self.frame).map(|k| (l, k)), deep: 0 };
                shapes_at(l, self.frame).into_iter().rev().find(|s| tied(s, &values).is_some_and(|s| hits(&s, place, p, 4.0 * unit, &self.art, &values))).map(|s| (l.id.clone(), s.id))
            });
        let Some((layer, id)) = hit else { if !shift { self.selected.clear(); } return Ok(()) };
        if layer != self.layer { self.layer = layer; self.selected.clear(); }
        match self.selected.iter().position(|s| *s == id) {
            Some(i) if shift => { self.selected.remove(i); }
            Some(_) => {}
            None => { if !shift { self.selected.clear(); } self.selected.push(id); }
        }
        let was = self.shapes().into_iter().filter(|s| self.selected.contains(&s.id)).collect();
        self.drag = Some(Drag::Move { from: p, was, moved: false });
        Ok(())
    }

    fn drag_to(&mut self, p: P, unit: f32, shift: bool) -> Result<(), String> {
        let Some(mut drag) = self.drag.take() else { return Ok(()) };
        let r = self.drag_step(&mut drag, p, unit, shift);
        if r.is_ok() { self.drag = Some(drag); }
        r
    }

    fn drag_step(&mut self, drag: &mut Drag, p: P, unit: f32, shift: bool) -> Result<(), String> {
        match drag {
            Drag::Move { from, was, moved } => {
                // A click that shakes a little is still a click.
                if !*moved && far(p, *from) < 3.0 * unit { return Ok(()) }
                let mut d = [p[0] - from[0], p[1] - from[1]];
                if shift { if d[0].abs() > d[1].abs() { d[1] = 0.0 } else { d[0] = 0.0 } }
                let now: Vec<Shape> = was.iter().cloned().map(|mut s| { s.x += d[0]; s.y += d[1]; s }).collect();
                self.replace(now, moved)
            }
            Drag::Handle { handle, was, moved } => {
                let (c, mut s) = (was.center(), was.clone());
                match *handle {
                    Handle::Turn => {
                        let a = (p[1] - c[1]).atan2(p[0] - c[0]).to_degrees() + 90.0;
                        // The nearest way round from where it was, so a small turn stays small in between.
                        let a = was.rot + (a - was.rot + 180.0).rem_euclid(360.0) - 180.0;
                        s.rot = if shift { (a / 15.0).round() * 15.0 } else { a };
                    }
                    Handle::Size(i, j) => {
                        let q = turn(p, c, -was.rot);
                        let q = [q[0] - c[0], q[1] - c[1]];
                        let half = [was.w / 2.0, was.h / 2.0];
                        let mut size = [was.w, was.h];
                        for (k, dir) in [i, j].into_iter().enumerate() { if dir != 0 { size[k] = (half[k] + q[k] * dir as f32).max(1.0); } }
                        if shift && i != 0 && j != 0 {
                            let k = (size[0] / was.w.max(1.0)).max(size[1] / was.h.max(1.0));
                            size = [was.w * k, was.h * k];
                        }
                        // The opposite side stays where it is.
                        let m = turn([c[0] + (size[0] - was.w) / 2.0 * i as f32, c[1] + (size[1] - was.h) / 2.0 * j as f32], c, was.rot);
                        s.set_box(m[0] - size[0] / 2.0, m[1] - size[1] / 2.0, size[0], size[1]);
                    }
                }
                self.replace(vec![s], moved)
            }
            Drag::Draw { from, points } => {
                let f = *from;
                let mut d = [p[0] - f[0], p[1] - f[1]];
                let mut s = match self.tool {
                    Tool::Pencil => {
                        if far(p, points[points.len() - 1]) >= 1.5 * unit { points.push(p); }
                        if points.len() < 2 { return Ok(()) }
                        Shape::from_points("draft", points, false)
                    }
                    Tool::Line => {
                        if shift { let a = (d[1].atan2(d[0]) / 45f32.to_radians()).round() * 45f32.to_radians(); let l = far(p, f); d = [a.cos() * l, a.sin() * l]; }
                        Shape::from_points("draft", &[f, [f[0] + d[0], f[1] + d[1]]], false)
                    }
                    t => {
                        if shift { let m = d[0].abs().max(d[1].abs()); d = [m.copysign(d[0]), m.copysign(d[1])]; }
                        Shape::new("draft", if t == Tool::Ellipse { Kind::Ellipse } else { Kind::Rect }, f[0].min(f[0] + d[0]), f[1].min(f[1] + d[1]), d[0].abs(), d[1].abs())
                    }
                };
                self.ink(&mut s);
                self.draft = Some(s);
                Ok(())
            }
        }
    }

    /// Gives a new shape the current colours. A line with no outline colour takes the fill's.
    fn ink(&self, s: &mut Shape) {
        let open = s.kind == Kind::Path && !s.closed;
        s.fill = if open { None } else { self.fill.clone() };
        s.stroke = if open { self.stroke.clone().or(self.fill.clone()).or(Some("#000000".into())) } else { self.stroke.clone() };
        s.width = if open { self.width.max(1.0) } else { self.width };
        s.opacity = self.opacity;
    }

    fn replace(&mut self, now: Vec<Shape>, moved: &mut bool) -> Result<(), String> {
        let before = (!*moved).then(|| self.scene.clone());
        for s in self.drawing()?.iter_mut() { if let Some(n) = now.iter().find(|n| n.id == s.id) { *s = n.clone(); } }
        if let Some(b) = before { self.remember(b, None); *moved = true; }
        Ok(())
    }

    fn up(&mut self, unit: f32) -> Result<(), String> {
        let (Some(Drag::Draw { points, .. }), Some(mut s)) = (self.drag.take(), self.draft.take()) else { return Ok(()) };
        // A click without a drag draws nothing.
        if s.w.max(s.h) < 3.0 * unit { return Ok(()) }
        if self.tool == Tool::Pencil {
            let mut p = simplify(&points, 1.2 * unit);
            // Ending near the start closes the shape, so it can be filled.
            let closed = p.len() > 3 && far(p[0], p[p.len() - 1]) < 14.0 * unit;
            if closed { p.pop(); }
            s = Shape::from_points("", &p, closed);
            s.smooth = p.len() > 2;
            self.ink(&mut s);
        }
        s.id = self.new_id();
        let (before, id) = (self.scene.clone(), s.id.clone());
        self.drawing()?.push(s);
        self.remember(before, None);
        // Ready to be adjusted right away.
        (self.selected, self.tool) = (vec![id], if self.tool == Tool::Pencil { Tool::Pencil } else { Tool::Select });
        Ok(())
    }

    /// What a window needs to show.
    pub fn state(&self) -> Value {
        let shapes = self.shapes();
        let l = &self.scene.layers[self.at()];
        let one = match self.selected.as_slice() { [id] => shapes.iter().find(|s| s.id == *id), _ => None };
        let first = self.selected.first().and_then(|id| shapes.iter().find(|s| s.id == *id));
        let k = l.key_index(self.frame).map(|k| if k + 1 == l.keys.len() && k > 0 { k - 1 } else { k });
        json!({
            "path": self.path, "name": self.scene.name, "frame": self.frame, "length": self.scene.length, "fps": self.scene.fps,
            "background": self.scene.background, "captions": self.scene.captions, "tool": self.tool, "layer": self.layer,
            "layers": self.scene.layers.iter().map(|l| json!({ "id": l.id, "name": l.name, "hidden": l.hidden, "locked": l.locked,
                "keys": l.keys.iter().map(|k| json!({ "at": k.at, "tween": k.tween, "empty": k.shapes.is_empty() })).collect::<Vec<_>>() })).collect::<Vec<_>>(),
            "onKey": l.keys.iter().any(|k| k.at == self.frame),
            "canTween": k.is_some_and(|k| k + 1 < l.keys.len()),
            "tween": k.filter(|k| k + 1 < l.keys.len()).and_then(|k| l.keys[k].tween),
            "selected": self.selected.len(),
            "shape": one.map(|s| json!({ "x": s.x, "y": s.y, "w": s.w, "h": s.h, "rot": s.rot })),
            "style": { "fill": first.map_or(&self.fill, |s| &s.fill), "stroke": first.map_or(&self.stroke, |s| &s.stroke), "width": first.map_or(self.width, |s| s.width), "opacity": first.map_or(self.opacity, |s| s.opacity) },
            "canUndo": !self.undo.is_empty(), "canRedo": !self.redo.is_empty(),
            "dirty": self.dirty(), "conflict": self.conflict, "dragging": self.drag.is_some(),
        })
    }

    /// Draws a view of w by h pixels, with this color around the scene. Playing shows only the scene, at the moment given; otherwise also what is selected or being drawn.
    pub fn paint(&self, p: &mut Painter, w: f32, h: f32, ratio: f32, around: [f32; 3], playing: Option<Now>) {
        let (o, k) = fit(self.scene.size, w, h, MARGIN * ratio);
        p.begin(o, k);
        let [sw, sh] = self.scene.size;
        let ink = |c: &str| color(c).unwrap_or([0.0, 0.0, 0.0, 1.0]);
        p.fill(&Shape::new("", Kind::Rect, 0.0, 0.0, sw, sh).path(), color(&self.scene.background).unwrap_or([1.0; 4]));
        match playing { Some(now) => p.scene_at(&self.scene, now, &self.art), None => p.edited(&self.scene, self.now(), &self.art) }
        if let Some(d) = &self.draft { p.shape(d, &self.art); }
        // What is outside the frame shows faintly while editing, and not at all while playing.
        let (l, t) = (o[0] / k + 1.0, o[1] / k + 1.0);
        let shade = [around[0], around[1], around[2], if playing.is_some() { 1.0 } else { 0.8 }];
        for (x, y, w, h) in [(-l, -t, l, sh + t * 2.0), (sw, -t, l, sh + t * 2.0), (0.0, -t, sw, t), (0.0, sh, sw, t)] { p.fill(&Shape::new("", Kind::Rect, x, y, w, h).path(), shade); }
        if playing.is_some() { return }
        let (unit, blue) = (ratio / k, ink("#4c9dff"));
        for s in self.shapes().iter().filter(|s| self.selected.contains(&s.id)) {
            let mut b = Shape::new("", Kind::Rect, s.x, s.y, s.w, s.h);
            b.rot = s.rot;
            p.stroke(&b.path(), 1.5 * unit, blue);
            if self.selected.len() > 1 { continue }
            for (h, at) in handles(s, unit) {
                let r = if h == Handle::Turn { 5.5 } else { 4.5 } * unit;
                let mut dot = Shape::new("", if h == Handle::Turn { Kind::Ellipse } else { Kind::Rect }, at[0] - r, at[1] - r, r * 2.0, r * 2.0);
                dot.rot = s.rot;
                p.fill(&dot.path(), ink("#ffffff"));
                p.stroke(&dot.path(), 1.5 * unit, blue);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_command_has_an_example_that_is_right() {
        for (json, says) in EXAMPLES {
            serde_json::from_str::<Command>(json).unwrap_or_else(|e| panic!("{json}: {e}"));
            assert!(says.ends_with('.'), "{says}");
        }
        // serde lists them all: unknown variant `?`, expected one of `state`, `pointer`, ...
        let error = serde_json::from_str::<Command>(r#"{"do":"?"}"#).unwrap_err().to_string();
        let known: Vec<&str> = error.split('`').skip(3).step_by(2).collect();
        assert!(known.len() > 20, "{error}");
        assert_eq!(EXAMPLES.iter().map(|e| command_name(e.0)).collect::<Vec<_>>(), known, "each command has one example in EXAMPLES, in the same order");
    }
}
