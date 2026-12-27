//! The maker's own layers and keys out of a timeline of an older .fla, and where a thing is between two keys.
//! Nobody has described this form. Three records are found by the bytes that are always the same in them; everything
//! else in a stream is passed over. The .swf decides in the end whether what was read here is right: agree.rs.
use super::older::{MARK, string};

/// A thing on a key: an instance of a symbol.
#[derive(Clone, Debug, PartialEq)]
pub struct Part { pub symbol: u16,
    /// A graphic, not a movie clip or a button.
    pub graphic: bool,
    /// The turning point, in the timeline around it, in pixels.
    pub turn: [f64; 2],
    /// a, b, c, d, x, y: how it is placed, in pixels.
    pub place: [f64; 6],
    /// Red, green, blue and alpha: multiplied by the first, then the second added.
    pub tone: ([f32; 4], [f32; 4]),
    /// None: not found, which is not the same as empty.
    pub name: Option<String> }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Move { Still, Motion, Shape,
    /// The motion of Flash CS4. Where it goes is not in the key.
    Other }

#[derive(Clone, Debug, PartialEq)]
pub struct Key {
    /// Its first frame, from 1, and how many it lasts.
    pub at: u32, pub long: u32, pub moves: Move,
    /// -100 to 100.
    pub ease: i16, pub label: String,
    /// Where in the stream its script begins, when it has one.
    pub script: Option<usize>, pub parts: Vec<Part> }

/// A layer. They come back to front.
#[derive(Clone, Debug, PartialEq)]
pub struct Row { pub name: String, pub keys: Vec<Key>,
    /// One of its keys could not be read, so nothing in it is sure.
    pub broken: bool }

impl Row {
    /// How many frames it has.
    pub fn long(&self) -> u32 { self.keys.last().map_or(0, |k| k.at + k.long - 1) }
}

/// The version bytes of a thing, a key and a layer. Those of one file belong together.
const VERSIONS: [[u8; 3]; 2] = [[0x13, 0x1A, 0x0B], [0x16, 0x1D, 0x0D]];
/// From the beginning of a thing to the empty string in it.
const TO_EMPTY: usize = 64;
const LAYER: [u8; 10] = [0, 0, 0, 0x80, 0, 0, 0, 0x80, 0, 0];
/// More frames than any timeline has.
const MOST: u32 = 100_000;

fn short(b: &[u8], at: usize) -> i16 { i16::from_le_bytes([b[at], b[at + 1]]) }
fn whole(b: &[u8], at: usize) -> f64 { i32::from_le_bytes([b[at], b[at + 1], b[at + 2], b[at + 3]]) as f64 }

/// The thing that has its empty string at this place.
fn part(all: &[u8], mark: usize, version: u8) -> Option<Part> {
    let from = mark.checked_sub(TO_EMPTY)?;
    let b = all.get(from..from + 72)?;
    let kind = short(b, 37);
    if b[8..10] != [0, 0] || b[10] != version || !matches!(kind, 0 | 2) || b[39] != 1 || b[67] != 0 || b[70..72] != [0, 0] { return None }
    let color = |i: usize| short(b, 40 + i * 2);
    // The file has alpha first.
    let order = [2, 4, 6, 0];
    if order.iter().any(|i| !(-256..=256).contains(&color(*i)) || !(-255..=255).contains(&color(*i + 1))) { return None }
    let (one, twentieth) = (65536.0, 20.0);
    let name = || {
        let at = from + 70 + if version == 0x13 { 9 } else { 111 };
        let head = all.get(at..at + 21)?;
        if head[..9] != [8, 5, 0, 0, 0, 1, 0, 0, 0] || head[13..] != [0; 8] { return None }
        string(all, string(all, at + 21)?.to).map(|t| t.text)
    };
    Some(Part {
        symbol: short(b, 68) as u16, graphic: kind == 0, turn: [whole(b, 0) / twentieth, whole(b, 4) / twentieth],
        place: [whole(b, 11) / one, whole(b, 15) / one, whole(b, 19) / one, whole(b, 23) / one, whole(b, 27) / twentieth, whole(b, 31) / twentieth],
        tone: (order.map(|i| color(i) as f32 / 256.0), order.map(|i| color(i + 1) as f32 / 255.0)), name: name(),
    })
}

/// The end of a key: what stands before the mark of its label. Its length, its move and its ease.
fn record(before: &[u8], version: u8) -> Option<(u32, Move, i16)> {
    [18, 26].into_iter().find_map(|long| {
        let b = &before[before.len().checked_sub(long)?..];
        let rest = if long == 18 { b[7..12] == [0, 0, 0, 0, 1] } else { b[7..9] != [0, 0] && b[9..11] == [1, 0] };
        let moves = [Move::Still, Move::Motion, Move::Shape, Move::Other].get(b[3] as usize)?;
        (b[0] == version && rest && (-100..=100).contains(&short(b, 5))).then_some((short(b, 1) as u16 as u32, *moves, short(b, 5)))
    })
}

