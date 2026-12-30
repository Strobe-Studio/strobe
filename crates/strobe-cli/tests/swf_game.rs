//! `strobe import-swf game.swf <folder> --game`, on small movies made here.
use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use strobe_player::{Blend, Key, Kind, Play, Scene, Shape, point, tween::shapes_at};
use swf::avm1::{types::{Action, Value}, write::Writer};
use swf::{BlendMode, Color, ColorTransform, FillStyle, Fixed8, Fixed16, Matrix, PlaceObject, PlaceObjectAction, Point, PointDelta, Rectangle, ShapeRecord, ShapeStyles, SwfStr, Tag, Twips};

// --- Making a movie -----------------------------------------------------------------

fn tw(n: f64) -> Twips { Twips::from_pixels(n) }
fn at(x: f64, y: f64) -> Matrix { mat([1.0, 0.0, 0.0, 1.0, x, y]) }
fn mat(m: [f64; 6]) -> Matrix { Matrix { a: Fixed16::from_f64(m[0]), b: Fixed16::from_f64(m[1]), c: Fixed16::from_f64(m[2]), d: Fixed16::from_f64(m[3]), tx: tw(m[4]), ty: tw(m[5]) } }
/// Turned by degrees after it was made larger, which below 0 mirrors it.
fn turned(deg: f64, sx: f64, sy: f64, x: f64, y: f64) -> Matrix { let (s, c) = deg.to_radians().sin_cos(); mat([c * sx, s * sx, -s * sy, c * sy, x, y]) }

