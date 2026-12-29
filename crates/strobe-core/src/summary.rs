//! A scene in a few words, for whoever cannot look at it or should not read all of it: what is in it, what is on one
//! frame, and what is different between two versions.
use serde::Serialize;
use serde_json::{Map, Value, json};
use strobe_player::format::every;
use strobe_player::text::USUAL;
use strobe_player::tween::shapes_at;
use strobe_player::{Ease, Key, Layer, Scene, Shape};

/// Layers and shapes that are told, unless all are asked for.
const LAYERS: usize = 40;
const SHAPES: usize = 50;
/// Sounds are one line, however many there are.
const SOUNDS: usize = 5;
/// A layer with more keys than this shows the first and the last ones.
const KEYS: usize = 12;
const FIRST: usize = 5;
const LAST: usize = 2;

/// Something in short, and how much of it that is.
pub struct Short { pub text: String, pub data: Value,
    /// Keys and layers of a scene, or shapes of a frame: how many are told, and how many there are.
    pub shown: usize, pub total: usize }

pub fn scene(s: &Scene) -> String { short_scene(s, false).text }
pub fn frame(s: &Scene, at: u32) -> String { short_frame(s, at, false).text }

/// "4981" as "4,981".
pub fn thousands(n: usize) -> String {
    let d = n.to_string();
    d.chars().enumerate().flat_map(|(i, c)| [(i > 0 && (d.len() - i).is_multiple_of(3)).then_some(','), Some(c)]).flatten().collect()
}
pub fn many(n: usize, one: &str) -> String { format!("{} {one}{}", thousands(n), if n == 1 { "" } else { "s" }) }

/// A number as people write it: 84, or 101.65.
fn n(x: f32) -> String { let s = format!("{x:.2}"); let s = s.trim_end_matches('0').trim_end_matches('.'); if s == "-0" { "0".into() } else { s.into() } }
fn ease(e: Ease) -> String { format!("{e:?}").to_lowercase() }

/// "First bounce, 1280 by 720, 48 frames at 24 a second (2.0 s)"
pub fn head(s: &Scene) -> String { format!("{}, {} by {}, {} at {} a second ({:.1} s)", s.name, n(s.size[0]), n(s.size[1]), many(s.length as usize, "frame"), n(s.fps), s.length as f32 / s.fps) }

/// The keys of a layer that are told: those at the start, and those at the end.
fn parts(keys: &[Key], all: bool) -> (&[Key], &[Key]) { if all || keys.len() <= KEYS { (keys, &[]) } else { (&keys[..FIRST], &keys[keys.len() - LAST..]) } }

fn keys(l: &Layer, all: bool) -> String {
    let one = |k: &Key| k.tween.map_or(k.at.to_string(), |t| format!("{} ({})", k.at, ease(t)));
    let (first, last) = parts(&l.keys, all);
    let mut out: Vec<String> = first.iter().map(one).collect();
    if !last.is_empty() { out.push(format!("… {} more …", thousands(l.keys.len() - FIRST - LAST))); }
    out.extend(last.iter().map(one));
    format!("{} {}", if l.keys.len() == 1 { "key" } else { "keys" }, out.join(" "))
}

fn flags(l: &Layer) -> &'static str { match (l.hidden, l.locked) { (true, true) => "   hidden, locked", (true, false) => "   hidden", (false, true) => "   locked", _ => "" } }

