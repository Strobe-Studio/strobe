//! Makes a Strobe project from a Flash animation (.swf): its drawings as SVG, its
//! movement as drawn frames and in-betweens, its soundtrack, and its subtitles as a document.
//! Or, for a game, every symbol as a clip of its own: that is in clips.rs and library.rs.
//! An older .fla gives the scripts to it, in older.rs and scripts.rs, and the maker's own keys, in keys.rs and agree.rs.
//! The sounds of a game, in media.rs. names.rs and choices.rs keep the lists that people fill in: names, and clips
//! whose frames are a choice.
mod agree;
mod choices;
mod clips;
mod keys;
mod library;
mod media;
mod names;
mod older;
mod scripts;
mod words;
pub use library::{again, game};
pub use strobe_core::letters::write as letters;
pub use scripts::import_fla;

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt::Write as _;
use std::path::Path;
use strobe_core::{Project, project::FILE};
use strobe_player::{Ease, Key, Layer, Scene, Shape, Transform, point, format::{Caption, Sound, hex}, tween::between};
use swf::{Color, FillStyle, GradientRecord, LineStyle, PlaceObjectAction, Rectangle, ShapeRecord, Tag, Twips};

/// How much larger the picture gets: Flash stages were small.
const WIDTH: f32 = 1280.0;
/// Frames drawn for each of Flash's, so in-betweens have somewhere to be.
const FINER: u32 = 2;

type M = [f64; 6];
const STILL: M = [1.0, 0.0, 0.0, 1.0, 0.0, 0.0];
/// Places b inside a.
fn within(a: M, b: M) -> M {
    [a[0] * b[0] + a[2] * b[1], a[1] * b[0] + a[3] * b[1], a[0] * b[2] + a[2] * b[3], a[1] * b[2] + a[3] * b[3], a[0] * b[4] + a[2] * b[5] + a[4], a[1] * b[4] + a[3] * b[5] + a[5]]
}
fn matrix(m: &swf::Matrix) -> M { [m.a.to_f64(), m.b.to_f64(), m.c.to_f64(), m.d.to_f64(), m.tx.to_pixels(), m.ty.to_pixels()] }

/// Multiplied, then added, for each of red, green, blue and alpha.
type Tone = ([f32; 4], [f32; 4]);
const PLAIN: Tone = ([1.0; 4], [0.0; 4]);

/// Something on the stage: which character, how it is placed, and since when.
#[derive(Clone, Debug)]
struct Thing { what: u16, place: M, tone: Tone, ratio: u16, since: u32, serial: u32,
    /// These count only for a game. A film goes without them.
    name: Option<String>, blend: swf::BlendMode, filters: Vec<swf::Filter>, hidden: bool, mask: bool, scripted: bool }
impl Thing {
    fn new(what: u16, serial: u32, since: u32) -> Self { Thing { what, place: STILL, tone: PLAIN, ratio: 0, since, serial, name: None, blend: swf::BlendMode::Normal, filters: vec![], hidden: false, mask: false, scripted: false } }
}
type Stage = BTreeMap<u16, Thing>;

/// A name or label. Flash before version 6 wrote them in the letters of the computer it ran on.
fn words(s: &swf::SwfStr) -> String { std::str::from_utf8(s.as_bytes()).map_or_else(|_| s.to_string_lossy(swf::WINDOWS_1252), str::to_owned) }

/// What the stage shows on each frame of a timeline.
fn play(tags: &[Tag], notes: &mut BTreeSet<String>) -> Vec<Stage> {
    let (mut now, mut out, mut serial) = (Stage::new(), vec![], 0);
    for t in tags {
        match t {
            Tag::ShowFrame => out.push(now.clone()),
            Tag::PlaceObject(p) => {
                if p.clip_depth.is_some() { notes.insert("Masks are not imported.".into()); }
                if p.filters.as_ref().is_some_and(|f| !f.is_empty()) || p.blend_mode.is_some_and(|b| b != swf::BlendMode::Normal) { notes.insert("Filters and blend modes are not imported.".into()); }
                let old = now.get(&p.depth).cloned();
                let mut thing = match (p.action, old) {
                    (PlaceObjectAction::Place(what), _) | (PlaceObjectAction::Replace(what), None) => { serial += 1; Thing::new(what, serial, out.len() as u32) }
                    (PlaceObjectAction::Replace(what), Some(o)) => Thing { what, since: if o.what == what { o.since } else { out.len() as u32 }, ..o },
                    (_, Some(o)) => o,
                    (_, None) => continue,
                };
                if let Some(m) = &p.matrix { thing.place = matrix(m); }
                if let Some(c) = &p.color_transform { thing.tone = (c.mult_rgba_normalized(), c.add_rgba_normalized()); }
                if let Some(r) = p.ratio { thing.ratio = r; }
                if let Some(n) = p.name { thing.name = Some(words(n)); }
                if let Some(b) = p.blend_mode { thing.blend = b; }
                if let Some(f) = &p.filters { thing.filters = f.clone(); }
                if let Some(v) = p.is_visible { thing.hidden = !v; }
                thing.mask |= p.clip_depth.is_some();
                thing.scripted |= p.clip_actions.is_some();
                now.insert(p.depth, thing);
            }
            Tag::RemoveObject(r) => { now.remove(&r.depth); }
            _ => {}
        }
    }
    out
}

