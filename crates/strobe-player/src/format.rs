//! The scene file, which a clip has too. Frames count from 1, as people say them. The first layer and
//! the first shape are at the back.
use lyon::math::{Angle, Point, Transform, point, vector};
use lyon::path::{Path, Winding, builder::BorderRadii, iterator::PathIterator};
use serde::{Deserialize, Deserializer, Serialize, de::Error};
use serde_json::{Map, Value};
use std::collections::{BTreeMap, HashSet};
use crate::names;
use crate::settings::{self, Setting, Type};
use crate::text::{Fit, Letters};

pub const VERSION: u32 = 1;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Scene {
    /// The format's version.
    pub strobe: u32,
    pub name: String,
    pub size: [f32; 2],
    pub fps: f32,
    /// How many frames it has.
    pub length: u32,
    /// Empty: see-through, as clips are.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub background: String,
    /// What an instance of another size does with this clip.
    #[serde(default, skip_serializing_if = "is_stretch")]
    pub resize: Resize,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub audio: Vec<Sound>,
    /// Words to show along with the picture, for whoever turns them on.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub captions: Vec<Caption>,
    /// Names for frames.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub labels: Vec<Label>,
    /// While it can be seen, only what is in it reacts to the pointer.
    #[serde(default, skip_serializing_if = "is_false")]
    pub menu: bool,
    /// What happens on frames without code.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub calls: Vec<FrameCall>,
    /// What each instance of this clip can fill in for itself, in the order people see them.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub settings: Vec<Setting>,
    pub layers: Vec<Layer>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Resize {
    /// Stretches all of it, as a picture would.
    #[default] Stretch,
    /// Lays it out again: the shapes on its layers keep their distance to the edges they are pinned to.
    Pins }

/// An edge of a clip that a shape is pinned to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Edge { Left, Right, Top, Bottom }

/// Words shown from a frame until the next caption. Empty words end the one before.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Caption { pub at: u32, pub text: String }

/// A name for a frame, and for the part from there to the next label.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Label { pub at: u32, pub name: String }

/// Something that happens without code. One field each.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Action {
    /// A method's name, never code.
    Call(String),
    /// A label of the same timeline, or a scene's name.
    Goto(String),
    Play(String), Stop(bool),
    /// A file's name without folder and ending.
    Sound(String),
    Link(String) }

/// An action on a frame. Several may be on one frame; they run in the order of the list.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct FrameCall { pub at: u32, #[serde(flatten)] pub action: Action }

impl Action {
    fn read(fields: Map<String, Value>) -> Result<Action, String> {
        const NONE: &str = "a call needs one of call, goto, play, stop, sound or link";
        let mut found = None;
        let mut strange = None;
        for (name, v) in fields {
            let text = |make: fn(String) -> Action| match &v { Value::String(s) => Ok(make(s.clone())), _ => Err(format!("\"{name}\" of a call takes text")) };
            let action = match name.as_str() {
                "call" => text(Action::Call)?,
                "goto" => text(Action::Goto)?,
                "play" => text(Action::Play)?,
                "sound" => text(Action::Sound)?,
                "link" => text(Action::Link)?,
                "stop" => Action::Stop(v.as_bool().ok_or("\"stop\" of a call takes only true")?),
                _ => { strange = Some(name); continue }
            };
            if found.replace(action).is_some() { return Err("a call has two of them: call, goto, play, stop, sound or link. Write a call for each".into()) }
        }
        match (found, strange) {
            (Some(a), None) => Ok(a),
            (Some(_), Some(s)) => Err(format!("a call has no \"{s}\"")),
            (None, Some(s)) => Err(format!("{NONE}, not \"{s}\"")),
            (None, None) => Err(NONE.into()),
        }
    }

    /// What is wrong with it, given the labels of the timeline it is for.
    fn check(&self, labels: &[Label]) -> Result<(), String> {
        let bare = |what: &str, name: &str, whole: bool| if name.trim().is_empty() { Err(format!("\"{what}\" needs a name")) }
            else if whole { Err(format!("\"{name}\" is a file. Write only its name, without folder and ending.")) } else { Ok(()) };
        match self {
            Action::Call(n) if settings::reachable(n) => Ok(()),
            Action::Call(n) => {
                let name = n.split('(').next().unwrap_or(n).trim().rsplit('.').next().unwrap_or(n);
                Err(format!("\"{n}\" is not a name. {}", if settings::reachable(name) { format!("Write only {name}.") } else { "A name starts with a letter and has only letters, digits and _.".into() }))
            }
            Action::Goto(n) => bare("goto", n, (n.contains('/') || n.ends_with(".json") || n.ends_with(".yaml")) && !labels.iter().any(|l| l.name == *n)),
            Action::Sound(n) => bare("sound", n, n.starts_with("audio/") || n.starts_with("music/") || Type::Sound.names(n)),
            Action::Play(n) => bare("play", n, false),
            Action::Stop(true) => Ok(()),
            Action::Stop(false) => Err("\"stop\" takes only true. Leave it out instead.".into()),
            Action::Link(a) if ["https://", "http://", "mailto:"].iter().any(|s| a.starts_with(s)) => Ok(()),
            Action::Link(a) => Err(format!("the link \"{a}\" has to begin with https://, http:// or mailto:")),
        }
    }
}

// By hand, since serde cannot say which fields are wrong in one that is flattened.
impl<'de> Deserialize<'de> for Action {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> { Action::read(Map::deserialize(d)?).map_err(D::Error::custom) }
}
impl<'de> Deserialize<'de> for FrameCall {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let mut fields: Map<String, Value> = Map::deserialize(d)?;
        let at = fields.remove("at").and_then(|v| u32::try_from(v.as_u64()?).ok()).ok_or(D::Error::custom("a call needs \"at\", the number of its frame"))?;
        Ok(FrameCall { at, action: Action::read(fields).map_err(D::Error::custom)? })
    }
}

/// A sound file that starts on a frame.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Sound { pub src: String, pub at: u32,
    /// Seconds of the file to leave out at its start.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub skip: f32 }

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Layer {
    pub id: String,
    pub name: String,
    #[serde(default, skip_serializing_if = "is_false")]
    pub hidden: bool,
    #[serde(default, skip_serializing_if = "is_false")]
    pub locked: bool,
    pub keys: Vec<Key>,
}

/// A drawn frame. It shows until the next key, or turns into it when it has a tween.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Key {
    pub at: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tween: Option<Ease>,
    pub shapes: Vec<Shape>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Ease { Linear, In, Out, Smooth }

/// How a shape's colours meet what is behind it. The order matters: the shader (strobe-gpu, layer.wgsl) uses the number.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Blend { #[default] Normal, Multiply, Screen, Overlay,
    /// Hard light.
    Hard,
    Darken, Lighten, Add, Subtract, Difference }

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind { Rect, Ellipse, Path,
    /// A drawing from an SVG file, stretched to the box.
    Art,
    /// A picture from a PNG file, stretched to the box.
    Pixels,
    /// Only holds the shapes inside it.
    Group,
    /// An instance of a clip: a drawing with its own timeline, stretched to the box.
    Clip,
    /// A window onto a map made of tiles.
    Map,
    /// Words, in one of the project's text styles.
    Text }

/// How an instance of a clip plays.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Play {
    /// By itself, from the moment it appears.
    #[default] Own,
    /// Counts from the key it sits on.
    Follow,
    /// Shows one frame.
    Hold }

/// How deep shapes go inside each other.
const DEPTH: usize = 32;

