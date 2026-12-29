//! What a clip lets each of its instances fill in, and where its shapes go when it is shown at another size.
use crate::format::{Edge, Kind, Scene, Shape, color, hex};
use crate::names;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::borrow::Cow;
use std::collections::{BTreeMap, HashSet};

/// What an instance's settings are, by name.
pub type Values = BTreeMap<String, Value>;

/// Names every clip has already. Code uses a setting's name as a property.
const TAKEN: &[&str] = &["x", "y", "w", "h", "scale", "turn", "alpha", "visible", "frame", "name", "scene", "parent", "play", "stop", "goto", "on", "sound", "start", "update", "set"];

/// What code has as well. Files from before may use these names for a setting, so reading lets them pass and
/// `strobe check` tells.
const LATER: &[&str] = &["depth", "part", "playing", "data", "off", "add", "remove", "touches", "contains", "all", "move", "walk", "toScene", "fromScene", "toFront", "toBack", "to", "from", "wait", "ended", "next", "halt", "tell", "restart", "constructor",
    "onPress", "onRelease", "onOver", "onOut", "onEnd", "onRemove", "onArrive", "onStep"];

/// Whether every clip has something with this name already, for code.
pub fn reserved(name: &str) -> bool { TAKEN.contains(&name) || LATER.contains(&name) }

/// Whether code can use this as a name: a letter or _, then letters, digits and _.
pub fn reachable(name: &str) -> bool {
    name.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_') && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Type { Text, Number, YesNo, Color, Choice,
    /// These three name a file, or nothing.
    Picture, Clip, Sound }

impl Type {
    /// As it is written in the file.
    pub fn word(self) -> &'static str {
        match self { Type::Text => "text", Type::Number => "number", Type::YesNo => "yesno", Type::Color => "color", Type::Choice => "choice", Type::Picture => "picture", Type::Clip => "clip", Type::Sound => "sound" }
    }

    /// Whether a file's name is one for a setting of this type.
    pub(crate) fn names(self, file: &str) -> bool {
        if self == Type::Clip { return names::is_clip(file) }
        let file = file.to_lowercase();
        let ends: &[&str] = match self { Type::Picture => &[".png"], Type::Sound => &[".wav", ".mp3", ".ogg", ".flac"], _ => &[] };
        ends.iter().any(|e| file.ends_with(e))
    }
}

/// Something each instance of a clip can fill in for itself.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Setting {
    pub name: String,
    #[serde(rename = "type")]
    pub kind: Type,
    /// What it is when an instance sets nothing.
    pub value: Value,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max: Option<f64>,
    /// What a choice can be.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub options: Vec<String>,
}

impl Setting {
    /// Whether it can have this value.
    pub fn takes(&self, v: &Value) -> bool {
        match self.kind {
            Type::Text => v.is_string(),
            Type::Number => v.as_f64().is_some_and(|n| self.min.is_none_or(|m| n >= m) && self.max.is_none_or(|m| n <= m)),
            Type::YesNo => v.is_boolean(),
            Type::Color => v.as_str().and_then(color).is_some(),
            Type::Choice => v.as_str().is_some_and(|v| self.options.iter().any(|o| o == v)),
            Type::Picture | Type::Clip | Type::Sound => v.is_null() || v.as_str().is_some_and(|f| self.kind.names(f)),
        }
    }

    /// What it can have, in words.
    pub fn wants(&self) -> String {
        match self.kind {
            Type::Text => "text".into(),
            Type::Number => match (self.min, self.max) {
                (Some(a), Some(b)) => format!("a number from {a} to {b}"),
                (Some(a), None) => format!("a number of at least {a}"),
                (None, Some(b)) => format!("a number of at most {b}"),
                _ => "a number".into(),
            },
            Type::YesNo => "true or false".into(),
            Type::Color => "a colour like #ff8800".into(),
            Type::Choice => format!("one of: {}", self.options.join(", ")),
            Type::Picture => "a .png file or null".into(),
            Type::Clip => "a .clip.yaml file or null".into(),
            Type::Sound => "a .wav, .mp3, .ogg or .flac file, or null".into(),
        }
    }
}