/// What one line of a button's list puts on it.
fn pressed(r: &swf::ButtonRecord, serial: u32) -> Thing {
    Thing { place: matrix(&r.matrix), tone: (r.color_transform.mult_rgba_normalized(), r.color_transform.add_rgba_normalized()), blend: r.blend_mode, filters: r.filters.clone(), ..Thing::new(r.id, serial, 0) }
}

/// A drawing found on a frame, sprites opened up.
struct Leaf { id: String, what: u16, place: M, tone: Tone, ratio: u16 }

struct Movie { sprites: HashMap<u16, Vec<Stage>>, art: HashMap<u16, ArtFiles> }
/// Where a drawing sits in its own coordinates, and its files. A morph has two of each.
struct ArtFiles { files: Vec<String>, boxes: Vec<[f64; 4]>, text: Vec<String>,
    /// Text has a place of its own, inside the place it is given.
    turned: M }
impl ArtFiles {
    /// Left, top, width and height, part of the way through a morph.
    fn covers(&self, ratio: u16) -> [f64; 4] {
        match &self.boxes[..] { [a, b, ..] => std::array::from_fn(|i| a[i] + (b[i] - a[i]) * (ratio as f64 / 65535.0)), _ => self.boxes[0] }
    }
}

impl Movie {
    fn open(&self, id: String, t: &Thing, age: u32, place: M, tone: Tone, out: &mut Vec<Leaf>, notes: &mut BTreeSet<String>) {
        let place = within(place, t.place);
        let tone = (std::array::from_fn(|i| tone.0[i] * t.tone.0[i]), std::array::from_fn(|i| tone.0[i] * t.tone.1[i] + tone.1[i]));
        if let Some(frames) = self.sprites.get(&t.what) {
            let Some(stage) = frames.get(age as usize % frames.len().max(1)) else { return };
            for c in stage.values() {
                // A loop keeps what it showed from its first frame on.
                let since = if c.since == 0 { age } else { (age as usize % frames.len()) as u32 - c.since };
                self.open(format!("{id}.{}", c.serial), c, since, place, tone, out, notes);
            }
        } else if self.art.contains_key(&t.what) { out.push(Leaf { id, what: t.what, place, tone, ratio: t.ratio }) }
        else { notes.insert("Some text on the stage was left out.".into()); }
    }

    fn shape(&self, l: &Leaf, zoom: f64) -> Option<Shape> {
        let a = &self.art[&l.what];
        let mix = if a.files.len() > 1 { l.ratio as f64 / 65535.0 } else { 0.0 };
        let b = a.covers(l.ratio);
        let m = within([zoom, 0.0, 0.0, zoom, 0.0, 0.0], within(l.place, a.turned));
        // Art squeezed flat cannot be seen.
        let wide = m[0].hypot(m[1]);
        if wide < 1e-6 || (m[0] * m[3] - m[1] * m[2]).abs() / wide < 1e-6 { return None }
        // From the art's top left corner, not from Flash's own middle.
        let m = within(m, [1.0, 0.0, 0.0, 1.0, b[0], b[1]]).map(|n| n as f32);
        let mut s = Shape::art(format!("{}-{}", l.what, l.id), a.files[0].clone(), 0.0, 0.0, 0.0, 0.0);
        s.set_placing(&Transform::from_array(m), [b[2] as f32, b[3] as f32]);
        if a.files.len() > 1 { (s.to, s.mix) = (Some(a.files[1].clone()), mix as f32); }
        colour(&mut s, l.tone);
        Some(s)
    }
}

/// Gives a shape its opacity and colours.
fn colour(s: &mut Shape, tone: Tone) {
    s.opacity = (tone.0[3] + tone.1[3]).clamp(0.0, 1.0);
    let ([r, g, b, _], add) = tone;
    let kept = (r + g + b) / 3.0;
    // Most colour changes lay one colour over the drawing. The rest are kept as they are.
    let even = (r - kept).abs() < 0.01 && (g - kept).abs() < 0.01 && (b - kept).abs() < 0.01;
    if even && kept < 0.996 && add[..3].iter().all(|a| (0.0..=1.004 - kept).contains(a)) {
        s.tinted = 1.0 - kept;
        s.tint = Some(hex(std::array::from_fn(|i| if i == 3 { 1.0 } else { add[i] / s.tinted })));
    } else if !even || kept < 0.996 || add[..3].iter().any(|a| a.abs() > 0.004) { s.tone = Some([r, g, b, add[0], add[1], add[2]]); }
}

// --- Drawings ---------------------------------------------------------------------

/// A line or curve at the start and the end of a morph (the same for a still drawing), in twips.
#[derive(Clone, Copy)]
struct Edge { from: [P; 2], bend: Option<[P; 2]>, to: [P; 2] }
type P = (i32, i32);
/// How much larger or smaller an outline is drawn, and where, in twips. Letters use it.
#[derive(Clone, Copy)]
struct At(f64, f64, f64);
impl Edge { fn back(self) -> Edge { Edge { from: self.to, bend: self.bend, to: self.from } } }

/// Flash keeps edges with a fill on each side. This gathers each fill's edges and walks
/// round them, the way SVG wants them.
struct Tracer<'a> { fills: &'a [[FillStyle; 2]], lines: &'a [[LineStyle; 2]], by_fill: BTreeMap<u32, Vec<Edge>>, by_line: BTreeMap<u32, Vec<Edge>>, at: At, out: [String; 2], defs: [String; 2], n: usize }

