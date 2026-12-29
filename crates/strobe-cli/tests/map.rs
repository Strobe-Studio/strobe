//! strobe map picture: a map to look at, and that a scene shows nothing of what is only for looking.
use serde_json::json;
use std::fs;
use std::path::{Path, PathBuf};
use strobe_cli::tools::{Answer, Place, Wrong, call};
use strobe_core::Project;

const HILL: &str = "levels/hill.map.yaml";

fn copy(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for e in fs::read_dir(from).unwrap().flatten() { if e.path().is_dir() { copy(&e.path(), &to.join(e.file_name())) } else { fs::copy(e.path(), to.join(e.file_name())).unwrap(); } }
}

struct Room(PathBuf);
impl Drop for Room { fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); } }
impl Room {
    fn new(name: &str) -> Room {
        let r = Room(std::env::temp_dir().join(format!("strobe-map-{name}-{}", std::process::id())));
        let _ = fs::remove_dir_all(&r.0);
        copy(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/first-bounce"), &r.0.join("film"));
        r
    }
    fn at(&self, path: &str) -> PathBuf { self.0.join("film").join(path) }
    fn change(&self, path: &str, from: &str, to: &str) { let t = fs::read_to_string(self.at(path)).unwrap(); assert!(t.contains(from), "{from}"); fs::write(self.at(path), t.replace(from, to)).unwrap(); }
    fn call(&self, tool: &str, input: serde_json::Value) -> Result<Answer, Wrong> { call(&Place { project: Some(Project::open(self.at("").to_str().unwrap()).unwrap()) }, tool, input) }
    fn map(&self, more: serde_json::Value) -> Result<Answer, Wrong> {
        let mut input = json!({ "do": "picture", "path": HILL, "out": self.0.join("a.png") });
        input.as_object_mut().unwrap().extend(more.as_object().unwrap().clone());
        self.call("map", input)
    }
}

struct Shot { size: (u32, u32), pixels: Vec<u8> }
fn shot(path: &Path) -> Shot {
    let mut r = png::Decoder::new(std::io::BufReader::new(fs::File::open(path).unwrap())).read_info().unwrap();
    let mut all = vec![0; r.output_buffer_size().unwrap()];
    let info = r.next_frame(&mut all).unwrap();
    let step = info.buffer_size() / (info.width * info.height) as usize;
    Shot { size: (info.width, info.height), pixels: all[..info.buffer_size()].chunks(step).flat_map(|p| [p[0], p[1], p[2]]).collect() }
}
impl Shot { fn many(&self, want: [u8; 3]) -> usize { self.pixels.chunks(3).filter(|p| p.iter().zip(want).all(|(a, b)| a.abs_diff(b) < 4)).count() } }

/// Without a graphics card nothing can be drawn.
fn no_card<T>(r: &Result<T, Wrong>) -> bool { let no = r.as_ref().is_err_and(|e| e.to_string().contains("graphics card")); if no { eprintln!("skipped: no graphics card"); } no }

/// The road, the flag of a danger, and the top of the box in the place of the rock.
const ROAD: [u8; 3] = [0xd9, 0xb3, 0x82];
const FLAG: [u8; 3] = [0xef, 0x44, 0x44];

#[test]
fn a_map_has_a_picture() {
    let r = Room::new("picture");
    let plain = r.map(json!({}));
    if no_card(&plain) { return }
    let plain = plain.unwrap();
    assert!(plain.text.starts_with("Hill, 8 by 5 cells: ") && plain.text.contains("Columns are along the lower left edge") && plain.pictures == [r.0.join("a.png")], "{}", plain.text);
    let all = shot(&r.0.join("a.png"));
    assert_eq!(all.size.0.max(all.size.1), 1200);
    assert!(all.many(ROAD) > 1000, "{}", all.many(ROAD));
    // What walks shows red over the water, and heights show numbers and yellow.
    r.map(json!({ "show": "walk" })).unwrap();
    let walk = shot(&r.0.join("a.png"));
    assert_eq!((walk.size, walk.many(ROAD)), (all.size, all.many(ROAD)));
    assert!(walk.pixels != all.pixels);
    r.map(json!({ "show": "heights" })).unwrap();
    let heights = shot(&r.0.join("a.png"));
    assert!(heights.many(ROAD) < all.many(ROAD));
    // Without the layer with the house there is less of its roof, and without objects none of the flag's red.
    r.map(json!({ "hide": ["things"], "no-objects": true, "size": 600 })).unwrap();
    let bare = shot(&r.0.join("a.png"));
    assert_eq!((bare.size.0.max(bare.size.1), bare.many(FLAG)), (600, 0));
    // A part of it, larger.
    let part = r.map(json!({ "area": "3,2,3,4", "size": 600 })).unwrap();
    assert_eq!(part.data.unwrap()["area"], json!([3, 2, 3, 4]));
    let part = shot(&r.0.join("a.png"));
    assert!(part.many(ROAD) as f32 / (part.size.0 * part.size.1) as f32 > 2.0 * all.many(ROAD) as f32 / (all.size.0 * all.size.1) as f32);
    // The square view has its columns below.
    r.change(HILL, "kind: iso", "kind: square");
    assert!(r.map(json!({ "size": 600 })).unwrap().text.contains("Columns are along the lower edge, rows along the left one."));
}

#[test]
fn what_is_written_wrong_is_told() {
    let r = Room::new("wrong");
    let says = |more| { let e = r.map(more).unwrap_err(); (e.exit(), e.to_string()) };
    for (more, want) in [
        (json!({ "show": "wlak" }), "The tile set has no column \"wlak\". Did you mean walk? There is walk, cost and heights."),
        (json!({ "hide": ["roofs"] }), "This map has no layer \"roofs\". It has ground and things."),
        (json!({ "area": "1,2" }), "area is \"1,2\". Write the first column and row, then the last ones, such as 2,1,6,4."),
        (json!({ "area": "1,2,8,4" }), "area 1,2,8,4 goes over the edge of the map. Its last column is 7 and its last row 4."),
        (json!({ "path": "levels/meadow.tiles.csv" }), "levels/meadow.tiles.csv is not a map. A map's name ends in .map.yaml. \"strobe files --kind map\" lists them."),
    ] { assert_eq!(says(more), (2, want.to_owned())); }
    r.change(HILL, "      ....t...\n", "      ....t....\n");
    let (code, text) = says(json!({}));
    assert!(code == 1 && text.starts_with("levels/hill.map.yaml, line 27: "), "{text}");
}

#[test]
fn a_scene_shows_nothing_of_it() {
    let r = Room::new("scene");
    let scene = "scenes/map.scene.yaml";
    fs::write(r.at(scene), "strobe: 1\nname: Map\nsize: [640, 360]\nfps: 24\nlength: 1\nbackground: \"#000000\"\nlayers:\n  - id: layer-1\n    name: Map\n    keys:\n      - at: 1\n        shapes:\n          - {id: shape-1, kind: map, x: 0, y: 0, w: 640, h: 360, src: levels/hill.map.yaml}\n").unwrap();
    let draw = || r.call("picture", json!({ "path": scene, "frames": "1", "out": r.0.join("s.png") })).map(|a| (a.text, shot(&r.0.join("s.png")).pixels));
    let with = draw();
    if no_card(&with) { return }
    // The same without the kinds, the places and the tile that has no picture.
    fs::remove_file(r.at("levels/kinds.yaml")).unwrap();
    r.change(HILL, "H......k", "H.......");
    r.change(HILL, "  way-in: {kind: start, at: [3, 3], data: {side: player, order: 1}}\n", "");
    r.change(HILL, "  trap: {kind: danger, at: [5, 2], covers: [2, 1], data: {damage: 10, stops: \"@coin-1\"}}\n", "");
    r.change(HILL, "  way-in-2: {kind: start, at: [6, 4], data: {side: enemy, order: 1}}\n", "");
    let (with, without) = (with.unwrap(), draw().unwrap());
    assert!(!with.0.contains("Left out") && with == without && with.1.iter().any(|n| *n > 200), "{}", with.0);
}

/// The scene of the guide, with the map in it.
const SCENE: &str = "strobe: 1\nname: Hill\nsize: [640, 360]\nfps: 24\nlength: 1\nbackground: \"#dbeafe\"\nlayers:\n  - id: layer-1\n    name: Map\n    keys:\n      - at: 1\n        shapes:\n          - {id: shape-1, kind: map, name: ground, x: 0, y: 0, w: 640, h: 360, src: levels/hill.map.yaml, zoom: 1.5}\n";

/// Plays a script in a project. Gives the exit code and the answer.
fn play(r: &Room, script: &str) -> (i32, serde_json::Value) {
    fs::write(r.at("tests/map.play.yaml"), script).unwrap();
    let out = std::process::Command::new(env!("CARGO_BIN_EXE_strobe")).current_dir(r.at("")).args(["play", "--script", "tests/map.play.yaml", "--json"]).output().unwrap();
    (out.status.code().unwrap(), serde_json::from_slice(&out.stdout).unwrap_or_else(|_| panic!("{}", String::from_utf8_lossy(&out.stderr))))
}

#[test]
fn the_code_of_the_guide_runs() {
    let r = Room::new("guide");
    let guide = include_str!("../../strobe-core/template/.agents/skills/maps/SKILL.md");
    let code = |path: &str| guide.split_once(&format!("`{path}`:\n\n```ts\n")).unwrap().1.split("```").next().unwrap();
    assert!(code("scenes/hill.ts").trim_end().split_once("extends").unwrap().1.lines().count() <= 12);
    let door = guide.lines().find_map(|l| l.strip_prefix("`door1: ")).unwrap().trim_end_matches('`');
    r.change(HILL, "objects:\n", &format!("objects:\n  door1: {door}\n"));
    fs::write(r.at("scenes/hill.scene.yaml"), SCENE).unwrap();
    fs::write(r.at("library/Door.clip.yaml"), "strobe: 1\nname: Door\nsize: [32, 40]\nfps: 24\nlength: 2\nlabels:\n  - {at: 1, name: shut}\n  - {at: 2, name: open}\nlayers:\n  - id: l\n    name: l\n    keys:\n      - at: 1\n        shapes:\n          - {id: a, kind: rect, x: 0, y: 0, w: 32, h: 40, fill: \"#92400e\"}\n").unwrap();
    for path in ["scenes/hill.ts", "library/Door.ts"] { fs::write(r.at(path), code(path)).unwrap(); }
    // The tile 3, 2, a little to the left of its middle, where the higher 4, 2 begins. Then a tile in another row.
    let script = "scene: hill\nsteps:\n  - wait: 2\n  - expect: ground.door1.locked == true\n  - press: [284, 144]\n  - wait: 5\n  - expect: ground.start.walking == true\n  - expect: ground.start.facing == east\n  - wait: 60\n  - expect: ground.start.col == 3\n  - expect: ground.start.row == 2\n  - press: [392, 120]\n  - wait: 60\n  - expect: ground.start.row == 2\n";
    let (code, answer) = play(&r, script);
    assert_eq!(code, 0, "{answer:#}");
    let (code, check) = { let o = std::process::Command::new(env!("CARGO_BIN_EXE_strobe")).args(["check", r.at("").to_str().unwrap()]).output().unwrap(); (o.status.code(), String::from_utf8_lossy(&o.stdout).into_owned()) };
    assert_eq!(code, Some(0), "{check}");
}

#[test]
fn a_turn_of_a_tactics_game() {
    let guide = include_str!("../../strobe-core/template/.agents/skills/maps/SKILL.md");
    let code = guide.split_once("`scenes/battle.ts`:\n\n```ts\n").unwrap().1.split("```").next().unwrap();
    assert!(code.trim_end().lines().count() <= 28, "{}", code.lines().count());
    for (view, name) in [("kind: iso, size: [64, 32], up: 16", "iso"), ("kind: square, size: [64, 32], up: 16", "square")] {
        let r = Room::new(&format!("battle-{name}"));
        r.change(HILL, "kind: iso, size: [64, 32], up: 16", view);
        fs::write(r.at("scenes/battle.scene.yaml"), SCENE.replace("name: Hill", "name: Battle")).unwrap();
        fs::write(r.at("scenes/battle.ts"), code).unwrap();
        let steps = "scene: battle\nsteps:\n  - wait: 2\n  - press: ground.way-in\n  - wait: 2\n";
        let (code, answer) = play(&r, steps);
        assert_eq!(code, 0, "{answer:#}");
        // Three steps from 3, 3, with the road at half the price, and the enemy on 6, 4.
        assert_eq!(answer["marks"], json!([{ "map": "ground", "name": "walk", "cells": 18 }, { "map": "ground", "name": "hit", "cells": 1 }]));
        let text = std::process::Command::new(env!("CARGO_BIN_EXE_strobe")).current_dir(r.at("")).args(["play", "--script", "tests/map.play.yaml"]).output().unwrap();
        assert!(String::from_utf8_lossy(&text.stdout).contains("  mark walk on ground: 18 cells\n  mark hit on ground: 1 cell\n"));
        // The tile 5, 3, which is one step up. The box looks at 3.5, 2.
        let tile = if name == "iso" { [344, 216] } else { [464, 204] };
        let go = format!("{steps}  - press: [{}, {}]\n  - wait: 2\n  - expect: ground.way-in.walking == true\n  - wait: 90\n  - expect: ground.way-in.col == 5\n  - expect: ground.way-in.row == 3\n", tile[0], tile[1]);
        let (code, answer) = play(&r, &go);
        assert!(code == 0 && answer.get("marks").is_none(), "{answer:#}");
        // The hero in the middle of what is blue, in front of his own tile.
        let picture = r.0.join("turn.png");
        let (_, answer) = play(&r, &format!("{steps}  - picture: {picture:?}\n"));
        if answer.to_string().contains("graphics card") { eprintln!("skipped: no graphics card"); return }
        if let Some(to) = std::env::var_os("STROBE_SHOTS") { fs::copy(&picture, Path::new(&to).join(format!("battle-{name}.png"))).unwrap(); }
        // Half blue over the green of the grass and over the road.
        let blue = shot(&picture).pixels.chunks(3).filter(|p| p[2] as i32 > p[0] as i32 + 20 && p[2] < 230 && p[2] > 100).count();
        assert!(blue > 3000, "{name}: {blue}");
    }
}

/// The body of the hero in a color that no roof has.
const BODY: [u8; 3] = [0x7c, 0x3a, 0xed];

#[test]
fn a_hero_goes_behind_a_house_and_in_front_of_it() {
    for (view, name) in [("kind: iso, size: [64, 32], up: 16", "iso"), ("kind: square, size: [64, 32], up: 16", "square")] {
        let r = Room::new(&format!("house-{name}"));
        fs::write(r.at("scenes/hill.scene.yaml"), SCENE).unwrap();
        r.change(HILL, "kind: iso, size: [64, 32], up: 16", view);
        r.change("library/Hero.clip.yaml", "#ef4444", "#7c3aed");
        // One more row, before the house.
        r.change(HILL, "size: [8, 5]", "size: [8, 6]");
        fs::write(r.at("scenes/hill.ts"), "import { Scene } from \"strobe\";\nexport default class Hill extends Scene<\"hill\"> {\n  async start() {\n    const m = this.ground;\n    m.stand(m.start, 1, 1);\n    await m.start.walk(m, [[1, 2]], { speed: 4 });\n    m.stand(m.start, 1, 4.8);\n  }\n}\n").unwrap();
        let picture = |n: u32| r.0.join(format!("{name}-{n}.png"));
        let script = format!("scene: hill\nsteps:\n  - wait: 1\n  - picture: {:?}\n  - wait: 15\n  - expect: ground.start.row == 4.8\n  - picture: {:?}\n", picture(1), picture(2));
        let (code, answer) = play(&r, &script);
        if answer.to_string().contains("graphics card") { eprintln!("skipped: no graphics card"); return }
        assert_eq!(code, 0, "{answer:#}");
        if let Some(to) = std::env::var_os("STROBE_SHOTS") { for n in [1, 2] { fs::copy(picture(n), Path::new(&to).join(format!("map-{name}-{n}.png"))).unwrap(); } }
        let [behind, before] = [1, 2].map(|n| shot(&picture(n)).many(BODY));
        // All of the body is 16 by 24, half as large again.
        assert!(before > 600 && behind < before / 2, "{name}: {behind} behind, {before} in front");
    }
}
