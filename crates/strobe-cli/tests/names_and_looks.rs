//! Names that are proven or written into a list, and clips whose frames are a choice. All files are made here.
use std::collections::BTreeSet;
use std::io::{Cursor, Write};
use std::path::PathBuf;
use std::process::{Command, Output};
use strobe_core::{Project, project::library};
use strobe_player::{Kind, Library, Scene, Shape, Values, play::{self, Now, Place}};
use swf::avm1::{types::{Action, Value}, write::Writer};
use swf::{Color, FillStyle, Fixed8, Fixed16, Matrix, PlaceObject, PlaceObjectAction, Point, PointDelta, Rectangle, ShapeRecord, ShapeStyles, SwfStr, Tag, Twips};

type Tags = Vec<Tag<'static>>;

// --- The .swf -------------------------------------------------------------------------

fn tw(n: f64) -> Twips { Twips::from_pixels(n) }
fn bounds(b: [f64; 4]) -> Rectangle<Twips> { Rectangle { x_min: tw(b[0]), y_min: tw(b[1]), x_max: tw(b[0] + b[2]), y_max: tw(b[1] + b[3]) } }
/// A drawing of its own colour and size.
fn rect(id: u16) -> Tag<'static> {
    let b = [0.0, 0.0, 10.0 + id as f64 % 30.0, 20.0];
    let line = |dx: f64, dy: f64| ShapeRecord::StraightEdge { delta: PointDelta::new(tw(dx), tw(dy)) };
    let edges = vec![ShapeRecord::StyleChange(Box::new(swf::StyleChangeData { move_to: Some(Point::new(tw(0.0), tw(0.0))), fill_style_0: None, fill_style_1: Some(1), line_style: None, new_styles: None })), line(b[2], 0.0), line(0.0, 20.0), line(-b[2], 0.0), line(0.0, -20.0)];
    let fill = FillStyle::Color(Color::from_rgb(0x3060C0u32.wrapping_mul(id as u32) & 0xFFFFFF, 255));
    Tag::DefineShape(Box::new(swf::Shape { version: 3, id, shape_bounds: bounds(b), edge_bounds: bounds(b), flags: swf::ShapeFlag::empty(), styles: ShapeStyles { fill_styles: vec![fill], line_styles: vec![] }, shape: edges }))
}
fn sprite(id: u16, tags: Tags) -> Tag<'static> { Tag::DefineSprite(swf::Sprite { id, num_frames: tags.iter().filter(|t| matches!(t, Tag::ShowFrame)).count() as u16, tags }) }
fn put(action: PlaceObjectAction, depth: u16, x: f64, name: &'static str) -> Tag<'static> {
    let one = Fixed16::from_f64(1.0);
    Tag::PlaceObject(Box::new(PlaceObject { version: 2, action, depth, matrix: Some(Matrix { a: one, b: Fixed16::ZERO, c: Fixed16::ZERO, d: one, tx: tw(x), ty: tw(0.0) }), color_transform: None, ratio: None, name: (!name.is_empty()).then(|| SwfStr::from_utf8_str(name)), clip_depth: None, class_name: None, filters: None, background_color: None, blend_mode: None, clip_actions: None, has_image: false, is_bitmap_cached: None, is_visible: None, amf_data: None }))
}
fn place(id: u16, depth: u16, x: f64, name: &'static str) -> Tag<'static> { put(PlaceObjectAction::Place(id), depth, x, name) }
fn shift(depth: u16, x: f64) -> Tag<'static> { put(PlaceObjectAction::Modify, depth, x, "") }
fn gone(depth: u16) -> Tag<'static> { Tag::RemoveObject(swf::RemoveObject { depth, character_id: None }) }
const SHOW: Tag<'static> = Tag::ShowFrame;
fn label(n: &'static str) -> Tag<'static> { Tag::FrameLabel(swf::FrameLabel { label: SwfStr::from_utf8_str(n), is_anchor: false }) }
fn exports(all: &[(u16, &'static str)]) -> Tag<'static> { Tag::ExportAssets(all.iter().map(|(id, n)| swf::ExportedAsset { id: *id, name: SwfStr::from_utf8_str(n) }).collect()) }
/// A script with these words in it, half of them from a list at its beginning, as Flash does it.
fn says(words: &[&'static str]) -> Tag<'static> {
    let mut b = vec![];
    let mut w = Writer::new(&mut b);
    let all: Vec<&SwfStr> = words.iter().map(|w| SwfStr::from_utf8_str(w)).collect();
    w.write_action(&Action::StopSounds).unwrap();
    w.write_constant_pool(&all).unwrap();
    for (i, s) in all.iter().enumerate() { w.write_push(&[if i % 2 == 0 { Value::ConstantPool(i as u16) } else { Value::Str(s) }]).unwrap(); }
    w.write_action(&Action::End).unwrap();
    Tag::DoAction(b.leak())
}
fn stop() -> Tag<'static> { let mut b = vec![]; let mut w = Writer::new(&mut b); w.write_action(&Action::Stop).unwrap(); w.write_action(&Action::End).unwrap(); Tag::DoAction(b.leak()) }
fn movie(tags: &[Tag]) -> Vec<u8> {
    let head = swf::Header { compression: swf::Compression::None, version: 8, stage_size: bounds([0.0, 0.0, 550.0, 400.0]), frame_rate: Fixed8::from_f32(24.0), num_frames: 1 };
    let mut out = vec![];
    swf::write_swf(&head, tags, &mut out).unwrap();
    out
}

// --- The .fla -------------------------------------------------------------------------

fn string(s: &str) -> Vec<u8> {
    let letters: Vec<u16> = s.encode_utf16().collect();
    let mut b = vec![0xFF, 0xFE, 0xFF];
    if letters.len() < 255 { b.push(letters.len() as u8) } else { b.push(0xFF); b.extend((letters.len() as u16).to_le_bytes()); }
    b.extend(letters.iter().flat_map(|l| l.to_le_bytes()));
    b
}
/// A key: how long it is, its script, and the symbols on it with where they stand and their names.
struct K(u16, &'static str, Vec<(u16, f64, &'static str)>);
struct S { number: u16, name: &'static str, export: &'static str, layers: Vec<Vec<K>>, texts: Vec<&'static str> }
fn symbol(number: u16, name: &'static str, export: &'static str, layers: Vec<Vec<K>>, texts: &[&'static str]) -> S { S { number, name, export, layers, texts: texts.to_vec() } }
/// One with a script and some words, and nothing that can be placed.
fn wordy(number: u16, name: &'static str, script: &'static str, texts: &[&'static str]) -> S { symbol(number, name, "", vec![vec![K(1, script, vec![])]], texts) }

fn stream(s: &S) -> Vec<u8> {
    let mut b = vec![3, 0x80, 5, 0];
    for (n, l) in s.layers.iter().enumerate() {
        for K(long, script, parts) in l {
            for (id, x, name) in parts {
                let x = ((x * 20.0) as i32).to_le_bytes();
                b.extend([&x[..], &[0; 4], &[0, 0, 0x16]].concat());
                for n in [65536i32, 0, 0, 65536] { b.extend(n.to_le_bytes()); }
                b.extend([&x[..], &[0; 4], &[0, 0, 2, 0, 1]].concat());
                for n in [256i16, 0, 256, 0, 256, 0, 256, 0] { b.extend(n.to_le_bytes()); }
                b.extend([4, 9, 8, 7, 6, 5, 4, 3]);
                b.extend(string(""));
                b.extend(id.to_le_bytes());
                b.extend([0; 111]);
                b.extend([8, 5, 0, 0, 0, 1, 0, 0, 0, 1, 2, 3, 4, 0, 0, 0, 0, 0, 0, 0, 0]);
                b.extend([string(""), string(name)].concat());
            }
            b.push(0x1D);
            b.extend(long.to_le_bytes());
            b.extend([0, 1, 0, 0, 0, 0, 0, 0, 1, 9, 9, 9, 9, 9, 9, 0xFF, 0xFF, 0xFF, 0x3F, 0xFF, 0xFF]);
            b.extend(string(""));
            b.extend([5, 0, 0, 0, 1, 0, 0, 0, 1, 2, 3, 4, 0, 0, 0, 0, 0, 0, 0, 0]);
            b.extend(string(script));
            b.extend([0; 20]);
            b.extend(string(""));
        }
        b.extend([0, 0, 0, 0x80, 0, 0, 0, 0x80, 0, 0, 0x0D]);
        b.extend(string(&format!("layer {n}")));
    }
    for t in &s.texts { b.extend([3, 1]); b.extend(string(t)); }
    b
}
fn fla(symbols: &[S]) -> Vec<u8> {
    let mut f = cfb::CompoundFile::create(Cursor::new(vec![])).unwrap();
    let mut list = vec![3, 0x80, 5, 0];
    for s in symbols {
        let name = format!("S {} 1230000000", s.number);
        list.push(name.len() as u8);
        list.extend(name.encode_utf16().flat_map(|l| l.to_le_bytes()));
        list.extend([&[1, 0][..], &string(s.name), &[1, 0], &string(s.export), &[1, 0]].concat());
        f.create_stream(&name).unwrap().write_all(&stream(s)).unwrap();
    }
    f.create_stream("Contents").unwrap().write_all(&list).unwrap();
    f.flush().unwrap();
    f.into_inner().into_inner()
}

// --- Bringing it in -------------------------------------------------------------------

struct Got { dir: PathBuf, says: String }
impl Drop for Got { fn drop(&mut self) { if !std::thread::panicking() && std::env::var("STROBE_KEEP").is_err() { let _ = std::fs::remove_dir_all(&self.dir); } } }
fn strobe(args: &[&str]) -> Output { Command::new(env!("CARGO_BIN_EXE_strobe")).args(args).output().unwrap() }
fn text(b: &[u8]) -> String { String::from_utf8_lossy(b).into_owned() }

/// `old` is a .fla, and `code` a script in a folder of its own.
fn import(name: &str, tags: &[Tag], old: Option<&[S]>, code: &str) -> Got {
    let dir = std::env::temp_dir().join(format!("strobe-names-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("code/units")).unwrap();
    let at = |n: &str| dir.join(n).to_str().unwrap().to_owned();
    std::fs::write(at("a.swf"), movie(tags)).unwrap();
    if !code.is_empty() { std::fs::write(at("code/units/Unit.as"), code).unwrap(); }
    let (swf, made, folder, old_file) = (at("a.swf"), at("made"), at("code"), at("a.fla"));
    let mut args = match old { Some(s) => { std::fs::write(&old_file, fla(s)).unwrap(); vec!["import-fla", &old_file, &made, "--swf", &swf] } None => vec!["import-swf", &swf, &made, "--game"] };
    if !code.is_empty() { args.extend(["--as", &folder]); }
    let r = strobe(&args);
    assert_eq!(r.status.code(), Some(0), "{}", text(&r.stderr));
    let g = Got { dir, says: text(&r.stdout) };
    g.fine();
    g
}

impl Got {
    fn made(&self) -> String { self.dir.join("made").to_str().unwrap().to_owned() }
    fn fine(&self) { let c = strobe(&["check", &self.made()]); assert_eq!((c.status.code(), text(&c.stdout)), (Some(0), String::new())); }
    fn read(&self, path: &str) -> String { std::fs::read_to_string(self.dir.join("made").join(path)).unwrap_or_else(|e| panic!("{path}: {e}")) }
    fn write(&self, path: &str, text: &str) { std::fs::write(self.dir.join("made").join(path), text).unwrap(); }
    fn has(&self, path: &str) -> bool { self.dir.join("made").join(path).exists() }
    fn clip(&self, name: &str) -> Scene { strobe_core::scene_text::read("a.scene.yaml", &self.read(&format!("library/{name}.clip.yaml"))).unwrap() }
    /// A line of a list, by how it begins.
    fn row(&self, list: &str, start: &str) -> Vec<String> {
        let text = self.read(&format!("references/flash/{list}.csv"));
        let line = text.lines().find(|l| l.starts_with(&format!("{start},"))).unwrap_or_else(|| panic!("{start} is not in {text}"));
        let (mut out, mut inside) = (vec![String::new()], false);
        for c in line.chars() { match c { '"' => inside = !inside, ',' if !inside => out.push(String::new()), c => out.last_mut().unwrap().push(c) } }
        out
    }
    /// Writes into a cell of a list, as a person would.
    fn fill(&self, list: &str, start: &str, column: usize, to: &str) {
        let path = format!("references/flash/{list}.csv");
        let mut row = self.row(list, start);
        row[column] = to.into();
        let new = row.iter().map(|c| if c.contains(',') { format!("\"{c}\"") } else { c.clone() }).collect::<Vec<_>>().join(",");
        let text: String = self.read(&path).lines().map(|l| if l.starts_with(&format!("{start},")) { format!("{new}\n") } else { format!("{l}\n") }).collect();
        self.write(&path, &text);
    }
    fn again(&self) -> String {
        let r = strobe(&["import-swf", "--again", &self.made()]);
        assert_eq!(r.status.code(), Some(0), "{}", text(&r.stderr));
        self.fine();
        // A second time there is nothing to do, and nothing is touched.
        let was = self.all();
        let second = strobe(&["import-fla", "--again", &self.made()]);
        assert!(text(&second.stdout).contains("Nothing was changed"), "{}{}", text(&second.stdout), text(&second.stderr));
        assert!(self.all() == was);
        text(&r.stdout)
    }
    fn refused(&self) -> String {
        let was = self.all();
        let r = strobe(&["import-swf", "--again", &self.made()]);
        assert_eq!(r.status.code(), Some(1), "{}", text(&r.stdout));
        assert!(self.all() == was, "something was changed");
        text(&r.stderr)
    }
    /// Every file, with what is in it.
    fn all(&self) -> Vec<(String, Vec<u8>, std::time::SystemTime)> {
        let p = Project::open(&self.made()).unwrap();
        p.files().into_iter().map(|f| { let at = p.root().join(&f.path); (f.path, std::fs::read(&at).unwrap(), std::fs::metadata(&at).unwrap().modified().unwrap()) }).collect()
    }
    /// Which drawings can be seen in a clip on a frame, with these settings.
    fn sees(&self, clip: &str, frame: u32, set: &[(&str, &str)]) -> Vec<String> {
        let p = Project::open(&self.made()).unwrap();
        let mut s = Shape { src: Some(format!("library/{clip}.clip.yaml")), first: frame, play: strobe_player::Play::Hold, ..Shape::new("me", Kind::Clip, 0.0, 0.0, 100.0, 100.0) };
        s.set = set.iter().map(|(a, b)| (a.to_string(), (*b).into())).collect();
        let mut scene = Scene::new("Test");
        scene.layers[0].keys[0].shapes = vec![s.clone()];
        let (l, wrong) = library(&p, &scene);
        assert!(wrong.is_empty(), "{wrong:?}");
        let mut out = vec![];
        go(&s, &l, Place { now: Now { frame: 1, passed: 0, fps: 24.0 }, layer: None, deep: 0 }, &Values::new(), &mut out);
        out
    }
}
fn go(s: &Shape, l: &Library, place: Place, around: &Values, out: &mut Vec<String>) {
    let Some(s) = strobe_player::settings::tied(s, around) else { return };
    match s.kind {
        Kind::Art => out.push(s.src.as_deref().unwrap().trim_start_matches("art/").trim_end_matches(".svg").into()),
        Kind::Clip => { let o = play::open(&s, l, place, around).unwrap(); for (i, p) in &o.shapes { go(i, l, *p, &o.values, out); } }
        _ => for i in &s.inside { go(i, l, place, around, out); },
    }
}
fn options(s: &Scene, name: &str) -> Vec<String> { s.settings.iter().find(|o| o.name == name).unwrap_or_else(|| panic!("{} has no {name}", s.name)).options.clone() }

// --- Names ----------------------------------------------------------------------------

#[test]
fn where_things_stand_names_them_all() {
    // Two movements with the same parts, seen from the front and from the back. Only the soldier is exported.
    let walk = |far: f64| vec![vec![K(2, "", vec![(11, far, "")])], vec![K(1, "", vec![(12, 30.0, "")]), K(1, "", vec![(12, 40.0 + far, "")])]];
    let bake = |far: f64| vec![place(11, 1, far, ""), place(12, 2, 30.0, ""), SHOW, shift(2, 40.0 + far), SHOW];
    let old = [
        // Both arms have the same name, and words that say the other way round are not listened to.
        symbol(11, "arm", "", vec![vec![K(1, "", vec![])]], &[]), symbol(12, "arm", "", vec![vec![K(1, "", vec![])]], &[]),
        wordy(13, "decoy", "alpha.beta(\"gamma\", delta, epsilon, zeta);", &[]),
        symbol(20, "walk_front", "", walk(1.0), &[]), symbol(21, "walk_back", "", walk(9.0), &[]),
        symbol(50, "soldier", "Soldier", vec![vec![K(1, "", vec![(20, 0.0, "")]), K(1, "", vec![(21, 5.0, "")])]], &[]),
    ];
    let words = says(&["alpha", "beta", "gamma", "delta", "epsilon", "zeta"]);
    let tags = [rect(1), rect(2), sprite(11, vec![place(1, 1, 0.0, ""), words, SHOW]), sprite(12, vec![place(2, 1, 0.0, ""), SHOW]), sprite(20, bake(1.0)), sprite(21, bake(9.0)),
        sprite(50, vec![place(20, 1, 0.0, ""), SHOW, gone(1), place(21, 1, 5.0, ""), SHOW]), exports(&[(50, "Soldier")]), SHOW];
    let g = import("placing", &tags, Some(&old), "");
    for (id, name) in [("11", "arm"), ("12", "arm-12"), ("20", "walk_front"), ("21", "walk_back")] { assert_eq!(g.row("names", id)[..4], [id.to_owned(), format!("library/{name}.clip.yaml"), name.into(), "fla".into()]); }
    assert_eq!(g.row("names", "20")[5], "in soldier, frame 1");
    assert_eq!(g.row("names", "12")[5], "in walk_front, frame 1 to 2");
    assert_eq!(g.row("names", "50")[2..], ["Soldier", "export", "", "exported as Soldier"]);
    assert!(!g.has("references/flash/pictures/names.png"));
    assert!(!g.read("references/flash/scripts/library/decoy.as").contains(", clip"));
}

/// What stands on a frame of the sprite that is number 7, and the symbols it is held against.
fn by_words(name: &str, tags: Tags, symbols: &[S]) -> (Vec<String>, Got) {
    let mut all = vec![rect(1)];
    let mut inside = vec![place(1, 1, 0.0, "")];
    inside.extend(tags);
    inside.push(SHOW);
    all.extend([sprite(7, inside), SHOW]);
    let g = import(name, &all, Some(symbols), "");
    (g.row("names", "7"), g)
}
const SCRIPT: &str = "// speaks\nvar i:Number = 3;\nfunction tell(who:Person) { var line = 1; board.write(\"hello\", colour, i); }\nstop();";
const WORDS: [&str; 6] = ["tell", "board", "write", "hello", "colour", "gotoAndStop"];

#[test]
fn words_prove_a_name_when_they_fit_only_one() {
    let (r, g) = by_words("words", vec![says(&WORDS), label("open")], &[wordy(3, "message", SCRIPT, &["open"]), wordy(4, "other", "elsewhere();", &[])]);
    assert_eq!(r[1..], ["library/message.clip.yaml", "message", "fla", "", "0 names, 1 script; fits only this"]);
    // The script has its clip, in both places.
    assert_eq!(g.row("library", "7")[8], "references/flash/scripts/library/message.as");
    assert!(g.read("references/flash/scripts/library/message.as").starts_with("// Symbol \"message\", clip library/message. 1 script,"));

    // The same twice: neither.
    let (r, g) = by_words("twice", vec![says(&WORDS), label("open")], &[wordy(3, "shoot_front", SCRIPT, &["open"]), wordy(4, "shoot_back", SCRIPT, &["open"])]);
    assert_eq!(r[1..], ["library/Sprite 7.clip.yaml", "", "number", "shoot_front / shoot_back", "0 names, 1 script; fits both"]);
    assert!(g.has("references/flash/pictures/names.png") || g.says.contains("The picture of the clips without a name could not be made"), "{}", g.says);
    assert_eq!(g.row("library", "7")[8], "");

    // Four words are not enough.
    let (r, _) = by_words("four", vec![says(&["a1", "b2", "c3", "d4"])], &[wordy(3, "small", "a1.b2(c3, \"d4\");", &[])]);
    assert_eq!(r[2..], ["", "number", "small", "0 names, 1 script; fits only this, but shares only 4 words"]);

    // One word more on either side, a label that is not there, another number of scripts.
    let more = [&WORDS[..], &["extra"]].concat();
    for (name, tags) in [("more", vec![says(&more)]), ("less", vec![says(&WORDS[..4])]), ("label", vec![says(&WORDS), label("shut")]), ("scripts", vec![says(&WORDS), SHOW, says(&["tell"])])] {
        let (r, _) = by_words(name, tags, &[wordy(3, "message", SCRIPT, &["open"])]);
        assert_eq!(r[2..5], ["", "number", ""], "{name}");
    }
}

#[test]
fn an_exported_name_wins() {
    let old = [wordy(3, "message", SCRIPT, &[])];
    let g = import("exported", &[rect(1), sprite(7, vec![place(1, 1, 0.0, ""), says(&WORDS), SHOW]), exports(&[(7, "ui.Message")]), SHOW], Some(&old), "");
    assert_eq!(g.row("names", "7")[1..], ["library/ui/Message.clip.yaml", "ui/Message", "export", "", "exported as ui.Message"]);
}

fn some_clips() -> Tags {
    let mut t = vec![rect(1)];
    for id in 40..44 { t.push(sprite(id, vec![place(1, 1, id as f64, ""), SHOW])); }
    t.extend([sprite(50, vec![place(40, 1, 0.0, ""), place(41, 2, 0.0, ""), SHOW]), exports(&[(50, "Hero")]), place(50, 1, 0.0, ""), place(40, 2, 9.0, ""), SHOW]);
    t
}

#[test]
fn a_name_in_the_list_is_given_everywhere() {
    let old = [wordy(3, "shoot", "a1();", &[]), wordy(4, "jump", "b2();", &[])];
    let g = import("list", &some_clips(), Some(&old), "");
    // Somebody worked on a file meanwhile.
    let hero = g.read("library/Hero.clip.yaml");
    g.write("library/Hero.clip.yaml", &hero.replace("name: Layer 1", "name: mine # by hand"));
    g.fill("names", "40", 2, "soldier/back/shoot");
    assert!(g.again().starts_with("1 clip has a new name."));
    assert!(g.has("library/soldier/back/shoot.clip.yaml") && !g.has("library/Sprite 40.clip.yaml"));
    assert!(g.read("library/Hero.clip.yaml").contains("name: mine # by hand\n"));
    let hero = g.clip("Hero");
    assert_eq!((hero.layers[0].name.as_str(), hero.clips().collect::<Vec<_>>()), ("mine", vec!["library/soldier/back/shoot.clip.yaml", "library/Sprite 41.clip.yaml"]));
    assert!(g.read("scenes/main.scene.yaml").contains("library/soldier/back/shoot.clip.yaml"));
    assert_eq!(g.row("names", "40")[1..4], ["library/soldier/back/shoot.clip.yaml", "soldier/back/shoot", "maker"]);
    // Now it is known whose script that is.
    assert_eq!(g.row("library", "40")[1..9], ["soldier/back/shoot", "maker", "sprite", "library/soldier/back/shoot.clip.yaml", "1", "", "2", "references/flash/scripts/library/shoot.as"]);
    assert!(g.read("references/flash/scripts/library/shoot.as").starts_with("// Symbol \"shoot\", clip library/soldier/back/shoot. 1 script,"));
    assert_eq!(g.row("library", "41")[8], "");
    // Two change names with each other.
    g.fill("names", "41", 2, "soldier/back/shoot");
    g.fill("names", "40", 2, "arm");
    g.again();
    assert_eq!(g.clip("Hero").clips().collect::<Vec<_>>(), ["library/arm.clip.yaml", "library/soldier/back/shoot.clip.yaml"]);
}

#[test]
fn a_list_with_a_mistake_changes_nothing() {
    let g = import("mistakes", &some_clips(), None, "");
    g.fill("names", "40", 2, "arm");
    g.fill("names", "42", 2, "Arm");
    let e = g.refused();
    assert!(e.contains("names.csv: lines 3 and 5 have the same name, Arm"), "{e}");
    for (name, says) in [("..", "line 5: \"..\" cannot be a name"), ("a//b", "line 5:"), ("target/x", "line 5:"), ("Hero", "have the same name")] {
        g.fill("names", "42", 2, name);
        let e = g.refused();
        assert!(e.contains(says), "{name}: {e}");
    }
    g.fill("names", "42", 2, "");
    // A clip that somebody else made is not written over.
    g.write("library/arm.clip.yaml", &g.read("library/Hero.clip.yaml"));
    assert!(g.refused().contains("line 3: library/arm.clip.yaml is there already"));
    let r = strobe(&["import-swf", "--again", g.dir.to_str().unwrap()]);
    assert_eq!(r.status.code(), Some(1));
}

// --- Choices --------------------------------------------------------------------------

/// A hand with nothing, a rifle, a knife for two frames, two drawings, and a flag.
fn hand(id: u16, first: Tags) -> Tag<'static> {
    let mut t = first;
    t.extend([SHOW, place(31, 1, 0.0, ""), SHOW, gone(1), label("knife"), place(2, 1, 0.0, ""), SHOW, SHOW, gone(1), place(3, 1, 0.0, ""), place(4, 2, 5.0, ""), SHOW, gone(1), gone(2), place(32, 1, 3.0, ""), SHOW]);
    sprite(id, t)
}
fn things() -> Tags { let mut t: Tags = (1..=6).map(rect).collect(); t.extend([sprite(31, vec![place(1, 1, 0.0, ""), SHOW]), sprite(32, vec![place(5, 1, 0.0, ""), SHOW]), exports(&[(31, "items.rifle"), (32, "items.flag")])]); t }
/// A movement of three frames with a hand in it.
fn movement(id: u16, hand: u16, name: &'static str) -> Tag<'static> { sprite(id, vec![place(6, 1, 0.0, ""), place(hand, 2, 10.0, name), SHOW, shift(2, 20.0), SHOW, shift(2, 5.0), SHOW]) }
fn soldier() -> Tags {
    let mut t = things();
    t.extend([hand(30, vec![stop()]), movement(20, 30, "gun"), movement(21, 30, "gun"), movement(22, 30, "gun")]);
    t.extend([sprite(50, vec![label("stand"), place(20, 1, 0.0, ""), SHOW, gone(1), label("walk"), place(21, 1, 0.0, ""), SHOW, gone(1), label("shoot"), place(22, 1, 0.0, ""), SHOW]), exports(&[(50, "Soldier")]), place(50, 1, 0.0, "hero"), SHOW]);
    t
}
const LOOKS: [&str; 5] = ["none", "rifle", "knife", "look-05", "flag"];

#[test]
fn what_a_hand_holds_is_one_choice_in_every_movement() {
    let g = import("hand", &soldier(), None, "class Unit {\n// gun.play();\nfunction arm(n) { this.body.gun.gotoAndStop(n); this.body[\"gun\"].gotoAndStop(this.weapon); } }");
    assert!(g.says.contains("1 clip is a choice. They are in references/flash/choices.csv.") || g.says.contains("1 clip is a choice. 1 more may be"), "{}", g.says);
    let c = g.clip("gun");
    assert_eq!((c.length, c.labels.len(), options(&c, "look")), (1, 0, LOOKS.map(str::to_owned).to_vec()));
    assert_eq!(g.row("choices", "library/gun.clip.yaml"), ["library/gun.clip.yaml", "6", "yes", "gun.gotoAndStop in 2 places", "", "none / rifle / knife / look-05 / flag"]);
    assert_eq!(g.row("library", "30")[5], "1 none, 2 rifle, 3-4 knife, 5 look-05, 6 flag");
    assert_eq!(options(&g.clip("Soldier"), "gun").len(), 5);
    // It holds while the soldier stands, walks and shoots.
    for frame in 1..=3 {
        for (set, sees) in [("none", &["6"][..]), ("rifle", &["6", "1"]), ("knife", &["6", "2"]), ("look-05", &["6", "3", "4"]), ("flag", &["6", "5"])] { assert_eq!(g.sees("Soldier", frame, &[("gun", set)]), sees, "frame {frame}, {set}"); }
        assert_eq!(g.sees("Soldier", frame, &[]), ["6"]);
    }
    // No copies, and nothing further out than the soldier, who stands in a scene.
    assert!(!g.read("scenes/main.scene.yaml").contains("gun"));
    assert_eq!(g.read("references/flash/library.csv").matches("Sprite").count(), 6);
}

#[test]
fn options_and_choices_in_the_list_are_followed() {
    let g = import("options", &soldier(), None, "gun.gotoAndStop(n);");
    // The maker chose something on the stage.
    let main = g.read("scenes/main.scene.yaml").replace("src: library/Soldier.clip.yaml", "src: library/Soldier.clip.yaml, set: {gun: look-05}");
    g.write("scenes/main.scene.yaml", &main);
    let hand = "library/gun.clip.yaml";
    g.fill("choices", hand, 5, "empty / rifle / knife / two swords, crossed / flag");
    g.again();
    assert!(g.read("scenes/main.scene.yaml").contains("gun: \"two swords, crossed\""));
    assert_eq!(g.sees("Soldier", 2, &[("gun", "two swords, crossed")]), ["6", "3", "4"]);
    assert_eq!(g.row("library", "30")[5], "1 empty, 2 rifle, 3-4 knife, 5 two swords, crossed, 6 flag");
    // A name too few, one twice, a word that is no answer.
    for (column, text, says) in [(5, "a / b", "has 5 looks, and there are 2 names"), (5, "a / b / c / d / a", "two options are called a"), (2, "perhaps", "it has to be yes, no or unsure"), (4, "2 hands", "cannot be the name of a setting")] {
        let was = g.read("references/flash/choices.csv");
        g.fill("choices", hand, column, text);
        let e = g.refused();
        assert!(e.contains("choices.csv") && e.contains(says), "{e}");
        g.write("references/flash/choices.csv", &was);
    }
    // It gets another name and another word at once.
    g.fill("names", "30", 2, "hand");
    g.fill("choices", hand, 4, "weapon");
    g.again();
    assert_eq!((g.clip("Soldier").settings[0].name.as_str(), g.sees("Soldier", 3, &[("weapon", "flag")])), ("weapon", vec!["6".to_owned(), "5".into()]));
    assert!(g.read("scenes/main.scene.yaml").contains("weapon: \"two swords, crossed\""));
    // It was no choice after all.
    g.fill("choices", "library/hand.clip.yaml", 2, "no");
    assert!(g.again().contains("1 clip got its frames back."));
    let c = g.clip("hand");
    assert_eq!((c.length, c.settings.len(), c.labels[2].at, g.clip("Soldier").settings.len()), (6, 0, 3, 0));
    assert_eq!([1, 2, 3, 4, 5, 6].map(|f| g.sees("hand", f, &[]).join("+")), ["", "1", "2", "2", "3+4", "5"]);
    assert_eq!(g.row("library", "30")[5], "6");
}

#[test]
fn states_and_animations_stay_as_they_are() {
    let mut t = things();
    // Labels with moving clips in them: states. Code goes from one to the other, and once puts such a movement on a frame.
    t.extend([sprite(30, vec![place(1, 1, 0.0, ""), SHOW, shift(1, 9.0), SHOW]), sprite(33, vec![place(2, 1, 0.0, ""), SHOW, shift(1, 9.0), SHOW])]);
    t.push(sprite(40, vec![stop(), label("idle"), place(30, 1, 0.0, "char"), SHOW, gone(1), label("walk"), place(33, 1, 0.0, "char"), SHOW]));
    // Eight frames drawn one by one.
    t.extend((60..68).map(rect));
    t.push(sprite(41, (60..68).flat_map(|i| if i == 60 { vec![place(i, 1, 0.0, ""), SHOW] } else { vec![gone(1), place(i, 1, 0.0, ""), SHOW] }).collect()));
    // Something that code sends about, but that moves.
    t.push(sprite(42, vec![stop(), place(3, 1, 0.0, ""), SHOW, shift(1, 30.0), SHOW]));
    t.extend([place(40, 1, 0.0, "unit"), place(41, 2, 50.0, "blast"), place(42, 3, 80.0, "door"), SHOW]);
    let g = import("states", &t, None, "unit.gotoAndStop(\"walk\"); unit.char.gotoAndStop(2); door.gotoAndStop(2);");
    let unit = g.clip("unit");
    assert_eq!((unit.length, unit.settings.len(), unit.labels.iter().map(|l| l.name.as_str()).collect::<Vec<_>>()), (2, 0, vec!["idle", "walk"]));
    assert_eq!(g.row("choices", "library/unit.clip.yaml")[2..4], ["unsure", "unit.gotoAndStop in 1 place; a clip in it moves by itself"]);
    assert_eq!((g.clip("blast").length, g.clip("door").length), (8, 2));
    assert_eq!(g.read("references/flash/choices.csv").lines().count(), 2);
    assert!(g.says.contains("0 clips are choices. 1 more may be: look at references/flash/choices.csv."), "{}", g.says);
}

#[test]
fn the_maker_says_what_is_a_choice() {
    let g = import("unsure", &soldier(), None, "");
    assert_eq!(g.row("choices", "library/gun.clip.yaml")[2..4], ["unsure", "no script found that chooses"]);
    assert_eq!(g.clip("gun").length, 6);
    let was = g.sees("Soldier", 2, &[]);
    g.fill("choices", "library/gun.clip.yaml", 2, "yes");
    assert!(g.again().contains("1 clip became a choice."));
    assert_eq!((g.clip("gun").length, g.sees("Soldier", 2, &[]), g.sees("Soldier", 2, &[("gun", "flag")])), (1, was, vec!["6".to_owned(), "5".into()]));
    assert_eq!(g.row("library", "30")[5], "1 none, 2 rifle, 3-4 knife, 5 look-05, 6 flag");
}

#[test]
fn clothes_follow_one_word() {
    let mut t: Tags = (1..=9).map(rect).collect();
    // Body, arm and leg, each with three sets of clothes, and a hat of another kind.
    let part = |id: u16, from: u16, labels: [&'static str; 3]| sprite(id, vec![stop(), label(labels[0]), place(from, 1, 0.0, ""), SHOW, gone(1), label(labels[1]), place(from + 1, 1, 0.0, ""), SHOW, gone(1), label(labels[2]), place(from + 2, 1, 0.0, ""), SHOW]);
    let sets = ["red", "blue", "green"];
    t.extend([part(30, 1, sets), part(31, 4, sets), part(32, 7, sets), part(33, 1, ["cap", "helmet", "crown"])]);
    let move_ = |id| sprite(id, vec![place(30, 1, 0.0, "body"), place(31, 2, 9.0, "arm"), place(32, 3, 20.0, "leg"), place(33, 4, 30.0, "turn"), SHOW]);
    t.extend([move_(20), move_(21), sprite(50, vec![place(20, 1, 0.0, ""), SHOW, gone(1), place(21, 1, 0.0, ""), SHOW]), exports(&[(50, "Hero")]), SHOW]);
    let g = import("clothes", &t, None, "function dress(n) { body.gotoAndStop(n); arm.gotoAndStop(n); leg.gotoAndStop(n); turn.gotoAndStop(n); }");
    let names = |c: &str| g.clip(c).settings.iter().map(|s| s.name.clone()).collect::<BTreeSet<_>>().into_iter().collect::<Vec<_>>();
    // A name that every clip has something of already gets a word behind it.
    assert_eq!(names("Hero"), ["arm", "body", "leg", "turnLook"]);
    let why = g.row("choices", "library/body.clip.yaml")[3].clone();
    assert!(why.starts_with("body.gotoAndStop in 1 place; ") && why.ends_with("and 1 more have the same 3 options"), "{why}");
    let file = |n: &str| format!("library/{n}.clip.yaml");
    for p in ["body", "arm", "leg"] { g.fill("choices", &file(p), 4, "clothes"); }
    g.again();
    assert_eq!(names("Hero"), ["clothes", "turnLook"]);
    for frame in [1, 2] { assert_eq!(g.sees("Hero", frame, &[("clothes", "blue")]), ["2", "5", "8", "1"]); }
    // Others cannot share it.
    g.fill("choices", &g.row("names", "33")[1], 4, "clothes");
    let e = g.refused();
    assert!(e.contains("line") && e.contains("other options"), "{e}");
    // New names for the options have to be the same for all that share a setting.
    g.fill("choices", &g.row("names", "33")[1], 4, "");
    g.fill("choices", &file("body"), 5, "rags / blue / green");
    assert!(g.refused().contains("the same options"));
    for p in ["arm", "leg"] { g.fill("choices", &file(p), 5, "rags / blue / green"); }
    g.again();
    assert_eq!(g.sees("Hero", 2, &[("clothes", "rags")]), ["1", "4", "7", "1"]);
}

#[test]
fn an_animation_changes_a_face_on_its_own_frames() {
    // The scripts on the frames of the movement send the mouth to a frame that is written there. Nobody else does.
    let mouth = |f: &'static str| K(2, f, vec![]);
    let talk = vec![vec![K(6, "", vec![(30, 10.0, "mouth")])], vec![mouth("mouth.gotoAndStop(2);"), mouth("stop(); mouth.gotoAndStop(\"wide\");"), mouth("")]];
    let old = [symbol(30, "mouth", "", vec![vec![K(3, "stop();", vec![])]], &[]), symbol(50, "talk", "Talk", talk, &[])];
    let t = [rect(1), rect(2), rect(3), sprite(30, vec![stop(), place(1, 1, 0.0, ""), SHOW, gone(1), place(2, 1, 0.0, ""), SHOW, gone(1), label("wide"), place(3, 1, 0.0, ""), SHOW]),
        sprite(50, vec![place(30, 1, 10.0, "mouth"), SHOW, SHOW, SHOW, SHOW, SHOW, SHOW]), exports(&[(50, "Talk")]), SHOW];
    let g = import("face", &t, Some(&old), "");
    let talk = g.clip("Talk");
    assert!(talk.settings.is_empty() && g.clip("mouth").length == 1, "{}", talk.to_text());
    assert_eq!([1, 2, 3, 4, 5, 6].map(|f| g.sees("Talk", f, &[]).join("")), ["2", "2", "3", "3", "3", "3"]);
    let ids: BTreeSet<&str> = talk.instances().map(|s| s.id.as_str()).collect();
    assert_eq!(ids.len(), 1);
    // One frame from everywhere: it always shows that.
    let g = import("fixed", &soldier(), None, "gun.gotoAndStop(\"knife\");");
    assert!(g.clip("Soldier").settings.is_empty());
    assert_eq!(g.sees("Soldier", 2, &[]), ["6", "2"]);
}

#[test]
fn two_choices_of_one_name_get_two_settings() {
    let mut t = things();
    t.extend([hand(30, vec![stop()]), hand(33, vec![stop(), label("bare")]), movement(20, 30, "gun"), movement(21, 33, "gun")]);
    t.extend([sprite(50, vec![place(20, 1, 0.0, ""), SHOW, gone(1), place(21, 1, 0.0, ""), SHOW]), exports(&[(50, "Soldier")]), SHOW]);
    let g = import("numbers", &t, None, "gun.gotoAndStop(n);");
    let s = g.clip("Soldier");
    assert_eq!(s.settings.iter().map(|s| (s.name.as_str(), s.options[0].as_str())).collect::<Vec<_>>(), [("gun", "none"), ("gun2", "bare")]);
    assert_eq!((g.sees("Soldier", 1, &[("gun", "flag")]), g.sees("Soldier", 2, &[("gun2", "flag")])), (vec!["6".to_owned(), "5".into()], vec!["6".to_owned(), "5".into()]));
}

#[test]
fn without_a_source_the_swf_can_only_hint() {
    let mut t = soldier();
    t.insert(t.len() - 1, says(&["hero", "gun", "gotoAndStop"]));
    let g = import("hint", &t, None, "");
    assert_eq!(g.row("choices", "library/gun.clip.yaml")[2..4], ["unsure", "gun and gotoAndStop are in one script of the .swf"]);
    assert_eq!(g.clip("gun").length, 6);
    assert_eq!(g.row("names", "50")[2..4], ["Soldier", "export"]);
    assert_eq!(g.row("names", "20")[2..4], ["", "number"]);
}

#[test]
fn options_that_do_not_fit_are_refused() {
    let says = |args: &[&str]| { let r = strobe(args); assert_eq!(r.status.code(), Some(1)); text(&r.stderr) };
    assert!(says(&["import-swf", "a.swf", "b", "--as", "c"]).contains("--as goes with"));
    assert!(says(&["import-swf", "a.swf", "b", "--again"]).contains("--again needs the folder"));
    assert!(says(&["import-swf", "a.swf", "b", "--again", "c"]).contains("needs only the project"));
}