/// A shape. The same id in two keys means the same thing at two moments.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Shape {
    pub id: String,
    pub kind: Kind,
    /// What people and code call it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    /// The words of a text. \n starts a new line.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    /// The name of its text style. None: the one called Text.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub style: Option<String>,
    /// What is different from the style in this text only.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub letters: Option<Box<Letters>>,
    #[serde(default, skip_serializing_if = "is_wrap")]
    pub fit: Fit,
    /// On the way between a key with a size or a spacing of its own and one without: how much of the way it is to the
    /// style's, for each of the two.
    #[serde(skip)]
    pub styleward: [f32; 2],
    /// The size that what is inside was drawn for. None: the shape's own w and h.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub view: Option<[f32; 2]>,
    /// Degrees, clockwise, around the pivot.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub rot: f32,
    /// The point it turns and slants around, as a part of its box. None: the middle.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pivot: Option<[f32; 2]>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fill: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stroke: Option<String>,
    #[serde(default = "four", skip_serializing_if = "is_four")]
    pub width: f32,
    #[serde(default = "one", skip_serializing_if = "is_one")]
    pub opacity: f32,
    #[serde(default, skip_serializing_if = "is_normal")]
    pub blend: Blend,
    /// A path's points, from its top left corner (x, y).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub points: Vec<[f32; 2]>,
    #[serde(default, skip_serializing_if = "is_false")]
    pub closed: bool,
    /// A curve through the points instead of straight lines.
    #[serde(default, skip_serializing_if = "is_false")]
    pub smooth: bool,
    /// The file of an art, a picture or a clip, from the project's folder.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub src: Option<String>,
    /// A picture keeps hard pixel edges when it is enlarged, for pixel art.
    #[serde(default, skip_serializing_if = "is_false")]
    pub crisp: bool,
    /// The column and row of a map that is in the middle of the box, at height 0. None: the middle of the map.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub look: Option<[f32; 2]>,
    /// How large a map shows its tiles. 1 is their own size.
    #[serde(default = "one", skip_serializing_if = "is_one")]
    pub zoom: f32,
    /// On the way between a key with `look` and one without: how much of the way it is to the middle of the map.
    #[serde(skip)]
    pub homeward: f32,
    #[serde(default, skip_serializing_if = "is_own")]
    pub play: Play,
    /// The clip's frame to start from, or to hold. Past the end is the last one.
    #[serde(default = "first", skip_serializing_if = "is_first")]
    pub first: u32,
    /// The clip stops on its last frame instead of repeating.
    #[serde(default, skip_serializing_if = "is_false")]
    pub once: bool,
    /// A drawing of the same lines it is turning into, and how far along it is, 0 to 1.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub to: Option<String>,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub mix: f32,
    /// Mirrored left to right.
    #[serde(default, skip_serializing_if = "is_false")]
    pub flip: bool,
    /// Slanted sideways, in degrees.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub skew: f32,
    /// A colour laid over it and what is inside, and how strongly, 0 to 1.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tint: Option<String>,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub tinted: f32,
    /// What a tint cannot say: red, green and blue multiplied by the first three, then the last three added.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tone: Option<[f32; 6]>,
    /// What an instance fills in of its clip's settings. The others are as the clip has them.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub set: BTreeMap<String, Value>,
    /// Which part of it follows which setting of the clip it is in: fill, stroke, opacity, show, src or set.<name>.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub tie: BTreeMap<String, String>,
    /// What a press on an instance does, to the scene or clip that holds it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub press: Option<Action>,
    /// What a screen reader says for an instance.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub says: Option<String>,
    /// An instance that is switched off does not react to the pointer.
    #[serde(default, skip_serializing_if = "is_false")]
    pub off: bool,
    /// The edges it keeps its distance to, in a clip that is laid out again for another size.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub pin: Vec<Edge>,
    /// Shapes it holds, back to front, counted from the top left corner of its box before it is turned.
    /// They show over its fill, under its outline and only within its outline. A group does not cut them off.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub inside: Vec<Shape>,
}

/// All shapes at all depths, holders before what is in them.
pub fn every(shapes: &[Shape]) -> impl Iterator<Item = &Shape> {
    let mut left: Vec<&Shape> = shapes.iter().rev().collect();
    std::iter::from_fn(move || { let s = left.pop()?; left.extend(s.inside.iter().rev()); Some(s) })
}

pub fn find<'a>(shapes: &'a [Shape], id: &str) -> Option<&'a Shape> {
    shapes.iter().find_map(|s| if s.id == id { Some(s) } else { find(&s.inside, id) })
}

pub fn find_mut<'a>(shapes: &'a mut [Shape], id: &str) -> Option<&'a mut Shape> {
    shapes.iter_mut().find_map(|s| if s.id == id { Some(s) } else { find_mut(&mut s.inside, id) })
}

/// Fits the box of every path, at every depth.
fn settle(shapes: &mut [Shape]) {
    for s in shapes { if s.kind == Kind::Path { s.settle(); } settle(&mut s.inside); }
}

fn is_false(b: &bool) -> bool { !*b }
fn is_zero(n: &f32) -> bool { *n == 0.0 }
fn is_one(n: &f32) -> bool { *n == 1.0 }
fn is_normal(b: &Blend) -> bool { *b == Blend::Normal }
fn one() -> f32 { 1.0 }
fn is_wrap(f: &Fit) -> bool { *f == Fit::Wrap }
fn is_stretch(r: &Resize) -> bool { *r == Resize::Stretch }
fn is_own(p: &Play) -> bool { *p == Play::Own }
fn first() -> u32 { 1 }
fn is_first(n: &u32) -> bool { *n == 1 }
fn is_four(n: &f32) -> bool { *n == 4.0 }
fn four() -> f32 { 4.0 }

/// Reads #rgb, #rrggbb or #rrggbbaa.
pub fn color(hex: &str) -> Option<[f32; 4]> {
    let h = hex.strip_prefix('#')?;
    if !h.bytes().all(|b| b.is_ascii_hexdigit()) { return None }
    let n = u32::from_str_radix(h, 16).ok()?;
    let n = match h.len() {
        3 => { let d = |s: u32| (n >> s & 15) * 17; d(8) << 24 | d(4) << 16 | d(0) << 8 | 255 }
        6 => n << 8 | 255,
        8 => n,
        _ => return None,
    };
    Some([24, 16, 8, 0].map(|s| (n >> s & 255) as f32 / 255.0))
}

pub fn hex(c: [f32; 4]) -> String {
    let b = c.map(|v| (v.clamp(0.0, 1.0) * 255.0).round() as u8);
    if b[3] == 255 { format!("#{:02x}{:02x}{:02x}", b[0], b[1], b[2]) } else { format!("#{:02x}{:02x}{:02x}{:02x}", b[0], b[1], b[2], b[3]) }
}

impl Shape {
    pub fn new(id: impl Into<String>, kind: Kind, x: f32, y: f32, w: f32, h: f32) -> Self {
        Shape { id: id.into(), kind, name: None, x, y, w, h, text: None, style: None, letters: None, fit: Fit::Wrap, styleward: [0.0; 2], view: None, rot: 0.0, pivot: None, fill: None, stroke: None, width: 4.0, opacity: 1.0, blend: Blend::Normal, points: vec![], closed: false, smooth: false, src: None, crisp: false, look: None, zoom: 1.0, homeward: 0.0, play: Play::Own, first: 1, once: false, to: None, mix: 0.0, flip: false, skew: 0.0, tint: None, tinted: 0.0, tone: None, set: BTreeMap::new(), tie: BTreeMap::new(), press: None, says: None, off: false, pin: vec![], inside: vec![] }
    }

    /// A path through points given in scene coordinates.
    pub fn from_points(id: impl Into<String>, points: &[[f32; 2]], closed: bool) -> Self {
        let min = points.iter().fold([f32::MAX; 2], |m, p| [m[0].min(p[0]), m[1].min(p[1])]);
        let max = points.iter().fold([f32::MIN; 2], |m, p| [m[0].max(p[0]), m[1].max(p[1])]);
        let mut s = Shape::new(id, Kind::Path, min[0], min[1], max[0] - min[0], max[1] - min[1]);
        s.points = points.iter().map(|p| [p[0] - min[0], p[1] - min[1]]).collect();
        s.closed = closed;
        s
    }

