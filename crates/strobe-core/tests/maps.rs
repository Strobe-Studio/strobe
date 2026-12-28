//! Maps as YAML: the example, comments that stay, mistakes with their line, what a check says, and hostile files.
use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use std::fs;
use std::time::{Duration, Instant};
use strobe_core::maps::{map_text, read_map};
use strobe_core::{Finding, Project, check};
use strobe_map::Map;

const EXAMPLE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../examples/first-bounce");
const HILL: &str = include_str!("../../../examples/first-bounce/levels/hill.map.yaml");

// ---- How much memory a test takes ----

struct Counted;
thread_local! { static NOW: Cell<isize> = const { Cell::new(0) }; static MOST: Cell<isize> = const { Cell::new(0) }; }
fn count(n: isize) { let _ = NOW.try_with(|now| { now.set(now.get() + n); let _ = MOST.try_with(|m| m.set(m.get().max(now.get()))); }); }
unsafe impl GlobalAlloc for Counted {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 { count(l.size() as isize); unsafe { System.alloc(l) } }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) { count(-(l.size() as isize)); unsafe { System.dealloc(p, l) } }
    unsafe fn realloc(&self, p: *mut u8, l: Layout, new: usize) -> *mut u8 { count(new as isize - l.size() as isize); unsafe { System.realloc(p, l, new) } }
}
#[global_allocator]
static MEMORY: Counted = Counted;

// ---- Reading and writing ----

fn changed(text: &str, from: &str, to: &str) -> String { assert_eq!(text.matches(from).count(), 1, "{from}"); text.replace(from, to) }

/// The same map with something else in its value.
fn with(map: &Map, change: impl FnOnce(&mut serde_json::Value)) -> Map { let mut v = map.to_value(); change(&mut v); Map::from_value(&v).unwrap() }

#[test]
fn the_example_stays_the_same() {
    let map = read_map(HILL).unwrap();
    assert_eq!(map_text(&map, None).as_deref(), Ok(HILL));
    assert_eq!(map_text(&map, Some(HILL)).as_deref(), Ok(HILL));
    assert_eq!(Map::parse(&map.to_value().to_string()), Ok(map.clone()));
    assert_eq!(map.objects.iter().map(|o| o.id.as_str()).collect::<Vec<_>>(), ["start", "coin-1", "way-in", "trap", "way-in-2"]);
    // One cell, one line. What people wrote stays, and so do rows that are shorter than the map.
    let mine = changed(&changed(&changed(HILL, "layers:\n", "# From below to above.\nlayers:\n"), "  things:\n", "  # Trees.\n  things: # all of them\n"), "at: [4.5, 1.5], set: {worth: 5}}", "at: [4.5, 1.50], set: {worth: 5}} # shiny");
    assert_eq!(read_map(&mine).as_ref(), Ok(&map));
    for text in [HILL.to_owned(), mine, HILL.replace('\n', "\r\n")] {
        let new = with(&map, |v| v["layers"]["things"]["rows"] = "t.......\n....tt..\n........\nH......k\n".into());
        assert_eq!(map_text(&new, Some(&text)), Ok(changed(&text, "....t...", "....tt..")));
    }
}