/// The scene in at most about 60 lines. `all` tells every layer and key.
pub fn short_scene(s: &Scene, all: bool) -> Short {
    let layers: Vec<&Layer> = s.layers.iter().rev().take(if all { usize::MAX } else { LAYERS }).collect();
    let rows: Vec<[String; 4]> = layers.iter().map(|l| {
        let most = l.keys.iter().map(|k| k.shapes.len()).max().unwrap_or(0);
        let same = l.keys.iter().all(|k| k.shapes.len() == most);
        [l.name.clone(), l.id.clone(), keys(l, all), format!("{}{}{}", if same { "" } else { "up to " }, many(most, "shape"), flags(l))]
    }).collect();
    // One very long line does not push the others away.
    let wide: [usize; 3] = std::array::from_fn(|i| rows.iter().map(|r| r[i].chars().count()).filter(|w| *w <= 60).max().unwrap_or(0));
    let mut out = head(s) + "\nLayers, front first:\n";
    for [name, id, keys, shapes] in &rows { out += &format!("  {name:a$}   {id:b$}   {keys:c$}   {shapes}\n", a = wide[0], b = wide[1], c = wide[2]); }
    if s.layers.len() > layers.len() { out += &format!("  … {} behind these\n", many(s.layers.len() - layers.len(), "more layer")); }
    if !s.audio.is_empty() {
        let told = s.audio.iter().take(if all { usize::MAX } else { SOUNDS }).map(|a| format!("{} at {}", a.src, a.at)).collect::<Vec<_>>().join(", ");
        out += &format!("Sound: {told}{}\n", if !all && s.audio.len() > SOUNDS { format!(", and {} more", thousands(s.audio.len() - SOUNDS)) } else { String::new() });
    }
    if !s.captions.is_empty() { out += &format!("Captions: {}\n", thousands(s.captions.iter().filter(|c| !c.text.is_empty()).count())); }
    let mut shown = layers.len();
    let data = layers.iter().map(|l| {
        let (first, last) = parts(&l.keys, all);
        shown += first.len() + last.len();
        json!({ "id": l.id, "name": l.name, "hidden": l.hidden, "locked": l.locked, "count": l.keys.len(), "keys": first.iter().chain(last).map(|k| json!({ "at": k.at, "tween": k.tween, "shapes": k.shapes.len() })).collect::<Vec<_>>() })
    }).collect::<Vec<_>>();
    let sounds = if all { &s.audio[..] } else { &s.audio[..s.audio.len().min(SOUNDS)] };
    shown += sounds.len();
    Short { text: out, shown, total: s.layers.len() + s.layers.iter().map(|l| l.keys.len()).sum::<usize>() + s.audio.len(),
        data: json!({ "name": s.name, "size": s.size, "fps": s.fps, "length": s.length, "seconds": s.length as f32 / s.fps, "background": s.background, "layers": data, "audio": sounds, "captions": s.captions.len() }) }
}

/// Letters of a text that are told.
const LETTERS: usize = 40;

/// The words of a text in quotes, on one line. Of many only the first ones.
fn quoted(words: &str) -> String {
    let words = words.replace('\n', " / ");
    let short: String = words.chars().take(LETTERS).collect();
    format!("\"{}{}\"", short.trim_end(), if words.chars().count() > LETTERS { "…" } else { "" })
}

/// What a shape is, where, how large and in which colors.
fn told(s: &Shape) -> String {
    let what = match &s.text { Some(t) => format!("words, style {}, {}", s.style.as_deref().unwrap_or(USUAL), quoted(t)), None => format!("{:?}", s.kind).to_lowercase() };
    let mut out = format!("{what} at {}, {}   {} by {}", n(s.x), n(s.y), n(s.w), n(s.h));
    if s.rot != 0.0 { out += &format!("   turned {}", n(s.rot)); }
    if let Some(c) = &s.fill { out += &format!("   filled {c}"); }
    if let Some(c) = &s.stroke { out += &format!("   outlined {c}, {} wide", n(s.width)); }
    if s.opacity != 1.0 { out += &format!("   opacity {}", n(s.opacity)); }
    if let Some(c) = &s.tint { out += &format!("   tinted {c}, {}", n(s.tinted)); }
    if let Some(f) = &s.src { out += &format!("   {f}"); }
    if !s.set.is_empty() { out += &format!("   sets {}", s.set.iter().map(|(k, v)| format!("{k}: {v}")).collect::<Vec<_>>().join(", ")); }
    out
}

/// How a layer comes to show what it shows on a frame.
fn stands(l: &Layer, at: u32) -> String {
    let Some(i) = l.key_index(at) else { return "before the first key".into() };
    match (&l.keys[i], l.keys.get(i + 1)) {
        (k, _) if k.at == at => format!("on key {at}"),
        (k, Some(next)) if k.tween.is_some() => format!("between keys {} and {}", k.at, next.at),
        (k, _) => format!("since key {}", k.at),
    }
}