fn px(t: f64) -> String { let s = format!("{:.2}", t / 20.0); s.trim_end_matches('0').trim_end_matches('.').to_owned() }

/// Joins edges end to end into as few runs as they allow.
fn runs(edges: Vec<Edge>) -> Vec<Vec<Edge>> {
    let mut at: HashMap<[P; 2], Vec<usize>> = HashMap::new();
    for (i, e) in edges.iter().enumerate().rev() { at.entry(e.from).or_default().push(i); }
    let (mut used, mut out) = (vec![false; edges.len()], vec![]);
    for i in 0..edges.len() {
        if used[i] { continue }
        used[i] = true;
        let mut run = vec![edges[i]];
        while run[run.len() - 1].to != run[0].from {
            let next = at.get_mut(&run[run.len() - 1].to).and_then(|l| loop { let i = l.pop()?; if !used[i] { break Some(i) } });
            let Some(i) = next else { break };
            used[i] = true;
            run.push(edges[i]);
        }
        out.push(run);
    }
    out
}

impl Tracer<'_> {
    fn flush(&mut self) {
        for (i, edges) in std::mem::take(&mut self.by_fill) {
            let Some(f) = self.fills.get(i as usize - 1) else { continue };
            let runs = runs(edges);
            for side in 0..2 { let paint = self.paint(&f[side], side); let d = path(&runs, side, true, self.at); let _ = writeln!(self.out[side], "<path d=\"{d}\" fill=\"{paint}\" fill-rule=\"evenodd\"/>"); }
        }
        for (i, edges) in std::mem::take(&mut self.by_line) {
            let Some(l) = self.lines.get(i as usize - 1) else { continue };
            let runs = runs(edges);
            // Up to a pixel wide, Flash drew a line one pixel wide at any size.
            let hair = l.iter().all(|l| l.width().get() <= 20);
            for side in 0..2 {
                let paint = self.paint(l[side].fill_style(), side);
                let d = path(&runs, side, false, self.at);
                let _ = writeln!(self.out[side], "<path d=\"{d}\" fill=\"none\" stroke=\"{paint}\" stroke-width=\"{}\"{} stroke-linecap=\"round\" stroke-linejoin=\"round\"/>", if hair { "1".into() } else { px(l[side].width().get().max(20) as f64) }, if hair { " vector-effect=\"non-scaling-stroke\"" } else { "" });
            }
        }
    }

    fn paint(&mut self, f: &FillStyle, side: usize) -> String {
        let (g, radial) = match f {
            FillStyle::Color(c) => return css(*c),
            FillStyle::LinearGradient(g) => (g, false),
            FillStyle::RadialGradient(g) | FillStyle::FocalGradient { gradient: g, .. } => (g, true),
            FillStyle::Bitmap { .. } => return "#808080".into(),
        };
        self.n += 1;
        let (name, m) = (if radial { "radialGradient" } else { "linearGradient" }, matrix(&g.matrix));
        let at = if radial { "cx=\"0\" cy=\"0\" r=\"819.2\"" } else { "x1=\"-819.2\" y1=\"0\" x2=\"819.2\" y2=\"0\"" };
        let _ = write!(self.defs[side], "<{name} id=\"g{}\" gradientUnits=\"userSpaceOnUse\" {at} gradientTransform=\"matrix({:.5} {:.5} {:.5} {:.5} {:.2} {:.2})\">", self.n, m[0], m[1], m[2], m[3], m[4], m[5]);
        for GradientRecord { ratio, color } in &g.records { let _ = write!(self.defs[side], "<stop offset=\"{:.3}\" stop-color=\"{}\"/>", *ratio as f32 / 255.0, css(*color)); }
        let _ = writeln!(self.defs[side], "</{name}>");
        format!("url(#g{})", self.n)
    }
}

fn css(c: Color) -> String { hex([c.r, c.g, c.b, c.a].map(|v| v as f32 / 255.0)) }

fn path(runs: &[Vec<Edge>], side: usize, fill: bool, at: At) -> String {
    let mut d = String::new();
    let p = |p: [P; 2]| format!("{} {}", px(p[side].0 as f64 * at.0 + at.1), px(p[side].1 as f64 * at.0 + at.2));
    for r in runs {
        let _ = write!(d, "M{}", p(r[0].from));
        for e in r { let _ = match e.bend { Some(b) => write!(d, "Q{} {}", p(b), p(e.to)), None => write!(d, "L{}", p(e.to)) }; }
        if fill || r[r.len() - 1].to == r[0].from { d.push('Z'); }
    }
    d
}