#[test]
fn only_what_differs_is_changed() {
    let map = read_map(HILL).unwrap();
    let text = changed(&changed(HILL, "  things:\n", "  # Trees.\n  things:\n"), "  coin-1:", "  # Money.\n  coin-1:");
    let to = |change: &dyn Fn(&mut serde_json::Value)| map_text(&with(&map, |v| change(v)), Some(&text)).unwrap();
    assert_eq!(to(&|v| v["objects"]["coin-1"]["at"][0] = 4.into()), changed(&text, "[4.5, 1.5]", "[4, 1.5]"));
    assert_eq!(to(&|v| v["view"]["kind"] = "square".into()), changed(&text, "kind: iso", "kind: square"));
    assert_eq!(to(&|v| { v["objects"].as_object_mut().unwrap().shift_remove("coin-1"); v["objects"]["trap"].as_object_mut().unwrap().shift_remove("covers"); }), changed(&changed(&text, "  coin-1: {clip: library/Coin.clip.yaml, at: [4.5, 1.5], set: {worth: 5}}\n", ""), " covers: [2, 1],", ""));
    // Layers and objects take their comments along to another place, and a new one may be in the middle.
    let turned = |v: &mut serde_json::Value, name: &str| { let o = v[name].as_object_mut().unwrap(); *o = std::mem::take(o).into_iter().rev().collect(); };
    let moved = to(&|v| { turned(v, "layers"); turned(v, "objects"); });
    let find = |s: &str| moved.find(s).unwrap_or_else(|| panic!("{s}\n{moved}"));
    assert!(find("layers:\n  # Trees.\n  things:") < find("  ground:") && find("  trap:") < find("  # Money.\n  coin-1:") && find("  coin-1:") < find("  start:"), "{moved}");
    let more = to(&|v| { let o = v["layers"].as_object_mut().unwrap(); o.shift_insert(1, "roofs".into(), serde_json::json!({ "legend": { "n": "grass", "1": "road" }, "hidden": true, "rows": "n1\n" })); });
    assert!(more.contains("gggrgggg\n  roofs:\n") && more.contains("  # Trees.\n  things:"), "{more}");
    // A layer that has nothing left stays, and all can go.
    let bare = to(&|v| v["layers"]["things"] = serde_json::json!({}));
    assert!(bare.contains("  # Trees.\n  things: {}\n"), "{bare}");
    assert!(!to(&|v| { v.as_object_mut().unwrap().shift_remove("layers"); }).contains("layers"));
    // Between brackets there are no lines to move.
    let flow = "{strobe: 1, name: A, size: [2, 1], view: {kind: iso, size: [4, 2]}, tiles: a.tiles.csv, layers: {a: {legend: {g: grass}, rows: gg}, b: {}}}\n";
    let new = with(&read_map(flow).unwrap(), |v| turned(v, "layers"));
    assert_eq!(read_map(&map_text(&new, Some(flow)).unwrap()), Ok(new));
}

#[test]
fn words_are_words() {
    // Nothing here is a number, or yes or no, though YAML would say so.
    let text = "strobe: 1\nname: 12\nsize: [3, 1]\nview: {kind: square, size: [16, 16]}\ntiles: levels/a.tiles.csv\nheights: 012\nlayers:\n  1:\n    name: no\n    legend: {y: 1, n: true, 1: null, ü: no}\n    rows: 1yn\n";
    let map = read_map(text).unwrap();
    assert_eq!(((0..3).map(|c| map.get(0, c, 0).unwrap()).collect::<Vec<_>>(), map.height(2, 0), map.name.as_str(), map.layers[0].called()), (vec!["null", "1", "true"], 2, "12", "no"));
    let whole = map_text(&map, None).unwrap();
    assert!(whole.contains("legend: {\"y\": \"1\", \"n\": \"true\", \"1\": \"null\", ü: \"no\"}\n    rows: |\n      1yn\n"), "{whole}");
    assert_eq!(read_map(&whole), Ok(map));
}

#[test]
fn a_mistake_has_its_line() {
    for (from, to, line, says) in [
        ("rrrrgggw", "rrrrgggwg", 19, "Ground, row 2 has 9 tiles, but the map is 8 wide."),
        ("....t...", "....x...", 27, "Things, row 1, column 4: x is not in the legend."),
        ("00012100", "0001-100", 9, "Heights, row 2, column 4"),
        ("t: tree", "tt: tree", 24, "\"tt\" is not one character"),
        ("damage: 10", "damage: [10]", 34, "damage in data"),
        ("strobe: 1\n", "", 1, "strobe is missing"),
        ("size: [8, 5]", "size: [8, 5", 4, "the ] of what begins in line 3"),
        ("up: 16", "down: 16", 4, "The view has no field \"down\""),
    ] {
        let w = read_map(&changed(HILL, from, to)).expect_err(to);
        assert_eq!(w.line, line, "{to}: {w}");
        assert!(w.says.contains(says), "{to}: {w}");
    }
    assert_eq!(read_map(&changed(HILL, "    rows: |\n      gg", "    rows: | # the ground\n      xg")).unwrap_err().line, 17);
}

// ---- Checking a project ----