/// Every shape on a frame, one in each line, front first. What is inside one stands indented under it.
pub fn short_frame(s: &Scene, at: u32, all: bool) -> Short {
    let mut out = format!("{}, frame {at} of {}, at {:.2} s. Front first:\n", s.name, s.length, at.saturating_sub(1) as f32 / s.fps);
    let (mut left, mut total, mut data) = (if all { usize::MAX } else { SHAPES }, 0, vec![]);
    fn tell(shapes: &[Shape], deep: usize, stands: &str, left: &mut usize, out: &mut String) {
        for s in shapes.iter().rev() {
            if *left == 0 { return }
            *left -= 1;
            let name = s.name.as_ref().map_or(String::new(), |n| format!(" \"{n}\""));
            *out += &format!("{}{}{name}   {}{}\n", "  ".repeat(deep + 2), s.id, told(s), if deep == 0 { format!("   {stands}") } else { String::new() });
            tell(&s.inside, deep + 1, stands, left, out);
        }
    }
    let mut nothing: Vec<&str> = vec![];
    for l in s.layers.iter().rev() {
        let shapes = shapes_at(l, at);
        if shapes.is_empty() { nothing.push(&l.name); continue }
        let how = stands(l, at);
        total += every(&shapes).count();
        if left == 0 { continue }
        out += &format!("  {} ({}){}\n", l.name, l.id, flags(l));
        let before = left;
        tell(&shapes, 0, &how, &mut left, &mut out);
        // As data, a shape comes whole, with what is inside it.
        let whole = shapes.iter().rev().take(before).collect::<Vec<_>>();
        data.push(json!({ "id": l.id, "name": l.name, "hidden": l.hidden, "locked": l.locked, "stands": how, "shapes": whole }));
    }
    if !nothing.is_empty() { out += &format!("  Nothing on {}{}\n", nothing.iter().take(10).copied().collect::<Vec<_>>().join(", "), if nothing.len() > 10 { format!(" and {} more", nothing.len() - 10) } else { String::new() }); }
    Short { text: out, shown: total.min(if all { usize::MAX } else { SHAPES }), total, data: json!({ "name": s.name, "frame": at, "length": s.length, "layers": data }) }
}

/// One thing that is another in two versions of a scene. `says` is a whole sentence.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Difference {
    /// The id of the layer. None: it is about the scene.
    pub layer: Option<String>,
    pub frame: Option<u32>,
    /// The shape.
    pub id: Option<String>,
    pub says: String }

/// What is different after a change, in the order of the layers from the back, and of their frames.
pub fn difference(before: &Scene, after: &Scene) -> Vec<Difference> {
    let mut out = vec![];
    let mut say = |says: String| out.push(Difference { layer: None, frame: None, id: None, says });
    let (a, b) = (fields(before), fields(after));
    for name in names(&a, &b) {
        let (was, is) = (a.get(name), b.get(name));
        if name == "layers" || was == is { continue }
        match name {
            "length" => say(format!("The scene is {} long (was {}).", many(after.length as usize, "frame"), before.length)),
            "fps" => say(format!("The scene has {} frames a second (was {}).", n(after.fps), n(before.fps))),
            _ => match (plain(was, "none"), plain(is, "none")) { (Some(was), Some(is)) => say(format!("The {name} of the scene is {is} (was {was}).")), _ => say(format!("The {name} of the scene is another.")) }
        }
    }
    let find = |s: &Scene, id: &str| s.layers.iter().position(|l| l.id == id);
    for (i, l) in after.layers.iter().enumerate() {
        let mut say = |says: String| out.push(Difference { layer: Some(l.id.clone()), frame: None, id: None, says });
        let Some(was) = find(before, &l.id).map(|i| &before.layers[i]) else {
            say(format!("Layer {} ({}) is new{}.", l.name, l.id, if i == 0 { String::new() } else { format!(", in front of {}", after.layers[i - 1].name) }));
            layer(&Layer::new(l.id.clone(), l.name.clone()), l, &mut out);
            continue
        };
        if was.name != l.name { say(format!("Layer {} is called {} now.", was.name, l.name)); }
        if was.hidden != l.hidden { say(format!("Layer {} is {} now.", l.name, if l.hidden { "hidden" } else { "shown" })); }
        if was.locked != l.locked { say(format!("Layer {} is {} now.", l.name, if l.locked { "locked" } else { "not locked" })); }
        layer(was, l, &mut out);
    }
    for l in before.layers.iter().filter(|l| find(after, &l.id).is_none()) {
        out.push(Difference { layer: Some(l.id.clone()), frame: None, id: None, says: format!("Layer {} is gone, with {}.", l.name, many(l.keys.len(), "drawing")) });
    }
    let order = |s: &Scene, other: &Scene| s.layers.iter().filter(|l| find(other, &l.id).is_some()).map(|l| l.id.clone()).collect::<Vec<_>>();
    if order(before, after) != order(after, before) { out.push(Difference { layer: None, frame: None, id: None, says: format!("The layers are in another order: {}, front first.", after.layers.iter().rev().map(|l| l.name.as_str()).collect::<Vec<_>>().join(", ")) }); }
    out
}