    /// Makes the box fit the points, which decide. People and agents writing files get this wrong easily.
    fn settle(&mut self) {
        if self.points.is_empty() || !self.points.iter().flatten().all(|n| n.is_finite()) { return }
        let at: Vec<[f32; 2]> = self.points.iter().map(|p| [p[0] + self.x, p[1] + self.y]).collect();
        let fit = Shape::from_points("", &at, self.closed);
        if [fit.x - self.x, fit.y - self.y, fit.w - self.w, fit.h - self.h].iter().all(|d| d.abs() < 0.05) { return }
        self.shift_inside([self.x - fit.x, self.y - fit.y], [fit.w, fit.h]);
        (self.x, self.y, self.w, self.h, self.points) = (fit.x, fit.y, fit.w, fit.h, fit.points);
    }

    pub fn center(&self) -> [f32; 2] { [self.x + self.w / 2.0, self.y + self.h / 2.0] }

    /// Moves what is inside by d, in units of this shape's box, and fits the view to a new size of the box.
    /// The scale of what is inside stays the same.
    fn shift_inside(&mut self, d: [f32; 2], size: [f32; 2]) {
        let view = self.view.unwrap_or([self.w, self.h]);
        let k = [self.w / view[0], self.h / view[1]].map(|k| if k.is_finite() && k > 1e-6 { k } else { 1.0 });
        for s in &mut self.inside { s.x += d[0] / k[0]; s.y += d[1] / k[1]; }
        if self.view.is_some() { self.view = view_for([size[0] / k[0], size[1] / k[1]], size); }
    }

    /// Moves and sizes it, taking a path's points and what is inside along.
    pub fn set_box(&mut self, x: f32, y: f32, w: f32, h: f32) {
        let k = [if self.w.abs() > 0.001 { w / self.w } else { 1.0 }, if self.h.abs() > 0.001 { h / self.h } else { 1.0 }];
        for p in &mut self.points { *p = [p[0] * k[0], p[1] * k[1]]; }
        if !self.inside.is_empty() {
            // A side that had no length has nothing to stretch from.
            let old = [if self.w.abs() > 0.001 { self.w } else { w }, if self.h.abs() > 0.001 { self.h } else { h }];
            self.view = view_for(self.view.unwrap_or(old), [w, h]);
        }
        (self.x, self.y, self.w, self.h) = (x, y, w, h);
    }

    /// Gives it another box, in unturned coordinates, while everything drawn stays where it is.
    pub fn reframe(&mut self, x: f32, y: f32, w: f32, h: f32) {
        // Mirrored, what is inside counts from the right side.
        let d = [if self.flip { x + w - self.x - self.w } else { self.x - x }, self.y - y];
        self.shift_inside(d, [w, h]);
        for p in &mut self.points { *p = [p[0] + d[0], p[1] + d[1]]; }
        let old = self.center();
        if let Some(p) = &mut self.pivot {
            let part = |at: f32, size: f32, or: f32| if size > 1e-6 { at / size } else { or };
            *p = [part(self.x + self.w * p[0] - x, w, p[0]), part(self.y + self.h * p[1] - y, h, p[1])];
        }
        (self.x, self.y, self.w, self.h) = (x, y, w, h);
        if self.pivot.is_none() && (self.rot != 0.0 || self.skew != 0.0) {
            // It turns around another middle now: put that where the old turn had it.
            let c = self.center();
            let v = self.lean().transform_vector(vector(c[0] - old[0], c[1] - old[1]));
            (self.x, self.y) = (x + old[0] + v.x - c[0], y + old[1] + v.y - c[1]);
        }
    }

    /// An art of its own file, filling a box.
    pub fn art(id: impl Into<String>, src: impl Into<String>, x: f32, y: f32, w: f32, h: f32) -> Self {
        Shape { src: Some(src.into()), ..Shape::new(id, Kind::Art, x, y, w, h) }
    }

    /// Its slant and turn, around 0.
    fn lean(&self) -> Transform {
        Transform::new(1.0, 0.0, self.skew.to_radians().tan(), 1.0, 0.0, 0.0).then_rotate(Angle::degrees(self.rot))
    }

    /// From coordinates of its own, size wide and high, to where this shows them in its holder or the scene.
    pub fn placing(&self, size: [f32; 2]) -> Transform { self.placed([self.w / size[0].max(1e-6), self.h / size[1].max(1e-6)]) }

    /// The same from the coordinates of its box, in units of its holder. A box without a width still has a place.
    pub(crate) fn upright(&self) -> Transform { self.placed([1.0; 2]) }

    /// From coordinates of its own that are drawn k times as large.
    fn placed(&self, k: [f32; 2]) -> Transform {
        let [px, py] = self.pivot.unwrap_or([0.5; 2]);
        let (px, py) = (px * self.w, py * self.h);
        let fit = if self.flip { Transform::scale(-k[0], k[1]).then_translate(vector(self.w, 0.0)) } else { Transform::scale(k[0], k[1]) };
        fit.then_translate(vector(-px, -py)).then(&self.lean()).then_translate(vector(self.x + px, self.y + py))
    }

    /// The way back from `placing`: takes a transform apart into place, size, turn, slant and mirroring. The pivot stays
    /// the same part of the box.
    pub fn set_placing(&mut self, m: &Transform, size: [f32; 2]) {
        let [a, b, c, d, tx, ty] = m.to_array().map(f64::from);
        // Mirrored things are unmirrored first, so what is left is a turn, a slant and a size.
        let flip = a * d - b * c < 0.0;
        let (p, q) = if flip { (-a, -b) } else { (a, b) };
        let wide = p.hypot(q);
        // Without any width, the turn is read from the other side.
        let (cos, sin) = if wide > 1e-9 { (p / wide, q / wide) } else if c.hypot(d) > 1e-9 { (d / c.hypot(d), -c / c.hypot(d)) } else { (1.0, 0.0) };
        let (over, tall) = (cos * c + sin * d, cos * d - sin * c);
        let (w, h) = (wide * size[0] as f64, tall * size[1] as f64);
        let [px, py] = self.pivot.unwrap_or([0.5; 2]).map(f64::from);
        // Where the pivot is in the coordinates that m starts from, and where m puts it.
        let (u, v) = (if flip { 1.0 - px } else { px } * size[0] as f64, py * size[1] as f64);
        let (x, y) = (a * u + c * v + tx, b * u + d * v + ty);
        self.set_box((x - w * px) as f32, (y - h * py) as f32, w as f32, h as f32);
        (self.flip, self.rot) = (flip, sin.atan2(cos).to_degrees() as f32);
        self.skew = if tall > 1e-9 { (over / tall).atan().to_degrees().clamp(-89.0, 89.0) as f32 } else { 0.0 };
    }

    /// From the coordinates of what is inside to those of its holder or the scene.
    pub fn content(&self) -> Transform { self.placing(self.view.unwrap_or([self.w, self.h])) }

    /// Its outline in its holder or the scene, turned. For art, pictures, groups, clips and text, their box.
    pub fn path(&self) -> Path {
        let still = self.rot == 0.0 && self.skew == 0.0 && !self.flip;
        // Turned, it is made in the coordinates of its box first.
        let [x, y] = if still { [self.x, self.y] } else { [0.0; 2] };
        let mut b = Path::builder();
        match self.kind {
            Kind::Rect | Kind::Art | Kind::Pixels | Kind::Group | Kind::Clip | Kind::Map | Kind::Text => b.add_rounded_rectangle(&lyon::math::Box2D::new(point(x, y), point(x + self.w, y + self.h)), &BorderRadii::new(0.0), Winding::Positive),
            Kind::Ellipse => b.add_ellipse(point(x + self.w / 2.0, y + self.h / 2.0), vector((self.w / 2.0).max(0.01), (self.h / 2.0).max(0.01)), Angle::zero(), Winding::Positive),
            Kind::Path if self.points.len() > 1 => {
                let p: Vec<Point> = self.points.iter().map(|p| point(p[0] + x, p[1] + y)).collect();
                let n = p.len();
                // The neighbours of a point, going round a closed path.
                let at = |i: isize| if self.closed { p[i.rem_euclid(n as isize) as usize] } else { p[i.clamp(0, n as isize - 1) as usize] };
                b.begin(p[0]);
                let segments = if self.closed && self.smooth { n } else { n - 1 };
                for i in 0..segments as isize {
                    let (p0, p1, p2, p3) = (at(i - 1), at(i), at(i + 1), at(i + 2));
                    if self.smooth { b.cubic_bezier_to(p1 + (p2 - p0) / 6.0, p2 - (p3 - p1) / 6.0, p2); } else { b.line_to(p2); }
                }
                b.end(self.closed);
            }
            Kind::Path => {}
        }
        let path = b.build();
        if still { path } else { path.transformed(&self.placing([self.w, self.h])) }
    }