fn copy(from: &std::path::Path, to: &std::path::Path) {
    fs::create_dir_all(to).unwrap();
    for e in fs::read_dir(from).unwrap().map(|e| e.unwrap()) { if e.path().is_dir() { copy(&e.path(), &to.join(e.file_name())) } else { fs::copy(e.path(), to.join(e.file_name())).unwrap(); } }
}

#[test]
fn a_check_sees_what_does_not_fit_together() {
    let dir = std::env::temp_dir().join(format!("strobe-maps-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    copy(EXAMPLE.as_ref(), &dir);
    let p = Project::open(dir.to_str().unwrap()).unwrap();
    const MAP: &str = "levels/hill.map.yaml";
    const SET: &str = "levels/meadow.tiles.csv";
    assert_eq!(check(&p), []);
    assert_eq!((p.map(MAP).unwrap().0.name.as_str(), p.tiles(SET).unwrap().0.iter().count()), ("Hill", 7));
    assert_eq!([MAP, SET, "a.map.yml", "a.csv"].map(strobe_core::project::kind), ["map", "tiles", "text", "table"]);
    let set = p.read(SET).unwrap().0;
    let says = |path: &str, from: &str, to: &str| -> Vec<(String, Option<u32>, String)> {
        let was = p.read(path).unwrap().0;
        p.write(path, &changed(&was, from, to), None).unwrap();
        let found = check(&p);
        p.write(path, &was, None).unwrap();
        found.into_iter().map(|Finding { path, line, says }| (path, line, says)).collect()
    };
    let one = |path: &str, from: &str, to: &str, at: (&str, Option<u32>), words: &str| {
        let found = says(path, from, to);
        assert!(found.len() == 1 && (found[0].0.as_str(), found[0].1) == at && found[0].2.contains(words), "{to}: {found:?}");
    };
    one(MAP, "gggrgggg\n      gggrgggg\n", "gggrgggg\n      gggrggggg\n", (MAP, Some(21)), "Ground, row 4 has 9 tiles");
    one(MAP, "w: water", "w: lava", (MAP, Some(15)), "Ground: w is lava, but levels/meadow.tiles.csv has no such tile");
    one(MAP, "meadow", "desert", (MAP, Some(5)), "uses levels/desert.tiles.csv, which does not exist");
    one(MAP, "Hero", "Villain", (MAP, Some(31)), "start uses library/Villain.clip.yaml, which does not exist");
    one(MAP, "worth: 5", "price: 5", (MAP, Some(32)), "coin-1 sets price, but Coin has no such setting");
    one(MAP, "worth: 5", "worth: much", (MAP, Some(32)), "it has to be a number of at least 0");
    one(MAP, "@coin-1", "@coin-2", (MAP, Some(34)), "trap: stops links to @coin-2, but there is no such object");
    one(MAP, "at: [5, 2]", "at: [7, 2]", (MAP, Some(34)), "trap is at [7, 2] and covers 2 by 1, which is outside the map: columns go from 0 to 7, rows from 0 to 4");
    one(MAP, "at: [3, 3]", "at: [-0.6, 3]", (MAP, Some(33)), "outside the map");
    one(MAP, "      H......k\n", "      H.H....k\n", (MAP, Some(25)), "Things: house at [2, 3] and house at [0, 3] are both on [2, 3]");
    one(SET, "grass.svg", "Grass.svg", (SET, None), "grass uses library/tiles/Grass.svg, but the file is called library/tiles/grass.svg");
    one(SET, "tone=#4aa8d8", "tone=blue", (SET, None), "water sets tone to \"blue\", but in Water it has to be a colour");
    one(SET, "tree.svg,,3,,", "tree.svg,,3,,a=1", (SET, None), "tree has something in set, but shows no clip");
    one(SET, "3x2", "3", (SET, None), "Row 7, house: covers is \"3\"");
    p.write("levels/bad.map.yaml", "a: [", None).unwrap();
    p.write("data/more.tiles.csv", &set, None).unwrap();
    let found = check(&p);
    assert_eq!(found.iter().map(|f| f.path.as_str()).collect::<Vec<_>>(), ["data/more.tiles.csv", "levels/bad.map.yaml"], "{found:?}");
    assert!(p.map("levels/bad.map.yaml").unwrap_err().starts_with("Line 1: "));
    fs::remove_dir_all(dir).unwrap();
}

// ---- Broken and hostile files ----

struct Chance(u64);
impl Chance { fn upto(&mut self, n: usize) -> usize { self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407); (self.0 >> 33) as usize % n.max(1) } }

#[test]
fn a_scene_brings_what_its_map_shows() {
    let dir = std::env::temp_dir().join(format!("strobe-shown-map-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    copy(EXAMPLE.as_ref(), &dir);
    let p = Project::open(dir.to_str().unwrap()).unwrap();
    let scene = |src: &str| format!("strobe: 1\nname: Shown\nsize: [640, 360]\nfps: 24\nlength: 24\nlayers:\n  - id: layer-1\n    name: Map\n    keys:\n      - at: 1\n        shapes:\n          - {{id: shape-1, kind: map, name: map, x: 0, y: 0, w: 640, h: 360, src: {src}, look: [4, 2], zoom: 1.5}}\n");
    fs::write(dir.join("scenes/shown.scene.yaml"), scene("levels/hill.map.yaml")).unwrap();
    // It is written again as it was read.
    let (shown, notes, _) = p.noted("scenes/shown.scene.yaml").unwrap();
    assert_eq!(strobe_core::scene_text::write("scenes/shown.scene.yaml", &shown, &notes), scene("levels/hill.map.yaml"));
    let read = || strobe_core::project::library(&p, &shown);
    let (l, wrong) = read();
    assert_eq!(wrong, [""; 0]);
    let names = |mut all: Vec<&String>| { all.sort(); all.into_iter().cloned().collect::<Vec<_>>() };
    assert_eq!((names(l.maps.keys().collect()), names(l.tiles.keys().collect())), (vec!["levels/hill.map.yaml".to_owned()], vec!["levels/meadow.tiles.csv".to_owned()]));
    assert_eq!(names(l.clips.keys().collect()), ["library/Coin.clip.yaml", "library/Hero.clip.yaml", "library/tiles/Water.clip.yaml"]);
    assert_eq!(names(l.art.keys().collect()), ["grass", "house", "ramp-north", "road", "tree"].map(|n| format!("library/tiles/{n}.svg")));
    assert_eq!(check(&p), []);
    let corners = |l: &strobe_player::Library| { let mut p = strobe_player::Painter::new(); p.begin([0.0, 0.0], 1.0); p.scene(&shown, 1, l); p.mesh.vertices.len() };
    let whole = corners(&l);
    // A tile set that cannot be read: nothing of the map is drawn, and it is said.
    let tiles = fs::read_to_string(dir.join("levels/meadow.tiles.csv")).unwrap();
    fs::write(dir.join("levels/meadow.tiles.csv"), "name\n").unwrap();
    let (l, wrong) = read();
    assert!(wrong.len() == 1 && wrong[0].starts_with("levels/meadow.tiles.csv: ") && corners(&l) == 0, "{wrong:?}");
    // The hero shows the map that he stands on.
    fs::write(dir.join("levels/meadow.tiles.csv"), tiles).unwrap();
    fs::write(dir.join("library/Hero.clip.yaml"), scene("levels/hill.map.yaml")).unwrap();
    let (l, wrong) = read();
    assert!(wrong.len() == 1 && wrong[0].ends_with(" is inside itself"), "{wrong:?}");
    assert!(corners(&l) <= whole);
    assert!(check(&p).iter().any(|f| f.path == "library/Hero.clip.yaml" && f.says == "is inside itself"));
    fs::write(dir.join("scenes/shown.scene.yaml"), scene("levels/gone.map.yaml")).unwrap();
    assert!(check(&p).iter().any(|f| f.path == "scenes/shown.scene.yaml" && f.says == "uses levels/gone.map.yaml, which does not exist"));
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn broken_files_get_a_sentence() {
    let json = read_map(HILL).unwrap().to_value().to_string();
    // 20,000 of them, in four parts beside each other.
    let good: usize = std::thread::scope(|s| {
        let parts: Vec<_> = (0..4).map(|part| { let json = &json; s.spawn(move || {
            let (mut chance, mut good) = (Chance(910 + part), 0);
            for n in 0..5000 {
                let text = if n % 2 == 0 { HILL } else { json };
                let mut bytes = text.as_bytes().to_vec();
                for _ in 0..1 + chance.upto(4) {
                    let from = chance.upto(bytes.len());
                    let to = (from + 1 + chance.upto(40)).min(bytes.len());
                    match chance.upto(4) {
                        0 if from < bytes.len() => bytes[from] = chance.upto(256) as u8,
                        1 if from < bytes.len() => bytes[from] = b"{}[]:,\"'|>-#@&*!\n\t 0"[chance.upto(20)],
                        2 => { bytes.drain(from..to); }
                        _ => { let twice = bytes[from..to].to_vec(); bytes.splice(to..to, twice); }
                    }
                }
                let text = String::from_utf8_lossy(&bytes);
                // The quickest of three, since the computer may be busy with something else.
                let took = (0..3).map(|_| {
                    let start = Instant::now();
                    let map = if n % 2 == 0 { read_map(&text).map_err(|w| w.says) } else { Map::parse(&text) };
                    let took = start.elapsed();
                    match map { Ok(_) => good += 1, Err(says) => assert!(says.ends_with('.') || says.ends_with('"'), "{says}") }
                    took
                }).find(|t| *t < Duration::from_millis(50));
                assert!(took.is_some(), "too slow:\n{text}");
            }
            good
        }) }).collect();
        parts.into_iter().map(|p| p.join().unwrap()).sum()
    });
    assert!(good > 300, "{good}");
}

#[test]
fn hostile_files_stay_small() {
    const FULL: usize = 8 * 1024 * 1024;
    let filled = |head: &str, with: &str, end: &str| format!("{head}{}{end}", with.repeat((FULL - head.len() - end.len()) / with.len()));
    let head = "strobe: 1\nname: A\nsize: [1024, 1024]\nview: {kind: iso, size: [64, 32]}\ntiles: a.tiles.csv\n";
    let largest = format!("{head}layers:\n{}", ["a", "b", "c"].map(|id| format!("  {id}:\n    legend: {{é: grass}}\n    rows: |\n{}", format!("      {}\n", "é".repeat(1024)).repeat(1024))).concat());
    let json = |with: &str| filled("{\"strobe\":1,\"data\":{\"a\":[", with, "0]}}");
    let mut late = vec![];
    for (what, text, ok) in [
        ("largest", largest, Some(true)),
        ("lists", filled("a: [", "[],", "]"), Some(false)),
        ("numbers", filled("a: [", "1,", "]"), Some(false)),
        ("lines", filled("", "- \n", ""), Some(false)),
        ("names", filled("a: {", "\"\": 1,", "}"), Some(false)),
        ("deep", filled("a: ", "[", ""), Some(false)),
        ("one word", filled("a: \"", "é", "\""), Some(false)),
        ("halves", filled("a: \"", "\\ud83d\\ude00", "\""), Some(false)),
        ("comments", filled(head, "#\n", ""), Some(true)),
        ("one row", filled(&format!("{head}heights: |\n  "), "0", "\n"), Some(false)),
        ("empty rows", filled(&format!("{head}heights: |\n  0\n"), "\n", "  0\n"), Some(false)),
        ("too long", "#".repeat(FULL + 1), Some(false)),
        ("json lists", json("[],"), None),
        ("json numbers", json("0,"), None),
        ("json text", json("\"\\u00e9\","), None),
        ("json one text", filled("{\"name\":\"", "\\u00e9", "\"}"), None),
        ("json deep", filled("", "[", ""), None),
    ] {
        MOST.set(NOW.get());
        let (before, start) = (NOW.get(), Instant::now());
        let done = match ok { Some(ok) => { let r = read_map(&text); assert_eq!(r.is_ok(), ok, "{what}: {:?}", r.as_ref().err()); r.is_ok() } None => Map::parse(&text).is_ok() };
        let (took, room) = (start.elapsed(), (MOST.get() - before) >> 20);
        eprintln!("{what}: {took:?}, {room} MB, {done}");
        if room > 100 || (!cfg!(debug_assertions) && took > Duration::from_secs(1)) { late.push(format!("{what}: {took:?}, {room} MB")); }
    }
    assert!(late.is_empty(), "{late:#?}");
}