/// Which key of the one is which of the other. Keys that only moved are the same ones.
fn pairs(a: &[Key], b: &[Key]) -> Vec<(Option<usize>, Option<usize>)> {
    let same = |i: usize, j: usize| a[i].shapes == b[j].shapes && a[i].tween == b[j].tween;
    let other = |i: &usize| a[*i].at != b[*i].at && !same(*i, *i);
    // As many as before, and most as they were: each is itself.
    if a.len() == b.len() && (0..a.len()).filter(other).count() * 2 < a.len().max(1) { return (0..a.len()).map(|i| (Some(i), Some(i))).collect() }
    let mut of: Vec<Option<usize>> = b.iter().map(|k| a.binary_search_by_key(&k.at, |k| k.at).ok()).collect();
    let mut used = vec![false; a.len()];
    for i in of.iter().flatten() { used[*i] = true; }
    let mut free: Vec<usize> = (0..a.len()).filter(|i| !used[*i]).collect();
    for (j, o) in of.iter_mut().enumerate() { if o.is_none() && let Some(at) = free.iter().position(|i| same(*i, j)) { *o = Some(free.remove(at)); } }
    let mut out: Vec<_> = of.into_iter().enumerate().map(|(j, i)| (i, Some(j))).chain(free.into_iter().map(|i| (Some(i), None))).collect();
    out.sort_by_key(|(i, j)| j.map_or_else(|| i.map_or(0, |i| a[i].at), |j| b[j].at));
    out
}

fn layer(a: &Layer, b: &Layer, out: &mut Vec<Difference>) {
    if a.keys == b.keys { return }
    let on = |frame: u32, id: Option<&str>, says: String| Difference { layer: Some(b.id.clone()), frame: Some(frame), id: id.map(str::to_owned), says };
    // Those that moved by the same number of frames, one after another, are one sentence.
    let mut moved: Option<(u32, u32, usize)> = None;
    let tell = |m: Option<(u32, u32, usize)>, out: &mut Vec<Difference>| if let Some((from, to, count)) = m {
        let by = many(from.abs_diff(to) as usize, "frame");
        let way = if to > from { "later" } else { "earlier" };
        out.push(on(to, None, if count == 1 { format!("The drawing on frame {from} of {} is on frame {to} now, {by} {way}.", b.name) } else { format!("{} on {} are {by} {way}: the first was on frame {from} and is on {to} now.", many(count, "drawing"), b.name) }));
    };
    for (i, j) in pairs(&a.keys, &b.keys) {
        let (was, is) = (i.map(|i| &a.keys[i]), j.map(|j| &b.keys[j]));
        match (was, is) {
            (Some(w), Some(k)) if w.at != k.at => match &mut moved {
                Some((from, to, count)) if i64::from(*to) - i64::from(*from) == i64::from(k.at) - i64::from(w.at) => *count += 1,
                m => tell(m.replace((w.at, k.at, 1)), out),
            },
            _ => tell(moved.take(), out),
        }
        let Some(k) = is else { if let Some(w) = was { out.push(on(w.at, None, format!("Frame {} on {} has no drawing of its own any more.", w.at, b.name))); } continue };
        let place = format!("Frame {} on {}", k.at, b.name);
        // A new drawing is compared with what was seen on its frame.
        let old = match was { Some(w) => w.shapes.clone(), None => { out.push(on(k.at, None, format!("{place} has a drawing of its own now."))); shapes_at(a, k.at) } };
        if let Some(w) = was && w.tween != k.tween {
            let word = |t: Option<Ease>| t.map_or("none".into(), ease);
            out.push(on(k.at, None, format!("{place}: the tween to the next drawing is {} (was {}).", word(k.tween), word(w.tween))));
        }
        shapes(&old, &k.shapes, &mut |id, says| out.push(on(k.at, Some(id), format!("{place}: {says}."))));
    }
    tell(moved, out);
}