    /// The outline as a run of points, and whether it closes.
    pub fn outline(&self) -> (Vec<[f32; 2]>, bool) {
        let mut out: Vec<[f32; 2]> = vec![];
        for e in self.path().iter().flattened(0.2) {
            let p = match e { lyon::path::Event::Begin { at } => at, lyon::path::Event::Line { to, .. } => to, _ => continue };
            if out.last().is_none_or(|l| (l[0] - p.x).abs() + (l[1] - p.y).abs() > 0.001) { out.push([p.x, p.y]); }
        }
        let closed = self.kind != Kind::Path || self.closed;
        if closed && out.len() > 2 && (out[0][0] - out[out.len() - 1][0]).abs() + (out[0][1] - out[out.len() - 1][1]).abs() < 0.001 { out.pop(); }
        (out, closed)
    }

    fn check(&self, depth: usize, settings: &[Setting], labels: &[Label]) -> Result<(), String> {
        let bad = |what: &str| Err(format!("shape \"{}\": {what}", self.id));
        if [self.x, self.y, self.w, self.h, self.rot, self.width, self.opacity, self.mix, self.skew, self.tinted, self.zoom].iter().chain(self.look.iter().flatten()).chain(self.tone.iter().flatten()).chain(self.points.iter().flatten()).chain(self.view.iter().flatten()).chain(self.pivot.iter().flatten()).any(|n| !n.is_finite() || n.abs() > 1e6) { return bad("a number is out of range") }
        if self.w < 0.0 || self.h < 0.0 || self.width < 0.0 { return bad("sizes cannot be negative") }
        if !(0.0..=1.0).contains(&self.opacity) { return bad("opacity goes from 0 to 1") }
        if self.kind == Kind::Path && self.points.len() < 2 { return bad("a path needs at least 2 points") }
        if self.kind == Kind::Art && self.src.is_none() { return bad("art needs a file: \"src\"") }
        if self.kind == Kind::Pixels {
            if !self.src.as_ref().is_some_and(|s| s.to_lowercase().ends_with(".png")) { return bad("pixels need a .png file: \"src\"") }
            if self.fill.is_some() || self.stroke.is_some() || !self.points.is_empty() || !self.inside.is_empty() { return bad("pixels have no fill, stroke, points or shapes inside: put them inside another shape to cut them off") }
        }
        if self.kind == Kind::Clip {
            if !self.src.as_ref().is_some_and(|s| names::is_clip(s)) { return bad("a clip needs a .clip.yaml file: \"src\"") }
            if self.fill.is_some() || self.stroke.is_some() || !self.points.is_empty() || !self.inside.is_empty() { return bad("a clip has no fill, stroke, points or shapes inside: change them in its own file, or colour it with \"tint\"") }
        }
        if self.kind == Kind::Map {
            if !self.src.as_ref().is_some_and(|s| names::is_map(s)) { return bad("a map needs a .map.yaml file: \"src\"") }
            if self.fill.is_some() || self.stroke.is_some() || !self.points.is_empty() || !self.inside.is_empty() { return bad("a map has no fill, stroke, points or shapes inside: put a shape behind it, or colour it with \"tint\"") }
            if !(0.01..=100.0).contains(&self.zoom) { return bad("zoom goes from 0.01 to 100") }
        } else if self.look.is_some() || self.zoom != 1.0 { return bad("only a map has \"look\" and \"zoom\"") }
        if self.kind == Kind::Text {
            if self.text.is_none() { return bad("a text needs its words: \"text\"") }
            if !self.points.is_empty() || self.src.is_some() { return bad("a text has no points or src: its font is in its style, or in \"letters\"") }
            if let Some(Err((_, e))) = self.letters.as_ref().map(|l| l.check()) { return bad(&format!("letters: {e}")) }
        } else if self.text.is_some() || self.style.is_some() || self.letters.is_some() || self.fit != Fit::Wrap { return bad("only a shape of the kind text has \"text\", \"style\", \"letters\" and \"fit\"") }
        if self.kind != Kind::Clip && (self.press.is_some() || self.says.is_some() || self.off) { return bad("only an instance of a clip has \"press\", \"says\" and \"off\": make a clip of it") }
        if let Some(Err(e)) = self.press.as_ref().map(|a| a.check(labels)) { return bad(&e) }
        if self.first < 1 { return bad("first counts frames from 1") }
        if self.kind == Kind::Group {
            if self.fill.is_some() || self.stroke.is_some() || !self.points.is_empty() { return bad("a group has no fill, stroke or points: give them to the shapes inside") }
            if self.inside.is_empty() { return bad("a group needs at least one shape inside") }
        }
        if self.kind == Kind::Path && !self.closed && !self.inside.is_empty() { return bad("an open path cannot hold shapes: add \"closed\": true") }
        if self.view.iter().flatten().any(|n| *n <= 0.0) { return bad("view needs a width and height above 0") }
        if depth > DEPTH { return bad(&format!("shapes go at most {DEPTH} levels deep")) }
        if !(0.0..=1.0).contains(&self.mix) || !(0.0..=1.0).contains(&self.tinted) { return bad("mix and tinted go from 0 to 1") }
        if self.skew.abs() >= 90.0 { return bad("skew stays under 90 degrees") }
        for c in [&self.fill, &self.stroke, &self.tint].into_iter().flatten() { if color(c).is_none() { return bad(&format!("\"{c}\" is not a colour like #ff8800")) } }
        if let Err(e) = settings::check_ties(self, settings) { return bad(&e) }
        self.inside.iter().try_for_each(|s| s.check(depth + 1, settings, labels))
    }

    /// A copy without what is inside.
    pub(crate) fn bare(&self) -> Shape {
        Shape { id: self.id.clone(), name: self.name.clone(), text: self.text.clone(), style: self.style.clone(), letters: self.letters.clone(), fill: self.fill.clone(), stroke: self.stroke.clone(), points: self.points.clone(), src: self.src.clone(), to: self.to.clone(), tint: self.tint.clone(), set: self.set.clone(), tie: self.tie.clone(), press: self.press.clone(), says: self.says.clone(), pin: self.pin.clone(), inside: vec![], ..*self }
    }

    /// Its text with rounded numbers. Each shape inside gets a line of its own, two spaces further in.
    fn write(&self, o: &mut String, indent: usize) {
        let r = |n: f32| (n * 100.0).round() / 100.0;
        let fine = |n: f32| (n * 1000.0).round() / 1000.0;
        let mut s = self.bare();
        for n in [&mut s.x, &mut s.y, &mut s.w, &mut s.h, &mut s.rot, &mut s.width, &mut s.opacity, &mut s.skew] { *n = r(*n); }
        for n in [&mut s.mix, &mut s.tinted, &mut s.zoom] { *n = fine(*n); }
        s.look = s.look.map(|l| l.map(fine));
        s.letters = s.letters.map(|l| Box::new(l.rounded()));
        s.tone = s.tone.map(|t| t.map(fine));
        s.view = s.view.map(|v| v.map(|n| r(n).max(0.01)));
        s.pivot = s.pivot.map(|p| p.map(fine));
        for p in &mut s.points { *p = p.map(r); }
        *o += &serde_json::to_string(&s).unwrap_or_default();
        if self.inside.is_empty() { return }
        o.pop();
        *o += ",\"inside\":[";
        for (i, s) in self.inside.iter().enumerate() {
            *o += if i > 0 { ",\n" } else { "\n" };
            *o += &" ".repeat(indent + 2);
            s.write(o, indent + 2);
        }
        *o += "]}";
    }
}