/// Finds mistakes in the settings a clip lists.
pub(crate) fn check(settings: &[Setting]) -> Result<(), String> {
    let mut names = HashSet::new();
    for s in settings {
        let bad = |what: String| Err(format!("setting \"{}\": {what}", s.name));
        if !s.name.starts_with(|c: char| c.is_ascii_alphabetic()) || !s.name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') { return bad("a name starts with a letter and holds only letters, digits and _".into()) }
        if TAKEN.contains(&s.name.as_str()) { return bad("every clip has something with that name already. Choose another name".into()) }
        if !names.insert(&s.name) { return bad("two settings have this name".into()) }
        if s.kind != Type::Number && (s.min.is_some() || s.max.is_some()) { return bad("only a number has min and max".into()) }
        if let (Some(a), Some(b)) = (s.min, s.max) && a > b { return bad("min is above max".into()) }
        if s.kind == Type::Choice && s.options.is_empty() { return bad("a choice needs at least one of its options".into()) }
        if s.kind != Type::Choice && !s.options.is_empty() { return bad("only a choice has options".into()) }
        if !s.takes(&s.value) { return bad(format!("its value is {}, and it has to be {}", s.value, s.wants())) }
    }
    Ok(())
}

/// Finds mistakes in what a shape is tied to, given the settings of the file it is in.
pub(crate) fn check_ties(s: &Shape, settings: &[Setting]) -> Result<(), String> {
    if s.kind != Kind::Clip && !s.set.is_empty() { return Err("only an instance of a clip has \"set\"".into()) }
    for (part, name) in &s.tie {
        let (name, option) = match name.split_once('=').filter(|_| part == "show") { Some((n, o)) => (n, Some(o)), None => (name.as_str(), None) };
        let plain = matches!(s.kind, Kind::Rect | Kind::Ellipse | Kind::Path | Kind::Text);
        let wants: &[Type] = match part.as_str() {
            "fill" | "stroke" if plain => &[Type::Color],
            "fill" | "stroke" => return Err(format!("it has no {part} to tie")),
            "opacity" => &[Type::Number],
            "show" if option.is_some() => &[Type::Choice],
            "show" => &[Type::YesNo],
            "src" if s.kind == Kind::Pixels => &[Type::Picture],
            "src" if s.kind == Kind::Clip => &[Type::Clip],
            "src" => return Err("only the src of pixels and clips can be tied".into()),
            p if p.strip_prefix("set.").is_some_and(|n| !n.is_empty()) => if s.kind == Kind::Clip { &[] } else { return Err(format!("only an instance of a clip can tie \"{p}\"")) },
            p => return Err(format!("\"{p}\" cannot be tied. What can: fill, stroke, opacity, show, src and set.<name>")),
        };
        let Some(to) = settings.iter().find(|o| o.name == name) else { return Err(format!("{part} is tied to \"{name}\", and this file has no such setting")) };
        if part == "show" && option.is_none() && to.kind == Type::Choice { return Err(format!("show is tied to the choice \"{name}\": say which option, such as \"{name}={}\"", to.options.first().map_or("", String::as_str))) }
        if !wants.is_empty() && !wants.contains(&to.kind) { return Err(format!("{part} is tied to \"{name}\", which is a {} and not a {}", to.kind.word(), wants[0].word())) }
        if let Some(o) = option && !to.options.iter().any(|p| p == o) { return Err(format!("show is tied to \"{name}={o}\", and \"{name}\" is {}", to.wants())) }
    }
    Ok(())
}