fn shapes(a: &[Shape], b: &[Shape], say: &mut dyn FnMut(&str, String)) {
    if a == b { return }
    for s in b {
        let Some(was) = a.iter().find(|o| o.id == s.id) else { say(&s.id, format!("{} is new, {}", s.id, told(s).replace("   ", ", "))); continue };
        if was == s { continue }
        let (x, y) = (fields(was), fields(s));
        let mut says = vec![];
        if (was.x, was.y) != (s.x, s.y) { says.push(format!("at {}, {} (was {}, {})", n(s.x), n(s.y), n(was.x), n(was.y))); }
        for name in names(&x, &y) {
            let (old, new) = (x.get(name), y.get(name));
            if old == new || matches!(name, "x" | "y" | "inside") { continue }
            if name == "text" && let (Some(old), Some(new)) = (&was.text, &s.text) { says.push(format!("saying {} (was {})", quoted(new), quoted(old))); continue }
            if name == "letters" {
                // Each by itself, since one change is what is mostly made.
                let of = |v: Option<&Value>| v.and_then(Value::as_object).cloned().unwrap_or_default();
                let (old, new) = (of(old), of(new));
                for name in names(&old, &new) {
                    let (a, b) = (old.get(name), new.get(name));
                    if a != b { says.push(match (plain(a, "that of the style"), plain(b, "that of the style")) { (Some(a), Some(b)) => format!("letters {name} {b} (was {a})"), _ => format!("letters with other {name}") }); }
                }
                continue
            }
            let usual = match name { "width" => "4", "opacity" | "first" => "1", "rot" | "skew" | "mix" | "tinted" => "0", "closed" | "smooth" | "crisp" | "once" | "flip" | "off" => "false", "blend" => "normal", "play" => "own", "style" => USUAL, "fit" => "wrap", _ => "none" };
            let (Some(old), Some(new)) = (plain(old, usual), plain(new, usual)) else { says.push(format!("with other {name}")); continue };
            // Closer together than the numbers are told.
            if old == new { continue }
            says.push(match name { "w" => format!("{new} wide (was {old})"), "h" => format!("{new} high (was {old})"), "rot" => format!("turned {new} (was {old})"), "fill" => format!("filled {new} (was {old})"), "stroke" => format!("outlined {new} (was {old})"), "width" => format!("outline {new} wide (was {old})"), _ => format!("{name} {new} (was {old})") });
        }
        if !says.is_empty() { say(&s.id, format!("{} is {}", s.id, says.join(", "))); }
        shapes(&was.inside, &s.inside, say);
    }
    for s in a.iter().filter(|s| !b.iter().any(|o| o.id == s.id)) { say(&s.id, format!("{} is gone", s.id)); }
    let order = |s: &[Shape], other: &[Shape]| s.iter().filter(|s| other.iter().any(|o| o.id == s.id)).map(|s| s.id.clone()).collect::<Vec<_>>();
    let now = order(b, a);
    if order(a, b) != now && let Some(front) = b.last() { say(&front.id, format!("the order is another, {} is in front", front.id)); }
}

