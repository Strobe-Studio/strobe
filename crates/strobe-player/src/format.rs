//! The scene file. Frames count from 1, as people say them. The first layer and
//! the first shape are at the back.
use lyon::math::{Angle, Point, Transform, point, vector};
use lyon::path::{Path, Winding, builder::BorderRadii, iterator::PathIterator};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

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
    pub background: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub audio: Vec<Sound>,
    /// Words to show along with the picture, for whoever turns them on.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub captions: Vec<Caption>,
    pub layers: Vec<Layer>,
}

/// Words shown from a frame until the next caption. Empty words end the one before.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Caption { pub at: u32, pub text: String }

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

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind { Rect, Ellipse, Path,
    /// A drawing from an SVG file, stretched to the box.
    Art }

/// A shape. The same id in two keys means the same thing at two moments.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Shape {
    pub id: String,
    pub kind: Kind,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    /// Degrees, clockwise, around the middle.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub rot: f32,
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
    /// The art's file, from the project's folder.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub src: Option<String>,
    /// A drawing of the same lines it is turning into, and how far along it is, 0 to 1.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub to: Option<String>,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub mix: f32,
    /// Art mirrored left to right.
    #[serde(default, skip_serializing_if = "is_false")]
    pub flip: bool,
    /// Art slanted sideways, in degrees.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub skew: f32,
    /// A colour laid over the art, and how strongly, 0 to 1.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tint: Option<String>,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub tinted: f32,
    /// What a tint cannot say: red, green and blue multiplied by the first three, then the last three added.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tone: Option<[f32; 6]>,
}