/// What a clip's settings are for one instance: the clip's own values, then the instance's set, then what is
/// passed on from the clip around it. A value of the wrong type or an unknown name is ignored.
pub fn values(clip: &Scene, instance: &Shape, around: &Values) -> Values {
    clip.settings.iter().map(|s| {
        let passed = if instance.tie.is_empty() { None } else { instance.tie.get(&format!("set.{}", s.name)).and_then(|n| around.get(n)) };
        let v = passed.filter(|v| s.takes(v)).or_else(|| instance.set.get(&s.name).filter(|v| s.takes(v))).unwrap_or(&s.value);
        (s.name.clone(), v.clone())
    }).collect()
}

/// The settings of a scene or clip that nothing holds: what is given for them, where it fits, and else its own values.
pub fn of(scene: &Scene, set: &Values) -> Values {
    scene.settings.iter().map(|s| (s.name.clone(), set.get(&s.name).filter(|v| s.takes(v)).unwrap_or(&s.value).clone())).collect()
}

/// Whether a shape's ties let it be seen.
fn seen(s: &Shape, values: &Values) -> bool {
    let shown = match s.tie.get("show") {
        None => true,
        Some(t) => match t.split_once('=') {
            Some((name, option)) => values.get(name).and_then(Value::as_str).is_none_or(|v| v == option),
            None => values.get(t).and_then(Value::as_bool).unwrap_or(true),
        },
    };
    shown && !s.tie.get("src").and_then(|n| values.get(n)).is_some_and(Value::is_null)
}

/// Puts what a shape is tied to in place of its own.
fn fill_in(s: &mut Shape, values: &Values) {
    let text = |part: &str| s.tie.get(part).and_then(|n| values.get(n)).and_then(Value::as_str);
    let tint = |part: &str, own: &Option<String>| {
        let c = color(text(part)?)?;
        // How far it is seen through stays its own, so it can still fade.
        let alpha = own.as_deref().and_then(color).map_or(c[3], |o| o[3]);
        Some(hex([c[0], c[1], c[2], alpha]))
    };
    let (fill, stroke, src) = (tint("fill", &s.fill), tint("stroke", &s.stroke), text("src").map(str::to_owned));
    if fill.is_some() { s.fill = fill; }
    if stroke.is_some() { s.stroke = stroke; }
    if src.is_some() { s.src = src; }
    if let Some(n) = s.tie.get("opacity").and_then(|n| values.get(n)).and_then(Value::as_f64) { s.opacity *= n.clamp(0.0, 1.0) as f32; }
}

/// The shape with its ties filled in. None when it is not to be seen. What is inside it keeps its own ties.
pub fn tied<'a>(s: &'a Shape, values: &Values) -> Option<Cow<'a, Shape>> {
    if s.tie.is_empty() || values.is_empty() { return Some(Cow::Borrowed(s)) }
    if !seen(s, values) { return None }
    if !["fill", "stroke", "opacity", "src"].iter().any(|p| s.tie.contains_key(*p)) { return Some(Cow::Borrowed(s)) }
    let mut s = s.clone();
    fill_in(&mut s, values);
    Some(Cow::Owned(s))
}

/// The same for a shape that is ours already, so nothing is copied.
pub(crate) fn tie(mut s: Shape, values: &Values) -> Option<Shape> {
    if s.tie.is_empty() || values.is_empty() { return Some(s) }
    if !seen(&s, values) { return None }
    fill_in(&mut s, values);
    Some(s)
}

/// Where a pinned shape goes when its clip is shown at another size.
pub fn pinned(s: &Shape, from: [f32; 2], to: [f32; 2]) -> Shape {
    let mut s = s.clone();
    pin(&mut s, from, to);
    s
}