/// Styles come in sets that can be replaced on the way, each drawn over the last.
fn trace(records: &[ShapeRecord], end: Option<&[ShapeRecord]>, fills: Vec<[FillStyle; 2]>, lines: Vec<[LineStyle; 2]>, place: At, default_line: u32) -> ([String; 2], [String; 2]) {
    let mut sets = vec![(fills, lines)];
    for r in records { if let ShapeRecord::StyleChange(c) = r && let Some(n) = &c.new_styles { sets.push((n.fill_styles.iter().map(|f| [f.clone(), f.clone()]).collect(), n.line_styles.iter().map(|l| [l.clone(), l.clone()]).collect())); } }
    let mut set = 0;
    let mut t = Tracer { fills: &sets[0].0, lines: &sets[0].1, by_fill: BTreeMap::new(), by_line: BTreeMap::new(), at: place, out: Default::default(), defs: Default::default(), n: 0 };
    // Letters carry no line of their own, so an outline asks for one here; a shape's own records name theirs.
    let (mut at, mut left, mut right, mut line) = ([(0, 0); 2], 0, 0, default_line);
    let mut others = end.map(|e| e.iter());
    for r in records {
        if let ShapeRecord::StyleChange(c) = r {
            if let Some(m) = &c.move_to {
                at = [(m.x.get(), m.y.get()); 2];
                if let Some(o) = &mut others && let Some(ShapeRecord::StyleChange(c)) = o.next() && let Some(m) = &c.move_to { at[1] = (m.x.get(), m.y.get()); }
            }
            if c.new_styles.is_some() { t.flush(); set += 1; (t.fills, t.lines) = (&sets[set].0, &sets[set].1); (left, right, line) = (0, 0, 0); }
            left = c.fill_style_0.unwrap_or(left);
            right = c.fill_style_1.unwrap_or(right);
            line = c.line_style.unwrap_or(line);
            continue
        }
        let mut other = r;
        if let Some(o) = &mut others {
            // The end may lift the pen where the start does not.
            loop {
                match o.next() {
                    Some(ShapeRecord::StyleChange(c)) => { if let Some(m) = &c.move_to { at[1] = (m.x.get(), m.y.get()); } }
                    Some(e) => { other = e; break }
                    None => break,
                }
            }
        }
        let step = |r: &ShapeRecord, a: P| -> (P, P, bool) {
            match r {
                ShapeRecord::StraightEdge { delta: d } => { let (x, y) = (d.dx.get(), d.dy.get()); ((a.0 + x / 2, a.1 + y / 2), (a.0 + x, a.1 + y), false) }
                ShapeRecord::CurvedEdge { control_delta: c, anchor_delta: d } => { let b = (a.0 + c.dx.get(), a.1 + c.dy.get()); (b, (b.0 + d.dx.get(), b.1 + d.dy.get()), true) }
                _ => (a, a, false),
            }
        };
        let (a, b) = (step(r, at[0]), step(other, at[1]));
        let e = Edge { from: at, bend: (a.2 || b.2).then_some([a.0, b.0]), to: [a.1, b.1] };
        at = e.to;
        if left != right {
            if right > 0 { t.by_fill.entry(right).or_default().push(e); }
            if left > 0 { t.by_fill.entry(left).or_default().push(e.back()); }
        }
        if line > 0 { t.by_line.entry(line).or_default().push(e); }
    }
    t.flush();
    (t.defs, t.out)
}

/// A little room round the drawing, so flat lines have a size too.
fn room(r: &Rectangle<Twips>) -> [f64; 4] { let (x, y) = (r.x_min.to_pixels() - 1.0, r.y_min.to_pixels() - 1.0); [x, y, r.x_max.to_pixels() + 1.0 - x, r.y_max.to_pixels() + 1.0 - y] }

fn svg(b: [f64; 4], defs: &str, body: &str) -> String {
    let defs = if defs.is_empty() { String::new() } else { format!("<defs>\n{defs}</defs>\n") };
    format!("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"{:.2} {:.2} {:.2} {:.2}\">\n{defs}{body}</svg>\n", b[0], b[1], b[2], b[3])
}

/// The outline a placement's filters ask for, if any acts as one. A DefineText keeps its words as a
/// drawing, so its outline is drawn into the drawing itself; the width is the blur alone, because the
/// drawing's own placement scales it. Only the first filter that acts as an outline is used.
fn outlines(tags: &[Tag], into: &mut HashMap<u16, (Color, f32)>) {
    for t in tags {
        match t {
            Tag::PlaceObject(p) => {
                if let (PlaceObjectAction::Place(what), Some(filters)) = (p.action, p.filters.as_ref()) {
                    if let Some(o) = filters.iter().find_map(|f| words::outline_colour(f, 1.0)) { into.insert(what, o); }
                }
            }
            Tag::DefineSprite(s) => outlines(&s.tags, into),
            _ => {}
        }
    }
}

