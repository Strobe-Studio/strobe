//! Movements made of numbers, for the tests: written as an older .fla with layers and keys, and baked into a .swf.
#![allow(dead_code)]
use std::collections::BTreeMap;
use std::io::{Cursor, Write};
use strobe_player::{Kind, Shape, Transform, tween::between};
use swf::avm1::{types::Action, write::Writer};
use swf::{Color, ColorTransform, FillStyle, Fixed8, Fixed16, PlaceObject, PlaceObjectAction, Point, PointDelta, Rectangle, ShapeRecord, ShapeStyles, SwfStr, Tag, Twips};

// The readers by themselves, for thousands of streams.
#[path = "../../src/flash/older.rs"]
pub mod older;
#[path = "../../src/flash/keys.rs"]
pub mod keys;

// --- A movement -----------------------------------------------------------------------

pub type M = [f64; 6];
/// What every part looks like: x, y, width and height from its zero point.
pub const BOX: [f64; 4] = [-6.0, -4.0, 30.0, 44.0];

#[derive(Clone)]
pub struct P { pub symbol: u16, pub graphic: bool, pub turn: [f64; 2], pub place: M,
    /// Alpha times, alpha plus, and the same for red, green and blue.
    pub tone: [i16; 8], pub name: Option<&'static str> }
#[derive(Clone)]
pub struct K { pub long: u16, pub moves: u8, pub ease: i16, pub label: &'static str, pub script: &'static str, pub sound: bool, pub damaged: bool, pub parts: Vec<P>,
    /// A drawing that only the .swf has, and whether it is a morph.
    pub drawn: Option<(u16, bool)> }
#[derive(Clone)]
pub struct L { pub name: String, pub keys: Vec<K> }

pub fn twentieths(n: f64) -> f64 { (n * 20.0).round() / 20.0 }
/// Turned by degrees, made larger and slanted, around a point of the part, which is at `to`.
pub fn set(symbol: u16, deg: f64, size: [f64; 2], slant: f64, around: [f64; 2], to: [f64; 2]) -> P {
    let ((s, c), (t, d)) = (deg.to_radians().sin_cos(), (deg - slant).to_radians().sin_cos());
    let m = [c * size[0], s * size[0], -t * size[1], d * size[1]].map(|n| (n * 65536.0).round() / 65536.0);
    let turn = to.map(twentieths);
    let place = [m[0], m[1], m[2], m[3], twentieths(turn[0] - m[0] * around[0] - m[2] * around[1]), twentieths(turn[1] - m[1] * around[0] - m[3] * around[1])];
    P { symbol, graphic: false, turn, place, tone: [256, 0, 256, 0, 256, 0, 256, 0], name: None }
}
pub fn at(symbol: u16, x: f64, y: f64) -> P { set(symbol, 0.0, [1.0, 1.0], 0.0, [0.0, 0.0], [x, y]) }
pub fn hold(long: u16, parts: Vec<P>) -> K { K { long, moves: 0, ease: 0, label: "", script: "", sound: false, damaged: false, parts, drawn: None } }
pub fn go(long: u16, ease: i16, part: P) -> K { K { moves: 1, ease, ..hold(long, vec![part]) } }
pub fn layer(name: &str, keys: Vec<K>) -> L { L { name: name.into(), keys } }
pub fn length(layers: &[L]) -> usize { layers.iter().map(|l| l.keys.iter().map(|k| k.long as usize).sum()).max().unwrap_or(0) }

/// Always the same numbers.
pub struct Dice(pub u64);
impl Dice {
    pub fn below(&mut self, n: usize) -> usize { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; (self.0 >> 16) as usize % n }
    pub fn from(&mut self, a: f64, b: f64) -> f64 { a + (b - a) * self.below(100_001) as f64 / 100_000.0 }
}

// --- The .fla -------------------------------------------------------------------------

pub fn string(s: &str) -> Vec<u8> {
    let letters: Vec<u16> = s.encode_utf16().collect();
    let mut b = vec![0xFF, 0xFE, 0xFF];
    if letters.len() < 255 { b.push(letters.len() as u8) } else { b.push(0xFF); b.extend((letters.len() as u16).to_le_bytes()); }
    b.extend(letters.iter().flat_map(|l| l.to_le_bytes()));
    b
}
/// Bytes that mean nothing, some of them like the beginning of something.
pub const NOISE: &[u8] = &[0x03, 0x80, 0x05, 0x00, 0x1D, 0x01, 0x00, 0xFF, 0xFF, 0x3F, 0x41, 0x00, 0xFE, 0xFF, 0, 0, 0, 0x80, 0, 0, 0];

pub fn thing(p: &P, new: bool) -> Vec<u8> {
    let mut b = vec![];
    let mut whole = |n: f64| b.extend((n.round() as i32).to_le_bytes());
    for n in p.turn { whole(n * 20.0); }
    b.extend([0, 0, if new { 0x16 } else { 0x13 }]);
    for n in &p.place[..4] { b.extend(((n * 65536.0).round() as i32).to_le_bytes()); }
    for n in &p.place[4..] { b.extend(((n * 20.0).round() as i32).to_le_bytes()); }
    b.extend([0, 0, if p.graphic { 0 } else { 2 }, 0, 1]);
    for n in p.tone { b.extend(n.to_le_bytes()); }
    b.extend([4, 9, 8, 7, 6, 5, 4, 3]);
    b.extend(string(""));
    b.extend(p.symbol.to_le_bytes());
    b.extend([0, 0]);
    if let Some(n) = p.name {
        b.extend(vec![0; if new { 109 } else { 7 }]);
        b.extend([8, 5, 0, 0, 0, 1, 0, 0, 0, 1, 2, 3, 4, 0, 0, 0, 0, 0, 0, 0, 0]);
        b.extend([string(""), string(n)].concat());
    }
    b
}
pub fn ending(k: &K, new: bool) -> Vec<u8> {
    let mut b = vec![if k.damaged { 0x77 } else if new { 0x1D } else { 0x1A }];
    b.extend(k.long.to_le_bytes());
    b.extend([k.moves, 1]);
    b.extend(k.ease.to_le_bytes());
    if k.sound { b.extend([12, 0, 1, 0]); b.extend([7; 15]); } else { b.extend([0, 0, 0, 0, 1, 9, 9, 9, 9, 9, 9]); }
    b.extend([0xFF, 0xFF, 0xFF, if k.long % 2 == 0 { 0x3F } else { 0x7F }, 0xFF, 0xFF]);
    b.extend(string(k.label));
    b.extend([5, 0, 0, 0, 1, 0, 0, 0, 1, 2, 3, 4, 0, 0, 0, 0, 0, 0, 0, 0]);
    b.extend(string(k.script));
    // As 585 found it: a script has twenty zeros behind it, and a string.
    b.extend([0; 20]);
    b.extend(string(""));
    b
}
pub fn last(name: &str, new: bool) -> Vec<u8> { [&[0, 0, 0, 0x80, 0, 0, 0, 0x80, 0, 0, if new { 0x0D } else { 0x0B }][..], &string(name)].concat() }
/// A timeline as Flash writes it, with something between any two records.
pub fn stream(layers: &[L], new: bool, noise: &mut dyn FnMut() -> Vec<u8>) -> Vec<u8> {
    let mut b = noise();
    for l in layers {
        for k in &l.keys { for p in &k.parts { b.extend(thing(p, new)); b.extend(noise()); } b.extend(ending(k, new)); b.extend(noise()); }
        b.extend(last(&l.name, new));
        b.extend(noise());
    }
    b
}

/// A symbol: its number, its name, the name it is exported by, and its layers.
pub struct S { pub number: u16, pub name: String, pub export: &'static str, pub layers: Vec<L> }
pub fn symbol(number: u16, name: &str, export: &'static str, layers: Vec<L>) -> S { S { number, name: name.into(), export, layers } }
/// A part that is only a drawing: the .fla does not tell what is on its layer.
pub fn part(number: u16, name: &str) -> S { symbol(number, name, "", vec![layer("Layer 1", vec![hold(1, vec![])])]) }

pub fn fla_with(symbols: &[S], new: bool, noise: &mut dyn FnMut() -> Vec<u8>) -> Vec<u8> {
    let mut f = cfb::CompoundFile::create(Cursor::new(vec![])).unwrap();
    let mut list = NOISE.to_vec();
    for s in symbols {
        // Number 0 is the scene.
        let name = if s.number == 0 { "P 1 1230000000".into() } else { format!("S {} 1230000000", s.number) };
        list.push(name.len() as u8);
        list.extend(name.encode_utf16().flat_map(|l| l.to_le_bytes()));
        list.extend([NOISE, &string(&s.name), NOISE, &string(s.export), NOISE].concat());
        f.create_stream(&name).unwrap().write_all(&stream(&s.layers, new, noise)).unwrap();
    }
    f.create_stream("Contents").unwrap().write_all(&list).unwrap();
    f.flush().unwrap();
    f.into_inner().into_inner()
}
pub fn fla(symbols: &[S], new: bool) -> Vec<u8> { fla_with(symbols, new, &mut || NOISE.to_vec()) }

// --- The .swf -------------------------------------------------------------------------

pub fn tw(n: f64) -> Twips { Twips::from_pixels(n) }
pub fn bounds(b: [f64; 4]) -> Rectangle<Twips> { Rectangle { x_min: tw(b[0]), y_min: tw(b[1]), x_max: tw(b[0] + b[2]), y_max: tw(b[1] + b[3]) } }
pub fn edges([x, y, w, h]: [f64; 4], first: bool) -> Vec<ShapeRecord> {
    let line = |dx: f64, dy: f64| ShapeRecord::StraightEdge { delta: PointDelta::new(tw(dx), tw(dy)) };
    vec![ShapeRecord::StyleChange(Box::new(swf::StyleChangeData { move_to: Some(Point::new(tw(x), tw(y))), fill_style_0: None, fill_style_1: first.then_some(1), line_style: None, new_styles: None })), line(w, 0.0), line(0.0, h), line(-w, 0.0), line(0.0, -h)]
}
pub fn fill(id: u16) -> Vec<FillStyle> { vec![FillStyle::Color(Color::from_rgb(0x3060C0u32.wrapping_mul(id as u32) & 0xFFFFFF, 255))] }
pub fn rect(id: u16, b: [f64; 4]) -> Tag<'static> {
    Tag::DefineShape(Box::new(swf::Shape { version: 3, id, shape_bounds: bounds(b), edge_bounds: bounds(b), flags: swf::ShapeFlag::empty(), styles: ShapeStyles { fill_styles: fill(id), line_styles: vec![] }, shape: edges(b, true) }))
}
pub fn morph(id: u16, a: [f64; 4], b: [f64; 4]) -> Tag<'static> {
    let end = |b, first| swf::MorphShape { shape_bounds: bounds(b), edge_bounds: bounds(b), fill_styles: fill(id), line_styles: vec![], shape: edges(b, first) };
    Tag::DefineMorphShape(Box::new(swf::DefineMorphShape { version: 1, id, flags: swf::DefineMorphShapeFlag::empty(), start: end(a, true), end: end(b, false) }))
}
pub fn sprite(id: u16, tags: Vec<Tag<'static>>) -> Tag<'static> { Tag::DefineSprite(swf::Sprite { id, num_frames: tags.iter().filter(|t| matches!(t, Tag::ShowFrame)).count() as u16, tags }) }
/// The drawing of a part, and the sprite with it.
pub fn body(id: u16) -> [Tag<'static>; 2] { [rect(id + 1000, BOX), sprite(id, vec![put(id + 1000, 1, None, [1.0, 0.0, 0.0, 1.0, 0.0, 0.0]), Tag::ShowFrame])] }
pub fn exports(all: &[(u16, &'static str)]) -> Tag<'static> { Tag::ExportAssets(all.iter().map(|(id, n)| swf::ExportedAsset { id: *id, name: SwfStr::from_utf8_str(n) }).collect()) }
/// Puts something at a depth, or moves what is there.
pub fn put(id: u16, depth: u16, tone: Option<[f64; 8]>, m: M) -> Tag<'static> { change(PlaceObjectAction::Place(id), depth, tone, m, None, None) }
pub fn change(action: PlaceObjectAction, depth: u16, tone: Option<[f64; 8]>, m: M, name: Option<&'static str>, ratio: Option<u16>) -> Tag<'static> {
    let fixed = |n: f64| Fixed16::from_bits((n * 65536.0).round() as i32);
    let color_transform = tone.map(|t| { let k = |i: usize| Fixed8::from_f64(t[i] / 256.0); let p = |i: usize| t[i].round() as i16; ColorTransform { a_multiply: k(0), a_add: p(1), r_multiply: k(2), r_add: p(3), g_multiply: k(4), g_add: p(5), b_multiply: k(6), b_add: p(7) } });
    Tag::PlaceObject(Box::new(PlaceObject { version: 2, action, depth, matrix: Some(swf::Matrix { a: fixed(m[0]), b: fixed(m[1]), c: fixed(m[2]), d: fixed(m[3]), tx: Twips::new((m[4] * 20.0).round() as i32), ty: Twips::new((m[5] * 20.0).round() as i32) }),
        color_transform, ratio, name: name.map(SwfStr::from_utf8_str), clip_depth: None, class_name: None, filters: None, background_color: None, blend_mode: None, clip_actions: None, has_image: false, is_bitmap_cached: None, is_visible: None, amf_data: None }))
}
pub fn movie(tags: &[Tag]) -> Vec<u8> {
    let head = swf::Header { compression: swf::Compression::None, version: 8, stage_size: bounds([0.0, 0.0, 550.0, 400.0]), frame_rate: Fixed8::from_f32(24.0), num_frames: 1 };
    let mut out = vec![];
    swf::write_swf(&head, tags, &mut out).unwrap();
    out
}
pub fn stop() -> Tag<'static> { let mut b = vec![]; let mut w = Writer::new(&mut b); w.write_action(&Action::Stop).unwrap(); w.write_action(&Action::End).unwrap(); Tag::DoAction(b.leak()) }

/// A part between two keys, made by the player's own in-betweens.
pub fn on_the_way(a: &P, b: &P, t: f64) -> (M, [f64; 8]) {
    let shape = |p: &P| {
        let mut s = Shape::new("p", Kind::Clip, 0.0, 0.0, 0.0, 0.0);
        let [u, v] = keys::inside(&a.place, a.turn).unwrap();
        let (u, v) = ((u - BOX[0]) / BOX[2], (v - BOX[1]) / BOX[3]);
        let m = &p.place;
        s.pivot = Some([if m[0] * m[3] < m[1] * m[2] { 1.0 - u } else { u } as f32, v as f32]);
        s.set_placing(&Transform::from_array([m[0], m[1], m[2], m[3], m[0] * BOX[0] + m[2] * BOX[1] + m[4], m[1] * BOX[0] + m[3] * BOX[1] + m[5]].map(|n| n as f32)), [BOX[2] as f32, BOX[3] as f32]);
        s
    };
    let (p, mut q) = (shape(a), shape(b));
    q.rot += ((p.rot - q.rot) / 360.0).round() * 360.0;
    let m = between(&p, &q, t as f32).placing([BOX[2] as f32, BOX[3] as f32]).to_array().map(f64::from);
    ([m[0], m[1], m[2], m[3], m[4] - m[0] * BOX[0] - m[2] * BOX[1], m[5] - m[1] * BOX[0] - m[3] * BOX[1]], std::array::from_fn(|i| a.tone[i] as f64 + (b.tone[i] - a.tone[i]) as f64 * t))
}
pub fn eased(ease: i16, t: f64) -> f64 { let s = -ease as f64 / 100.0; t + s * (t - t * t) }

/// The same movement with every frame written out. A symbol has the same number in both files.
pub fn bake(layers: &[L]) -> Vec<Tag<'static>> {
    let (mut out, mut stage) = (vec![], BTreeMap::<u16, (u16, usize)>::new());
    for f in 0..length(layers) {
        let mut now = BTreeMap::new();
        for (n, l) in layers.iter().enumerate() {
            let (mut from, mut i) = (0, 0);
            while i < l.keys.len() && from + l.keys[i].long as usize <= f { from += l.keys[i].long as usize; i += 1; }
            let Some(k) = l.keys.get(i) else { continue };
            let t = eased(k.ease, (f - from) as f64 / k.long as f64);
            if !k.label.is_empty() && f == from { out.push(Tag::FrameLabel(swf::FrameLabel { label: SwfStr::from_utf8_str(k.label), is_anchor: false })); }
            if !k.script.is_empty() && f == from { out.push(stop()); }
            let depth = n as u16 * 20 + 1;
            if let Some((id, turns)) = k.drawn { now.insert(depth, (id, i, [1.0, 0.0, 0.0, 1.0, 0.0, 0.0], None, None, turns.then_some((t * 65535.0) as u16))); }
            for (j, p) in k.parts.iter().enumerate() {
                let next = l.keys.get(i + 1).filter(|n| k.moves == 1 && k.parts.len() == 1 && n.parts.len() == 1);
                let (m, tone) = next.map_or_else(|| (p.place, p.tone.map(f64::from)), |b| on_the_way(p, &b.parts[0], t));
                now.insert(depth + 1 + j as u16, (p.symbol, i, m, Some(tone), p.name, None));
            }
        }
        for d in stage.keys().filter(|d| !now.contains_key(d)) { out.push(Tag::RemoveObject(swf::RemoveObject { depth: *d, character_id: None })); }
        for (d, (id, _, m, tone, name, ratio)) in &now {
            let same = stage.get(d).is_some_and(|o| o.0 == *id);
            if !same && stage.contains_key(d) { out.push(Tag::RemoveObject(swf::RemoveObject { depth: *d, character_id: None })); }
            out.push(change(if same { PlaceObjectAction::Modify } else { PlaceObjectAction::Place(*id) }, *d, *tone, *m, name.filter(|_| !same), *ratio));
        }
        stage = now.into_iter().map(|(d, n)| (d, (n.0, n.1))).collect();
        out.push(Tag::ShowFrame);
    }
    out
}