pub(crate) fn pin(s: &mut Shape, from: [f32; 2], to: [f32; 2]) {
    let side = |at: f32, long: f32, i: usize, [start, end]: [Edge; 2]| {
        let more = to[i] - from[i];
        match (s.pin.contains(&start), s.pin.contains(&end)) {
            (true, true) => (at, (long + more).max(0.0)),
            (true, false) => (at, long),
            (false, true) => (at + more, long),
            (false, false) => ((at + long / 2.0) * to[i] / from[i].max(1e-6) - long / 2.0, long),
        }
    };
    let ((x, w), (y, h)) = (side(s.x, s.w, 0, [Edge::Left, Edge::Right]), side(s.y, s.h, 1, [Edge::Top, Edge::Bottom]));
    s.set_box(x, y, w, h);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::format::{Ease, find};
    use crate::play::{self, Now, Place};
    use crate::tween::shapes_at;
    use crate::{Library, Painter};
    use serde_json::json;
    use std::sync::Arc;

    const BUTTON: &str = r##"{
"strobe": 1, "name": "Button", "size": [200, 60], "fps": 24, "length": 3, "resize": "pins",
"labels": [{"at":1,"name":"up"},{"at":2,"name":"over"},{"at":3,"name":"down"}],
"settings": [
  {"name":"label","type":"text","value":"Button"},
  {"name":"color","type":"color","value":"#ffcf3f"},
  {"name":"strength","type":"number","value":1,"min":0.0,"max":1.0},
  {"name":"badge","type":"yesno","value":false},
  {"name":"mood","type":"choice","value":"calm","options":["calm","angry"]},
  {"name":"icon","type":"clip","value":null}],
"layers": [
{"id": "layer-1", "name": "Layer 1", "keys": [
  {"at": 1, "shapes": [
    {"id":"back","kind":"rect","x":0.0,"y":0.0,"w":200.0,"h":60.0,"fill":"#ffcf3f","tie":{"fill":"color","opacity":"strength"},"pin":["left","right","top","bottom"]},
    {"id":"icon","kind":"clip","x":10.0,"y":10.0,"w":40.0,"h":40.0,"src":"library/Star.clip.json","tie":{"src":"icon"},"pin":["left"]},
    {"id":"dot","kind":"ellipse","x":184.0,"y":-6.0,"w":22.0,"h":22.0,"fill":"#ef4444","tie":{"show":"badge"},"pin":["right","top"]},
    {"id":"brows","kind":"path","x":90.0,"y":20.0,"w":20.0,"h":6.0,"stroke":"#1f2430","points":[[0.0,0.0],[10.0,6.0],[20.0,0.0]],"tie":{"show":"mood=angry"}}]},
  {"at": 2, "shapes": [
    {"id":"back","kind":"rect","x":0.0,"y":0.0,"w":200.0,"h":60.0,"fill":"#ffffff80","tie":{"fill":"color"},"pin":["left","right","top","bottom"]}]},
  {"at": 3, "shapes": [
    {"id":"back","kind":"rect","x":0.0,"y":4.0,"w":200.0,"h":56.0,"fill":"#000000","tie":{"fill":"color"},"pin":["left","right","top","bottom"]}]}]}
]}
"##;
    const PLAY: &str = r##"{"id":"shape-9","kind":"clip","name":"playButton","x":540.0,"y":600.0,"w":260.0,"h":60.0,"src":"library/Button.clip.json","set":{"color":"#22c55e","icon":"library/Play.clip.json"}}"##;
    const OK: &str = r##"{"id":"ok","kind":"clip","x":20.0,"y":200.0,"w":200.0,"h":60.0,"src":"library/Button.clip.json","tie":{"set.color":"color","set.label":"okLabel"}}"##;

    fn shape(text: &str) -> Shape { serde_json::from_str(text).unwrap() }
    fn button() -> Scene { Scene::parse(BUTTON).unwrap() }
    fn part(id: &str) -> Shape { find(&button().layers[0].keys[0].shapes, id).unwrap().clone() }
    fn given(v: Value) -> Values { serde_json::from_value(v).unwrap() }
    fn library(clips: Vec<(&str, Scene)>) -> Library {
        let mut l = Library::default();
        for (n, c) in clips { l.clips.insert(format!("library/{n}.clip.json"), Arc::new(c)); }
        l
    }
    fn dialog() -> Scene {
        let mut d = Scene { size: [400.0, 300.0], background: String::new(), ..Scene::new("Dialog") };
        d.settings = serde_json::from_value(json!([{"name":"okLabel","type":"text","value":"OK"},{"name":"color","type":"color","value":"#0000ff"}])).unwrap();
        d.layers[0].keys[0].shapes = vec![shape(OK)];
        d
    }

    #[test]
    fn settings_survive_a_round_trip() {
        assert_eq!(button().to_text(), BUTTON);
        let mut s = Scene::new("Menu");
        s.layers[0].keys[0].shapes = vec![shape(PLAY)];
        let text = s.to_text();
        assert!(text.contains(PLAY), "{text}");
        assert_eq!(Scene::parse(&text).unwrap(), s);
        for word in ["settings", "resize", "\"tie\"", "\"pin\""] { assert!(!text.contains(word), "{text}"); }
        let text = dialog().to_text();
        assert!(text.contains(OK), "{text}");
        assert_eq!(Scene::parse(&text).unwrap(), dialog());
    }

    #[test]
    fn files_in_settings_are_used() {
        let mut s = Scene::new("Menu");
        s.settings = serde_json::from_value(json!([{"name":"a","type":"picture","value":"library/a.png"},{"name":"b","type":"clip","value":"library/B.clip.json"},{"name":"c","type":"sound","value":"audio/c.wav"},{"name":"d","type":"picture","value":null},{"name":"e","type":"text","value":"e.png"}])).unwrap();
        let mut i = shape(PLAY);
        i.set.extend(given(json!({"face":"library/f.png","hit":"audio/h.mp3","label":"Go"})));
        s.layers[0].keys[0].shapes = vec![Shape { inside: vec![i], ..Shape::new("g", Kind::Group, 0.0, 0.0, 9.0, 9.0) }];
        assert_eq!(s.pictures().collect::<Vec<_>>(), ["library/a.png", "library/f.png"]);
        assert_eq!(s.clips().collect::<Vec<_>>(), ["library/Button.clip.json", "library/B.clip.json", "library/Play.clip.json"]);
        assert_eq!(s.sounds().collect::<Vec<_>>(), ["audio/c.wav", "audio/h.mp3"]);
    }

    #[test]
    fn mistakes_are_explained() {
        for (from, to, says) in [
            (r#""name":"label""#, r#""name":"play""#, "\"play\": every clip has"),
            (r#""name":"label""#, r#""name":"2nd""#, "starts with a letter"),
            (r#""name":"label""#, r#""name":"my-label""#, "starts with a letter"),
            (r#""name":"label""#, r#""name":"color""#, "two settings"),
            (r#""type":"text""#, r#""type":"words""#, "words"),
            (r#""value":1,"#, r#""value":"much","#, "a number from 0 to 1"),
            (r#""value":1,"#, r#""value":2,"#, "a number from 0 to 1"),
            (r#""value":1,"#, "", "value"),
            (r#""min":0.0"#, r#""min":3.0"#, "min is above max"),
            (r#""value":false"#, r#""value":"no""#, "true or false"),
            (r##""value":"#ffcf3f""##, r#""value":"yellow""#, "a colour like"),
            (r#""value":"calm""#, r#""value":"sad""#, "one of: calm, angry"),
            (r#","options":["calm","angry"]"#, "", "at least one of its options"),
            (r#""value":"Button""#, r#""value":"Button","options":["a"]"#, "only a choice"),
            (r#""value":"Button""#, r#""value":"Button","max":3"#, "only a number"),
            (r#""value":null"#, r#""value":"library/a.png""#, ".clip.yaml file"),
            (r#""src":"icon""#, r#""src":"picture""#, "no such setting"),
            (r#""src":"icon""#, r#""src":"color""#, "is a color and not a clip"),
            (r#""show":"badge""#, r#""show":"mood""#, "mood=calm"),
            (r#""show":"badge""#, r#""show":"label""#, "is a text and not a yesno"),
            (r#""show":"badge""#, r#""show":"badge=yes""#, "is a yesno and not a choice"),
            (r#""show":"badge""#, r#""src":"icon""#, "only the src"),
            (r#""show":"badge""#, r#""width":"strength""#, "\"width\" cannot be tied"),
            (r#""show":"badge""#, r#""set.icon":"icon""#, "only an instance"),
            ("mood=angry", "mood=sad", "one of: calm, angry"),
            (r#""tie":{"src":"icon"}"#, r#""tie":{"fill":"color"}"#, "no fill"),
            (r#""tie":{"show":"badge"}"#, r#""set":{"badge":true}"#, "only an instance"),
            (r#""pin":["left"]"#, r#""pin":["middle"]"#, "middle"),
            (r#""resize": "pins""#, r#""resize": "grow""#, "grow"),
        ] {
            assert!(BUTTON.contains(from), "{from}");
            let e = Scene::parse(&BUTTON.replacen(from, to, 1)).unwrap_err();
            assert!(e.contains(says), "{to}: {e}");
        }
    }

    #[test]
    fn values_come_from_the_clip_then_the_instance_then_around_it() {
        let (b, none) = (button(), Values::new());
        let own = values(&b, &Shape { set: Values::new(), ..shape(PLAY) }, &none);
        assert_eq!((own.len(), &own["color"], &own["strength"], &own["icon"]), (6, &json!("#ffcf3f"), &json!(1), &Value::Null));
        let set = values(&b, &shape(PLAY), &none);
        assert_eq!((&set["color"], &set["icon"], &set["label"]), (&json!("#22c55e"), &json!("library/Play.clip.json"), &json!("Button")));
        let ok = Shape { set: given(json!({"color":"#111111"})), ..shape(OK) };
        let passed = values(&b, &ok, &given(json!({"okLabel":"Fine","color":"#222222"})));
        assert_eq!((&passed["color"], &passed["label"]), (&json!("#222222"), &json!("Fine")));
        // What does not fit is as if it were not there.
        assert_eq!(values(&b, &ok, &given(json!({"color":3})))["color"], "#111111");
        let wrong = Shape { set: given(json!({"color":"red","strength":7,"badge":"yes","mood":"sad","icon":"a.png","label":1,"extra":1})), ..shape(PLAY) };
        assert_eq!(values(&b, &wrong, &none), own);
    }

    #[test]
    fn each_tie_does_its_part() {
        let get = |s: &Shape, v: Value| tied(s, &given(v)).map(Cow::into_owned);
        let back = Shape { opacity: 0.5, stroke: Some("#00000040".into()), ..part("back") };
        let both = Shape { tie: [("fill", "color"), ("stroke", "color"), ("opacity", "strength")].map(|(a, b)| (a.into(), b.into())).into(), ..back.clone() };
        let s = get(&both, json!({"color":"#22c55e","strength":0.5})).unwrap();
        assert_eq!((s.fill.as_deref(), s.stroke.as_deref(), s.opacity), (Some("#22c55e"), Some("#22c55e40"), 0.25));
        assert_eq!(get(&Shape { fill: None, ..both }, json!({"color":"#22c55e80"})).unwrap().fill.as_deref(), Some("#22c55e80"));
        for (v, seen) in [(json!({"badge":true}), true), (json!({"badge":false}), false)] { assert_eq!(get(&part("dot"), v).is_some(), seen); }
        for (v, seen) in [(json!({"mood":"angry"}), true), (json!({"mood":"calm"}), false)] { assert_eq!(get(&part("brows"), v).is_some(), seen); }
        assert_eq!(get(&part("icon"), json!({"icon":"library/Play.clip.json"})).unwrap().src.as_deref(), Some("library/Play.clip.json"));
        assert_eq!(get(&part("icon"), json!({"icon":null})), None);
        let face = Shape { src: Some("a.png".into()), tie: [("src".into(), "face".into())].into(), ..Shape::new("f", Kind::Pixels, 0.0, 0.0, 9.0, 9.0) };
        assert_eq!(get(&face, json!({"face":"b.png"})).unwrap().src.as_deref(), Some("b.png"));
        assert_eq!(get(&face, json!({"face":null})), None);
        // Without a tie, without settings and with nothing to change, nothing is copied.
        let plain = Shape { tie: Default::default(), ..back.clone() };
        for (s, v) in [(&plain, json!({"color":"#22c55e"})), (&back, json!({})), (&part("dot"), json!({"badge":true})), (&shape(OK), json!({"color":"#22c55e"}))] { assert!(matches!(tied(s, &given(v)), Some(Cow::Borrowed(_)))); }
    }

    #[test]
    fn every_frame_shows_the_colour_of_the_instance() {
        let l = library(vec![("Button", button())]);
        for (first, want) in [(1, "#22c55e"), (2, "#22c55e80"), (3, "#22c55e")] {
            let s = Shape { first, play: crate::Play::Hold, ..shape(PLAY) };
            let o = play::open(&s, &l, Place::LOOSE, &Values::new()).unwrap();
            assert_eq!(o.shapes[0].0.fill.as_deref(), Some(want), "frame {first}");
        }
    }

    #[test]
    fn a_tie_wins_over_a_tween() {
        let mut b = button();
        b.layers[0].keys[0].tween = Some(Ease::Linear);
        b.layers[0].keys[1].at = 3;
        b.layers[0].keys.pop();
        // The end is another kind of shape, so it is morphed.
        for kind in [Kind::Rect, Kind::Ellipse] {
            b.layers[0].keys[1].shapes[0].kind = kind;
            b.layers[0].keys[1].shapes[0].tie.clear();
            let s = shapes_at(&b.layers[0], 2).remove(0);
            assert_eq!((s.tie.len(), s.pin.len()), (2, 4));
            // Halfway from opaque to half seen through.
            assert_eq!(tied(&s, &given(json!({"color":"#22c55e"}))).unwrap().fill.as_deref(), Some("#22c55ec0"));
        }
    }

    #[test]
    fn pinned_shapes_keep_their_distance() {
        let at = |id: &str, to| { let s = pinned(&part(id), [200.0, 60.0], to); [s.x, s.y, s.w, s.h] };
        assert_eq!(at("back", [260.0, 60.0]), [0.0, 0.0, 260.0, 60.0]);
        assert_eq!(at("icon", [260.0, 60.0]), [10.0, 10.0, 40.0, 40.0]);
        assert_eq!(at("dot", [260.0, 60.0]), [244.0, -6.0, 22.0, 22.0]);
        let [x, _, w, _] = at("brows", [260.0, 60.0]);
        assert_eq!((x + w / 2.0, w), (130.0, 20.0));
        // Upright: the icon is not pinned there, so its middle stays halfway.
        assert_eq!(at("icon", [200.0, 100.0]), [10.0, 30.0, 40.0, 40.0]);
        assert_eq!(at("dot", [200.0, 100.0])[1], -6.0);
        let inset = Shape { x: 10.0, w: 180.0, ..part("back") };
        assert_eq!(pinned(&inset, [200.0, 60.0], [5.0, 60.0]).w, 0.0);
        // Points and what is inside go along.
        let path = Shape { pin: vec![Edge::Left, Edge::Right], ..part("brows") };
        assert_eq!(pinned(&path, [200.0, 60.0], [220.0, 60.0]).points[2], [40.0, 0.0]);
    }

    #[test]
    fn only_a_clip_with_pins_is_laid_out_again() {
        let mut b = button();
        let l = library(vec![("Button", b.clone())]);
        let open = |l: &Library| { let o = play::open(&shape(PLAY), l, Place::LOOSE, &Values::new()).unwrap(); (o.size, o.shapes[0].0.w) };
        assert_eq!(open(&l), ([260.0, 60.0], 260.0));
        b.resize = Default::default();
        assert_eq!(open(&library(vec![("Button", b)])), ([200.0, 60.0], 200.0));
    }

    #[test]
    fn a_dialog_passes_its_settings_to_its_button() {
        let l = library(vec![("Button", button()), ("Dialog", dialog())]);
        let d = Shape { src: Some("library/Dialog.clip.json".into()), set: given(json!({"okLabel":"Fine","color":"#00ff00"})), ..Shape::new("d", Kind::Clip, 0.0, 0.0, 400.0, 300.0) };
        let outer = play::open(&d, &l, Place::LOOSE, &Values::new()).unwrap();
        let (ok, place) = &outer.shapes[0];
        let inner = play::open(ok, &l, *place, &outer.values).unwrap();
        assert_eq!((&inner.values["label"], inner.shapes[0].0.fill.as_deref()), (&json!("Fine"), Some("#00ff00")));
        // The painter does the same, and has no settings left when it is done.
        let mut p = Painter::new();
        p.begin([0.0, 0.0], 1.0);
        p.shape(&d, &l);
        p.shape(&Shape { set: Values::new(), y: 400.0, ..shape(PLAY) }, &l);
        let colors: Vec<_> = p.mesh.vertices.iter().map(|v| hex(v.color)).collect();
        assert!(colors.iter().any(|c| c == "#00ff00") && colors.iter().any(|c| c == "#ffcf3f") && colors.iter().all(|c| c == "#00ff00" || c == "#ffcf3f"), "{colors:?}");
    }

    #[test]
    fn ties_inside_a_group_hold_too() {
        let mut b = button();
        let shapes = std::mem::take(&mut b.layers[0].keys[0].shapes);
        b.layers[0].keys[0].shapes = vec![Shape { inside: shapes, ..Shape::new("g", Kind::Group, 0.0, 0.0, 200.0, 60.0) }];
        let mut p = Painter::new();
        p.begin([0.0, 0.0], 1.0);
        p.shape(&shape(PLAY), &library(vec![("Button", b)]));
        // Only the back: no badge, no brows, and the icon has no file.
        assert!(p.mesh.vertices.len() == 4 && p.mesh.vertices.iter().all(|v| hex(v.color) == "#22c55e"));
    }

    #[test]
    fn a_clip_in_a_slot_plays_on() {
        let mut blink = Scene { length: 4, background: String::new(), ..Scene::new("Play") };
        blink.layers[0].keys[0].shapes = vec![Shape::new("s", Kind::Rect, 0.0, 0.0, 9.0, 9.0)];
        let mut long = Scene { labels: vec![], length: 40, ..button() };
        long.layers[0].keys.truncate(1);
        let l = library(vec![("Button", long), ("Play", blink)]);
        let mut scene = Scene::new("Menu");
        scene.layers[0].keys[0].shapes = vec![shape(PLAY)];
        let frame = |n: u32| {
            let shown = play::shown(&scene, Now { frame: n, passed: n - 1, fps: 24.0 }, 0, scene.size, &Values::new());
            let o = play::open(&shown[0].0, &l, shown[0].1, &Values::new()).unwrap();
            let (icon, place) = o.shapes.iter().find(|(s, _)| s.id == "icon").unwrap();
            play::open(icon, &l, *place, &o.values).unwrap().shapes[0].1.now.frame
        };
        assert_eq!([1, 2, 3, 4, 5].map(frame), [1, 2, 3, 4, 1]);
    }
}
