//! What a remaster needs of an imported game, shown with one character made of parts: a part is one file, and what is
//! changed in it is changed in every movement. The game is made here, with every movement baked, as Flash publishes it.
use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;
use std::process::{Command, Output};
use std::sync::Arc;
use serde_json::{Value, json};
use strobe_core::{Editor, Project, project::library};
use strobe_export::Job;
use strobe_player::{Ease, Key, Kind, Layer, Library, Play, Scene, Shape, Transform, Values, picture::Picture, play::{self, Now, Place}, point, settings::tied, tween::shapes_at};
use swf::{Color, FillStyle, LineStyle, Point, PointDelta, ShapeRecord, ShapeStyles, Tag};

mod movement;
use movement::*;

// --- The character --------------------------------------------------------------------

const ARM: &[[f64; 2]] = &[[-4.0, -3.0], [9.0, -4.0], [11.0, 14.0], [22.0, 24.0], [13.0, 32.0], [-2.0, 20.0]];
const LEG: &[[f64; 2]] = &[[-6.0, -4.0], [6.0, -4.0], [7.0, 30.0], [20.0, 32.0], [20.0, 38.0], [-5.0, 38.0]];
const BODY: &[[f64; 2]] = &[[-16.0, -22.0], [16.0, -22.0], [12.0, 24.0], [-12.0, 24.0]];
const HEAD: &[[f64; 2]] = &[[-13.0, -30.0], [12.0, -28.0], [15.0, -4.0], [0.0, 2.0], [-14.0, -5.0]];
const THINGS: [&[[f64; 2]]; 4] = [&[[-2.0, 2.0], [0.0, -36.0], [3.0, 2.0]], &[[-3.0, -3.0], [30.0, -3.0], [30.0, 4.0], [-3.0, 4.0]], &[[-6.0, 0.0], [6.0, 0.0], [9.0, 14.0], [-9.0, 14.0]], &[[-1.0, 8.0], [-1.0, -30.0], [22.0, -22.0], [2.0, -14.0], [2.0, 8.0]]];
const RING: &[[f64; 2]] = &[[0.0, -30.0], [26.0, -15.0], [26.0, 15.0], [0.0, 30.0], [-26.0, 15.0], [-26.0, -15.0]];
/// The points that the arm and the leg turn around, from the zero point of their drawings.
const SHOULDER: [f64; 2] = [3.0, 2.0];
const HIP: [f64; 2] = [0.0, 1.0];
/// The width of every outline.
const LINE: f64 = 2.0;

const CLOTHES: [&str; 3] = ["red", "blue", "green"];
const HELD: [&str; 5] = ["none", "sword", "gun", "bell", "flag"];
/// The numbers of the symbols. A drawing has the number of its symbol times ten, and more for the frame.
const PARTS: [(u16, &str); 5] = [(10, "body"), (11, "arm"), (12, "leg"), (13, "head"), (14, "hand")];
const MOVES: [(u16, &str); 3] = [(20, "idle"), (21, "walk"), (22, "shoot")];
const HERO: u16 = 50;
const EFFECT: u16 = 60;

/// A drawing with straight sides and an outline.
fn outlined(id: u16, points: &[[f64; 2]], color: u32) -> Tag<'static> {
    let (least, most) = (|i: usize| points.iter().map(|p| p[i]).fold(f64::MAX, f64::min), |i: usize| points.iter().map(|p| p[i]).fold(f64::MIN, f64::max));
    let edge = [least(0), least(1), most(0) - least(0), most(1) - least(1)];
    let seen = [edge[0] - LINE / 2.0, edge[1] - LINE / 2.0, edge[2] + LINE, edge[3] + LINE];
    let mut shape = vec![ShapeRecord::StyleChange(Box::new(swf::StyleChangeData { move_to: Some(Point::new(tw(points[0][0]), tw(points[0][1]))), fill_style_0: None, fill_style_1: Some(1), line_style: Some(1), new_styles: None }))];
    for (i, p) in points.iter().enumerate() { let q = points[(i + 1) % points.len()]; shape.push(ShapeRecord::StraightEdge { delta: PointDelta::new(tw(q[0] - p[0]), tw(q[1] - p[1])) }); }
    let styles = ShapeStyles { fill_styles: vec![FillStyle::Color(Color::from_rgb(color, 255))], line_styles: vec![LineStyle::new().with_width(tw(LINE)).with_color(Color::from_rgb(0x1F2430, 255))] };
    Tag::DefineShape(Box::new(swf::Shape { version: 3, id, shape_bounds: bounds(seen), edge_bounds: bounds(edge), flags: swf::ShapeFlag::empty(), styles, shape }))
}

