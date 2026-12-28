//! The maker's own keys out of an older .fla, held against the .swf. Both files are made here from the same movements.
use std::collections::{BTreeMap, HashMap};
use std::path::PathBuf;
use std::process::{Command, Output};
use strobe_player::{Ease, Kind, Layer, Scene, Shape, point, tween::shapes_at};
use swf::{PlaceObjectAction, Tag};

mod movement;
use movement::{*, keys::Move};

// --- Bringing it in -------------------------------------------------------------------

struct Got { dir: PathBuf, says: String }
impl Drop for Got { fn drop(&mut self) { if !std::thread::panicking() { let _ = std::fs::remove_dir_all(&self.dir); } } }
fn strobe(args: &[&str]) -> Output { Command::new(env!("CARGO_BIN_EXE_strobe")).args(args).output().unwrap() }
fn text(b: &[u8]) -> String { String::from_utf8_lossy(b).into_owned() }
fn folder(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("strobe-keys-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}
fn import(name: &str, fla: &[u8], tags: &[Tag]) -> Got {
    let dir = folder(name);
    let at = |n: &str| dir.join(n).to_str().unwrap().to_owned();
    std::fs::write(at("old.fla"), fla).unwrap();
    std::fs::write(at("old.swf"), movie(tags)).unwrap();
    let r = strobe(&["import-fla", &at("old.fla"), &at("made"), "--swf", &at("old.swf")]);
    assert_eq!(r.status.code(), Some(0), "{}", text(&r.stderr));
    let check = strobe(&["check", &at("made")]);
    assert_eq!((check.status.code(), text(&check.stdout)), (Some(0), String::new()));
    Got { dir, says: text(&r.stdout) }
}
impl Got {
    fn read(&self, path: &str) -> String { std::fs::read_to_string(self.dir.join("made").join(path)).unwrap_or_else(|e| panic!("{path}: {e}")) }
    fn clip(&self, name: &str) -> Scene { strobe_core::scene_text::read("a.scene.yaml", &self.read(&format!("library/{name}.clip.yaml"))).unwrap() }
    fn notes(&self) -> String { self.read("references/flash/README.md") }
    /// name, from, file and keys of a symbol of the .swf.
    fn row(&self, id: u16) -> [String; 4] {
        let list = self.read("references/flash/library.csv");
        let row: Vec<&str> = list.lines().find(|l| l.starts_with(&format!("{id},"))).unwrap_or_else(|| panic!("{id} is not in the list")).split(',').collect();
        [row[1], row[2], row[4], row[row.len() - 1]].map(str::to_owned)
    }
    fn keys(&self, id: u16) -> String { self.row(id)[3].clone() }

    /// Holds a clip against the frames of its sprite. Gives how far the worst corner is, and where the clip's zero point is.
    fn agrees(&self, name: &str, tags: &[Tag]) -> (f64, [f64; 2]) {
        let clip = self.clip(name);
        let main = strobe_core::scene_text::read("a.scene.yaml", &self.read("scenes/main.scene.yaml")).unwrap();
        let file = format!("library/{name}.clip.yaml");
        let s = main.instances().find(|s| s.src.as_ref() == Some(&file)).unwrap_or_else(|| panic!("{name} is not on the stage"));
        // Nothing says what the main timeline is, so its instances still turn around their zero point.
        let zero: [f64; 2] = std::array::from_fn(|i| s.pivot.unwrap_or([0.5; 2])[i] as f64 * clip.size[i] as f64);
        let (mut stage, mut frame, mut worst) = (BTreeMap::<u16, (u16, M)>::new(), 0, 0.0f64);
        for t in tags {
            match t {
                Tag::RemoveObject(r) => { stage.remove(&r.depth); }
                Tag::PlaceObject(p) => {
                    let m = p.matrix.unwrap();
                    let id = match p.action { PlaceObjectAction::Place(id) => id, _ => stage[&p.depth].0 };
                    stage.insert(p.depth, (id, [m.a.to_f64(), m.b.to_f64(), m.c.to_f64(), m.d.to_f64(), m.tx.to_pixels(), m.ty.to_pixels()]));
                }
                Tag::ShowFrame => {
                    frame += 1;
                    let got: Vec<Shape> = clip.layers.iter().flat_map(|l| shapes_at(l, frame)).collect();
                    assert_eq!(got.len(), stage.len(), "{name}, frame {frame}");
                    for ((id, m), s) in stage.values().zip(&got) {
                        assert!(s.id.starts_with(&format!("{id}-")), "{name}, frame {frame}: {} is not {id}", s.id);
                        if s.kind != Kind::Clip { continue }
                        // A part's box has a pixel of room around it.
                        let (w, h) = (BOX[2] + 2.0, BOX[3] + 2.0);
                        let to = s.placing([w as f32, h as f32]);
                        for [u, v] in [[0.0, 0.0], [w, 0.0], [0.0, h], [w, h]] {
                            let (x, y) = (BOX[0] - 1.0 + u, BOX[1] - 1.0 + v);
                            let p = to.transform_point(point(u as f32, v as f32));
                            worst = worst.max((p.x as f64 - zero[0] - m[0] * x - m[2] * y - m[4]).hypot(p.y as f64 - zero[1] - m[1] * x - m[3] * y - m[5]));
                        }
                    }
                }
                _ => {}
            }
        }
        assert_eq!(clip.length, frame, "{name}");
        // The box of a clip may be a hundredth larger than what is in it.
        assert!(worst <= 0.52, "{name}: {worst} pixels away");
        (worst, zero)
    }
}
fn ats(l: &Layer) -> Vec<(u32, Option<Ease>)> { l.keys.iter().map(|k| (k.at, k.tween)).collect() }
fn names(s: &Scene) -> Vec<&str> { s.layers.iter().map(|l| l.name.as_str()).collect() }
/// A stage with these sprites on it.
fn stage(ids: &[u16]) -> Vec<Tag<'static>> { let mut t: Vec<Tag> = ids.iter().enumerate().map(|(i, id)| put(*id, i as u16 + 1, None, [1.0, 0.0, 0.0, 1.0, 100.0, 100.0])).collect(); t.push(Tag::ShowFrame); t }
/// Everything for one movement, number 50, called walk and exported as Walk.
fn walk(name: &str, theirs: Vec<L>, frames: &[L], new: bool) -> (Got, Vec<Tag<'static>>) {
    let mut ids: Vec<u16> = theirs.iter().flat_map(|l| &l.keys).flat_map(|k| &k.parts).map(|p| p.symbol).collect();
    ids.sort(); ids.dedup();
    let tags = bake(frames);
    let mut all: Vec<Tag> = ids.iter().flat_map(|id| body(*id)).collect();
    all.extend([rect(900, [0.0, 0.0, 50.0, 50.0]), rect(901, [3.0, 0.0, 50.0, 50.0]), morph(902, [0.0, 0.0, 20.0, 20.0], [40.0, 0.0, 60.0, 30.0]), sprite(50, bake(frames)), exports(&[(50, "Walk")])]);
    all.extend(stage(&[50]));
    let mut symbols: Vec<S> = ids.iter().map(|id| part(*id, &format!("part {id}"))).collect();
    symbols.push(symbol(50, "walk", "Walk", theirs));
    (import(name, &fla(&symbols, new), &all), tags)
}

/// Five parts in 15 frames, with keys at 1, 5, 10 and 15.
fn steps() -> Vec<L> {
    ["leg2", "leg", "body", "head", "arm"].iter().enumerate().map(|(i, n)| {
        let (n, i) = (*n, i as f64);
        let now = |deg: f64, up: f64| set(i as u16 + 1, deg, [1.0, 1.2], 0.0, [10.0, 2.0 + i], [40.0 + i * 25.0, 60.0 + up]);
        layer(n, vec![go(4, 0, now(-20.0, 0.0)), go(5, -100, now(15.0 + i, -6.0)), go(5, 100, now(-30.0, 3.0)), hold(1, vec![now(-20.0, 0.0)])])
    }).collect()
}

// --- The tests ------------------------------------------------------------------------

#[test]
fn a_walk_has_the_keys_its_maker_gave_it() {
    for new in [false, true] {
        let (g, tags) = walk(&format!("walk-{new}"), steps(), &steps(), new);
        let c = g.clip("Walk");
        assert_eq!(names(&c), ["leg2", "leg", "body", "head", "arm"]);
        let (_, zero) = g.agrees("Walk", &tags);
        for (l, theirs) in c.layers.iter().zip(steps()) {
            assert_eq!(ats(l), [(1, Some(Ease::Linear)), (5, Some(Ease::Out)), (10, Some(Ease::In)), (15, None)], "{}", l.name);
            for (k, p) in l.keys.iter().zip(theirs.keys.iter().map(|k| &k.parts[0])) {
                let (s, [u, v]) = (&k.shapes[0], k.shapes[0].pivot.unwrap());
                let far = ((s.x + u * s.w) as f64 - zero[0] - p.turn[0]).hypot((s.y + v * s.h) as f64 - zero[1] - p.turn[1]);
                assert!(far < 0.1, "{}, frame {}: it turns around a point {far} pixels away", l.name, k.at);
            }
        }
        assert_eq!(g.keys(50), "maker");
        // The parts have no exported names, but they are where the .fla says they are.
        assert_eq!(g.row(2), ["part 2", "fla", "library/part 2.clip.yaml", "maker"]);
        assert!(g.says.contains("Movements: 1 clip has the maker's own keys, 0 in part, 0 were worked out from the frames"), "{}", g.says);
        assert!(g.notes().contains("placed in walk at 15 of 15 frames"), "{}", g.notes());
    }
}

fn made_up(d: &mut Dice, symbol: u16) -> Vec<K> {
    let around = [d.from(-10.0, 40.0), d.from(-10.0, 50.0)];
    let (deg, slant, flip) = (d.from(-180.0, 180.0), d.from(-25.0, 25.0), if d.below(5) == 0 { -1.0 } else { 1.0 });
    let ends = [0, 1].map(|i| {
        let turn = if i == 0 { 0.0 } else { d.from(-170.0, 170.0) };
        let mut p = set(symbol, deg + turn, [flip * d.from(0.5, 2.0), d.from(0.5, 2.0)], slant + if i == 0 { 0.0 } else { d.from(-6.0, 6.0) }, around, [d.from(-150.0, 150.0), d.from(-150.0, 150.0)]);
        let dark = d.below(257) as i16;
        p.tone = [d.below(257) as i16, 0, dark, d.below(256 - dark.min(255) as usize) as i16, dark, 0, dark, 0];
        p
    });
    let [a, b] = ends;
    vec![go(2 + d.below(24) as u16, d.below(201) as i16 - 100, a), hold(1 + d.below(3) as u16, vec![b])]
}

#[test]
fn three_hundred_made_up_movements_are_read_and_agree() {
    let mut d = Dice(0x2545_F491_4F6C_DD1D);
    let all: Vec<Vec<L>> = (0..300).map(|i| vec![layer(&format!("move {i}"), made_up(&mut d, 1))]).collect();
    // Read exactly as written.
    for (i, layers) in all.iter().enumerate() {
        let rows = keys::read(&stream(layers, i % 2 == 0, &mut || NOISE.to_vec()));
        assert_eq!((rows.len(), rows[0].name.as_str(), rows[0].broken), (1, layers[0].name.as_str(), false));
        let mut at = 1;
        assert_eq!(rows[0].keys.len(), 2);
        for (k, w) in rows[0].keys.iter().zip(&layers[0].keys) {
            assert_eq!((k.at, k.long, k.moves, k.ease, k.parts.len()), (at, w.long as u32, if w.moves == 1 { Move::Motion } else { Move::Still }, w.ease, 1));
            let (p, q) = (&k.parts[0], &w.parts[0]);
            assert_eq!((p.symbol, p.turn, p.place), (q.symbol, q.turn, q.place));
            assert_eq!(p.tone, (std::array::from_fn(|i| q.tone[[2, 4, 6, 0][i]] as f32 / 256.0), std::array::from_fn(|i| q.tone[[3, 5, 7, 1][i]] as f32 / 255.0)));
            at += k.long;
        }
    }
    // And the same after the import, in every frame.
    let ids: Vec<u16> = (0..300).map(|i| 2 + i).collect();
    let export: Vec<&'static str> = ids.iter().map(|i| &*format!("Move{i}").leak()).collect();
    let frames: Vec<_> = all.iter().map(|l| bake(l)).collect();
    let mut tags: Vec<Tag> = body(1).into();
    for (id, l) in ids.iter().zip(&all) { tags.push(sprite(*id, bake(l))); }
    tags.push(exports(&ids.iter().copied().zip(export.iter().copied()).collect::<Vec<_>>()));
    tags.extend(stage(&ids));
    let mut symbols: Vec<S> = ids.iter().zip(&export).zip(all).map(|((id, e), l)| symbol(*id, "move", e, l)).collect();
    symbols.push(part(1, "arm"));
    let g = import("many", &fla(&symbols, true), &tags);
    let worst = export.iter().zip(&frames).map(|(e, f)| g.agrees(e, f).0).fold(0.0, f64::max);
    let own = ids.iter().filter(|i| g.keys(**i) == "maker").count();
    println!("{own} of 300 with the maker's keys, the worst corner {worst:.3} pixels away");
    assert!(own >= 270, "only {own} have the maker's keys");
    assert_eq!(g.row(1)[0], "arm");
}

#[test]
fn the_swf_wins() {
    // One key, 3 pixels to the side.
    let mut theirs = steps();
    let p = &mut theirs[4].keys[1].parts[0];
    p.turn[0] += 3.0; p.place[4] += 3.0;
    let (g, tags) = walk("moved", theirs, &steps(), true);
    g.agrees("Walk", &tags);
    let c = g.clip("Walk");
    assert_eq!(names(&c), ["leg2", "leg", "body", "head", "Layer 1"]);
    for l in &c.layers[..4] { assert_eq!(l.keys.iter().map(|k| k.at).collect::<Vec<_>>(), [1, 5, 10, 15]); }
    assert_eq!(g.keys(50), "some");
    assert!(g.notes().contains("Walk: layer arm, frame 5: 3.0 pixels away"), "{}", g.notes());
    assert!(g.says.contains("Movements: 0 clips have the maker's own keys, 1 in part, 0 were"), "{}", g.says);

    // One frame more: nothing in it can be held against the .swf.
    let mut theirs = steps();
    for l in &mut theirs { l.keys[3].long = 2; }
    let (g, tags) = walk("longer", theirs, &steps(), true);
    g.agrees("Walk", &tags);
    assert_eq!((names(&g.clip("Walk")), g.keys(50)), (vec!["Layer 1", "Layer 2", "Layer 3", "Layer 4", "Layer 5"], "baked".into()));
    assert!(g.notes().contains("Walk: 16 frames in the .fla, 15 in the .swf"), "{}", g.notes());
}

#[test]
fn only_the_layer_that_is_not_sure_comes_from_the_frames() {
    for (name, why) in [("motion", "layer body, frame 5: a motion of Flash CS4"), ("damaged", "layer body, a key could not be read")] {
        let mut theirs = steps();
        let k = &mut theirs[2].keys[1];
        if name == "motion" { k.moves = 3; } else { k.damaged = true; }
        let (g, tags) = walk(name, theirs, &steps(), false);
        g.agrees("Walk", &tags);
        // It is still between the same two.
        assert_eq!((names(&g.clip("Walk")), g.keys(50)), (vec!["leg2", "leg", "Layer 1", "head", "arm"], "some".into()));
        assert!(g.notes().contains(why), "{}", g.notes());
    }
}

#[test]
fn keys_of_every_kind_are_where_they_were() {
    let still = |x| hold(4, vec![at(1, x, 0.0), at(2, x, 60.0)]);
    let theirs = vec![
        // One of no frames comes first and is no key; what was on it stays for the next.
        layer("first", vec![K { long: 0, ..hold(0, vec![at(1, 0.0, 200.0)]) }, hold(12, vec![at(3, 90.0, 200.0)])]),
        layer("gap", vec![K { sound: true, label: "loud", ..still(0.0) }, hold(3, vec![]), K { label: "again", sound: true, ..go(5, 0, at(1, 30.0, 0.0)) }]),
        layer("short", vec![go(6, 0, at(2, 200.0, 0.0)), hold(1, vec![at(2, 260.0, 0.0)])]),
        layer("drawn", vec![K { drawn: Some((900, false)), ..hold(5, vec![]) }, K { drawn: Some((901, false)), ..hold(7, vec![]) }]),
        layer("shape", vec![K { drawn: Some((902, true)), moves: 2, ease: -100, ..hold(11, vec![]) }, K { drawn: Some((901, false)), ..hold(1, vec![]) }]),
    ];
    let mut frames = theirs.clone();
    frames[0].keys[1].parts.insert(0, at(1, 0.0, 200.0));
    let (g, _) = walk("kinds", theirs, &frames, true);
    let c = g.clip("Walk");
    assert_eq!(g.keys(50), "maker", "{}", g.notes());
    assert_eq!(names(&c), ["first", "gap", "short", "drawn", "shape"]);
    assert_eq!(c.layers.iter().map(|l| l.keys.iter().map(|k| (k.at, k.shapes.len())).collect::<Vec<_>>()).collect::<Vec<_>>(), [
        vec![(1, 2)], vec![(1, 2), (5, 0), (8, 1)], vec![(1, 1), (7, 1), (8, 0)], vec![(1, 1), (6, 1)],
        // Its last frame is not a drawing the morph can end with, so the tween ends one before that. An ease cut short is made of even parts.
        c.layers[4].keys.iter().map(|k| (k.at, 1)).collect(),
    ]);
    let shape = &c.layers[4].keys;
    assert!(shape[0].at == 1 && shape.last().unwrap().at == 12, "{shape:?}");
    for f in 1..=11 { let (got, t) = (shapes_at(&c.layers[4], f)[0].mix, (f - 1) as f32 / 11.0); assert!((got - t * (2.0 - t)).abs() <= 0.02, "frame {f}: {got}"); }
}

#[test]
fn a_shape_tween_is_one_tween() {
    let theirs = |ease| vec![layer("blob", vec![K { drawn: Some((902, true)), moves: 2, ease, ..hold(10, vec![]) }])];
    let (g, _) = walk("shape", theirs(0), &theirs(0), true);
    let c = g.clip("Walk");
    assert_eq!((names(&c), ats(&c.layers[0]), g.keys(50)), (vec!["blob"], vec![(1, Some(Ease::Linear)), (10, None)], "maker".into()));
    // The .swf has it another way.
    let (g, _) = walk("shape-other", theirs(-80), &theirs(0), true);
    assert_eq!((names(&g.clip("Walk")), g.keys(50)), (vec!["Layer 1"], "baked".into()));
    assert!(g.notes().contains("layer blob, frame 2: its shape tween is not as far"), "{}", g.notes());
}

#[test]
fn an_ease_with_a_number_becomes_even_tweens() {
    let theirs = vec![layer("ball", vec![go(20, -52, at(1, 0.0, 0.0)), hold(1, vec![at(1, 200.0, 40.0)])])];
    let (g, tags) = walk("ease", theirs.clone(), &theirs, true);
    g.agrees("Walk", &tags);
    let l = &g.clip("Walk").layers[0];
    let more = l.keys.len() - 2;
    assert!(more > 0 && l.keys[0].at == 1 && l.keys.last().unwrap().at == 21 && l.keys[..=more].iter().all(|k| matches!(k.tween, Some(Ease::Linear) | None)), "{:?}", ats(l));
    assert!(g.notes().contains(&format!("Walk: layer ball, frame 1: ease -52 became {more} key")), "{}", g.notes());
    assert_eq!(g.keys(50), "maker");
    // Turned over on the way: a cut.
    let theirs = vec![layer("ball", vec![go(6, 0, at(1, 0.0, 0.0)), hold(2, vec![set(1, 0.0, [-1.0, 1.0], 0.0, [0.0, 0.0], [9.0, 0.0])])])];
    let mut frames = theirs.clone();
    frames[0].keys[0].moves = 0;
    let (g, tags) = walk("mirrored", theirs, &frames, true);
    g.agrees("Walk", &tags);
}

#[test]
fn colours_run_evenly() {
    let tone = |x, tone| P { tone, ..at(1, x, 0.0) };
    let theirs = vec![
        layer("fade", vec![go(10, 0, at(1, 0.0, 0.0)), hold(1, vec![tone(50.0, [0, 0, 256, 0, 256, 0, 256, 0])])]),
        layer("tint", vec![go(10, 0, tone(0.0, [256, 0, 256, 0, 256, 0, 256, 0])), hold(1, vec![tone(0.0, [256, 0, 64, 191, 64, 48, 64, 0])])]),
        layer("both", vec![go(10, -60, tone(90.0, [200, 0, 128, 100, 128, 20, 128, 90])), hold(1, vec![tone(90.0, [100, 0, 30, 0, 30, 200, 30, 0])])]),
    ];
    let (g, tags) = walk("colours", theirs.clone(), &theirs, true);
    g.agrees("Walk", &tags);
    let c = g.clip("Walk");
    assert_eq!((names(&c), g.keys(50)), (vec!["fade", "tint", "both"], "maker".into()));
    for (l, k) in c.layers.iter().zip(theirs.iter().map(|l| &l.keys)) {
        for f in 0..=10u32 {
            let (a, b, t) = (&k[0].parts[0].tone, &k[1].parts[0].tone, eased(k[0].ease, f as f64 / 10.0));
            let want: Vec<f64> = (0..8).map(|i| (a[i] as f64 + (b[i] - a[i]) as f64 * t) / if i % 2 == 0 { 256.0 } else { 255.0 }).collect();
            let s = &shapes_at(l, f + 1)[0];
            assert!((s.opacity as f64 - want[0]).abs() < 0.022, "{}, frame {}: {} is not {}", l.name, f + 1, s.opacity, want[0]);
            // Laid over grey, which shows both what is multiplied and what is added.
            let over = s.tint.as_deref().and_then(strobe_player::format::color).unwrap_or_default();
            for i in 0..3 {
                let base = s.tone.map_or(0.5, |t| 0.5 * t[i] + t[i + 3]);
                let got = (base * (1.0 - s.tinted) + over[i] * s.tinted) as f64;
                assert!((got - want[2 + i * 2] * 0.5 - want[3 + i * 2]).abs() < 0.032, "{}, frame {}: {got}", l.name, f + 1);
            }
        }
    }
    // Another colour in the .fla than in the .swf.
    let mut other = theirs.clone();
    other[0].keys[1].parts[0].tone[0] = 60;
    let (g, _) = walk("other-colour", other, &theirs, true);
    assert!(g.keys(50) == "some" && g.notes().contains("layer fade, frame 2: another colour"), "{}", g.notes());
}

#[test]
fn every_part_of_a_character_gets_its_symbol() {
    // Only the outermost one is exported. The same arm and leg are in all three movements.
    let moves: Vec<Vec<L>> = (0..3).map(|n| {
        let a = |deg: f64, x: f64| set(11, deg, [1.0, 1.0], 0.0, [5.0, 5.0], [x, 20.0]);
        vec![layer("leg", vec![go(6, 0, at(12, 0.0, 50.0 + n as f64 * 7.0)), hold(1, vec![at(12, 30.0, 50.0)])]), layer("arm", vec![go(6, 0, a(0.0, 10.0)), hold(1, vec![a(40.0 + n as f64 * 9.0, 60.0)])])]
    }).collect();
    let hero = vec![layer("moves", (0..3).map(|n| hold(1, vec![at(20 + n, n as f64 * 3.0, 0.0)])).collect())];
    let mut tags: Vec<Tag> = [11, 12].into_iter().flat_map(body).collect();
    for (n, m) in moves.iter().enumerate() { tags.push(sprite(20 + n as u16, bake(m))); }
    tags.extend([sprite(50, bake(&hero)), exports(&[(50, "Hero")])]);
    tags.extend(stage(&[50]));
    let mut symbols = vec![part(11, "arm"), part(12, "leg"), symbol(50, "hero", "Hero", hero)];
    for (n, m) in moves.into_iter().enumerate() { symbols.push(symbol(20 + n as u16, ["walk", "run", "wave"][n], "", m)); }
    let g = import("character", &fla(&symbols, false), &tags);
    for (id, name) in [(11, "arm"), (12, "leg"), (20, "walk"), (21, "run"), (22, "wave")] { assert_eq!(g.row(id), [name.into(), "fla".into(), format!("library/{name}.clip.yaml"), "maker".into()]); }
    assert_eq!(g.row(50)[..2], ["Hero", "export"]);
    for m in ["walk", "run", "wave"] { assert!(g.clip(m).clips().any(|c| c == "library/arm.clip.yaml")); }
    assert!(g.says.contains("Names: 1 exported, 5 from the .fla, 0 from instances, 0 only a number"), "{}", g.says);
}

#[test]
fn what_lies_at_one_place_is_told_apart_by_what_moves() {
    // Both begin at the same place. One moves away, on the second key.
    let one = |a: P, b: P| vec![layer("a", vec![go(5, 0, at(1, 0.0, 0.0)), hold(1, vec![a])]), layer("b", vec![go(5, 0, at(2, 0.0, 0.0)), hold(1, vec![b])])];
    let l = one(at(1, 60.0, 0.0), at(2, 0.0, 60.0));
    let (g, _) = walk("apart", l.clone(), &l, true);
    assert_eq!([g.row(1)[0].clone(), g.row(2)[0].clone()], ["part 1", "part 2"]);
    // These never differ. Nothing is said about which is which, and the picture is right all the same.
    let l = one(at(1, 60.0, 0.0), at(2, 60.0, 0.0));
    let (g, tags) = walk("together", l.clone(), &l, true);
    g.agrees("Walk", &tags);
    for id in [1, 2] { assert_eq!((g.row(id)[1].as_str(), g.keys(id)), ("number", "baked".into())); }

    // Two instances with different names are not the same thing, wherever they are.
    let named = |n| vec![layer("a", vec![hold(2, vec![P { name: Some(n), ..at(1, 5.0, 5.0) }])])];
    for (theirs, keys) in [("eye", "maker"), ("", "maker"), ("ear", "baked")] {
        let (g, _) = walk(&format!("named-{theirs}"), named(theirs), &named("eye"), theirs.is_empty());
        assert_eq!(g.keys(50), keys, "{theirs}: {}", g.notes());
    }
}

#[test]
fn a_clip_that_would_get_two_symbols_gets_none() {
    // In one movement the arm stands where the other has the leg, and the .swf has the same clip in both places.
    let theirs = |id| vec![layer("limb", vec![hold(2, vec![at(id, 10.0, 0.0)])])];
    let hand = vec![layer("hand", vec![hold(1, vec![at(3, 4.0, 4.0)])])];
    let mut tags: Vec<Tag> = body(3).into();
    tags.extend([sprite(1, bake(&hand)), sprite(50, bake(&theirs(1))), sprite(51, bake(&theirs(1))), exports(&[(50, "Walk"), (51, "Run")])]);
    tags.extend(stage(&[50, 51]));
    let g = import("twice", &fla(&[symbol(1, "arm", "", hand.clone()), symbol(2, "leg", "", hand), part(3, "finger"), symbol(50, "walk", "Walk", theirs(1)), symbol(51, "run", "Run", theirs(2))], true), &tags);
    // What was found only through it is not sure either.
    for id in [1, 3] { assert_eq!((g.row(id)[1].as_str(), g.keys(id)), ("number", "baked".into())); }
    assert!(g.notes().contains("A clip fits two symbols of the .fla, so it is taken for neither") && g.notes().contains("arm, leg"), "{}", g.notes());
}

#[test]
fn scripts_stand_under_their_frames() {
    let script = |long, script| K { script, ..hold(long, vec![]) };
    let theirs = vec![layer("actions", vec![script(4, "stop();"), script(8, ""), script(2, "gotoAndPlay(\"rest\");"), script(1, "stop();")]), layer("more", vec![script(6, ""), script(9, "attack();")])];
    let (g, tags) = walk("scripts", theirs.clone(), &theirs, true);
    let file = g.read("references/flash/scripts/library/walk.as");
    assert_eq!(file, "// Symbol \"walk\", clip library/Walk. 3 scripts, in the order of the frames.\n\n// ---- frame 1, layer \"actions\"; frame 15, layer \"actions\"\nstop();\n\n// ---- frame 7, layer \"more\"\nattack();\n\n// ---- frame 13, layer \"actions\"\ngotoAndPlay(\"rest\");\n");
    // The .swf has its actions on the same frames.
    let mut said: Vec<usize> = file.split("frame ").skip(1).filter_map(|s| s.split(',').next()?.parse().ok()).collect();
    said.sort();
    let mut frame = 1;
    let mut real = vec![];
    for t in &tags { match t { Tag::ShowFrame => frame += 1, Tag::DoAction(_) => real.push(frame), _ => {} } }
    assert_eq!(said, real);
    // Without a .swf they are known as well. In a layer that is damaged they are not.
    let mut broken = theirs;
    broken[1].keys[1].damaged = true;
    let dir = folder("scripts-alone");
    std::fs::write(dir.join("a.fla"), fla(&[symbol(50, "walk", "", broken)], false)).unwrap();
    assert!(strobe(&["import-fla", dir.join("a.fla").to_str().unwrap(), dir.join("made").to_str().unwrap()]).status.success());
    let file = std::fs::read_to_string(dir.join("made/references/flash/scripts/library/walk.as")).unwrap();
    assert!(file.contains("The frames some stood on are not known.") && file.contains("// ---- frame 13, layer \"actions\"\n") && file.ends_with("// ---- 3 of 3, on a frame\nattack();\n"), "{file}");
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn what_only_looks_like_a_record_does_no_harm() {
    // Four files of 500 streams each, side by side.
    let all: Vec<[usize; 3]> = std::thread::scope(|s| (0..4).map(|n| s.spawn(move || among_noise(n))).collect::<Vec<_>>().into_iter().map(|t| t.join().unwrap()).collect());
    let [own, part, keyed] = std::array::from_fn(|i| all.iter().map(|a| a[i]).sum::<usize>());
    println!("{own} of 2000 whole, {part} in part, {keyed} layers with the maker's keys");
    // Some streams have only harmless noise in them, and some do not.
    assert!(own > 200 && own + part < 1900, "{own} whole, {part} in part");
}

/// How many clips are whole, how many in part, and how many layers have the maker's keys.
fn among_noise(round: u64) -> [usize; 3] {
    let mut d = Dice(0x9E37_79B9_7F4A_7C15 + round);
    let mut noise = Dice(0xD1B5_4A32_D192_ED03 + round);
    // Bytes of a drawing: anything, now and then with a whole record or a piece of one in it.
    let mut drawing = || -> Vec<u8> {
        let mut b: Vec<u8> = (0..noise.below(60)).map(|_| [0, 0xFF, 0xFE, 1, noise.below(256) as u8][noise.below(5)]).collect();
        let new = noise.below(4) > 0;
        let like = match noise.below(24) {
            0 => thing(&at(1 + noise.below(3) as u16, noise.from(-99.0, 99.0), 0.0), new),
            1 => ending(&hold(noise.below(9) as u16, vec![]), new),
            2 => ending(&K { damaged: true, ..hold(3, vec![]) }, new),
            3 => last("nothing", new),
            _ => vec![],
        };
        let whole = noise.below(2) == 0;
        b.extend(&like[..if whole || like.is_empty() { like.len() } else { noise.below(like.len()) }]);
        b.extend((0..noise.below(20)).map(|_| noise.below(256) as u8));
        b
    };
    let (mut own, mut part_of, mut keyed) = (0, 0, 0);
    let ids: Vec<u16> = (0..500).map(|i| 10 + i).collect();
    let export: Vec<&'static str> = ids.iter().map(|i| &*format!("Move{i}").leak()).collect();
    let all: Vec<Vec<L>> = ids.iter().map(|_| (0..2).map(|n| {
        let x = d.from(-90.0, 90.0);
        let step = 2 + d.below(6) as u16;
        layer(["one", "two"][n], vec![go(step, 0, at(n as u16 + 1, x, 0.0)), go(8 - step + 1, 0, at(n as u16 + 1, x + 40.0, 30.0)), hold(2, vec![at(n as u16 + 1, x, 60.0)])])
    }).collect()).collect();
    let frames: Vec<_> = all.iter().map(|l| bake(l)).collect();
    let mut tags: Vec<Tag> = [1, 2].into_iter().flat_map(body).collect();
    for (id, l) in ids.iter().zip(&all) { tags.push(sprite(*id, bake(l))); }
    tags.push(exports(&ids.iter().copied().zip(export.iter().copied()).collect::<Vec<_>>()));
    tags.extend(stage(&ids));
    let symbols: Vec<S> = ids.iter().zip(&export).zip(&all).map(|((id, e), l)| symbol(*id, "move", e, l.clone())).collect();
    let g = import(&format!("noise-{round}"), &fla_with(&symbols, true, &mut drawing), &tags);
    for (((id, e), f), l) in ids.iter().zip(&export).zip(&frames).zip(&all) {
        g.agrees(e, f);
        match g.keys(*id).as_str() { "maker" => own += 1, "some" => part_of += 1, _ => {} }
        let want: HashMap<&str, Vec<u32>> = l.iter().map(|l| (l.name.as_str(), vec![1, 1 + l.keys[0].long as u32, 10])).collect();
        for made in g.clip(e).layers.iter().filter(|m| !m.name.starts_with("Layer ")) {
            keyed += 1;
            assert_eq!(Some(&made.keys.iter().map(|k| k.at).collect()), want.get(made.name.as_str()), "{e}, layer {}", made.name);
        }
    }
    [own, part_of, keyed]
}

#[test]
fn damaged_files_are_no_danger() {
    let mut symbols: Vec<S> = (1..=5).map(|id| part(id, "part")).collect();
    symbols.push(symbol(50, "walk", "Walk", steps()));
    let whole = fla(&symbols, true);
    let bytes = stream(&steps(), true, &mut || NOISE.to_vec());
    let mut tags: Vec<Tag> = (1..=5).flat_map(body).collect();
    tags.extend([sprite(50, bake(&steps())), exports(&[(50, "Walk")])]);
    tags.extend(stage(&[50]));
    let dir = folder("fuzz");
    let path = |n: &str| dir.join(n).to_str().unwrap().to_owned();
    std::fs::write(path("a.swf"), movie(&tags)).unwrap();
    let mut d = Dice(0x2545_F491_4F6C_DD1D);
    let mut read = 0;
    for i in 0..5000 {
        let mut hurt = |data: &[u8]| {
            let mut data = data.to_vec();
            if d.below(4) == 0 { data.truncate(d.below(data.len())); }
            for _ in 0..=d.below(12) { if !data.is_empty() { let at = d.below(data.len()); data[at] = [0, 0xFF, 0xFE, 1, 0x7F, d.below(256) as u8][d.below(6)]; } }
            data
        };
        let rows = keys::read(&hurt(&bytes));
        for r in &rows { for (k, key) in r.keys.iter().enumerate() { for p in 0..key.parts.len() { keys::stands(r, k, p, key.at + key.long - 1); } } }
        let data = hurt(&whole);
        if let Ok(f) = older::read(&data) { read += 1; for s in &f.streams { keys::read(&s.bytes); } }
        // Some go all the way.
        if i % 100 == 0 {
            std::fs::write(path("a.fla"), &data).unwrap();
            let r = strobe(&["import-fla", &path("a.fla"), &path(&format!("made-{i}")), "--swf", &path("a.swf")]);
            assert!(matches!(r.status.code(), Some(0 | 1)), "file {i}: {}", text(&r.stderr));
        }
    }
    assert!((500..5000).contains(&read), "{read} of the files could still be read");
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn without_a_fla_nothing_is_said_about_keys() {
    let dir = folder("alone");
    let path = |n: &str| dir.join(n).to_str().unwrap().to_owned();
    let mut tags: Vec<Tag> = (1..=5).flat_map(body).collect();
    tags.extend([sprite(50, bake(&steps())), exports(&[(50, "Walk")])]);
    tags.extend(stage(&[50]));
    std::fs::write(path("a.swf"), movie(&tags)).unwrap();
    let r = strobe(&["import-swf", &path("a.swf"), &path("made"), "--game"]);
    assert!(r.status.success() && !text(&r.stdout).contains("Movements"));
    let g = Got { says: text(&r.stdout), dir };
    assert!(g.read("references/flash/library.csv").starts_with("symbol,name,from,kind,file,frames,labels,used\n") && !g.notes().contains(".fla"));
    assert_eq!(names(&g.clip("Walk")), ["Layer 1", "Layer 2", "Layer 3", "Layer 4", "Layer 5"]);
}