/// The view to keep for a box of this size: none when they are the same.
fn view_for(view: [f32; 2], size: [f32; 2]) -> Option<[f32; 2]> {
    let same = view.iter().zip(size).all(|(v, s)| (v - s).abs() < 0.005);
    (!same).then(|| view.map(|n| n.max(0.01)))
}

impl Scene {
    pub fn new(name: impl Into<String>) -> Self {
        Scene { strobe: VERSION, name: name.into(), size: [1280.0, 720.0], fps: 24.0, length: 48, background: "#ffffff".into(), resize: Resize::Stretch, audio: vec![], captions: vec![], labels: vec![], menu: false, calls: vec![], settings: vec![], layers: vec![Layer::new("layer-1", "Layer 1")] }
    }

    /// Reads and checks the file of a scene or a clip. The message says what to fix.
    pub fn parse(text: &str) -> Result<Scene, String> {
        let mut s: Scene = serde_json::from_str(text).map_err(|e| format!("The file could not be read: {e}"))?;
        if s.strobe != VERSION { return Err(format!("This file uses format {}, and this version of Strobe reads format {VERSION}.", s.strobe)) }
        s.captions.sort_by_key(|c| c.at);
        s.labels.sort_by_key(|l| l.at);
        // Those on one frame keep their order.
        s.calls.sort_by_key(|c| c.at);
        for l in &mut s.layers {
            l.keys.sort_by_key(|k| k.at);
            for k in &mut l.keys { settle(&mut k.shapes); }
        }
        s.check()?;
        Ok(s)
    }

    pub fn check(&self) -> Result<(), String> {
        if !self.size.iter().all(|n| (1.0..=8192.0).contains(n)) { return Err("size must be between 1 and 8192".into()) }
        if !(1.0..=120.0).contains(&self.fps) { return Err("fps must be between 1 and 120".into()) }
        if !(1..=100_000).contains(&self.length) { return Err("length must be between 1 and 100000 frames".into()) }
        if !self.background.is_empty() && color(&self.background).is_none() { return Err(format!("background \"{}\" is not a colour", self.background)) }
        if self.captions.iter().any(|c| c.at < 1) { return Err("captions count frames from 1".into()) }
        let mut names = HashSet::new();
        for l in &self.labels {
            if l.name.trim().is_empty() { return Err("a label needs a name".into()) }
            if !names.insert(&l.name) { return Err(format!("two labels have the name \"{}\"", l.name)) }
            if !(1..=self.length).contains(&l.at) { return Err(format!("the label \"{}\" is on frame {}, and there are frames 1 to {}", l.name, l.at, self.length)) }
        }
        for c in &self.calls {
            if !(1..=self.length).contains(&c.at) { return Err(format!("a call is on frame {}, and there are frames 1 to {}", c.at, self.length)) }
            c.action.check(&self.labels).map_err(|e| format!("frame {}: {e}", c.at))?;
        }
        settings::check(&self.settings)?;
        if self.layers.is_empty() { return Err("at least one layer is needed".into()) }
        let mut ids = HashSet::new();
        for l in &self.layers {
            if !ids.insert(&l.id) { return Err(format!("two layers have the id \"{}\"", l.id)) }
            if l.keys.windows(2).any(|k| k[0].at == k[1].at) { return Err(format!("layer \"{}\" has two keys on one frame", l.name)) }
            for k in &l.keys {
                if k.at < 1 { return Err("frames count from 1".into()) }
                let mut ids = HashSet::new();
                for s in every(&k.shapes) {
                    if !ids.insert(&s.id) { return Err(format!("frame {} of \"{}\" has two shapes with the id \"{}\"", k.at, l.name, s.id)) }
                }
                for s in &k.shapes { s.check(1, &self.settings, &self.labels)?; }
            }
        }
        Ok(())
    }

    /// Every shape of a kind, in all keys and at every depth.
    fn all(&self, kind: Kind) -> impl Iterator<Item = &Shape> { self.layers.iter().flat_map(|l| &l.keys).flat_map(|k| every(&k.shapes)).filter(move |s| s.kind == kind) }

    /// Every art file it uses.
    pub fn art(&self) -> impl Iterator<Item = &str> { self.all(Kind::Art).flat_map(|s| [&s.src, &s.to]).flatten().map(String::as_str) }

    /// Every file of this type that a setting names: its own settings, and what it sets on instances. Those go by how
    /// the name ends, since what the other clip lists is not known here.
    fn named(&self, kind: Type) -> impl Iterator<Item = &str> {
        let own = self.settings.iter().filter(move |s| s.kind == kind).filter_map(|s| s.value.as_str());
        own.chain(self.all(Kind::Clip).flat_map(|s| s.set.values()).filter_map(Value::as_str).filter(move |f| kind.names(f)))
    }

    /// Every PNG file it uses, also through settings.
    pub fn pictures(&self) -> impl Iterator<Item = &str> { self.all(Kind::Pixels).filter_map(|s| s.src.as_deref()).chain(self.named(Type::Picture)) }

    /// Every clip file it shows or gives to a setting, not those that are only inside these clips.
    pub fn clips(&self) -> impl Iterator<Item = &str> { self.instances().filter_map(|s| s.src.as_deref()).chain(self.named(Type::Clip)) }

    /// Every map it shows, not what is on them.
    pub fn maps(&self) -> impl Iterator<Item = &str> { self.all(Kind::Map).filter_map(|s| s.src.as_deref()) }

    /// Every text in it, in all keys and at every depth.
    pub fn texts(&self) -> impl Iterator<Item = &Shape> { self.all(Kind::Text) }

    /// Every sound file it uses, also through settings.
    pub fn sounds(&self) -> impl Iterator<Item = &str> { self.audio.iter().map(|s| s.src.as_str()).chain(self.named(Type::Sound)) }

    /// Every instance of a clip, in all keys and at every depth.
    pub fn instances(&self) -> impl Iterator<Item = &Shape> { self.all(Kind::Clip) }

    /// The file's text: numbers rounded, one shape per line, so it is short to read and changes show clearly.
    pub fn to_text(&self) -> String {
        let q = |s: &str| serde_json::to_string(s).unwrap_or_default();
        let r = |n: f32| (n * 100.0).round() / 100.0;
        let mut o = format!("{{\n\"strobe\": {}, \"name\": {}, \"size\": [{}, {}], \"fps\": {}, \"length\": {}{}{},\n{}{}{}{}{}{}\"layers\": [", self.strobe, q(&self.name), r(self.size[0]), r(self.size[1]), r(self.fps), self.length,
            if self.background.is_empty() { String::new() } else { format!(", \"background\": {}", q(&self.background)) },
            if self.resize == Resize::Pins { ", \"resize\": \"pins\"" } else { "" },
            if self.audio.is_empty() { String::new() } else { format!("\"audio\": {},\n", serde_json::to_string(&self.audio).unwrap_or_default()) },
            if self.captions.is_empty() { String::new() } else { format!("\"captions\": [\n{}],\n", self.captions.iter().map(|c| format!("  {}", serde_json::to_string(c).unwrap_or_default())).collect::<Vec<_>>().join(",\n")) },
            if self.labels.is_empty() { String::new() } else { format!("\"labels\": {},\n", serde_json::to_string(&self.labels).unwrap_or_default()) },
            if self.menu { "\"menu\": true,\n" } else { "" },
            if self.calls.is_empty() { String::new() } else { format!("\"calls\": [\n{}],\n", self.calls.iter().map(|c| format!("  {}", serde_json::to_string(c).unwrap_or_default())).collect::<Vec<_>>().join(",\n")) },
            if self.settings.is_empty() { String::new() } else { format!("\"settings\": [\n{}],\n", self.settings.iter().map(|s| format!("  {}", serde_json::to_string(s).unwrap_or_default())).collect::<Vec<_>>().join(",\n")) });
        for (i, l) in self.layers.iter().enumerate() {
            o += if i > 0 { ",\n" } else { "\n" };
            o += &format!("{{\"id\": {}, \"name\": {}, ", q(&l.id), q(&l.name));
            if l.hidden { o += "\"hidden\": true, " }
            if l.locked { o += "\"locked\": true, " }
            o += "\"keys\": [";
            for (i, k) in l.keys.iter().enumerate() {
                o += if i > 0 { ",\n  " } else { "\n  " };
                o += &format!("{{\"at\": {}, ", k.at);
                if let Some(t) = k.tween { o += &format!("\"tween\": {}, ", serde_json::to_string(&t).unwrap_or_default()) }
                o += "\"shapes\": [";
                for (i, s) in k.shapes.iter().enumerate() {
                    o += if i > 0 { ",\n    " } else { "\n    " };
                    s.write(&mut o, 4);
                }
                o += "]}";
            }
            o += "]}";
        }
        o + "\n]}\n"
    }
}