/// Films go without the texts that Flash kept in its second form, which may be see-through.
fn drawings(tags: &[Tag], art: &mut HashMap<u16, ArtFiles>, film: bool) {
    let mut fonts: HashMap<u16, (f64, Vec<&[ShapeRecord]>)> = HashMap::new();
    let mut glow: HashMap<u16, (Color, f32)> = HashMap::new();
    outlines(tags, &mut glow);
    for t in tags {
        match t {
            // Letters are drawn on a square of 1024, or 20 times that in newer fonts.
            Tag::DefineFont(f) => { fonts.insert(f.id, (1024.0, f.glyphs.iter().map(Vec::as_slice).collect())); }
            Tag::DefineFont2(f) => { fonts.insert(f.id, (if f.version >= 3 { 20480.0 } else { 1024.0 }, f.glyphs.iter().map(|g| g.shape_records.as_slice()).collect())); }
            Tag::DefineText2(_) if film => {}
            Tag::DefineText(t) | Tag::DefineText2(t) => {
                let (mut font, mut color, mut x, mut y, mut tall, mut body, mut edge) = (0, Color::BLACK, 0.0, 0.0, 240.0, String::new(), String::new());
                let glow = glow.get(&t.id).copied();
                for r in &t.records {
                    font = r.font_id.unwrap_or(font);
                    color = r.color.unwrap_or(color);
                    if let Some(v) = r.x_offset { x = v.get() as f64; }
                    if let Some(v) = r.y_offset { y = v.get() as f64; }
                    if let Some(v) = r.height { tall = v.get() as f64; }
                    let Some((square, letters)) = fonts.get(&font) else { continue };
                    for g in &r.glyphs {
                        if let Some(l) = letters.get(g.index as usize) {
                            let at = At(tall / square, x, y);
                            body += &trace(l, None, vec![[FillStyle::Color(color), FillStyle::Color(color)]], vec![], at, 0).1[0];
                            // A glow or shadow that acts as an outline is drawn behind the words, in its own colour.
                            if let Some((oc, w)) = glow {
                                let line = LineStyle::new().with_color(oc).with_width(Twips::from_pixels(w as f64));
                                edge += &trace(l, None, vec![[FillStyle::Color(oc), FillStyle::Color(oc)]], vec![[line.clone(), line]], at, 1).1[0];
                            }
                        }
                        x += g.advance as f64;
                    }
                }
                let body = if edge.is_empty() { body } else { format!("{edge}{body}") };
                let b = room(&t.bounds);
                art.insert(t.id, ArtFiles { files: vec![format!("art/{}.svg", t.id)], boxes: vec![b], text: vec![svg(b, "", &body)], turned: matrix(&t.matrix) });
            }
            Tag::DefineShape(s) => {
                let twice = |f: &FillStyle| [f.clone(), f.clone()];
                let (defs, out) = trace(&s.shape, None, s.styles.fill_styles.iter().map(twice).collect(), s.styles.line_styles.iter().map(|l| [l.clone(), l.clone()]).collect(), At(1.0, 0.0, 0.0), 0);
                let b = room(&s.shape_bounds);
                art.insert(s.id, ArtFiles { files: vec![format!("art/{}.svg", s.id)], boxes: vec![b], text: vec![svg(b, &defs[0], &out[0])], turned: STILL });
            }
            Tag::DefineMorphShape(m) => {
                let (a, b) = (&m.start, &m.end);
                let (defs, out) = trace(&a.shape, Some(&b.shape), a.fill_styles.iter().cloned().zip(b.fill_styles.iter().cloned()).map(|(a, b)| [a, b]).collect(), a.line_styles.iter().cloned().zip(b.line_styles.iter().cloned()).map(|(a, b)| [a, b]).collect(), At(1.0, 0.0, 0.0), 0);
                let boxes = vec![room(&a.shape_bounds), room(&b.shape_bounds)];
                art.insert(m.id, ArtFiles { files: vec![format!("art/{}-start.svg", m.id), format!("art/{}-end.svg", m.id)], text: (0..2).map(|i| svg(boxes[i], &defs[i], &out[i])).collect(), boxes, turned: STILL });
            }
            _ => {}
        }
    }
}

// --- Movement ---------------------------------------------------------------------

/// How keys are looked for.
struct Grain {
    /// Frames drawn for each of Flash's.
    finer: u32,
    /// What goes further than this in one frame has jumped.
    far: f32,
    /// How far a corner may be from where Flash had it. None: about right is enough.
    near: Option<f32> }
const FILM: Grain = Grain { finer: FINER, far: WIDTH / 6.0, near: None };

/// The same things, moved a little: a frame can be drawn between the two.
fn flows(a: &[Shape], b: &[Shape], g: &Grain) -> bool {
    !a.is_empty() && a.len() == b.len() && a.iter().zip(b).all(|(a, b)| {
        let (p, q) = (a.center(), b.center());
        let grown = |a: f32, b: f32| (a.max(1.0) / b.max(1.0)).max(b.max(1.0) / a.max(1.0));
        a.id == b.id && a.src == b.src && a.to == b.to && a.flip == b.flip && (p[0] - q[0]).hypot(p[1] - q[1]) < g.far
            && (a.rot - b.rot).abs() < 60.0 && grown(a.w, b.w) < 1.6 && grown(a.h, b.h) < 1.6 && (a.skew - b.skew).abs() < 30.0
            // A sudden change of colour is meant to be sudden.
            && (a.tone == b.tone || a.tone.iter().flatten().zip(b.tone.iter().flatten()).all(|(a, b)| (a - b).abs() < 0.34))
    })
}

/// Whether what Flash drew is where a steady move would have it.
fn on_the_way(a: &[Shape], b: &[Shape], real: &[Shape], t: f32, g: &Grain) -> bool {
    a.iter().zip(b).zip(real).all(|((a, b), r)| {
        if a.id != r.id || a.src != r.src || a.flip != r.flip { return false }
        let s = between(a, b, t);
        let (p, q) = (s.center(), r.center());
        (p[0] - q[0]).abs() < 0.6 && (p[1] - q[1]).abs() < 0.6 && (s.w - r.w).abs() < 0.8 && (s.h - r.h).abs() < 0.8
            && (s.rot - r.rot).abs() < 0.4 && (s.skew - r.skew).abs() < 0.4 && (s.opacity - r.opacity).abs() < 0.01 && (s.mix - r.mix).abs() < 0.004 && (s.tinted - r.tinted).abs() < 0.01
            && a.tone.is_some() == r.tone.is_some() && s.tone.iter().flatten().zip(r.tone.iter().flatten()).all(|(a, b)| (a - b).abs() < 0.01)
            && g.near.is_none_or(|n| same(&s, r, n))
    })
}