fn rows(all: &[u8], [thing, key, layer]: [u8; 3]) -> Vec<Row> {
    let (mut out, mut parts, mut keys, mut broken, mut at) = (vec![], vec![], Vec::<Key>::new(), false, 1);
    // Each of the three has a string in it, and a string begins with bytes that are rare.
    let marks = (0..all.len().saturating_sub(MARK.len())).filter(|i| all[*i] == MARK[0] && all[*i..].starts_with(&MARK));
    for mark in marks {
        if let Some(p) = part(all, mark, thing) { parts.push(p); continue }
        let before = &all[..mark];
        if let Some(b) = [0x3F, 0x7F].iter().find_map(|n| before.strip_suffix(&[0xFF, 0xFF, 0xFF, *n, 0xFF, 0xFF])) {
            let Some(label) = string(all, mark) else { continue };
            match record(b, key) {
                // Many layers begin with one that has no frames. It is no key.
                Some((0, ..)) => {}
                Some((long, moves, ease)) if at + long <= MOST => {
                    let t = label.to;
                    let script = all.get(t..t + 20).filter(|b| b[..8] == [5, 0, 0, 0, 1, 0, 0, 0] && b[12..] == [0; 8]).and_then(|_| string(all, t + 20)).filter(|s| !s.text.is_empty()).map(|s| s.from);
                    keys.push(Key { at, long, moves, ease, label: label.text, script, parts: std::mem::take(&mut parts) });
                    at += long;
                }
                _ => { broken = true; parts.clear(); }
            }
        } else if before.strip_suffix(&[layer]).is_some_and(|b| b.ends_with(&LAYER)) && let Some(name) = string(all, mark) {
            // Every layer has a key. Of two names with none between them one is false, and it is not known which.
            if keys.is_empty() && !broken { if let Some(r) = out.last_mut() { let r: &mut Row = r; r.broken = true; } }
            else { out.push(Row { name: name.text, keys: std::mem::take(&mut keys), broken: std::mem::take(&mut broken) }); }
            parts.clear();
            at = 1;
        }
    }
    out
}

/// The layers of a timeline, back to front.
pub fn read(bytes: &[u8]) -> Vec<Row> {
    let [a, b] = VERSIONS.map(|v| rows(bytes, v));
    let count = |r: &[Row]| r.iter().map(|r| r.keys.len()).sum::<usize>();
    if count(&b) > count(&a) { b } else { a }
}

/// How far along a movement is after `part` of its time, with the maker's ease.
pub fn eased(ease: i16, part: f64) -> f64 { part - ease as f64 / 100.0 * (part - part * part) }

/// Whether a key moves on its way to the next one, as far as a key tells.
pub fn goes(row: &Row, key: usize) -> bool { row.keys[key].moves == Move::Motion && row.keys[key].parts.len() == 1 && row.keys.get(key + 1).is_some_and(|n| n.parts.len() == 1) }

/// Where a part of a key stands on one of the key's frames, and its colours.
pub fn stands(row: &Row, key: usize, part: usize, frame: u32) -> ([f64; 6], ([f32; 4], [f32; 4])) {
    let (k, a) = (&row.keys[key], &row.keys[key].parts[part]);
    if !goes(row, key) || frame <= k.at { return (a.place, a.tone) }
    let b = &row.keys[key + 1].parts[0];
    let t = eased(k.ease, (frame - k.at) as f64 / k.long as f64);
    let mix = |a: f64, b: f64| a + (b - a) * t;
    // Each axis for itself: its length, and its angle the short way round.
    let axis = |i: usize| {
        let [(p, long), (q, end)] = [&a.place, &b.place].map(|m| (m[i + 1].atan2(m[i]), m[i].hypot(m[i + 1])));
        let (p, q) = if long == 0.0 { (q, q) } else if end == 0.0 { (p, p) } else { (p, q) };
        let round = (q - p + std::f64::consts::PI).rem_euclid(std::f64::consts::TAU) - std::f64::consts::PI;
        let (sin, cos) = (p + round * t).sin_cos();
        [mix(long, end) * cos, mix(long, end) * sin]
    };
    let ([xx, xy], [yx, yy]) = (axis(0), axis(2));
    let place = match inside(&a.place, a.turn) {
        Some([u, v]) => { let to = [mix(a.turn[0], b.turn[0]), mix(a.turn[1], b.turn[1])]; [xx, xy, yx, yy, to[0] - xx * u - yx * v, to[1] - xy * u - yy * v] }
        None => [xx, xy, yx, yy, mix(a.place[4], b.place[4]), mix(a.place[5], b.place[5])],
    };
    let color = |a: [f32; 4], b: [f32; 4]| std::array::from_fn(|i| mix(a[i] as f64, b[i] as f64) as f32);
    (place, (color(a.tone.0, b.tone.0), color(a.tone.1, b.tone.1)))
}

/// A point of the timeline in the coordinates of what is placed there. None when that is pressed flat.
pub fn inside(m: &[f64; 6], [x, y]: [f64; 2]) -> Option<[f64; 2]> {
    let (area, x, y) = (m[0] * m[3] - m[1] * m[2], x - m[4], y - m[5]);
    (area.abs() > 1e-9).then(|| [(m[3] * x - m[2] * y) / area, (m[0] * y - m[1] * x) / area])
}