/// A part in the hands of its maker: where it is on each key, how long that is, and its ease.
fn moved(layer_name: &str, name: &'static str, symbol: u16, around: [f64; 2], wide: f64, keys: &[(u16, i16, f64, [f64; 2])]) -> L {
    let last = keys.len() - 1;
    layer(layer_name, keys.iter().enumerate().map(|(i, (long, ease, deg, to))| {
        let p = P { name: Some(name), ..set(symbol, *deg, [wide, 1.0], 0.0, around, *to) };
        if i == last { hold(*long, vec![p]) } else { go(*long, *ease, p) }
    }).collect())
}
/// All seven things of a movement, back to front. `swing` is how far arms and legs go on each key.
fn movement_of(keys: &[(u16, i16)], swing: &[[f64; 3]]) -> Vec<L> {
    let each = |of: &dyn Fn([f64; 3]) -> (f64, [f64; 2])| keys.iter().zip(swing).map(|((long, ease), s)| { let (deg, to) = of(*s); (*long, *ease, deg, to) }).collect::<Vec<_>>();
    // Where the left arm ends is where the hand is.
    let fist = |deg: f64| { let (s, c) = deg.to_radians().sin_cos(); let [x, y] = [18.0 - SHOULDER[0], 27.0 - SHOULDER[1]]; [15.0 + x * c - y * s, -14.0 + x * s + y * c] };
    vec![
        moved("arm behind", "armR", 11, SHOULDER, -1.0, &each(&|s| (-s[0], [-15.0, -14.0 + s[2]]))),
        moved("leg behind", "legR", 12, HIP, -1.0, &each(&|s| (-s[1], [-7.0, 24.0]))),
        moved("leg", "legL", 12, HIP, 1.0, &each(&|s| (s[1], [7.0, 24.0]))),
        moved("body", "body", 10, [0.0, 0.0], 1.0, &each(&|s| (s[2], [0.0, s[2] / 2.0]))),
        moved("head", "head", 13, [0.0, 0.0], 1.0, &each(&|s| (-s[2] * 2.0, [0.0, -22.0 + s[2]]))),
        moved("arm", "armL", 11, SHOULDER, 1.0, &each(&|s| (s[0], [15.0, -14.0 + s[2]]))),
        moved("hand", "hand", 14, [0.0, 0.0], 1.0, &each(&|s| { let [x, y] = fist(s[0]); (s[0] / 2.0, [x, y + s[2]]) })),
    ]
}
/// Each with 4 to 6 keys.
fn movements() -> [Vec<L>; 3] {
    [
        movement_of(&[(4, 0), (4, -100), (4, 100), (1, 0)], &[[0.0, 0.0, 0.0], [6.0, 0.0, 2.0], [-4.0, 0.0, 1.0], [0.0, 0.0, 0.0]]),
        movement_of(&[(4, 0), (4, 0), (4, 100), (3, -100), (1, 0)], &[[30.0, -24.0, 0.0], [-10.0, 8.0, 3.0], [-40.0, 26.0, 0.0], [5.0, 4.0, 3.0], [30.0, -24.0, 0.0]]),
        movement_of(&[(3, 100), (2, -100), (2, 0), (3, 0), (4, 0), (1, 0)], &[[0.0, 0.0, 0.0], [-60.0, 5.0, 1.0], [-95.0, 12.0, 2.0], [-80.0, 14.0, -1.0], [-95.0, 12.0, 2.0], [0.0, 0.0, 0.0]]),
    ]
}
/// One drawing after the other on one layer, that stops on the first. None: nothing is there.
fn looks(name: &str, drawings: &[Option<u16>]) -> Vec<L> {
    vec![layer(name, drawings.iter().enumerate().map(|(i, d)| K { drawn: d.map(|d| (d, false)), script: if i == 0 && drawings.len() > 1 { "stop();" } else { "" }, ..hold(1, vec![]) }).collect())]
}
const SCRIPT: &str = "stop();\nfunction dress(n) {\n  move.body.gotoAndStop(n); move.armL.gotoAndStop(n); move.armR.gotoAndStop(n);\n  move.legL.gotoAndStop(n); move.legR.gotoAndStop(n);\n}\nfunction take(n) { move.hand.gotoAndStop(n); }";

/// The .swf and the .fla beside it.
fn game() -> (Vec<u8>, Vec<u8>) {
    let mut tags = vec![];
    for (part, points) in [(10, BODY), (11, ARM), (12, LEG)] { for (i, c) in [0xE05A4Eu32, 0x4A7FD6, 0x4FA866].into_iter().enumerate() { tags.push(outlined(part * 10 + i as u16, points, c - part as u32 * 0x050505 + 0x323232)); } }
    tags.push(outlined(130, HEAD, 0xF4C9A0));
    for (i, (points, c)) in THINGS.iter().zip([0xB8C4D6, 0x3A3F55, 0xF2C230, 0xD94FA0]).enumerate() { tags.push(outlined(141 + i as u16, points, c)); }
    tags.extend([morph(600, [0.0, 0.0, 20.0, 20.0], [-10.0, -8.0, 50.0, 34.0]), outlined(610, RING, 0xFFE08A)]);

    let three = |part: u16| [0, 1, 2].map(|i| Some(part * 10 + i));
    let mut symbols: Vec<S> = [(10, "body"), (11, "arm"), (12, "leg")].map(|(id, n)| symbol(id, n, "", looks(n, &three(id)))).into();
    symbols.push(symbol(13, "head", "", looks("head", &[Some(130)])));
    symbols.push(symbol(14, "hand", "", looks("thing", &[None, Some(141), Some(142), Some(143), Some(144)])));
    for ((id, n), l) in MOVES.into_iter().zip(movements()) { symbols.push(symbol(id, n, "", l)); }
    // The movements stand at the same place, each on a frame with its name.
    symbols.push(symbol(HERO, "hero", "Hero", vec![layer("moves", MOVES.iter().enumerate().map(|(i, (id, n))| K { label: n, script: if i == 0 { SCRIPT } else { "" }, ..hold(1, vec![P { name: Some("move"), ..at(*id, 0.0, 0.0) }]) }).collect())]));
    symbols.push(symbol(61, "ring", "", looks("ring", &[Some(610)])));
    symbols.push(symbol(EFFECT, "blast", "", vec![
        layer("ring", vec![go(9, 0, at(61, 0.0, 0.0)), hold(1, vec![P { tone: [0, 0, 256, 0, 256, 0, 256, 0], ..at(61, 12.0, 0.0) }])]),
        layer("blob", vec![K { drawn: Some((600, true)), moves: 2, ..hold(10, vec![]) }]),
    ]));
    let stage = vec![layer("hero", vec![hold(1, vec![P { name: Some("hero"), ..at(HERO, 200.0, 180.0) }])]), layer("effect", vec![hold(1, vec![at(EFFECT, 380.0, 180.0)])])];
    symbols.push(symbol(0, "Scene 1", "", stage));
    for s in &symbols { if s.number > 0 { tags.push(sprite(s.number, bake(&s.layers))); } }
    tags.push(exports(&[(HERO, "Hero")]));
    tags.extend(bake(&symbols[symbols.len() - 1].layers));
    (movie(&tags), fla(&symbols, true))
}