fn fields(of: &impl Serialize) -> Map<String, Value> { match serde_json::to_value(of) { Ok(Value::Object(o)) => o, _ => Map::new() } }
/// The names in either, each once.
fn names<'a>(a: &'a Map<String, Value>, b: &'a Map<String, Value>) -> Vec<&'a str> { a.keys().chain(b.keys().filter(|k| !a.contains_key(*k))).map(String::as_str).collect() }
/// A value in a sentence. None when it is too long for one.
fn plain(v: Option<&Value>, usual: &str) -> Option<String> {
    Some(match v {
        None | Some(Value::Null) => usual.into(),
        Some(Value::String(s)) if s.is_empty() => usual.into(),
        Some(Value::String(s)) => s.clone(),
        Some(Value::Number(x)) => n(x.as_f64().unwrap_or(0.0) as f32),
        Some(Value::Bool(b)) => b.to_string(),
        Some(Value::Array(a)) if a.len() <= 4 && a.iter().all(|v| v.is_number() || v.is_string()) => a.iter().filter_map(|v| plain(Some(v), "")).collect::<Vec<_>>().join(", "),
        Some(_) => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use strobe_player::Kind;

    fn ball(h: f32) -> Shape { Shape { fill: Some("#ff0000".into()), ..Shape::new("ball", Kind::Ellipse, 10.0, 20.0, 30.0, h) } }
    fn film(keys: &[(u32, f32)]) -> Scene {
        let mut s = Scene::new("Film");
        s.length = 48;
        s.layers[0].name = "Ball".into();
        s.layers[0].keys = keys.iter().map(|(at, h)| Key { at: *at, tween: Some(Ease::Linear), shapes: vec![ball(*h)] }).collect();
        s
    }
    fn says(a: &Scene, b: &Scene) -> Vec<String> { difference(a, b).into_iter().map(|d| d.says).collect() }

    #[test]
    fn a_difference_is_a_sentence() {
        let a = film(&[(1, 40.0), (11, 80.0), (21, 40.0)]);
        assert_eq!(says(&a, &a), [""; 0]);
        let mut b = a.clone();
        b.layers[0].keys[1].shapes[0].h = 60.0;
        b.layers[0].keys[1].shapes[0].fill = None;
        assert_eq!(says(&a, &b), ["Frame 11 on Ball: ball is 60 high (was 80), filled none (was #ff0000)."]);
        // A new drawing in a tween is compared with what was seen there.
        let mut b = a.clone();
        b.layers[0].keys.insert(1, Key { at: 6, tween: Some(Ease::Linear), shapes: vec![ball(10.0)] });
        assert_eq!(says(&a, &b), ["Frame 6 on Ball has a drawing of its own now.", "Frame 6 on Ball: ball is 10 high (was 60)."]);
        assert_eq!(says(&b, &a), ["Frame 6 on Ball has no drawing of its own any more."]);
        let mut b = a.clone();
        b.layers[0].keys[1].at = 14;
        b.layers[0].keys[2].at = 24;
        b.length = 60;
        assert_eq!(says(&a, &b), ["The scene is 60 frames long (was 48).", "2 drawings on Ball are 3 frames later: the first was on frame 11 and is on 14 now."]);
        let mut b = a.clone();
        b.layers.push(Layer::new("layer-2", "Hat"));
        b.layers[1].keys[0].shapes.push(ball(5.0));
        b.layers[0].locked = true;
        assert_eq!(says(&a, &b), ["Layer Ball is locked now.", "Layer Hat (layer-2) is new, in front of Ball.", "Frame 1 on Hat: ball is new, ellipse at 10, 20, 30 by 5, filled #ff0000."]);
        assert_eq!(says(&b, &a), ["Layer Ball is not locked now.", "Layer Hat is gone, with 1 drawing."]);
    }

    #[test]
    fn words_are_told() {
        let words = |text: &str, style: Option<&str>, size: Option<f32>| {
            let letters = size.map(|n| Box::new(strobe_player::Letters { size: Some(n), ..Default::default() }));
            let mut s = Scene::new("Menu");
            s.layers[0].keys[0].shapes = vec![Shape { text: Some(text.into()), style: style.map(Into::into), letters, ..Shape::new("play", Kind::Text, 1.0, 2.0, 30.0, 4.0) }];
            s
        };
        let a = words("Press Play\nto begin the game, or anything else to leave it", Some("Title"), None);
        assert!(frame(&a, 1).contains("play   words, style Title, \"Press Play / to begin the game, or anyth…\" at 1, 2   30 by 4"), "{}", frame(&a, 1));
        assert!(frame(&words("Go", None, None), 1).contains("words, style Text, \"Go\" at"));
        assert_eq!(says(&words("Go", Some("Title"), None), &words("Stop", None, Some(30.0))), ["Frame 1 on Layer 1: play is saying \"Stop\" (was \"Go\"), style Text (was Title), letters size 30 (was that of the style)."]);
    }

    #[test]
    fn a_large_scene_stays_short() {
        let mut s = film(&(1..=5000).map(|i| (i, i as f32)).collect::<Vec<_>>());
        s.length = 5000;
        assert!(scene(&s).contains("keys 1 (linear) 2 (linear) 3 (linear) 4 (linear) 5 (linear) … 4,993 more … 4999 (linear) 5000 (linear)   1 shape"), "{}", scene(&s));
        s.layers = (0..200).map(|i| Layer { id: format!("l{i}"), ..s.layers[0].clone() }).collect();
        s.layers[199].keys[6].shapes = vec![Shape { inside: vec![ball(3.0)], ..ball(9.0) }; 100];
        for text in [scene(&s), frame(&s, 7)] { assert!(text.lines().count() < 60, "{text}"); }
        let short = short_frame(&s, 7, false);
        assert_eq!((short.shown, short.total), (50, 399));
        assert!(short_frame(&s, 7, true).text.lines().count() > 399);
    }
}