/// Whether two moments of a thing look the same: every corner, its colours and how it is laid over the rest.
fn same(a: &Shape, b: &Shape, near: f32) -> bool {
    let (p, q) = (a.placing([1.0, 1.0]), b.placing([1.0, 1.0]));
    let color = |s: &Shape| s.tint.as_deref().filter(|_| s.tinted > 0.0).and_then(strobe_player::format::color);
    a.blend == b.blend && a.name == b.name
        && [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0], [1.0, 1.0]].iter().all(|[x, y]| (p.transform_point(point(*x, *y)) - q.transform_point(point(*x, *y))).length() <= near)
        && match (color(a), color(b)) { (Some(a), Some(b)) => a.iter().zip(b).all(|(a, b)| (a - b).abs() < 0.02), (None, None) => true, _ => false }
}

/// Turns count on from the frame before, so nothing spins back the long way.
fn unwind(f: &mut [Vec<Shape>]) {
    for i in 1..f.len() {
        let (before, now) = f.split_at_mut(i);
        for (a, b) in before[i - 1].iter().zip(now[0].iter_mut()) { if a.id == b.id { b.rot += ((a.rot - b.rot) / 360.0).round() * 360.0; } }
    }
}

fn keys(mut f: Vec<Vec<Shape>>, g: &Grain) -> Vec<Key> {
    unwind(&mut f);
    let (mut out, mut i) = (vec![], 0);
    let at = |i: usize| i as u32 * g.finer + 1;
    while i < f.len() {
        let mut held = i;
        while held + 1 < f.len() && f[held + 1] == f[i] { held += 1; }
        if held > i {
            out.push(Key { at: at(i), tween: None, shapes: f[i].clone() });
            // A move that starts here starts from the last frame it stood still.
            let moves = held + 2 < f.len() && flows(&f[held], &f[held + 1], g) && f[held + 1] != f[held + 2] && flows(&f[held + 1], &f[held + 2], g);
            i = if moves { held } else { held + 1 };
            if !moves { continue }
        }
        if i + 1 < f.len() && flows(&f[i], &f[i + 1], g) {
            let mut end = i + 1;
            while end + 1 < f.len() && end - i < 240 && flows(&f[end], &f[end + 1], g) && f[end] != f[end + 1]
                && (i + 1..=end).all(|m| on_the_way(&f[i], &f[end + 1], &f[m], (m - i) as f32 / (end + 1 - i) as f32, g)) { end += 1; }
            // Between two frames that follow each other there is nothing to fill in.
            out.push(Key { at: at(i), tween: (g.finer > 1 || end > i + 1).then_some(Ease::Linear), shapes: f[i].clone() });
            i = end;
            if i + 1 == f.len() { out.push(Key { at: at(i), tween: None, shapes: f[i].clone() }); break }
        } else { out.push(Key { at: at(i), tween: None, shapes: f[i].clone() }); i += 1; }
    }
    out
}

// --- The whole file ---------------------------------------------------------------

fn unpack(file: &str) -> Result<swf::SwfBuf, String> {
    let data = std::fs::read(file).map_err(|e| format!("{file}: {e}"))?;
    swf::decompress_swf(&data[..]).map_err(|e| format!("This is not a Flash animation: {e}"))
}

/// A new project's folder, which has to be empty.
fn fresh(folder: &str) -> Result<Project, String> {
    let root = Path::new(folder);
    if root.exists() && std::fs::read_dir(root).map_err(|e| e.to_string())?.next().is_some() { return Err(format!("{folder} is not empty. Choose a new folder.")) }
    std::fs::create_dir_all(root).map_err(|e| e.to_string())?;
    Project::open(folder)
}

/// What a project made from this file is called.
fn title(file: &str) -> String { Path::new(file).file_stem().map_or("Animation".into(), |n| n.to_string_lossy().replace('_', " ")) }