// --- Bringing it in -------------------------------------------------------------------

struct Got { dir: PathBuf, project: Project }
impl Drop for Got { fn drop(&mut self) { if !std::thread::panicking() && std::env::var("STROBE_KEEP").is_err() { let _ = std::fs::remove_dir_all(&self.dir); } } }
fn strobe(args: &[&str]) -> Output { Command::new(env!("CARGO_BIN_EXE_strobe")).args(args).output().unwrap() }
fn text(b: &[u8]) -> String { String::from_utf8_lossy(b).into_owned() }
fn file(name: &str) -> String { format!("library/{name}.clip.yaml") }
type Files = BTreeMap<String, Vec<u8>>;

/// Brings the game in and follows the lists, filled in as a person would. `older`: with the .fla.
fn import(name: &str, older: bool) -> Got {
    let dir = std::env::temp_dir().join(format!("strobe-one-{name}-{older}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let at = |n: &str| dir.join(n).to_str().unwrap().to_owned();
    let (swf, fla) = game();
    std::fs::write(at("a.swf"), swf).unwrap();
    std::fs::write(at("a.fla"), fla).unwrap();
    let r = if older { strobe(&["import-fla", &at("a.fla"), &at("made"), "--swf", &at("a.swf")]) } else { strobe(&["import-swf", &at("a.swf"), &at("made"), "--game"]) };
    assert_eq!(r.status.code(), Some(0), "{}", text(&r.stderr));
    let g = Got { project: Project::open(&at("made")).unwrap(), dir: dir.clone() };
    g.quiet();

    let all: Vec<(u16, &str)> = PARTS.into_iter().chain(MOVES).chain([(EFFECT, "blast"), (61, "ring")]).collect();
    let files: BTreeMap<u16, String> = g.table("names").iter().map(|r| (r[0].parse().unwrap(), r[1].clone())).collect();
    if older { for (id, n) in &all { assert_eq!(files[id], file(n), "the .fla has its name"); } }
    else { for (id, n) in &all { g.fill("names", 0, &id.to_string(), &[(2, n)]); } }
    // With the scripts it is sure what is a choice. Without them somebody has to say so.
    for row in g.table("choices") { assert_eq!(row[2], if older && row[0] != file("Hero") { "yes" } else { "unsure" }, "{row:?}"); }
    for part in [10, 11, 12] { g.fill("choices", 0, &files[&part], &[(2, "yes"), (4, "clothes"), (5, &CLOTHES.join(" / "))]); }
    g.fill("choices", 0, &files[&14], &[(2, "yes"), (4, "hand"), (5, &HELD.join(" / "))]);
    g.fill("choices", 0, &file("Hero"), &[(2, "no")]);
    let again = |says: &str| { let r = strobe(&["import-fla", "--again", &at("made")]); assert!(text(&r.stdout).contains(says), "{}{}", text(&r.stdout), text(&r.stderr)); };
    again("written.");
    again("Nothing was changed");
    g.quiet();
    g
}

impl Got {
    fn quiet(&self) { let c = strobe(&["check", self.project.root().to_str().unwrap()]); assert_eq!((c.status.code(), text(&c.stdout)), (Some(0), String::new())); }
    fn scene(&self, path: &str) -> Scene { strobe_core::scene_text::read("a.scene.yaml", &self.project.read(path).unwrap().0).unwrap() }
    fn table(&self, list: &str) -> Vec<Vec<String>> {
        self.project.read(&format!("references/flash/{list}.csv")).unwrap().0.lines().skip(1).map(|l| {
            let (mut out, mut inside) = (vec![String::new()], false);
            for c in l.chars() { match c { '"' => inside = !inside, ',' if !inside => out.push(String::new()), c => out.last_mut().unwrap().push(c) } }
            out
        }).collect()
    }
    /// Writes into some cells of the row that has this in a column.
    fn fill(&self, list: &str, column: usize, is: &str, cells: &[(usize, &str)]) {
        let path = format!("references/flash/{list}.csv");
        let mut out = self.project.read(&path).unwrap().0.lines().next().unwrap().to_owned() + "\n";
        let mut met = false;
        for mut row in self.table(list) {
            if row[column] == is { met = true; for (i, to) in cells { row[*i] = (*to).into(); } }
            out += &(row.iter().map(|c| if c.contains(',') { format!("\"{c}\"") } else { c.clone() }).collect::<Vec<_>>().join(",") + "\n");
        }
        assert!(met, "{is} is not in {list}.csv:\n{out}");
        self.project.write(&path, &out, None).unwrap();
    }
    fn files(&self) -> Files { self.project.files().into_iter().map(|f| { let b = std::fs::read(self.project.root().join(&f.path)).unwrap(); (f.path, b) }).collect() }
    /// Which files are not as they were.
    fn changed(&self, was: &Files) -> Vec<String> {
        let now = self.files();
        was.keys().chain(now.keys()).filter(|f| was.get(*f) != now.get(*f)).cloned().collect::<BTreeSet<_>>().into_iter().collect()
    }
    /// The editor's own commands, as the window sends them.
    fn edit(&self, path: &str, commands: &[Value]) {
        let mut e = Editor::open(self.project.clone(), path, Default::default()).unwrap();
        for c in commands { e.run(serde_json::from_value(c.clone()).unwrap()).unwrap_or_else(|e| panic!("{c}: {e}")); }
        e.run(serde_json::from_value(json!({"do": "save"})).unwrap()).unwrap();
        assert!(!e.dirty());
    }
}

// --- Looking at it --------------------------------------------------------------------

/// Tests run side by side, and the graphics card's loader can crash when one begins with it while another ends.
fn export(job: &Job) -> Result<u32, String> {
    static TURN: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let _turn = TURN.lock().unwrap_or_else(|e| e.into_inner());
    strobe_export::export(job)
}

/// Room round each picture of the character, for what sticks out.
const ROOM: f32 = 24.0;

/// The character on every frame of its three movements, a row for each. All of it is played by the player.
struct Sheet { scene: Scene, library: Library, long: [u32; 3] }
/// Something that can be seen: what holds it, its file, and the way from its own box to the sheet.
#[derive(Clone)]
struct Seen { cell: (usize, u32), name: String, src: String, size: [f32; 2], to: Transform }

impl Got {
    fn sheet(&self, set: &[(&str, &str)]) -> Sheet {
        let hero = self.scene(&file("Hero"));
        let long = MOVES.map(|(_, n)| self.scene(&file(n)).length);
        let cell = hero.size.map(|n| n.ceil() + ROOM * 2.0);
        let mut scene = Scene { size: [cell[0] * long.into_iter().max().unwrap() as f32, cell[1] * 3.0], ..Scene::new("Sheet") };
        let mut shapes = vec![];
        for (row, (_, name)) in MOVES.iter().enumerate() {
            let first = hero.labels.iter().find(|l| l.name == *name).unwrap().at;
            for f in 1..=long[row] {
                let mut s = Shape { src: Some(format!("library/Hero@{f}.clip.yaml")), play: Play::Hold, first, ..Shape::new(format!("{row}-{f}"), Kind::Clip, cell[0] * (f - 1) as f32 + ROOM, cell[1] * row as f32 + ROOM, hero.size[0], hero.size[1]) };
                s.set = set.iter().map(|(a, b)| (a.to_string(), (*b).into())).collect();
                shapes.push(s);
            }
        }
        let (mut library, wrong) = library(&self.project, &Scene { layers: vec![Layer { keys: vec![Key { at: 1, tween: None, shapes: vec![Shape { src: Some(file("Hero")), ..shapes[0].clone() }] }], ..Layer::new("a", "a") }], ..Scene::new("Hero") });
        assert!(wrong.is_empty(), "{wrong:?}");
        // A film has no code that holds the character while the movement in it goes on, so there is one for each frame.
        for f in 1..=long.into_iter().max().unwrap() {
            let mut h = hero.clone();
            for s in h.layers.iter_mut().flat_map(|l| &mut l.keys).flat_map(|k| &mut k.shapes) { (s.play, s.first) = (Play::Hold, f); }
            library.clips.insert(format!("library/Hero@{f}.clip.yaml"), Arc::new(h));
        }
        scene.layers[0].keys[0].shapes = shapes;
        Sheet { scene, library, long }
    }
}

impl Sheet {
    fn cells(&self) -> Vec<(usize, u32)> { (0..3).flat_map(|r| (1..=self.long[r]).map(move |f| (r, f))).collect() }
    fn seen(&self) -> Vec<Seen> {
        fn go(s: &Shape, l: &Library, place: Place, around: &Values, to: &Transform, name: &str, cell: (usize, u32), out: &mut Vec<Seen>) {
            let Some(s) = tied(s, around) else { return };
            match s.kind {
                Kind::Clip => {
                    let o = play::open(&s, l, place, around).unwrap();
                    let (to, name) = (s.placing(o.size).then(to), s.name.as_deref().unwrap_or(name));
                    out.push(Seen { cell, name: name.into(), src: s.src.clone().unwrap(), size: o.size, to });
                    for (i, p) in &o.shapes { go(i, l, *p, &o.values, &to, name, cell, out); }
                }
                Kind::Group => for i in &s.inside { go(i, l, place, around, &s.content().then(to), name, cell, out); },
                _ => out.push(Seen { cell, name: name.into(), src: s.src.clone().unwrap_or_default(), size: [s.w, s.h], to: s.placing([s.w, s.h]).then(to) }),
            }
        }
        let mut out = vec![];
        for (s, cell) in self.scene.layers[0].keys[0].shapes.iter().zip(self.cells()) { go(s, &self.library, Place { now: Now { frame: 1, passed: 0, fps: 24.0 }, layer: None, deep: 0 }, &Values::new(), &Transform::identity(), "", cell, &mut out); }
        out
    }
    /// All instances of a clip.
    fn all(&self, part: &str) -> Vec<Seen> { self.seen().into_iter().filter(|s| s.src == file(part)).collect() }
    /// The drawings of each instance on each frame, by its name.
    fn drawings(&self) -> BTreeMap<((usize, u32), String), String> { self.seen().into_iter().filter(|s| s.src.ends_with(".svg")).map(|s| ((s.cell, s.name), s.src)).collect() }
    /// None: this computer has no graphics card.
    fn shot(&self, g: &Got, name: &str) -> Option<Shot> { self.shot_at(g, name, 1.0) }
    /// With this many pixels for each of the stage's.
    fn shot_at(&self, g: &Got, name: &str, scale: f32) -> Option<Shot> {
        let out = g.dir.join(name);
        let job = Job { project: g.project.clone(), scene: self.scene.clone(), art: Some(self.library.clone()), out: out.clone(), from: 1, to: None, width: Some((self.scene.size[0] * scale) as u32), gentle: false };
        if let Err(e) = export(&job) { assert!(e.contains("graphics card"), "{e}"); eprintln!("skipped: no graphics card"); return None }
        let mut r = png::Decoder::new(std::io::BufReader::new(std::fs::File::open(out).unwrap())).read_info().unwrap();
        let mut bytes = vec![0; r.output_buffer_size().unwrap()];
        assert_eq!(r.next_frame(&mut bytes).unwrap().color_type, png::ColorType::Rgba);
        Some(Shot { scale, wide: r.info().width as usize, cell: [self.scene.size[0] / self.long.into_iter().max().unwrap() as f32, self.scene.size[1] / 3.0], pixels: bytes.chunks_exact(4).map(|c| [c[0], c[1], c[2]]).collect() })
    }
}

struct Shot { scale: f32, wide: usize, cell: [f32; 2], pixels: Vec<[u8; 3]> }
fn far(a: [u8; 3], b: [u8; 3]) -> u8 { (0..3).map(|i| a[i].abs_diff(b[i])).max().unwrap() }
impl Shot {
    /// The colour at a point of the sheet.
    fn at(&self, p: [f32; 2]) -> [u8; 3] { self.pixels[(p[1] * self.scale) as usize * self.wide + (p[0] * self.scale) as usize] }
    /// Where the two differ, on each frame, as points of the sheet.
    fn differs(&self, o: &Shot) -> BTreeMap<(usize, u32), Vec<[f32; 2]>> {
        assert_eq!((self.wide, self.pixels.len()), (o.wide, o.pixels.len()));
        let mut out: BTreeMap<_, Vec<_>> = BTreeMap::new();
        for (i, _) in self.pixels.iter().zip(&o.pixels).enumerate().filter(|(_, (a, b))| a != b && far(**a, **b) > 2) {
            let p = [((i % self.wide) as f32 + 0.5) / self.scale, ((i / self.wide) as f32 + 0.5) / self.scale];
            out.entry(((p[1] / self.cell[1]) as usize, (p[0] / self.cell[0]) as u32 + 1)).or_default().push(p);
        }
        out
    }
}
impl Seen {
    /// Whether a point of the sheet is in its box, or this near to it.
    fn has(&self, p: [f32; 2], near: f32) -> bool {
        let Some(back) = self.to.inverse() else { return false };
        let (q, [a, b, c, d, ..]) = (back.transform_point(point(p[0], p[1])), self.to.to_array());
        let (x, y) = (near / a.hypot(b), near / c.hypot(d));
        q.x >= -x && q.y >= -y && q.x <= self.size[0] + x && q.y <= self.size[1] + y
    }
    fn point(&self, p: [f32; 2]) -> [f32; 2] { self.to.transform_point(point(p[0], p[1])).to_array() }
}

/// Every frame with one of these differs there, and nothing differs anywhere else.
fn only_there(before: &Shot, after: &Shot, parts: &[Seen], why: &str) {
    let news = before.differs(after);
    for s in parts { assert!(news.get(&s.cell).is_some_and(|all| all.iter().filter(|p| s.has(**p, 0.0)).count() > 20), "{why}: {} is as before in {:?}", s.name, s.cell); }
    for (cell, all) in &news {
        let boxes: Vec<&Seen> = parts.iter().filter(|s| s.cell == *cell).collect();
        if let Some(p) = all.iter().find(|p| !boxes.iter().any(|s| s.has(**p, 2.0))) { panic!("{why}: {cell:?} differs at {p:?}, which is outside"); }
    }
}

/// Six frames of each movement, before above after. It is for people to look at, so it is made when the folders are kept.
fn one_above_the_other(g: &Got, sheet: &Sheet, name: &str, shots: [&str; 2]) {
    if std::env::var("STROBE_KEEP").is_err() { return }
    let cell = [sheet.scene.size[0] / sheet.long.into_iter().max().unwrap() as f32, sheet.scene.size[1] / 3.0];
    let mut scene = Scene { size: [cell[0] * 6.0, cell[1] * 6.0 + 12.0], background: "#1f2430".into(), ..Scene::new("Both") };
    let mut library = Library::default();
    for (n, shot) in shots.into_iter().enumerate() {
        library.pictures.insert(shot.into(), Arc::new(Picture::parse(&std::fs::read(g.dir.join(shot)).unwrap()).unwrap()));
        for row in 0..3 { for i in 0..6u32 {
            let from = (i * (sheet.long[row] - 1) / 5) as f32 * cell[0];
            let to = [i as f32 * cell[0], (n * 3 + row) as f32 * cell[1] + n as f32 * 12.0];
            // A window that shows one frame of the sheet.
            let whole = Shape { src: Some(shot.into()), ..Shape::new(format!("p{n}{row}{i}"), Kind::Pixels, -from, -(row as f32) * cell[1], sheet.scene.size[0], sheet.scene.size[1]) };
            scene.layers[0].keys[0].shapes.push(Shape { fill: Some("#ffffff".into()), inside: vec![whole], ..Shape::new(format!("w{n}{row}{i}"), Kind::Rect, to[0], to[1], cell[0], cell[1]) });
        } }
    }
    export(&Job { project: g.project.clone(), scene, art: Some(library), out: g.dir.join(name), from: 1, to: None, width: None, gentle: false }).unwrap();
}

// --- The changes ----------------------------------------------------------------------

/// Where the zero point of a clip's drawing is in the clip.
fn zero(clip: &Scene, points: &[[f64; 2]]) -> [f32; 2] {
    let art = strobe_player::format::every(&clip.layers[0].keys[0].shapes).find(|s| s.kind == Kind::Art).unwrap();
    // A pixel of room, and half of the outline.
    let least = |i: usize| (points.iter().map(|p| p[i]).fold(f64::MAX, f64::min) - LINE / 2.0 - 1.0) as f32;
    [art.x - least(0), art.y - least(1)]
}
/// Draws the arm anew: a yellow, pink or black one, with a wide outline. `grown` makes it larger around the shoulder.
fn new_arm(g: &Got, grown: f32) {
    let clip = g.scene(&file("arm"));
    let z = zero(&clip, ARM);
    let s = SHOULDER.map(|n| n as f32);
    let points: Vec<[f32; 2]> = ARM.iter().map(|p| [0, 1].map(|i| z[i] + s[i] + (p[i] as f32 - s[i]) * grown)).collect();
    let mut commands = vec![json!({"do": "set_layer", "layer": clip.layers[0].id})];
    for (look, color) in clip.layers[0].keys[0].shapes.iter().zip(["#facc15", "#ec4899", "#334155"]) {
        let path = Shape { fill: Some(color.into()), stroke: Some("#7c2d12".into()), width: 4.0, ..Shape::from_points(format!("new-{}", look.id), &points, true) };
        let new = Shape { inside: vec![path], ..look.clone() };
        commands.extend([json!({"do": "select", "ids": [look.id]}), json!({"do": "delete"}), json!({"do": "add_shape", "shape": new})]);
    }
    g.edit(&file("arm"), &commands);
}

// --- What must be so ------------------------------------------------------------------

#[test]
fn a_part_is_one_file_that_all_movements_name() {
    for older in [true, false] {
        let g = import("files", older);
        let all = g.files();
        for (id, part) in PARTS {
            for (_, m) in MOVES { assert!(g.scene(&file(m)).clips().any(|c| c == file(part)), "{m} does not name {part}"); }
            assert_eq!(all.keys().filter(|f| f.to_lowercase().contains(&format!("/{part}"))).filter(|f| f.ends_with(".clip.yaml")).count(), 1);
            // Its drawings, each in one file that only this clip names.
            let own: Vec<&String> = all.keys().filter(|f| f.strip_prefix("art/").and_then(|f| f.strip_suffix(".svg")?.parse::<u16>().ok()).is_some_and(|n| n / 10 == id)).collect();
            assert_eq!(own.len(), match part { "head" => 1, "hand" => 4, _ => 3 });
            for svg in own {
                let line = text(&all[svg]).lines().find(|l| l.starts_with("<path")).unwrap().split('"').nth(1).unwrap().to_owned();
                let naming: Vec<&String> = all.iter().filter(|(f, b)| !f.starts_with("references/") && text(b).contains(svg.as_str())).map(|f| f.0).collect();
                assert_eq!(naming, [&file(part)], "{svg}");
                // Nor is it written out anywhere else. Clothes have the same outline in other colours.
                let copies = all.iter().filter(|(f, b)| text(b).contains(&line) && f.strip_prefix("art/").is_none_or(|f| f[..2] != id.to_string())).count();
                assert_eq!(copies, 0, "{svg}");
            }
        }
        // The main scene has the character once.
        assert_eq!(g.scene("scenes/main.scene.yaml").instances().filter(|s| s.src.as_deref() == Some(&file("Hero"))).count(), 1);
    }
}

#[test]
fn a_new_arm_is_new_in_every_movement() {
    for older in [true, false] {
        let g = import("arm", older);
        let before = g.sheet(&[]);
        let shot = before.shot(&g, "before.png");
        let was = g.files();
        new_arm(&g, 1.0);
        assert_eq!(g.changed(&was), [file("arm")]);
        g.quiet();
        let after = g.sheet(&[]);
        let arms = after.all("arm");
        assert_eq!(arms.len(), after.cells().len() * 2);
        let (Some(a), Some(b)) = (shot, after.shot(&g, "after.png")) else { return };
        only_there(&a, &b, &arms, "a new arm");
        one_above_the_other(&g, &after, "both.png", ["before.png", "after.png"]);

        // With nothing in front of them, each arm is the other in a mirror.
        let mut bare = g.sheet(&[]);
        for part in ["body", "leg", "head", "hand"] { let c = bare.library.clips.get_mut(&file(part)).unwrap(); *c = Arc::new(Scene { layers: vec![], ..(**c).clone() }); }
        let c = bare.shot_at(&g, "arms.png", 2.0).unwrap();
        for cell in bare.cells() {
            let two: Vec<&Seen> = arms.iter().filter(|s| s.cell == cell).collect();
            let [l, r] = ["armL", "armR"].map(|n| *two.iter().find(|s| s.name == n).unwrap());
            let turned = |s: &Seen| { let [a, b, c, d, ..] = s.to.to_array(); a * d - b * c };
            assert!(turned(l) > 0.0 && turned(r) < 0.0);
            let (mut same, mut plain, mut n) = (0, 0, 0);
            for i in 1..40 { for j in 1..40 {
                let (u, v) = (l.size[0] * i as f32 / 40.0, l.size[1] * j as f32 / 40.0);
                let (p, q) = (l.point([u, v]), r.point([u, v]));
                if r.has(p, 1.0) || l.has(q, 1.0) { continue }
                n += 1;
                if far(c.at(p), c.at(q)) < 60 { same += 1; }
                if far(c.at(p), c.at(r.point([l.size[0] - u, v]))) < 60 { plain += 1; }
            } }
            assert!(n > 400 && same * 100 > n * 93 && plain * 100 < n * 85, "{cell:?}: {same} of {n} are the same, and {plain} when it is not mirrored");
        }
    }
}

#[test]
fn a_part_of_another_size_keeps_its_joint() {
    for older in [true, false] {
        let g = import("size", older);
        let clip = g.scene(&file("arm"));
        let z = zero(&clip, ARM);
        let shoulder: [f32; 2] = std::array::from_fn(|i| z[i] + SHOULDER[i] as f32);
        let places = |at: [f32; 2]| g.sheet(&[]).all("arm").iter().map(|s| s.point(at)).collect::<Vec<_>>();
        let was = places(shoulder);
        let apart = |now: &[[f32; 2]]| was.iter().zip(now).map(|(a, b)| (a[0] - b[0]).hypot(a[1] - b[1])).fold(0.0, f32::max);

        // Drawn half as large again around the joint, and the clip's size left alone: it sticks out, and nothing cuts it off.
        let before = g.sheet(&[]).shot(&g, "before.png");
        new_arm(&g, 1.5);
        assert_eq!(g.scene(&file("arm")).size, clip.size);
        assert!(apart(&places(shoulder)) < 0.01);
        let after = g.sheet(&[]);
        if let (Some(a), Some(b)) = (before, after.shot(&g, "after.png")) {
            one_above_the_other(&g, &after, "both.png", ["before.png", "after.png"]);
            assert!(a.differs(&b).iter().all(|(cell, all)| { let boxes: Vec<Seen> = after.all("arm").into_iter().filter(|s| s.cell == *cell).collect(); all.iter().any(|p| !boxes.iter().any(|s| s.has(*p, 2.0))) }), "a larger arm is seen outside its old box");
        }

        // With another size the instances press the whole clip into the box they have. The joint stays when it is the same
        // part of the new box.
        let write = |size: [f32; 2]| { let path = file("arm"); let (_, stamp) = g.project.read(&path).unwrap(); g.project.write(&path, &Scene { size, ..g.scene(&path) }.to_text(), Some(&stamp)).unwrap(); };
        write([clip.size[0] * 1.5, clip.size[1] * 2.0]);
        assert!(apart(&places([shoulder[0] * 1.5, shoulder[1] * 2.0])) < 0.01);
        // And it goes away when it is not. That is what the format cannot do, and what the skill tells the artist.
        assert!(apart(&places(shoulder)) > 0.5);
        g.quiet();
        assert!(include_str!("../../strobe-core/template/.agents/skills/clips/SKILL.md").contains("Drawing a clip anew"));
    }
}

#[test]
fn what_it_holds_and_wears_is_said_once() {
    for older in [true, false] {
        let g = import("looks", older);
        let plain = g.sheet(&[]);
        let shot = plain.shot(&g, "plain.png");
        let cells = plain.cells();
        for (h, held) in HELD.iter().enumerate() { for (c, clothes) in CLOTHES.iter().enumerate() {
            let now = g.sheet(&[("hand", held), ("clothes", clothes)]);
            let mut want = BTreeMap::new();
            for cell in &cells {
                for (name, part) in [("body", 10), ("armL", 11), ("armR", 11), ("legL", 12), ("legR", 12)] { want.insert((*cell, name.to_owned()), format!("art/{}.svg", part * 10 + c)); }
                want.insert((*cell, "head".into()), "art/130.svg".into());
                if h > 0 { want.insert((*cell, "hand".into()), format!("art/{}.svg", 140 + h)); }
            }
            assert_eq!(now.drawings(), want, "{held}, {clothes}");
            // Nothing has moved.
            for (a, b) in plain.seen().iter().filter(|s| s.src.ends_with(".clip.yaml")).zip(now.seen().iter().filter(|s| s.src.ends_with(".clip.yaml"))) { assert!(a.src == b.src && a.cell == b.cell && a.to == b.to); }
        } }
        let Some(a) = shot else { return };
        let held = g.sheet(&[("hand", "gun")]);
        only_there(&a, &held.shot(&g, "gun.png").unwrap(), &held.all("hand"), "a gun");
        let dressed = g.sheet(&[("clothes", "blue")]);
        only_there(&a, &dressed.shot(&g, "blue.png").unwrap(), &["body", "arm", "leg"].map(|p| dressed.all(p)).concat(), "blue clothes");
        let both = g.sheet(&[("clothes", "green"), ("hand", "sword")]);
        both.shot(&g, "both-set.png");
        one_above_the_other(&g, &both, "both.png", ["plain.png", "both-set.png"]);

        // On the character in the main scene it is one line.
        let main = "scenes/main.scene.yaml";
        let (old, stamp) = g.project.read(main).unwrap();
        let mut scene = strobe_core::scene_text::read("a.scene.yaml", &old).unwrap();
        for s in scene.layers.iter_mut().flat_map(|l| &mut l.keys).flat_map(|k| &mut k.shapes) { if s.src.as_deref() == Some(&file("Hero")) { s.set = [("hand", "bell"), ("clothes", "blue")].map(|(a, b)| (a.to_owned(), b.into())).into(); } }
        let was = g.files();
        g.project.write(main, &scene.to_text(), Some(&stamp)).unwrap();
        assert_eq!(g.changed(&was), [main]);
        g.quiet();
    }
}

#[test]
fn a_picture_can_take_the_place_of_the_head() {
    for older in [true, false] {
        let g = import("head", older);
        // A face, made with the player itself: 70 by 90 pixels, shown at half of that.
        let mut face = Scene { size: [70.0, 90.0], background: "#22c55e".into(), ..Scene::new("Face") };
        face.layers[0].keys[0].shapes = [(18.0, 30.0, 10.0, 14.0), (44.0, 30.0, 10.0, 14.0), (18.0, 62.0, 36.0, 8.0)].iter().enumerate().map(|(i, (x, y, w, h))| Shape { fill: Some("#0f172a".into()), ..Shape::new(format!("s{i}"), Kind::Rect, *x, *y, *w, *h) }).collect();
        if let Err(e) = export(&Job { project: g.project.clone(), scene: face, art: None, out: g.project.root().join("art/face.png"), from: 1, to: None, width: None, gentle: false }) { assert!(e.contains("graphics card"), "{e}"); eprintln!("skipped: no graphics card"); return }
        let before = g.sheet(&[]).shot(&g, "before.png").unwrap();
        let was = g.files();
        let path = file("head");
        let clip = g.scene(&path);
        // The neck is the zero point of the old head.
        let [x, y] = zero(&clip, HEAD);
        let new = Shape { src: Some("art/face.png".into()), ..Shape::new("face", Kind::Pixels, x - 17.5, y - 43.0, 35.0, 45.0) };
        g.edit(&path, &[json!({"do": "set_layer", "layer": clip.layers[0].id}), json!({"do": "select", "ids": [clip.layers[0].keys[0].shapes[0].id]}), json!({"do": "delete"}), json!({"do": "add_shape", "shape": new})]);
        assert_eq!(g.changed(&was), [path]);
        g.quiet();
        let after = g.sheet(&[]);
        let faces: Vec<Seen> = after.seen().into_iter().filter(|s| s.src == "art/face.png").collect();
        assert_eq!(faces.len(), after.cells().len());
        let shot = after.shot(&g, "after.png").unwrap();
        // The old head was a little wider than the new one, so where it was differs too.
        only_there(&before, &shot, &[faces.clone(), after.all("head")].concat(), "a new head");
        one_above_the_other(&g, &after, "both.png", ["before.png", "after.png"]);
        // In its own proportions: green on the forehead, dark in the mouth.
        for f in &faces {
            assert!(far(shot.at(f.point([17.5, 6.0])), [0x22, 0xC5, 0x5E]) < 12, "{:?}", f.cell);
            assert!(far(shot.at(f.point([18.0, 33.0])), [0x0F, 0x17, 0x2A]) < 12, "{:?}", f.cell);
        }
    }
}

#[test]
fn a_walk_has_the_keys_of_its_maker_and_one_can_be_moved() {
    let g = import("keys", true);
    for row in g.table("library").iter().filter(|r| r[3] == "sprite") { assert_eq!(row[row.len() - 1], "maker", "{row:?}"); }
    for ((_, name), theirs) in MOVES.iter().zip(movements()) {
        let c = g.scene(&file(name));
        assert_eq!(c.layers.iter().map(|l| &l.name).collect::<Vec<_>>(), theirs.iter().map(|l| &l.name).collect::<Vec<_>>());
        for (l, t) in c.layers.iter().zip(&theirs) {
            let mut at = 1;
            let want: Vec<(u32, Option<Ease>)> = t.keys.iter().map(|k| { let w = (at, (k.moves == 1).then_some(match k.ease { 0 => Ease::Linear, 100 => Ease::In, _ => Ease::Out })); at += k.long as u32; w }).collect();
            assert_eq!(l.keys.iter().map(|k| (k.at, k.tween)).collect::<Vec<_>>(), want, "{name}, {}", l.name);
        }
    }
    let path = file("walk");
    let before = g.scene(&path);
    let arm = before.layers.iter().find(|l| l.name == "arm").unwrap();
    let k = &arm.keys[1];
    let was = g.files();
    g.edit(&path, &[json!({"do": "set_layer", "layer": arm.id}), json!({"do": "set_frame", "frame": k.at}), json!({"do": "select", "ids": [k.shapes[0].id]}), json!({"do": "place", "x": k.shapes[0].x + 9.0, "y": k.shapes[0].y - 6.0})]);
    assert_eq!(g.changed(&was), [path.clone()]);
    let after = g.scene(&path);
    for (a, b) in before.layers.iter().zip(&after.layers) { for f in 1..=before.length {
        assert_eq!(shapes_at(a, f) != shapes_at(b, f), a.id == arm.id && f > arm.keys[0].at && f < arm.keys[2].at, "layer {}, frame {f}", a.name);
    } }
    g.quiet();
}

#[test]
fn the_effect_is_a_shape_tween_and_a_fade() {
    for older in [true, false] {
        let g = import("effect", older);
        let c = g.scene(&file("blast"));
        let [ring, blob] = &c.layers[..] else { panic!("{}", c.to_text()) };
        for l in [ring, blob] { assert_eq!(l.keys.iter().map(|k| (k.at, k.tween)).collect::<Vec<_>>(), [(1, Some(Ease::Linear)), (10, None)], "{}", l.name); }
        let [a, b] = [0, 1].map(|i| &blob.keys[i].shapes[0]);
        assert!(a.id == b.id && a.src == b.src && a.src != a.to && a.to == b.to && a.to.is_some());
        assert!(a.mix == 0.0 && b.mix > 0.85, "{} to {}", a.mix, b.mix);
        assert_eq!([0, 1].map(|i| ring.keys[i].shapes[0].opacity), [1.0, 0.0]);
        if older { assert_eq!([&ring.name, &blob.name], ["ring", "blob"]); }
    }
}