fn is_false(b: &bool) -> bool { !*b }
fn is_zero(n: &f32) -> bool { *n == 0.0 }
fn is_one(n: &f32) -> bool { *n == 1.0 }
fn is_normal(b: &Blend) -> bool { *b == Blend::Normal }
fn one() -> f32 { 1.0 }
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
        Shape { id: id.into(), kind, x, y, w, h, rot: 0.0, fill: None, stroke: None, width: 4.0, opacity: 1.0, blend: Blend::Normal, points: vec![], closed: false, smooth: false, src: None, to: None, mix: 0.0, flip: false, skew: 0.0, tint: None, tinted: 0.0, tone: None }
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
        (self.x, self.y, self.w, self.h, self.points) = (fit.x, fit.y, fit.w, fit.h, fit.points);
    }

    pub fn center(&self) -> [f32; 2] { [self.x + self.w / 2.0, self.y + self.h / 2.0] }

    /// Moves and sizes it, taking a path's points along.
    pub fn set_box(&mut self, x: f32, y: f32, w: f32, h: f32) {
        let k = [if self.w.abs() > 0.001 { w / self.w } else { 1.0 }, if self.h.abs() > 0.001 { h / self.h } else { 1.0 }];
        for p in &mut self.points { *p = [p[0] * k[0], p[1] * k[1]]; }
        (self.x, self.y, self.w, self.h) = (x, y, w, h);
    }

    /// An art of its own file, filling a box.
    pub fn art(id: impl Into<String>, src: impl Into<String>, x: f32, y: f32, w: f32, h: f32) -> Self {
        Shape { src: Some(src.into()), ..Shape::new(id, Kind::Art, x, y, w, h) }
    }

    /// From an art's own coordinates to where this shows it in the scene.
    pub fn placing(&self, size: [f32; 2]) -> Transform {
        let c = self.center();
        let k = [self.w / size[0].max(1e-6) * if self.flip { -1.0 } else { 1.0 }, self.h / size[1].max(1e-6)];
        Transform::translation(-size[0] / 2.0, -size[1] / 2.0).then_scale(k[0], k[1])
            .then(&Transform::new(1.0, 0.0, self.skew.to_radians().tan(), 1.0, 0.0, 0.0))
            .then_rotate(Angle::degrees(self.rot)).then_translate(vector(c[0], c[1]))
    }

    /// Its outline in the scene, turned. For art, its slanted box.
    pub fn path(&self) -> Path {
        let mut b = Path::builder();
        match self.kind {
            Kind::Art => {
                b.add_rectangle(&lyon::math::Box2D::new(point(0.0, 0.0), point(self.w, self.h)), Winding::Positive);
                return b.build().transformed(&self.placing([self.w, self.h]))
            }
            Kind::Rect => b.add_rounded_rectangle(&lyon::math::Box2D::new(point(self.x, self.y), point(self.x + self.w, self.y + self.h)), &BorderRadii::new(0.0), Winding::Positive),
            Kind::Ellipse => { let c = self.center(); b.add_ellipse(point(c[0], c[1]), vector((self.w / 2.0).max(0.01), (self.h / 2.0).max(0.01)), Angle::zero(), Winding::Positive) }
            Kind::Path if self.points.len() > 1 => {
                let p: Vec<Point> = self.points.iter().map(|p| point(p[0] + self.x, p[1] + self.y)).collect();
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
        if self.rot == 0.0 { return path }
        let c = self.center();
        path.transformed(&Transform::translation(-c[0], -c[1]).then_rotate(Angle::degrees(self.rot)).then_translate(vector(c[0], c[1])))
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

    fn check(&self) -> Result<(), String> {
        let bad = |what: &str| Err(format!("shape \"{}\": {what}", self.id));
        if [self.x, self.y, self.w, self.h, self.rot, self.width, self.opacity, self.mix, self.skew, self.tinted].iter().chain(self.tone.iter().flatten()).chain(self.points.iter().flatten()).any(|n| !n.is_finite() || n.abs() > 1e6) { return bad("a number is out of range") }
        if self.w < 0.0 || self.h < 0.0 || self.width < 0.0 { return bad("sizes cannot be negative") }
        if !(0.0..=1.0).contains(&self.opacity) { return bad("opacity goes from 0 to 1") }
        if self.kind == Kind::Path && self.points.len() < 2 { return bad("a path needs at least 2 points") }
        if self.kind == Kind::Art && self.src.is_none() { return bad("art needs a file: \"src\"") }
        if !(0.0..=1.0).contains(&self.mix) || !(0.0..=1.0).contains(&self.tinted) { return bad("mix and tinted go from 0 to 1") }
        if self.skew.abs() >= 90.0 { return bad("skew stays under 90 degrees") }
        for c in [&self.fill, &self.stroke, &self.tint].into_iter().flatten() { if color(c).is_none() { return bad(&format!("\"{c}\" is not a colour like #ff8800")) } }
        Ok(())
    }
}

impl Scene {
    pub fn new(name: impl Into<String>) -> Self {
        Scene { strobe: VERSION, name: name.into(), size: [1280.0, 720.0], fps: 24.0, length: 48, background: "#ffffff".into(), audio: vec![], captions: vec![], layers: vec![Layer::new("layer-1", "Layer 1")] }
    }

    /// Reads and checks a scene file. The message says what to fix.
    pub fn parse(text: &str) -> Result<Scene, String> {
        let mut s: Scene = serde_json::from_str(text).map_err(|e| format!("The scene file could not be read: {e}"))?;
        if s.strobe != VERSION { return Err(format!("This scene uses format {}, and this version of Strobe reads format {VERSION}.", s.strobe)) }
        s.captions.sort_by_key(|c| c.at);
        for l in &mut s.layers {
            l.keys.sort_by_key(|k| k.at);
            for s in l.keys.iter_mut().flat_map(|k| &mut k.shapes).filter(|s| s.kind == Kind::Path) { s.settle(); }
        }
        s.check()?;
        Ok(s)
    }

    pub fn check(&self) -> Result<(), String> {
        if !self.size.iter().all(|n| (1.0..=8192.0).contains(n)) { return Err("size must be between 1 and 8192".into()) }
        if !(1.0..=120.0).contains(&self.fps) { return Err("fps must be between 1 and 120".into()) }
        if !(1..=100_000).contains(&self.length) { return Err("length must be between 1 and 100000 frames".into()) }
        if color(&self.background).is_none() { return Err(format!("background \"{}\" is not a colour", self.background)) }
        if self.captions.iter().any(|c| c.at < 1) { return Err("captions count frames from 1".into()) }
        if self.layers.is_empty() { return Err("a scene needs at least one layer".into()) }
        let mut ids = HashSet::new();
        for l in &self.layers {
            if !ids.insert(&l.id) { return Err(format!("two layers have the id \"{}\"", l.id)) }
            if l.keys.windows(2).any(|k| k[0].at == k[1].at) { return Err(format!("layer \"{}\" has two keys on one frame", l.name)) }
            for k in &l.keys {
                if k.at < 1 { return Err("frames count from 1".into()) }
                let mut ids = HashSet::new();
                for s in &k.shapes {
                    if !ids.insert(&s.id) { return Err(format!("frame {} of \"{}\" has two shapes with the id \"{}\"", k.at, l.name, s.id)) }
                    s.check()?;
                }
            }
        }
        Ok(())
    }

    /// Every art file it uses.
    pub fn art(&self) -> impl Iterator<Item = &str> { self.layers.iter().flat_map(|l| &l.keys).flat_map(|k| &k.shapes).flat_map(|s| [&s.src, &s.to]).flatten().map(String::as_str) }

    /// The file's text: numbers rounded, one shape per line, so it is short to read and changes show clearly.
    pub fn to_text(&self) -> String {
        let q = |s: &str| serde_json::to_string(s).unwrap_or_default();
        let r = |n: f32| (n * 100.0).round() / 100.0;
        let mut o = format!("{{\n\"strobe\": {}, \"name\": {}, \"size\": [{}, {}], \"fps\": {}, \"length\": {}, \"background\": {},\n{}{}\"layers\": [", self.strobe, q(&self.name), r(self.size[0]), r(self.size[1]), r(self.fps), self.length, q(&self.background),
            if self.audio.is_empty() { String::new() } else { format!("\"audio\": {},\n", serde_json::to_string(&self.audio).unwrap_or_default()) },
            if self.captions.is_empty() { String::new() } else { format!("\"captions\": [\n{}],\n", self.captions.iter().map(|c| format!("  {}", serde_json::to_string(c).unwrap_or_default())).collect::<Vec<_>>().join(",\n")) });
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
                    let mut s = s.clone();
                    for n in [&mut s.x, &mut s.y, &mut s.w, &mut s.h, &mut s.rot, &mut s.width, &mut s.opacity, &mut s.skew] { *n = r(*n); }
                    for n in [&mut s.mix, &mut s.tinted] { *n = (*n * 1000.0).round() / 1000.0; }
                    s.tone = s.tone.map(|t| t.map(|n| (n * 1000.0).round() / 1000.0));
                    for p in &mut s.points { *p = p.map(r); }
                    o += if i > 0 { ",\n    " } else { "\n    " };
                    o += &serde_json::to_string(&s).unwrap_or_default();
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