pub fn import(file: &str, folder: &str, from: Option<u32>, to: Option<u32>) -> Result<String, String> {
    let buf = unpack(file)?;
    let movie = swf::parse_swf(&buf).map_err(|e| format!("The animation is damaged: {e}"))?;
    let root = Path::new(folder);
    let project = fresh(folder)?;

    let mut notes = BTreeSet::new();
    let mut buttons = BTreeSet::new();
    let (mut art, mut sprites, mut texts, mut labels) = (HashMap::new(), HashMap::new(), HashMap::new(), vec![]);
    drawings(&movie.tags, &mut art, true);
    let mut frame = 0;
    // Sound that streams is cut in pieces, one for each frame. A gap means another sound began.
    let mut sounds: Vec<(usize, usize, Vec<u8>)> = vec![];
    for t in &movie.tags {
        match t {
            Tag::ShowFrame => frame += 1,
            Tag::DefineSprite(s) => { sprites.insert(s.id, play(&s.tags, &mut notes)); }
            Tag::DefineEditText(e) => { texts.insert(e.id(), plain(&e.initial_text().map(|t| t.to_string_lossy(swf::UTF_8)).unwrap_or_default())); }
            Tag::FrameLabel(l) => labels.push((frame, l.label.to_string_lossy(swf::UTF_8))),
            Tag::SoundStreamHead(h) if h.stream_format.compression != swf::AudioCompression::Mp3 => { notes.insert("The soundtrack is not MP3, so it was left out.".into()); }
            Tag::SoundStreamBlock(b) => { if b.len() > 4 {
                match sounds.last_mut() { Some(s) if frame - s.1 <= 3 => { s.1 = frame; s.2.extend_from_slice(&b[4..]); } _ => sounds.push((frame, frame, b[4..].to_vec())) }
            } }
            Tag::StartSound(_) | Tag::DefineSound(_) => { notes.insert("Sounds outside the soundtrack were left out.".into()); }
            Tag::DefineButton(b) | Tag::DefineButton2(b) => {
                let shown = b.records.iter().filter(|r| r.states.contains(swf::ButtonState::UP));
                sprites.insert(b.id, vec![shown.enumerate().map(|(i, r)| (r.depth, pressed(r, i as u32 + 1))).collect()]);
                buttons.insert(b.id);
                notes.insert("Buttons are plain drawings for now: they do nothing.".into());
            }
            _ => {}
        }
    }
    // Sprites that are mostly text are subtitles: they become captions, and a document.
    let captions: BTreeSet<u16> = sprites.iter().filter(|(_, f)| f.len() > 1).filter(|(_, f)| { let all: BTreeSet<u16> = f.iter().flat_map(|s| s.values()).map(|t| t.what).collect(); all.iter().filter(|t| texts.contains_key(t)).count() * 2 > all.len() }).map(|(id, _)| *id).collect();

    let mut stages = play(&movie.tags, &mut notes);
    stages.truncate(to.unwrap_or(u32::MAX) as usize);
    let first = from.unwrap_or(1).max(1) as usize - 1;
    if first >= stages.len() { return Err(format!("The animation has {} frames.", stages.len())) }
    let size = movie.header.stage_size();
    let zoom = WIDTH as f64 / size.width().to_pixels();
    let fps = movie.header.frame_rate().to_f32();
    let name = title(file);
    let movie_art = Movie { sprites, art };

    let depths: BTreeSet<u16> = stages[first..].iter().flat_map(|s| s.keys().copied()).collect();
    let (mut layers, mut lyrics, mut used) = (vec![], vec![], BTreeSet::new());
    for depth in depths {
        let mut frames = vec![];
        for (i, stage) in stages.iter().enumerate().skip(first) {
            let mut leaves = vec![];
            // A button that is there from before the start is a control of the old player, like a subtitles switch.
            let control = |t: &&Thing| buttons.contains(&t.what) && (t.since as usize) < first;
            if stage.get(&depth).as_ref().is_some_and(control) { notes.insert("A button that was there all along was left out.".into()); }
            if let Some(t) = stage.get(&depth).filter(|t| !control(t)) {
                let age = i as u32 - t.since;
                if captions.contains(&t.what) {
                    let f = &movie_art.sprites[&t.what];
                    // Flash made outlined text from copies of it.
                    let said: BTreeSet<_> = f[age as usize % f.len()].values().filter_map(|t| texts.get(&t.what).cloned()).collect();
                    lyrics.push((i - first, said.into_iter().collect::<Vec<_>>().join(" ")));
                } else { movie_art.open(t.serial.to_string(), t, age, STILL, PLAIN, &mut leaves, &mut notes); }
            }
            frames.push(leaves.iter().filter_map(|l| movie_art.shape(l, zoom)).collect::<Vec<_>>());
        }
        if frames.iter().all(Vec::is_empty) { continue }
        for s in frames.iter().flatten() { used.extend(s.src.iter().chain(&s.to).cloned()); }
        let mut l = Layer::new(format!("layer-{}", layers.len() + 1), format!("Layer {}", layers.len() + 1));
        l.keys = keys(frames, &FILM);
        layers.push(l);
    }

    let mut scene = Scene::new(name.clone());
    scene.size = [WIDTH, (size.height().to_pixels() * zoom).round() as f32];
    scene.fps = fps * FINER as f32;
    scene.length = (stages.len() - first) as u32 * FINER;
    scene.background = movie.header.background_color().map_or("#ffffff".into(), css);
    scene.layers = layers;
    for (at, _, data) in sounds.iter().filter(|s| s.1 >= first && s.0 < stages.len()) {
        let src = if scene.audio.is_empty() { "audio/soundtrack.mp3".to_owned() } else { format!("audio/soundtrack-{}.mp3", scene.audio.len() + 1) };
        std::fs::create_dir_all(root.join("audio")).and_then(|()| std::fs::write(root.join(&src), data)).map_err(|e| e.to_string())?;
        scene.audio.push(Sound { src, at: at.saturating_sub(first) as u32 * FINER + 1, skip: first.saturating_sub(*at) as f32 / fps });
    }
    lyrics.sort_by_key(|l| l.0);
    let mut before = 0;
    for (f, text) in lyrics {
        let last = scene.captions.last().map_or("", |c| c.text.as_str());
        // The words left the stage for a while.
        if f > before + 1 && !last.is_empty() && !text.is_empty() && text == last { scene.captions.push(Caption { at: (before as u32 + 1) * FINER + 1, text: String::new() }); }
        if text != scene.captions.last().map_or("", |c| c.text.as_str()) { scene.captions.push(Caption { at: f as u32 * FINER + 1, text }); }
        before = f;
    }
    if scene.captions.last().is_some_and(|c| !c.text.is_empty()) && before + 1 < stages.len() - first { scene.captions.push(Caption { at: (before as u32 + 1) * FINER + 1, text: String::new() }); }
    scene.check()?;

    project.add(FILE, &Project::starter(&name))?;
    let kept: Vec<_> = movie_art.art.values().filter(|a| a.files.iter().any(|f| used.contains(f))).collect();
    for a in &kept { for (file, text) in a.files.iter().zip(&a.text) { project.add(file, text)?; } }
    let main = "scenes/main.scene.yaml";
    project.add(main, &strobe_core::scene_text::write(main, &scene, &Default::default()))?;

    let clock = |f: usize| { let s = f as f32 / fps; format!("{}:{:04.1}", (s / 60.0) as u32, s % 60.0) };
    let mut words = String::from("# Lyrics\n\n");
    for c in scene.captions.iter().filter(|c| !c.text.is_empty()) { let _ = writeln!(words, "- **{}** {}", clock(((c.at - 1) / FINER) as usize), c.text); }
    if words.len() > 12 { project.add("docs/lyrics.md", &words)?; }
    let mut doc = format!("# {name}\n\nImported from a Flash animation: {} seconds, {} drawings, {} layers.\n", (stages.len() - first) as f32 / fps, kept.len(), scene.layers.len());
    for (f, l) in labels.iter().filter(|l| l.0 >= first) { let _ = write!(doc, "\n- **{}** {l}", clock(f - first)); }
    if !notes.is_empty() { doc += "\n## Left out\n\n"; for n in &notes { let _ = writeln!(doc, "- {n}"); } }
    project.add("docs/game-design.md", &doc)?;

    let drawn: usize = scene.layers.iter().map(|l| l.keys.len()).sum();
    let mut says = format!("{folder}: {} drawings, {} layers, {drawn} drawn frames, {:.0} seconds", kept.len(), scene.layers.len(), scene.length as f32 / scene.fps);
    for n in notes { let _ = write!(says, "\n  {n}"); }
    Ok(says)
}