impl Layer {
    pub fn new(id: impl Into<String>, name: impl Into<String>) -> Self {
        Layer { id: id.into(), name: name.into(), hidden: false, locked: false, keys: vec![Key { at: 1, tween: None, shapes: vec![] }] }
    }
    /// The key a frame shows: the last one at or before it.
    pub fn key_index(&self, frame: u32) -> Option<usize> { self.keys.iter().rposition(|k| k.at <= frame) }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ARM: &str = r##"{"id":"arm","kind":"group","name":"left arm","x":400,"y":200,"w":120,"h":60,"rot":-30,"pivot":[0,0.5],"opacity":0.5,"inside":[
  {"id":"sleeve","kind":"rect","x":0,"y":10,"w":80,"h":40,"fill":"#3b82f6"},
  {"id":"hand","kind":"ellipse","x":70,"y":5,"w":50,"h":50,"fill":"#fca5a5"}]}"##;
    const BALL: &str = r##"{"id":"ball","kind":"ellipse","x":500,"y":140,"w":120,"h":84,"view":[120,120],"fill":"#ef4444","stroke":"#1f2430","inside":[
  {"id":"shade","kind":"ellipse","x":20,"y":50,"w":120,"h":100,"fill":"#7f1d1d","blend":"multiply"}]}"##;

    fn shape(text: &str) -> Shape { serde_json::from_str(text).unwrap() }
    fn scene(shapes: Vec<Shape>) -> Scene { let mut s = Scene::new("Test"); s.layers[0].keys[0].shapes = shapes; s }
    fn wrong(shapes: Vec<Shape>) -> String { Scene::parse(&scene(shapes).to_text()).unwrap_err() }
    fn at(m: &Transform, x: f32, y: f32) -> [f32; 2] { m.transform_point(point(x, y)).to_array() }
    #[track_caller]
    fn near(a: [f32; 2], b: [f32; 2]) { assert!((a[0] - b[0]).abs() < 0.01 && (a[1] - b[1]).abs() < 0.01, "{a:?} is not {b:?}"); }

    /// Boxes with every mix of a turn, a slant and mirroring.
    fn boxes() -> Vec<Shape> {
        let mut out = vec![];
        for rot in [0.0, 30.0, -100.0] { for skew in [0.0, 25.0, -40.0] { for flip in [false, true] {
            out.push(Shape { rot, skew, flip, ..Shape::new("s", Kind::Rect, 40.0, -20.0, 120.0, 60.0) });
        } } }
        out
    }

    #[test]
    fn shapes_inside_survive_a_round_trip() {
        let s = scene(vec![shape(ARM), shape(BALL)]);
        let text = s.to_text();
        assert_eq!(Scene::parse(&text).unwrap(), s);
        let lines: Vec<&str> = text.lines().filter(|l| l.contains("\"id\":\"")).collect();
        assert_eq!(lines.iter().map(|l| l.len() - l.trim_start().len()).collect::<Vec<_>>(), [4, 6, 6, 4, 6], "{text}");
        assert!(lines.iter().all(|l| l.matches("\"id\":").count() == 1), "{text}");
        assert!(text.contains(r#""name":"left arm""#) && text.contains(r#""pivot":[0.0,0.5]"#) && text.contains(r#""view":[120.0,120.0]"#), "{text}");
        // Numbers are rounded at every depth.
        let mut long = shape(BALL);
        (long.view, long.pivot, long.inside[0].x) = (Some([119.9999, 0.0001]), Some([0.33333, 0.5]), 20.001);
        let back = Scene::parse(&scene(vec![long]).to_text()).unwrap().layers[0].keys[0].shapes[0].clone();
        assert_eq!((back.view, back.pivot, back.inside[0].x), (Some([120.0, 0.01]), Some([0.333, 0.5]), 20.0));
    }

    #[test]
    fn nested_shapes_are_found_and_settled() {
        let mut arm = shape(ARM);
        arm.inside.push(Shape { inside: vec![Shape::art("nail", "library/nail.svg", 0.0, 0.0, 5.0, 5.0)], ..Shape::new("finger", Kind::Rect, 0.0, 0.0, 9.0, 9.0) });
        let mut shapes = vec![arm, Shape::new("last", Kind::Rect, 0.0, 0.0, 1.0, 1.0)];
        assert_eq!(every(&shapes).map(|s| s.id.as_str()).collect::<Vec<_>>(), ["arm", "sleeve", "hand", "finger", "nail", "last"]);
        assert_eq!(scene(shapes.clone()).art().collect::<Vec<_>>(), ["library/nail.svg"]);
        find_mut(&mut shapes, "nail").unwrap().x = 3.0;
        assert_eq!(find(&shapes, "nail").unwrap().x, 3.0);
        assert!(find(&shapes, "toe").is_none());
        // The box of a path does not fit its points: both the points and what is inside stay where they were.
        let mut path = Shape { closed: true, points: vec![[10.0, 20.0], [110.0, 20.0], [110.0, 70.0]], view: Some([50.0, 50.0]), ..Shape::new("p", Kind::Path, 100.0, 100.0, 100.0, 100.0) };
        path.inside = vec![Shape::new("in", Kind::Rect, 10.0, 15.0, 5.0, 5.0)];
        let was = at(&path.content(), 10.0, 15.0);
        let group = Shape { inside: vec![path], ..Shape::new("g", Kind::Group, 0.0, 0.0, 300.0, 300.0) };
        let back = Scene::parse(&scene(vec![group]).to_text()).unwrap();
        let p = find(&back.layers[0].keys[0].shapes, "p").unwrap();
        assert_eq!([p.x, p.y, p.w, p.h], [110.0, 120.0, 100.0, 50.0]);
        near(at(&p.content(), p.inside[0].x, p.inside[0].y), was);
    }

    #[test]
    fn mistakes_with_shapes_inside_are_explained() {
        let twin = Shape::new("hand", Kind::Rect, 0.0, 0.0, 1.0, 1.0);
        let e = wrong(vec![shape(ARM), twin]);
        assert!(e.contains("two shapes") && e.contains("\"hand\""), "{e}");
        let open = Shape { inside: vec![Shape::new("in", Kind::Rect, 0.0, 0.0, 1.0, 1.0)], ..Shape::from_points("line", &[[0.0, 0.0], [9.0, 9.0]], false) };
        for (s, id, says) in [
            (Shape { fill: Some("#ff0000".into()), ..shape(ARM) }, "arm", "no fill"),
            (Shape { inside: vec![], ..shape(ARM) }, "arm", "at least one"),
            (open, "line", "open path"),
            (Shape { pivot: Some([f32::MAX, 0.0]), ..shape(ARM) }, "arm", "range"),
        ] {
            let e = scene(vec![s]).check().unwrap_err();
            assert!(e.contains(&format!("\"{id}\"")) && e.contains(says), "{e}");
        }
        let e = scene(vec![Shape { view: Some([0.0, 5.0]), ..shape(BALL) }]).check().unwrap_err();
        assert!(e.contains("\"ball\"") && e.contains("view"), "{e}");
        let deep = |n: usize| (1..n).fold(Shape::new("s0", Kind::Rect, 0.0, 0.0, 1.0, 1.0), |s, i| Shape { inside: vec![s], ..Shape::new(format!("s{i}"), Kind::Group, 0.0, 0.0, 1.0, 1.0) });
        let fine = scene(vec![deep(32)]);
        assert_eq!(Scene::parse(&fine.to_text()).unwrap(), fine);
        assert!(wrong(vec![deep(33)]).contains("32 levels"));
    }

    #[test]
    fn pictures_go_inside_a_shape() {
        let face = shape(r##"{"id":"face","kind":"ellipse","x":300,"y":100,"w":200,"h":240,"fill":"#fcd7b8","stroke":"#1f2430","inside":[
  {"id":"blush","kind":"pixels","src":"library/hero/blush.png","x":-10,"y":60,"w":220,"h":120,"blend":"multiply","opacity":0.7}]}"##);
        let mut s = scene(vec![face, Shape::art("a", "library/a.svg", 0.0, 0.0, 1.0, 1.0)]);
        let text = s.to_text();
        assert_eq!(Scene::parse(&text).unwrap(), s);
        assert!(!text.contains("crisp"), "{text}");
        assert_eq!((s.pictures().collect::<Vec<_>>(), s.art().collect::<Vec<_>>()), (vec!["library/hero/blush.png"], vec!["library/a.svg"]));
        find_mut(&mut s.layers[0].keys[0].shapes, "blush").unwrap().crisp = true;
        let text = s.to_text();
        assert!(text.contains(r#""crisp":true"#), "{text}");
        assert_eq!(Scene::parse(&text).unwrap(), s);
    }

    #[test]
    fn mistakes_with_pictures_are_explained() {
        let p = |more: &str| shape(&format!(r##"{{"id":"p","kind":"pixels","x":0,"y":0,"w":9,"h":9{more}}}"##));
        assert!(scene(vec![p(r#","src":"a.PNG""#)]).check().is_ok());
        for more in ["", r#","src":"a.jpg""#] { let e = wrong(vec![p(more)]); assert!(e.contains("\"p\"") && e.contains("pixels need a .png file"), "{e}"); }
        for more in [r##""fill":"#ff0000""##, r##""stroke":"#ff0000""##, r#""points":[[0,0],[1,1]]"#, r#""inside":[{"id":"in","kind":"rect","x":0,"y":0,"w":1,"h":1}]"#] {
            let e = wrong(vec![p(&format!(r#","src":"a.png",{more}"#))]);
            assert!(e.contains("\"p\"") && e.contains("pixels have no"), "{e}");
        }
    }

    const CLIP: &str = r##"{
"strobe": 1, "name": "Ball", "size": [120, 120], "fps": 12, "length": 6,
"labels": [{"at":1,"name":"idle"},{"at":4,"name":"squash"}],
"layers": [
{"id": "layer-1", "name": "Body", "keys": [
  {"at": 1, "shapes": [
    {"id":"body","kind":"ellipse","x":0.0,"y":0.0,"w":120.0,"h":120.0,"fill":"#ef4444"}]},
  {"at": 4, "shapes": [
    {"id":"body","kind":"ellipse","x":-10.0,"y":30.0,"w":140.0,"h":90.0,"fill":"#ef4444"}]}]}
]}
"##;

    #[test]
    fn a_clip_and_its_instances_survive_a_round_trip() {
        let c = Scene::parse(CLIP).unwrap();
        assert_eq!((c.to_text().as_str(), c.background.as_str(), c.labels[1].at), (CLIP, "", 4));
        // Labels come in any order.
        let turned = CLIP.replace(r#"{"at":1,"name":"idle"},{"at":4,"name":"squash"}"#, r#"{"at":4,"name":"squash"},{"at":1,"name":"idle"}"#);
        assert_eq!(Scene::parse(&turned).unwrap(), c);
        let lines = [
            r#"{"id":"shape-7","kind":"clip","name":"ball","x":500.0,"y":140.0,"w":120.0,"h":120.0,"src":"library/Ball.clip.json"}"#,
            r#"{"id":"mouth","kind":"clip","x":40.0,"y":80.0,"w":60.0,"h":30.0,"src":"library/Mouth.clip.json","play":"hold","first":3}"#,
            r#"{"id":"walk","kind":"clip","x":0.0,"y":0.0,"w":200.0,"h":300.0,"src":"library/Walk.clip.json","play":"follow","first":5,"once":true}"#,
        ];
        let group = Shape { inside: vec![shape(lines[2])], ..Shape::new("g", Kind::Group, 0.0, 0.0, 9.0, 9.0) };
        let s = scene(vec![shape(lines[0]), shape(lines[1]), group]);
        let text = s.to_text();
        for l in lines { assert!(text.contains(l), "{text}"); }
        assert_eq!(Scene::parse(&text).unwrap(), s);
        assert_eq!(s.clips().collect::<Vec<_>>(), ["library/Ball.clip.json", "library/Mouth.clip.json", "library/Walk.clip.json"]);
    }

    #[test]
    fn mistakes_with_clips_are_explained() {
        let c = |more: &str| shape(&format!(r##"{{"id":"c","kind":"clip","x":0,"y":0,"w":9,"h":9{more}}}"##));
        for more in ["", r#","src":"library/a.svg""#] { let e = wrong(vec![c(more)]); assert!(e.contains("\"c\"") && e.contains(".clip.yaml"), "{e}"); }
        for more in [r##""fill":"#ff0000""##, r##""stroke":"#ff0000""##, r#""points":[[0,0],[1,1]]"#, r#""inside":[{"id":"in","kind":"rect","x":0,"y":0,"w":1,"h":1}]"#] {
            let e = wrong(vec![c(&format!(r#","src":"library/A.clip.json",{more}"#))]);
            assert!(e.contains("\"c\"") && e.contains("a clip has no"), "{e}");
        }
        assert!(wrong(vec![c(r#","src":"library/A.clip.json","first":0"#)]).contains("from 1"));
        for (from, to, says) in [("squash", "idle", "two labels"), (r#""at":4,"name":"squash""#, r#""at":7,"name":"squash""#, "frame 7"), (r#""at":1,"name":"idle""#, r#""at":0,"name":"idle""#, "frame 0")] {
            let e = Scene::parse(&CLIP.replace(from, to)).unwrap_err();
            assert!(e.contains(says), "{e}");
        }
    }

    #[test]
    fn a_map_survives_a_round_trip() {
        let line = r#"{"id":"shape-1","kind":"map","name":"map","x":0.0,"y":0.0,"w":1280.0,"h":720.0,"src":"levels/hill.map.yaml","look":[4.0,2.125],"zoom":1.5}"#;
        let s = scene(vec![shape(line)]);
        assert!(s.to_text().contains(line), "{}", s.to_text());
        assert_eq!((Scene::parse(&s.to_text()).unwrap(), s.maps().collect::<Vec<_>>()), (s.clone(), vec!["levels/hill.map.yaml"]));
        let plain = Shape { look: None, zoom: 1.0, ..shape(line) };
        assert!(!scene(vec![plain]).to_text().contains("zoom"));
        let map = |more: &str| wrong(vec![shape(&format!(r##"{{"id":"m","kind":"map","x":0,"y":0,"w":9,"h":9{more}}}"##))]);
        for (more, says) in [("", ".map.yaml"), (r#","src":"levels/a.csv""#, ".map.yaml"), (r##","src":"a.map.yaml","fill":"#ff0000""##, "a map has no fill"), (r##","src":"a.map.yaml","stroke":"#ff0000""##, "a map has no"), (r#","src":"a.map.yaml","inside":[{"id":"in","kind":"rect","x":0,"y":0,"w":1,"h":1}]"#, "a map has no"), (r#","src":"a.map.yaml","zoom":0"#, "zoom goes from")] {
            let e = map(more);
            assert!(e.contains("\"m\"") && e.contains(says), "{e}");
        }
        assert!(wrong(vec![Shape { zoom: 2.0, ..Shape::new("r", Kind::Rect, 0.0, 0.0, 9.0, 9.0) }]).contains("only a map has"));
    }

    const CALLS: &str = r#""calls": [
  {"at":1,"call":"land"},
  {"at":2,"stop":true},
  {"at":2,"play":"idle"},
  {"at":3,"goto":"level-2"},
  {"at":4,"sound":"click"},
  {"at":5,"link":"https://example.com"}],
"#;

    #[test]
    fn actions_survive_a_round_trip() {
        let text = CLIP.replace("\"layers\"", &format!("\"menu\": true,\n{CALLS}\"layers\""));
        let c = Scene::parse(&text).unwrap();
        assert_eq!((c.to_text(), c.menu, c.calls.len()), (text.clone(), true, 6));
        // Calls come in any order. Those on one frame keep theirs.
        let last = "  {\"at\":5,\"link\":\"https://example.com\"}";
        let turned = text.replace(&format!(",\n{last}"), "").replace("\"calls\": [\n", &format!("\"calls\": [\n{last},\n"));
        assert_ne!(turned, text);
        assert_eq!(Scene::parse(&turned).unwrap(), c);
        assert_eq!(c.calls[1..3].iter().map(|c| c.action.clone()).collect::<Vec<_>>(), [Action::Stop(true), Action::Play("idle".into())]);
        let line = r#"{"id":"shape-9","kind":"clip","name":"playButton","x":540.0,"y":600.0,"w":260.0,"h":60.0,"src":"library/Button.clip.json","press":{"goto":"level-1"},"says":"Start the game","off":true}"#;
        let s = scene(vec![shape(line)]);
        assert!(s.to_text().contains(line), "{}", s.to_text());
        assert_eq!(Scene::parse(&s.to_text()).unwrap(), s);
        // In a tween they are those of the first key.
        let b = Shape { press: None, says: None, off: false, x: 0.0, ..shape(line) };
        let half = crate::tween::between(&shape(line), &b, 0.5);
        assert_eq!((half.x, half.press, half.says.as_deref(), half.off), (270.0, Some(Action::Goto("level-1".into())), Some("Start the game"), true));
        // Old files say nothing of all this.
        for word in ["menu", "calls", "press", "says", "off"] { assert!(!Scene::parse(CLIP).unwrap().to_text().contains(&format!("\"{word}\""))); }
    }

    #[test]
    fn mistakes_with_actions_are_explained() {
        for (action, says) in [
            ("", "a call needs one of call, goto, play, stop, sound or link"),
            (r#""cal":"land""#, "not \"cal\""),
            (r#""call":"land","stop":true"#, "a call has two of them"),
            (r#""call":"land","loud":true"#, "a call has no \"loud\""),
            (r#""call":5"#, "takes text"),
            (r#""call":"land()""#, "\"land()\" is not a name. Write only land."),
            (r#""call":"this.land()""#, "Write only land."),
            (r#""call":"9 lives""#, "starts with a letter"),
            (r#""stop":false"#, "only true"),
            (r#""stop":1"#, "only true"),
            (r#""goto":"scenes/a.scene.json""#, "without folder and ending"),
            (r#""goto":"""#, "needs a name"),
            (r#""play":" ""#, "needs a name"),
            (r#""sound":"click.wav""#, "without folder and ending"),
            (r#""link":"example.com""#, "https://"),
        ] {
            let comma = if action.is_empty() { "" } else { "," };
            let e = Scene::parse(&CLIP.replace("\"layers\"", &format!("\"calls\": [{{\"at\":3{comma}{action}}}],\n\"layers\""))).unwrap_err();
            assert!(e.contains(says), "{e}");
            let press = format!(r#"{{"id":"b","kind":"clip","src":"library/B.clip.json","x":0,"y":0,"w":9,"h":9,"press":{{{action}}}}}"#);
            let e = match serde_json::from_str::<Shape>(&press) { Ok(s) => wrong(vec![s]), Err(e) => e.to_string() };
            assert!(e.contains(says), "{e}");
        }
        for (call, says) in [(r#"{"call":"a"}"#, "needs \"at\""), (r#"{"at":0,"call":"a"}"#, "frame 0"), (r#"{"at":7,"call":"a"}"#, "frames 1 to 6")] {
            let e = Scene::parse(&CLIP.replace("\"layers\"", &format!("\"calls\": [{call}],\n\"layers\""))).unwrap_err();
            assert!(e.contains(says), "{e}");
        }
        for more in [r#""press":{"stop":true}"#, r#""says":"Hi""#, r#""off":true"#] {
            let e = wrong(vec![shape(&format!(r#"{{"id":"r","kind":"rect","x":0,"y":0,"w":9,"h":9,{more}}}"#))]);
            assert!(e.contains("\"r\"") && e.contains("only an instance"), "{e}");
        }
    }

    #[test]
    fn the_middle_is_the_pivot_when_none_is_set() {
        for s in boxes() {
            let (size, c) = ([30.0, 50.0], s.center());
            let k = [s.w / size[0] * if s.flip { -1.0 } else { 1.0 }, s.h / size[1]];
            let old = Transform::translation(-size[0] / 2.0, -size[1] / 2.0).then_scale(k[0], k[1])
                .then(&Transform::new(1.0, 0.0, s.skew.to_radians().tan(), 1.0, 0.0, 0.0))
                .then_rotate(Angle::degrees(s.rot)).then_translate(vector(c[0], c[1]));
            for [x, y] in [[0.0, 0.0], [30.0, 0.0], [7.0, 50.0]] { near(at(&s.placing(size), x, y), at(&old, x, y)); }
        }
        let s = Shape { rot: 90.0, pivot: Some([0.0, 0.5]), ..Shape::new("s", Kind::Rect, 40.0, -20.0, 120.0, 60.0) };
        near(at(&s.placing([120.0, 60.0]), 0.0, 30.0), [40.0, 10.0]);
        near(at(&s.placing([120.0, 60.0]), 120.0, 30.0), [40.0, 130.0]);
    }

    #[test]
    fn a_placing_is_taken_apart_again() {
        for s in boxes() { for pivot in [None, Some([0.0, 0.5]), Some([1.5, -0.25])] {
            let (s, size) = (Shape { pivot, ..s.clone() }, [30.0, 50.0]);
            let mut back = Shape { pivot, ..Shape::new("s", Kind::Rect, 0.0, 0.0, 1.0, 1.0) };
            back.set_placing(&s.placing(size), size);
            for (a, b) in [(s.x, back.x), (s.y, back.y), (s.w, back.w), (s.h, back.h), (s.rot, back.rot), (s.skew, back.skew)] { assert!((a - b).abs() < 0.01, "{s:?} {back:?}"); }
            assert_eq!(s.flip, back.flip);
        } }
    }

    #[test]
    fn a_new_frame_leaves_the_drawing_where_it_is() {
        for s in boxes() { for pivot in [None, Some([0.0, 0.5])] { for view in [None, Some([60.0, 90.0])] {
            let mut path = Shape { pivot, view, kind: Kind::Path, closed: true, points: vec![[0.0, 0.0], [120.0, 10.0], [50.0, 60.0]], ..s.clone() };
            path.inside = vec![Shape::new("in", Kind::Rect, 10.0, 15.0, 20.0, 5.0)];
            let corners = |s: &Shape| { let i = &s.inside[0]; [at(&s.content(), i.x, i.y), at(&s.content(), i.x + i.w, i.y + i.h)] };
            let (was, line) = (corners(&path), path.outline().0);
            path.reframe(-10.0, 5.0, 200.0, 33.0);
            for (a, b) in corners(&path).into_iter().zip(was).chain(path.outline().0.into_iter().zip(line)) { near(a, b); }
        } } }
    }

    #[test]
    fn what_is_inside_stretches_with_a_new_size() {
        let mut arm = shape(ARM);
        arm.set_box(0.0, 0.0, 240.0, 60.0);
        assert_eq!(arm.view, Some([120.0, 60.0]));
        arm.set_box(5.0, 0.0, 120.0, 60.0);
        assert_eq!((arm.view, arm.inside[0].x), (None, 0.0));
    }
}