fn bounds(b: [f64; 4]) -> Rectangle<Twips> { Rectangle { x_min: tw(b[0]), y_min: tw(b[1]), x_max: tw(b[0] + b[2]), y_max: tw(b[1] + b[3]) } }
fn edges([x, y, w, h]: [f64; 4], first: bool) -> Vec<ShapeRecord> {
    let line = |dx: f64, dy: f64| ShapeRecord::StraightEdge { delta: PointDelta::new(tw(dx), tw(dy)) };
    let style = first.then_some(1);
    vec![ShapeRecord::StyleChange(Box::new(swf::StyleChangeData { move_to: Some(Point::new(tw(x), tw(y))), fill_style_0: None, fill_style_1: style, line_style: None, new_styles: None })), line(w, 0.0), line(0.0, h), line(-w, 0.0), line(0.0, -h)]
}
fn fill(rgb: u32) -> Vec<FillStyle> { vec![FillStyle::Color(Color::from_rgb(rgb, 255))] }
/// A drawing of one rectangle: x, y, width, height from its zero point.
fn rect(id: u16, b: [f64; 4], rgb: u32) -> Tag<'static> {
    Tag::DefineShape(Box::new(swf::Shape { version: 3, id, shape_bounds: bounds(b), edge_bounds: bounds(b), flags: swf::ShapeFlag::empty(), styles: ShapeStyles { fill_styles: fill(rgb), line_styles: vec![] }, shape: edges(b, true) }))
}
fn morph(id: u16, a: [f64; 4], b: [f64; 4]) -> Tag<'static> {
    let end = |b, first| swf::MorphShape { shape_bounds: bounds(b), edge_bounds: bounds(b), fill_styles: fill(0x3366cc), line_styles: vec![], shape: edges(b, first) };
    Tag::DefineMorphShape(Box::new(swf::DefineMorphShape { version: 1, id, flags: swf::DefineMorphShapeFlag::empty(), start: end(a, true), end: end(b, false) }))
}
fn put(action: PlaceObjectAction, depth: u16) -> PlaceObject<'static> {
    PlaceObject { version: 2, action, depth, matrix: None, color_transform: None, ratio: None, name: None, clip_depth: None, class_name: None, filters: None, background_color: None, blend_mode: None, clip_actions: None, has_image: false, is_bitmap_cached: None, is_visible: None, amf_data: None }
}
fn tag(p: PlaceObject<'static>) -> Tag<'static> { Tag::PlaceObject(Box::new(p)) }
fn place(id: u16, depth: u16, m: Matrix) -> Tag<'static> { tag(PlaceObject { matrix: Some(m), ..put(PlaceObjectAction::Place(id), depth) }) }
fn named(id: u16, depth: u16, m: Matrix, name: &'static str) -> Tag<'static> { tag(PlaceObject { matrix: Some(m), name: Some(SwfStr::from_utf8_str(name)), ..put(PlaceObjectAction::Place(id), depth) }) }
fn shift(depth: u16, m: Matrix) -> Tag<'static> { tag(PlaceObject { matrix: Some(m), ..put(PlaceObjectAction::Modify, depth) }) }
fn gone(depth: u16) -> Tag<'static> { Tag::RemoveObject(swf::RemoveObject { depth, character_id: None }) }
fn sprite(id: u16, tags: Vec<Tag<'static>>) -> Tag<'static> { Tag::DefineSprite(swf::Sprite { id, num_frames: tags.iter().filter(|t| matches!(t, Tag::ShowFrame)).count() as u16, tags }) }
fn exports(all: &[(u16, &'static str)]) -> Tag<'static> { Tag::ExportAssets(all.iter().map(|(id, n)| swf::ExportedAsset { id: *id, name: SwfStr::from_utf8_str(n) }).collect()) }
fn label(n: &'static str) -> Tag<'static> { Tag::FrameLabel(swf::FrameLabel { label: SwfStr::from_utf8_str(n), is_anchor: false }) }
const SHOW: Tag<'static> = Tag::ShowFrame;
fn shows(n: usize) -> Vec<Tag<'static>> { (0..n).map(|_| SHOW).collect() }

enum Do { Say(&'static str), Zero, Act(Action<'static>) }
fn script(all: &[Do]) -> Tag<'static> {
    let mut out = vec![];
    let mut w = Writer::new(&mut out);
    for d in all {
        match d {
            Do::Say(s) => w.write_push(&[Value::Str(SwfStr::from_utf8_str(s))]).unwrap(),
            Do::Zero => w.write_push(&[Value::Int(0)]).unwrap(),
            Do::Act(a) => w.write_action(a).unwrap(),
        }
    }
    w.write_action(&Action::End).unwrap();
    Tag::DoAction(out.leak())
}
fn stop() -> Tag<'static> { script(&[Do::Act(Action::Stop)]) }

fn movie(tags: &[Tag]) -> Vec<u8> {
    let head = swf::Header { compression: swf::Compression::None, version: 8, stage_size: bounds([0.0, 0.0, 550.0, 400.0]), frame_rate: Fixed8::from_f32(24.0), num_frames: tags.iter().filter(|t| matches!(t, Tag::ShowFrame)).count() as u16 };
    let mut out = vec![];
    swf::write_swf(&head, tags, &mut out).unwrap();
    out
}

// --- Bringing it in -----------------------------------------------------------------

struct Got { dir: PathBuf, says: String }
impl Drop for Got { fn drop(&mut self) { if !std::thread::panicking() { let _ = std::fs::remove_dir_all(&self.dir); } } }

fn strobe(args: &[&str]) -> Output { Command::new(env!("CARGO_BIN_EXE_strobe")).args(args).output().unwrap() }
fn text(b: &[u8]) -> String { String::from_utf8_lossy(b).into_owned() }

fn import(name: &str, tags: &[Tag], more: &[&str]) -> Got {
    let dir = std::env::temp_dir().join(format!("strobe-swf-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("small_game.swf"), movie(tags)).unwrap();
    let (file, to) = (dir.join("small_game.swf"), dir.join("made"));
    let r = strobe(&[&["import-swf", file.to_str().unwrap(), to.to_str().unwrap()], more].concat());
    assert!(r.status.success(), "{}", text(&r.stderr));
    let got = Got { dir, says: text(&r.stdout) };
    let check = strobe(&["check", to.to_str().unwrap()]);
    assert_eq!((check.status.code(), text(&check.stdout)), (Some(0), String::new()));
    if more.contains(&"--game") { agree(tags, &to, 0.1); }
    got
}
fn game(name: &str, tags: &[Tag]) -> Got { import(name, tags, &["--game"]) }

impl Got {
    fn read(&self, path: &str) -> String { std::fs::read_to_string(self.dir.join("made").join(path)).unwrap_or_else(|e| panic!("{path}: {e}")) }
    fn clip(&self, name: &str) -> Scene { strobe_core::scene_text::read("a.scene.yaml", &self.read(&format!("library/{name}.clip.yaml"))).unwrap() }
    fn main(&self) -> Scene { strobe_core::scene_text::read("a.scene.yaml", &self.read("scenes/main.scene.yaml")).unwrap() }
    fn has(&self, path: &str) -> bool { self.dir.join("made").join(path).exists() }
    fn notes(&self) -> String { self.read("references/flash/README.md") }
    fn row(&self, symbol: u16) -> String { self.read("references/flash/library.csv").lines().find(|l| l.starts_with(&format!("{symbol},"))).unwrap_or("").to_owned() }
}

/// What a scene shows on a frame, back to front.
fn on(s: &Scene, frame: u32) -> Vec<Shape> { s.layers.iter().flat_map(|l| shapes_at(l, frame)).collect() }
fn ats(keys: &[Key]) -> Vec<(u32, bool)> { keys.iter().map(|k| (k.at, k.tween.is_some())).collect() }
/// Where its pivot is: what x and y are in game code.
fn pivot(s: &Shape) -> [f32; 2] { let [x, y] = s.pivot.unwrap_or([0.5; 2]); [s.x + s.w * x, s.y + s.h * y] }
#[track_caller]
fn near(a: [f32; 2], b: [f64; 2], by: f64) { assert!((a[0] as f64 - b[0]).hypot(a[1] as f64 - b[1]) <= by, "{a:?} is not {b:?}"); }

fn cells(line: &str) -> Vec<String> {
    let (mut out, mut inside) = (vec![String::new()], false);
    for c in line.chars() { match c { '"' => inside = !inside, ',' if !inside => out.push(String::new()), c => out.last_mut().unwrap().push(c) } }
    out
}

/// Holds every clip against the file, in every frame: each corner of each part lies where Flash's matrix puts it.
/// Plays the timelines by itself, so it does not repeat a mistake of the import. Gives how many it looked at.
fn agree(tags: &[Tag], project: &Path, by: f64) -> (usize, f64) {
    let read = |p: &str| std::fs::read_to_string(project.join(p)).unwrap();
    let files: HashMap<u16, (String, String)> = read("references/flash/library.csv").lines().skip(1).map(|l| { let c = cells(l); (c[0].parse().unwrap(), (c[3].clone(), c[4].clone())) }).collect();
    let clips: HashMap<&str, Scene> = files.values().filter(|f| f.1.ends_with(".clip.yaml")).map(|f| (f.1.as_str(), strobe_core::scene_text::read("a.scene.yaml", &read(&f.1)).unwrap())).collect();
    // The box each drawing on its own is drawn for.
    let boxes: HashMap<&str, [f64; 4]> = files.values().filter(|f| f.0 == "shape" && f.1.ends_with(".svg")).map(|f| {
        let svg = read(&f.1);
        let v: Vec<f64> = svg.split('"').nth(3).unwrap().split(' ').map(|n| n.parse().unwrap()).collect();
        (f.1.as_str(), [v[0], v[1], v[2], v[3]])
    }).collect();
    let main = strobe_core::scene_text::read("a.scene.yaml", &read("scenes/main.scene.yaml")).unwrap();
    let mut lines: Vec<(&Scene, &[Tag])> = vec![(&main, tags)];
    for t in tags { if let Tag::DefineSprite(s) = t && let Some((_, f)) = files.get(&s.id) { lines.push((clips.get(f.as_str()).unwrap_or_else(|| panic!("{} is {f}", s.id)), &s.tags)); } }
    let (mut looked, mut worst) = (0, 0.0f64);
    for (scene, tags) in lines {
        let (mut stage, mut frame, mut zero) = (BTreeMap::<u16, (u16, [f64; 6], bool)>::new(), 0, None);
        for t in tags {
            match t {
                Tag::RemoveObject(r) => { stage.remove(&r.depth); }
                Tag::PlaceObject(p) => {
                    let old = stage.get(&p.depth).copied();
                    let mut now = match (p.action, old) {
                        (PlaceObjectAction::Place(id), _) | (PlaceObjectAction::Replace(id), None) => (id, [1.0, 0.0, 0.0, 1.0, 0.0, 0.0], p.clip_depth.is_some()),
                        (PlaceObjectAction::Replace(id), Some(o)) => (id, o.1, o.2),
                        (_, Some(o)) => o,
                        _ => continue,
                    };
                    if let Some(m) = p.matrix { now.1 = [m.a.to_f64(), m.b.to_f64(), m.c.to_f64(), m.d.to_f64(), m.tx.to_pixels(), m.ty.to_pixels()]; }
                    stage.insert(p.depth, now);
                }
                Tag::ShowFrame => {
                    frame += 1;
                    let want: Vec<_> = stage.values().filter(|(id, _, mask)| !mask && files.contains_key(id)).collect();
                    let got = on(scene, frame);
                    // What is pressed flat is not drawn at all.
                    if want.iter().any(|w| (w.1[0] * w.1[3] - w.1[1] * w.1[2]).abs() < 1e-4) { continue }
                    assert_eq!(want.len(), got.len(), "{} frame {frame}", scene.name);
                    for ((id, m, _), s) in want.into_iter().zip(&got) {
                        let file = &files[id].1;
                        assert!(s.src.as_ref() == Some(file) && s.id.starts_with(&format!("{id}-")), "{} frame {frame}: {} is not {file}", scene.name, s.id);
                        // The box it was drawn for, from its own zero point.
                        let b: [f64; 4] = match clips.get(file.as_str()) {
                            Some(c) => { let p = s.pivot.unwrap_or([0.5; 2]).map(f64::from); let (w, h) = (c.size[0] as f64, c.size[1] as f64); [-w * if s.flip { 1.0 - p[0] } else { p[0] }, -h * p[1], w, h] }
                            None => match boxes.get(file.as_str()) { Some(b) => *b, None => continue },
                        };
                        let to = s.placing([b[2] as f32, b[3] as f32]);
                        for [u, v] in [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0], [1.0, 1.0]] {
                            let (x, y) = (b[0] + b[2] * u, b[1] + b[3] * v);
                            let want = [m[0] * x + m[2] * y + m[4], m[1] * x + m[3] * y + m[5]];
                            let p = to.transform_point(point((b[2] * u) as f32, (b[3] * v) as f32));
                            let off = [p.x as f64 - want[0], p.y as f64 - want[1]];
                            // A clip begins at the corner of its box: all of it is moved by the same.
                            let zero = *zero.get_or_insert_with(|| if std::ptr::eq(scene, &main) { [0.0; 2] } else { zero_of(scene, &clips, &main).unwrap_or(off) });
                            let far = (off[0] - zero[0]).hypot(off[1] - zero[1]);
                            worst = worst.max(far);
                            assert!(far <= by, "{} frame {frame}: {} is {far} away", scene.name, s.id);
                        }
                        looked += 1;
                    }
                }
                _ => {}
            }
        }
        assert_eq!(scene.length.max(1), frame.max(1), "{}", scene.name);
    }
    (looked, worst)
}

/// A clip's zero point in its own box, as its instances have it. None when it is nowhere.
fn zero_of(clip: &Scene, clips: &HashMap<&str, Scene>, main: &Scene) -> Option<[f64; 2]> {
    let file = clips.iter().find(|(_, c)| std::ptr::eq(*c, clip))?.0;
    let s = clips.values().chain([main]).flat_map(|c| c.instances()).find(|s| s.src.as_deref() == Some(file))?;
    let p = s.pivot.unwrap_or([0.5; 2]).map(f64::from);
    Some([clip.size[0] as f64 * if s.flip { 1.0 - p[0] } else { p[0] }, clip.size[1] as f64 * p[1]])
}

// --- The tests ----------------------------------------------------------------------

#[test]
fn what_only_code_uses_comes_along_under_its_name() {
    let g = game("names", &[
        rect(1, [0.0, 0.0, 40.0, 20.0], 0x00ff00), rect(2, [0.0, 0.0, 10.0, 10.0], 0xff0000),
        sprite(3, vec![label("grow"), place(1, 1, at(0.0, 0.0)), SHOW, label("rest, still"), SHOW]),
        sprite(4, vec![place(1, 1, at(5.0, 0.0)), SHOW]), sprite(5, vec![place(1, 1, at(6.0, 0.0)), SHOW]), sprite(6, vec![place(1, 1, at(7.0, 0.0)), SHOW]),
        sprite(7, vec![SHOW]), sprite(8, vec![SHOW]),
        exports(&[(3, "game.tiles.Grass"), (4, "Hero"), (5, "hero"), (6, "Game.Tiles.Sand"), (2, "dot"), (8, "why? \"me\"")]),
        named(7, 1, at(0.0, 0.0), "door"), SHOW,
    ]);
    let grass = g.clip("game/tiles/Grass");
    assert_eq!((grass.length, grass.fps, grass.name.as_str(), grass.labels.iter().map(|l| (l.at, l.name.as_str())).collect::<Vec<_>>()), (2, 24.0, "Grass", vec![(1, "grow"), (2, "rest, still")]));
    assert_eq!(g.row(3), "3,game.tiles.Grass,export,sprite,library/game/tiles/Grass.clip.yaml,2,\"1 grow, 2 rest, still\",0");
    assert_eq!((g.row(4), g.row(5)), ("4,Hero,export,sprite,library/Hero.clip.yaml,1,,0".into(), "5,hero,export,sprite,library/hero 2.clip.yaml,1,,0".into()));
    // One folder, whichever way it is written.
    assert_eq!(g.row(6), "6,Game.Tiles.Sand,export,sprite,library/game/tiles/Sand.clip.yaml,1,,0");
    // A drawing with a name is a clip although it stands nowhere, and so is an empty sprite.
    assert_eq!(on(&g.clip("dot"), 1)[0].src.as_deref(), Some("art/2.svg"));
    assert_eq!(g.row(7), "7,door,instance,sprite,library/door.clip.yaml,1,,1");
    assert_eq!(g.row(8), "8,\"why? \"\"me\"\"\",export,sprite,library/why me.clip.yaml,1,,0");
    assert_eq!(on(&g.main(), 1)[0].name.as_deref(), Some("door"));
    assert_eq!(g.says.lines().next(), Some("ActionScript 2, Flash 8, 24 frames a second, 550 by 400, 8 symbols"));
}

#[test]
fn a_part_is_one_clip_that_all_movements_name() {
    let walk = |id, x| sprite(id, vec![place(1, 1, at(x, 0.0)), place(2, 2, at(0.0, 0.0)), SHOW, shift(1, at(x + 9.0, 3.0)), SHOW]);
    let g = game("parts", &[
        rect(1, [-5.0, -5.0, 10.0, 30.0], 0xaa0000), rect(2, [0.0, 0.0, 8.0, 8.0], 0x00aa00), rect(9, [0.0, 0.0, 8.0, 8.0], 0x0000aa),
        walk(3, 0.0), walk(4, 20.0),
        sprite(5, vec![place(9, 1, at(1.0, 2.0)), SHOW]),
        sprite(6, vec![place(5, 1, at(3.0, 4.0)), place(3, 2, at(0.0, 0.0)), SHOW]),
        exports(&[(4, "run")]), place(6, 1, at(10.0, 10.0)), SHOW,
    ]);
    for s in [g.clip("Sprite 3"), g.clip("run")] {
        assert_eq!(s.clips().collect::<std::collections::BTreeSet<_>>().into_iter().collect::<Vec<_>>(), ["library/Shape 1.clip.yaml", "library/Shape 2.clip.yaml"]);
        assert_eq!(s.art().count(), 0);
        // The same one in both frames.
        assert_eq!(on(&s, 1)[0].id, on(&s, 2)[0].id);
    }
    assert!(g.row(1).ends_with(",2") && g.row(1).contains("Shape 1.clip.yaml"), "{}", g.row(1));
    assert_eq!(g.clip("Shape 1").art().collect::<Vec<_>>(), ["art/1.svg"]);
    // Used once, with one frame: a clip all the same. Its drawing stands nowhere else and is drawn where it is.
    let five = g.clip("Sprite 5");
    assert_eq!((on(&five, 1)[0].kind, on(&five, 1)[0].src.as_deref()), (Kind::Art, Some("art/9.svg")));
    assert!(!g.has("library/Shape 9.clip.yaml"));
    let six = on(&g.clip("Sprite 6"), 1);
    assert_eq!(six.iter().map(|s| s.src.as_deref().unwrap()).collect::<Vec<_>>(), ["library/Sprite 5.clip.yaml", "library/Sprite 3.clip.yaml"]);
}

#[test]
fn places_and_frames_are_those_of_the_old_scripts() {
    let mut tags = vec![rect(1, [-7.0, 13.0, 333.0, 57.0], 0x445566), sprite(2, vec![place(1, 1, at(0.0, 0.0)), SHOW]), rect(4, [30.0, 40.0, 5.0, 5.0], 0x112233), sprite(5, vec![place(4, 1, at(0.0, 0.0)), SHOW])];
    tags.extend(shows(12));
    tags.extend([label("start"), named(2, 1, at(100.0, 50.0), "hero"), place(5, 2, turned(30.0, 2.0, 2.0, 200.0, 60.0)), SHOW, SHOW]);
    let g = game("places", &tags);
    let s = g.main();
    assert_eq!((s.length, s.fps, s.size, s.labels[0].at), (14, 24.0, [550.0, 400.0], 13));
    assert!(on(&s, 12).is_empty());
    let now = on(&s, 13);
    near(pivot(&now[0]), [100.0, 50.0], 0.011);
    // Its zero point lies outside its box, and is still what x and y say.
    assert!(now[1].pivot.unwrap()[0] < 0.0, "{:?}", now[1]);
    near(pivot(&now[1]), [200.0, 60.0], 0.011);
    let c = g.clip("hero");
    assert!((335.0..336.0).contains(&c.size[0]) && (59.0..59.2).contains(&c.size[1]), "{:?}", c.size);
}

#[test]
fn mirrored_parts_in_mirrored_parts_stay_where_they_were() {
    // import() holds all corners in all frames against the matrices.
    let spin = |depth, sx: f64, sy: f64, by: f64| -> Vec<Tag<'static>> { (1..12).flat_map(|i| [shift(depth, turned(20.0 + i as f64 * by, sx, sy, 30.0 + i as f64 * 4.0, 10.0)), SHOW]).collect() };
    let mut arm = vec![place(1, 1, turned(20.0, -1.5, 1.0, 30.0, 10.0)), SHOW];
    arm.extend(spin(1, -1.5, 1.0, 7.0));
    let mut body = vec![place(2, 1, turned(20.0, 1.0, -0.8, 30.0, 10.0)), place(2, 2, turned(200.0, 1.0, 1.0, 5.0, 5.0)), place(1, 3, mat([-1.0, 0.0, 0.0, -1.0, 0.0, 0.0])), place(1, 4, mat([-1.2, 0.3, 0.5, 0.9, 4.0, 2.0])), SHOW];
    body.extend(spin(1, 1.0, -0.8, -11.0));
    let g = game("mirrored", &[rect(1, [-3.0, -4.0, 40.0, 12.0], 0xcc8800), sprite(2, arm), sprite(3, body), place(3, 1, turned(-35.0, -1.0, 1.0, 250.0, 200.0)), SHOW]);
    let b = on(&g.clip("Sprite 3"), 1);
    assert_eq!(b.iter().map(|s| s.flip).collect::<Vec<_>>(), [true, false, false, true]);
    // Both sides turned over is half a turn.
    assert_eq!((b[2].rot.abs(), b[2].skew), (180.0, 0.0));
    assert!(on(&g.main(), 1)[0].flip);
}

#[test]
fn one_that_jumps_leaves_the_others_their_tweens() {
    let mut tags = vec![rect(1, [0.0, 0.0, 20.0, 20.0], 0xff00ff)];
    for i in 0..12 {
        for d in 1..=3u16 { let m = at(i as f64 * 5.0 * d as f64, d as f64 * 30.0); tags.push(if i == 0 { place(1, d, m) } else { shift(d, m) }); }
        let m = at(if i % 2 == 0 { 0.0 } else { 400.0 }, 200.0);
        tags.push(if i == 0 { place(1, 4, m) } else { shift(4, m) });
        tags.push(SHOW);
    }
    let s = game("jump", &tags).main();
    assert_eq!(s.layers.len(), 4);
    for l in &s.layers[..3] { assert_eq!(ats(&l.keys), [(1, true), (12, false)]); }
    assert_eq!(s.layers[3].keys.len(), 12);
    assert!(s.layers[3].keys.iter().all(|k| k.tween.is_none()));
}

#[test]
fn shape_tweens_and_fades_have_two_keys() {
    let mut tags = vec![morph(1, [0.0, 0.0, 20.0, 20.0], [-10.0, 0.0, 60.0, 30.0]), rect(2, [0.0, 0.0, 10.0, 10.0], 0x222222), sprite(3, vec![place(2, 1, at(0.0, 0.0)), SHOW])];
    for i in 0..11u16 {
        let part = i as f64 / 10.0;
        let new = |id, d| if i == 0 { PlaceObjectAction::Place(id) } else { let _ = d; PlaceObjectAction::Modify };
        tags.push(tag(PlaceObject { matrix: Some(at(100.0, 100.0)), ratio: Some((part * 65535.0) as u16), ..put(new(1, 1), 1) }));
        let c = |a: f64| ColorTransform { a_multiply: Fixed8::from_f64(a), ..ColorTransform::IDENTITY };
        tags.push(tag(PlaceObject { matrix: Some(at(9.0, 9.0)), color_transform: Some(c(1.0 - part)), ..put(new(3, 2), 2) }));
        // Red comes over it.
        let red = ColorTransform { r_multiply: Fixed8::from_f64(1.0 - part), g_multiply: Fixed8::from_f64(1.0 - part), b_multiply: Fixed8::from_f64(1.0 - part), r_add: (part * 255.0) as i16, ..ColorTransform::IDENTITY };
        tags.push(tag(PlaceObject { matrix: Some(at(50.0, 9.0)), color_transform: Some(red), ..put(new(3, 3), 3) }));
        tags.push(SHOW);
    }
    let g = game("tweens", &tags);
    let s = g.main();
    for l in &s.layers[..2] { assert_eq!(ats(&l.keys), [(1, true), (11, false)]); }
    let (a, b) = (&s.layers[0].keys[0].shapes[0], &s.layers[0].keys[1].shapes[0]);
    assert_eq!((a.kind, a.src.as_deref(), a.to.as_deref(), a.mix, b.mix), (Kind::Art, Some("art/1-start.svg"), Some("art/1-end.svg"), 0.0, 1.0));
    near([a.x, a.y], [99.0, 99.0], 0.01);
    near([b.x, b.w], [89.0, 62.0], 0.01);
    let fade = &s.layers[1].keys;
    assert_eq!((fade[0].shapes[0].opacity, fade[1].shapes[0].opacity, fade[1].shapes[0].tint.is_none(), fade[1].shapes[0].tone), (1.0, 0.0, true, None));
    let red = on(&s, 11).remove(2);
    assert_eq!((red.tint.as_deref(), red.tinted, red.opacity), (Some("#ff0000"), 1.0, 1.0));
    assert!(g.row(1).contains(",morph,art/1-start.svg,"), "{}", g.row(1));
}

#[test]
fn a_clip_that_stops_is_held_or_plays_once() {
    let this = || [Do::Say("this"), Do::Act(Action::GetVariable)];
    let short = || script(&[Do::Say("this"), Do::Act(Action::GetVariable), Do::Act(Action::RemoveSprite)]);
    let long = || { let [a, b] = this(); script(&[Do::Zero, a, b, Do::Say("removeMovieClip"), Do::Act(Action::CallMethod), Do::Act(Action::Pop)]) };
    let three = |id, first: Option<Tag<'static>>, mid: Option<Tag<'static>>, last: Option<Tag<'static>>| {
        let mut t = vec![place(1, 1, at(id as f64, 0.0))];
        for s in [first, mid, last] { t.extend(s); t.push(SHOW); }
        sprite(id, t)
    };
    let mut tags = vec![rect(1, [0.0, 0.0, 9.0, 9.0], 0x123456),
        three(2, Some(stop()), None, None), three(3, None, None, Some(stop())), three(4, None, None, Some(short())), three(5, None, None, Some(long())),
        three(6, None, Some(stop()), None), three(7, None, None, Some(script(&[Do::Act(Action::Stop), Do::Act(Action::Play)]))), three(8, None, None, None),
        sprite(9, vec![place(8, 1, at(0.0, 0.0)), stop(), SHOW])];
    for id in 2..=9u16 { tags.push(place(id, id, at(id as f64 * 20.0, 0.0))); }
    tags.push(SHOW);
    let g = game("stops", &tags);
    let how: Vec<(Play, bool)> = on(&g.main(), 1).iter().map(|s| (s.play, s.once)).collect();
    let (own, once) = ((Play::Own, false), (Play::Own, true));
    assert_eq!(how, [(Play::Hold, false), once, once, once, own, own, own, own]);
    let n = g.notes();
    assert!(n.contains("Removes itself at its end. Here it plays once and stays on its last frame. 2 times: `Sprite 4`; `Sprite 5`"), "{n}");
    // Plan 594: a frame whose script only stops or plays gets a call instead of a note. Sprite 6 stops on frame 2, a
    // frame 584 does not cover, so it is a call; sprite 7's stop and play on the last frame is a call too.
    assert!(!n.contains("Stops here"), "{n}");
    assert!(!n.contains("A frame has a script"), "{n}");
    let stop = || vec![strobe_player::Action::Stop(true)];
    assert_eq!(g.clip("Sprite 6").calls.iter().map(|c| c.action.clone()).collect::<Vec<_>>(), stop());
    assert_eq!(g.clip("Sprite 7").calls.iter().map(|c| c.action.clone()).collect::<Vec<_>>(), stop());
}

#[test]
fn buttons_have_three_states() {
    use swf::ButtonState as S;
    let rec = |id, depth, states| swf::ButtonRecord { states, id, depth, matrix: at(2.0, 3.0), color_transform: ColorTransform::IDENTITY, filters: vec![], blend_mode: BlendMode::Normal };
    let button = |id, records| Tag::DefineButton2(Box::new(swf::Button { id, is_track_as_menu: false, records, actions: vec![] }));
    let g = game("buttons", &[
        rect(1, [0.0, 0.0, 50.0, 20.0], 0x990000), rect(2, [0.0, 0.0, 50.0, 20.0], 0x009900), rect(3, [0.0, 0.0, 90.0, 90.0], 0),
        button(4, vec![rec(1, 1, S::UP | S::DOWN), rec(2, 2, S::OVER), rec(3, 9, S::HIT_TEST)]),
        button(5, vec![rec(1, 1, S::UP), rec(2, 1, S::OVER)]),
        place(4, 1, at(0.0, 0.0)), place(5, 2, at(0.0, 50.0)), SHOW,
    ]);
    let shows = |name: &str| { let c = g.clip(name); assert_eq!(c.labels.iter().map(|l| (l.at, l.name.as_str())).collect::<Vec<_>>(), [(1, "up"), (2, "over"), (3, "down")]); (1..=3).map(|f| on(&c, f)[0].src.clone().unwrap()).collect::<Vec<_>>() };
    let [a, b] = [1, 2].map(|n| format!("library/Shape {n}.clip.yaml"));
    assert_eq!(shows("Button 4"), [a.clone(), b.clone(), a.clone()]);
    assert_eq!(shows("Button 5"), [a, b.clone(), b]);
    assert!(g.notes().contains("The area that can be pressed is left out for now") && g.row(3).is_empty(), "{}", g.notes());
}

#[test]
fn what_cannot_come_along_is_noted() {
    let mask = tag(PlaceObject { matrix: Some(at(0.0, 0.0)), clip_depth: Some(5), ..put(PlaceObjectAction::Place(1), 1) });
    let mixed = |id, d, b| tag(PlaceObject { version: 3, matrix: Some(at(0.0, 0.0)), blend_mode: Some(b), ..put(PlaceObjectAction::Place(id), d) });
    let tags = [
        rect(1, [0.0, 0.0, 30.0, 30.0], 0xffffff), rect(2, [0.0, 0.0, 60.0, 60.0], 0x808080), rect(3, [0.0, 0.0, 9.0, 9.0], 0x808080),
        sprite(4, vec![mask, place(2, 2, at(0.0, 0.0)), SHOW]),
        sprite(5, vec![place(3, 1, at(0.0, 0.0)), SHOW]), sprite(6, vec![place(5, 1, at(0.0, 0.0)), SHOW]), sprite(7, vec![SHOW]),
        exports(&[(4, "hidden"), (6, "UIScrollBar"), (7, "__Packages.game.Score")]),
        named(4, 1, at(0.0, 0.0), "play"), named(4, 2, at(0.0, 0.0), "enemy"), named(4, 3, at(0.0, 0.0), "enemy"),
        mixed(4, 4, BlendMode::Multiply), mixed(4, 5, BlendMode::Invert), place(6, 6, at(0.0, 0.0)), SHOW,
    ];
    let g = game("notes", &tags);
    let n = g.notes();
    for says in ["A mask is not drawn, and what it covered is drawn whole. Once: `hidden, frame 1: Shape 1`", "in invert", "own components are left out", "`UIScrollBar`", "One of Flash's own components stood here. Once: `main, frame 1: UIScrollBar`", "A class is only code, so it did not become a clip. Once: `game.Score`", "`play in main`", "`enemy2 in main`"] {
        assert!(n.contains(says) || says == "in invert" && n.contains("(invert, alpha or erase)"), "{says}\n{n}");
    }
    assert_eq!(on(&g.clip("hidden"), 1).iter().map(|s| s.src.as_deref().unwrap()).collect::<Vec<_>>(), ["art/2.svg"]);
    let s = on(&g.main(), 1);
    assert_eq!(s.iter().map(|s| (s.name.as_deref(), s.blend)).collect::<Vec<_>>(), [(Some("playClip"), Blend::Normal), (Some("enemy"), Blend::Normal), (Some("enemy2"), Blend::Normal), (None, Blend::Multiply), (None, Blend::Normal)]);
    // What only the component used went with it.
    assert!(g.says.contains("components: 3 symbols left out") && !g.has("library/UIScrollBar.clip.yaml") && g.row(5).is_empty() && g.row(3).is_empty(), "{}", g.says);
    let all = import("components", &tags, &["--game", "--components"]);
    assert!(all.has("library/UIScrollBar.clip.yaml") && all.has("library/Sprite 5.clip.yaml"));
}

#[test]
fn a_folder_with_something_in_it_is_refused() {
    let g = game("full", &[SHOW]);
    let (file, to) = (g.dir.join("small_game.swf"), g.dir.join("made"));
    let r = strobe(&["import-swf", file.to_str().unwrap(), to.to_str().unwrap(), "--game"]);
    assert!(!r.status.success() && text(&r.stderr).contains("is not empty"));
    let r = strobe(&["import-swf", file.to_str().unwrap(), g.dir.join("new").to_str().unwrap(), "--game", "--from", "2"]);
    assert!(!r.status.success() && text(&r.stderr).contains("Leave out --from"));
}

fn film() -> Vec<Tag<'static>> {
    let mut tags = vec![rect(1, [-10.0, -10.0, 20.0, 20.0], 0xff8800), morph(2, [0.0, 0.0, 20.0, 20.0], [-10.0, 0.0, 60.0, 30.0]),
        sprite(3, vec![place(1, 1, at(0.0, 0.0)), SHOW, shift(1, turned(30.0, -1.0, 1.0, 5.0, 0.0)), SHOW]),
        place(3, 1, at(100.0, 50.0)), tag(PlaceObject { matrix: Some(at(300.0, 200.0)), ratio: Some(0), ..put(PlaceObjectAction::Place(2), 2) }), named(1, 3, at(9.0, 9.0), "dot"), SHOW];
    for i in 1..6u16 { tags.extend([shift(3, at(9.0 + 20.0 * i as f64, 9.0)), tag(PlaceObject { ratio: Some(i * 10_000), ..put(PlaceObjectAction::Modify, 2) }), SHOW]); }
    tags.extend([gone(1), label("end"), stop(), SHOW]);
    tags
}

#[test]
fn without_game_it_is_a_film_as_before() {
    let g = import("film", &film(), &[]);
    let mut all = String::new();
    for f in ["art/1.svg", "art/2-end.svg", "art/2-start.svg", "docs/game-design.md"] { all += &format!("=== {f}\n{}", g.read(f)); }
    // Written by the version before --game was there, when scenes were JSON.
    all += &format!("=== scenes/main.scene.json\n{}=== strobe.yaml\n{}", g.main().to_text(), g.read("strobe.yaml"));
    assert_eq!(all, include_str!("film-before.txt"));
    assert!(!g.has("library") && !g.has("references"));
}

/// By hand, with a file of one's own: STROBE_SWF=game.swf STROBE_MADE=<its import> cargo test ... -- --ignored
#[test]
#[ignore = "needs a real file"]
fn a_real_file_agrees() {
    let buf = swf::decompress_swf(&std::fs::read(std::env::var("STROBE_SWF").unwrap()).unwrap()[..]).unwrap();
    let (looked, worst) = agree(&swf::parse_swf(&buf).unwrap().tags, Path::new(&std::env::var("STROBE_MADE").unwrap()), 0.25);
    println!("{looked} placements, at most {worst:.3} pixels away");
}