/// Text without Flash's HTML.
fn plain(html: &str) -> String {
    let (mut out, mut tag) = (String::new(), false);
    for c in html.chars() { match c { '<' => tag = true, '>' => tag = false, '\r' | '\n' => out.push(' '), c if !tag => out.push(c), _ => {} } }
    for (a, b) in [("&apos;", "'"), ("&quot;", "\""), ("&lt;", "<"), ("&gt;", ">"), ("&nbsp;", " "), ("&amp;", "&")] { out = out.replace(a, b); }
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;
    fn thing(x: f32) -> Vec<Shape> { vec![Shape::art("1-1", "art/1.svg", x, 0.0, 100.0, 50.0)] }

    #[test]
    fn a_steady_move_becomes_two_drawings() {
        let f: Vec<_> = (0..11).map(|i| thing(if i < 3 { 0.0 } else { (i - 2) as f32 * 10.0 })).collect();
        let k = keys(f, &FILM);
        assert_eq!(k.iter().map(|k| (k.at, k.tween.is_some(), k.shapes[0].x)).collect::<Vec<_>>(), [(1, false, 0.0), (5, true, 0.0), (21, false, 80.0)]);
    }

    #[test]
    fn a_jump_stays_a_jump() {
        let k = keys(vec![thing(0.0), thing(0.0), thing(900.0), thing(900.0)], &FILM);
        assert_eq!(k.iter().map(|k| (k.at, k.tween.is_some())).collect::<Vec<_>>(), [(1, false), (5, false)]);
    }

    #[test]
    fn placing_survives_being_taken_apart() {
        let art = ArtFiles { files: vec!["a".into()], boxes: vec![[-5.0, -5.0, 10.0, 20.0]], text: vec![], turned: STILL };
        let m = Movie { sprites: HashMap::new(), art: HashMap::from([(1, art)]) };
        for place in [[1.0, 0.0, 0.0, 1.0, 3.0, 4.0], [-2.0, 0.3, 0.4, 1.5, 3.0, 4.0], [0.0, 1.0, -1.0, 0.0, 0.0, 0.0], [0.5, 0.5, 0.9, -0.2, 7.0, 0.0]] {
            let s = m.shape(&Leaf { id: "1".into(), what: 1, place, tone: PLAIN, ratio: 0 }, 1.0).unwrap();
            // The box's own corner, and where Flash would put it.
            let p = s.placing([10.0, 20.0]).transform_point(strobe_player::point(0.0, 0.0));
            let want = [place[0] * -5.0 + place[2] * -5.0 + place[4], place[1] * -5.0 + place[3] * -5.0 + place[5]];
            assert!((p.x as f64 - want[0]).abs() < 1e-3 && (p.y as f64 - want[1]).abs() < 1e-3, "{place:?}: {p:?} {want:?}");
        }
    }
}
