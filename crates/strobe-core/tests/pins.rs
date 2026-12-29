//! Notes pinned to a place: their files, the words found again, and the frames that move along.
use std::fs;
use std::path::PathBuf;
use strobe_core::pins::{self, On, Shift, State, find, read, text};
use strobe_core::{Editor, Project};

struct Room(PathBuf);
impl Drop for Room { fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); } }
const SCENE: &str = "strobe: 1\nname: Fall\nsize: [1280, 720]\nfps: 24\nlength: 48\nlayers:\n  - id: ball\n    name: Ball\n    keys:\n      - at: 1\n        shapes:\n          - { id: b, kind: ellipse, x: 10, y: 10, w: 50, h: 50, fill: \"#ff0000\" }\n      - at: 30\n        shapes: []\n  - id: sky\n    name: Sky\n    keys:\n      - at: 1\n        shapes: []\n";
impl Room {
    fn new(name: &str) -> (Room, Project) {
        let dir = std::env::temp_dir().join(format!("strobe-pins-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("scenes")).unwrap();
        let r = Room(fs::canonicalize(dir).unwrap());
        for (path, text) in [("strobe.yaml", "strobe: 1\nname: Film\n"), ("a.md", "# A\n\nThe ball falls.\n"), ("scenes/fall.scene.yaml", SCENE)] { fs::write(r.0.join(path), text).unwrap(); }
        let p = Project::open(r.0.to_str().unwrap()).unwrap();
        (r, p)
    }
}
fn words(text: &str, before: &str, after: &str, line: Option<u32>) -> On { On::Words { text: text.into(), before: before.into(), after: after.into(), line } }
fn frames(frame: u32, to: Option<u32>, layer: Option<&str>) -> On { On::Frames { frame, to, layer: layer.map(Into::into) } }
fn at<'a>(doc: &'a str, on: &On) -> Option<&'a str> { find(doc, on).map(|r| &doc[r]) }

const DOC: &str = "# Design\n\nThe ball hangs in the air for a while.\n\nIt hits the ground and squashes flat. Then it springs back.\n\nThe sun sets.\n";

#[test]
fn words_are_found_in_a_paragraph_that_moved() {
    let on = words("It hits the ground and squashes flat.", "", " Then it", Some(5));
    assert_eq!(at(DOC, &on), Some("It hits the ground and squashes flat."));
    let moved = "# Design\n\nIt hits the ground and squashes flat. Then it springs back.\n\nMore.\n\nThe ball hangs in the air for a while.\n";
    assert_eq!(find(moved, &on).unwrap().start, 10);
    // Something else around it.
    assert_eq!(at("So: It hits the ground and squashes flat. End.", &on), Some("It hits the ground and squashes flat."));
}

#[test]
fn words_are_found_when_one_inside_changed() {
    let on = words("It hits the ground and squashes flat.", "", " Then it", Some(5));
    let doc = DOC.replace("squashes", "bounces");
    assert_eq!(at(&doc, &on), Some("It hits the ground and bounces flat"));
    // Half of them is not enough, and neither are words from two paragraphs.
    assert_eq!(at("It hits the wall and breaks.", &on), None);
    assert_eq!(at("It hits the ground.\n\nAnd squashes flat.", &on), None);
}

#[test]
fn words_can_be_gone() {
    let on = words("It hits the ground and squashes flat.", "", "", None);
    assert_eq!(find("# Design\n\nThe sun sets.\n", &on), None);
    assert_eq!(find("", &on), None);
    assert_eq!(find(DOC, &On::File), None);
}

#[test]
fn the_same_words_twice_are_told_apart() {
    let doc = "Red ball.\nBlue ball.\n\nThe end: a ball.\n";
    assert_eq!(find(doc, &words("ball", "Blue ", ".", None)).unwrap().start, 15);
    // Nothing around them fits any more: the nearest to the line.
    assert_eq!(find(doc, &words("ball", "Green ", "!", Some(4))).unwrap().start, 33);
    assert_eq!(find(doc, &words("ball", "Green ", "!", Some(1))).unwrap().start, 4);
}

#[test]
fn letters_of_more_bytes_and_other_line_ends() {
    let doc = "Größe über alles.\r\n\r\nDer Ball fällt\r\nund springt.\r\n";
    assert_eq!(at(doc, &words("Ball fällt\nund", "Der ", " springt", Some(3))), Some("Ball fällt\r\nund"));
    assert_eq!(at(doc, &words("springt", "und ", "", None)), Some("springt"));
}

/// Each form there and back, and a comment that stays when somebody answers.
#[test]
fn every_form_there_and_back() {
    let (room, p) = Room::new("forms");
    for (on, line) in [
        (On::File, ""),
        (words("The ball: \"falls\" #1", "0.5s ", "", None), "0.5s "),
        (words("falls", "", ".", Some(3)), "line: 3"),
        (frames(12, Some(15), Some("layer-2")), "to: 15"),
        (frames(12, None, None), "frame: 12"),
        (On::Area { frame: 13, area: [420.0, 510.5, 180.0, 90.0] }, "420"),
        (On::Shot { shot: "shot-2".into() }, "shot-2"),
        (On::Cells { cells: [10, 4, 20, 12] }, "20"),
    ] {
        let id = pins::add(&p, "a.md", on.clone(), pins::PERSON, "Flatter: hold it\none frame longer. # yes").unwrap();
        assert_eq!(id.len(), 4);
        let file = room.0.join(".strobe/notes").join(format!("{id}.yaml"));
        let written = fs::read_to_string(&file).unwrap();
        assert!(written.contains(line), "{written}");
        assert!(!written.contains("420.0"), "{written}");
        let note = read(&id, &written).unwrap_or_else(|e| panic!("{e}\n{written}"));
        assert_eq!((&note.on, note.state, note.says[0].who.as_str()), (&on, State::Open, "you"));
        assert_eq!(note.says[0].text, "Flatter: hold it\none frame longer. # yes");
        assert_eq!(read(&id, &text(&note)).unwrap(), note);

        fs::write(&file, format!("# Mine\n{written}")).unwrap();
        pins::say(&p, &id, "Sam", "Done.", State::Answered).unwrap();
        pins::set(&p, &id, State::Done).unwrap();
        let now = fs::read_to_string(&file).unwrap();
        assert!(now.starts_with("# Mine\n"), "{now}");
        let after = read(&id, &now).unwrap();
        assert_eq!((after.on, after.state, after.says.len(), after.says[1].who.as_str()), (on, State::Done, 2, "Sam"));
    }
    assert_eq!(pins::all(&p).0.len(), 8);
}

#[test]
fn a_mistake_has_its_line() {
    let note = |on: &str| format!("strobe: 1\npath: a.md\n{on}state: open\nsays:\n  - who: you\n    at: 2026-12-27T10:00:00Z\n    text: Hello\n");
    for (on, line, says) in [
        ("on:\n  frame: 12\n  lair: x\n", 5, "lair"),
        ("on:\n  frame: 0\n", 4, "from 1"),
        ("on:\n  text: a\n  frame: 3\n", 5, "not both"),
        ("on:\n  frame: 3\n  area: [1, 2, 3]\n", 5, "four numbers"),
        ("on:\n  frame: 3\n  to: 2\n", 5, "before"),
        ("on:\n  cells: [1, 2, 3, 4.5]\n", 4, "whole"),
        ("color: red\n", 3, "color"),
        ("on: 12\n", 3, "section"),
    ] {
        let e = read("7k2q", &note(on)).unwrap_err();
        assert_eq!(e.line, line, "{on}: {e}");
        assert!(e.says.contains(says), "{on}: {e}");
    }
    assert_eq!(read("7k2q", &note("").replace("open", "opened")).unwrap_err().line, 3);
    assert!(read("7k2q", "strobe: 1\npath: a.md\n").unwrap_err().says.contains("says"));
    let e = read("7k2q", &note("").replace("    text: Hello", "    txt: Hello")).unwrap_err();
    assert_eq!(e.line, 7, "{e}");
}

/// A broken note is said with its line, and hides no other.
#[test]
fn a_broken_file_hides_nothing() {
    let (room, p) = Room::new("broken");
    let id = pins::add(&p, "a.md", On::File, "you", "Hello").unwrap();
    fs::write(room.0.join(".strobe/notes/zzzz.yaml"), "strobe: 1\npath: a.md\nwhat: 1\nsays: []\n").unwrap();
    let (notes, wrong) = pins::all(&p);
    assert_eq!((notes.len(), notes[0].id.as_str(), wrong.len()), (1, id.as_str(), 1));
    let found = strobe_core::check::check(&p);
    assert!(found.iter().any(|f| f.path == ".strobe/notes/zzzz.yaml" && f.line == Some(3) && f.says.contains("what")), "{found:?}");
    assert!(pins::get(&p, "nope").unwrap_err().contains("no note nope"));
}

#[test]
fn the_oldest_is_first_also_within_a_second() {
    let (room, p) = Room::new("oldest");
    let made: Vec<String> = (0..12).map(|i| {
        std::thread::sleep(std::time::Duration::from_millis(3));
        pins::add(&p, "a.md", On::File, "you", &format!("Note {i}")).unwrap()
    }).collect();
    assert_eq!(pins::all(&p).0.into_iter().map(|n| n.id).collect::<Vec<_>>(), made);
    // One written by hand has whole seconds.
    for (id, at) in [("aaa1", "2020-01-01T10:00:00.120Z"), ("zzz1", "2020-01-01T10:00:00Z")] {
        fs::write(room.0.join(format!(".strobe/notes/{id}.yaml")), format!("path: a.md\nsays:\n  - who: you\n    at: {at}\n    text: Hello\n")).unwrap();
    }
    assert_eq!(pins::all(&p).0.iter().take(2).map(|n| n.id.as_str()).collect::<Vec<_>>(), ["zzz1", "aaa1"]);
}

#[test]
fn frames_move() {
    let put = Shift { layer: "ball".into(), at: 5, by: 7 };
    assert_eq!([4, 5, 13].map(|n| put.moves(n)), [4, 12, 20]);
    assert_eq!([4, 5, 11, 12, 20].map(|n| put.back().moves(n)), [4, 4, 4, 5, 13]);
}

fn run(e: &mut Editor, c: serde_json::Value) { e.run(serde_json::from_value(c).unwrap()).unwrap(); }
fn on(p: &Project, id: &str) -> On { pins::get(p, id).unwrap().on }

/// Frames put in in Strobe move the notes with them, once the scene is saved. Another program's leave them.
#[test]
fn notes_go_along_with_their_frames() {
    let (room, p) = Room::new("frames");
    let path = "scenes/fall.scene.yaml";
    let add = |on| pins::add(&p, path, on, "you", "Look").unwrap();
    let (one, two, sky, area, before) = (add(frames(13, None, None)), add(frames(12, Some(15), Some("ball"))), add(frames(13, None, Some("sky"))), add(On::Area { frame: 13, area: [1.0, 2.0, 3.0, 4.0] }), add(frames(2, None, None)));
    let mut e = Editor::open(p.clone(), path, Default::default()).unwrap();
    run(&mut e, serde_json::json!({ "do": "set_layer", "layer": "ball" }));
    run(&mut e, serde_json::json!({ "do": "set_frame", "frame": 4 }));
    run(&mut e, serde_json::json!({ "do": "add_frames", "count": 7 }));
    assert_eq!(on(&p, &one), frames(13, None, None), "before the save");
    run(&mut e, serde_json::json!({ "do": "save" }));
    assert_eq!(on(&p, &one), frames(20, None, None));
    assert_eq!(on(&p, &two), frames(19, Some(22), Some("ball")));
    assert_eq!(on(&p, &sky), frames(13, None, Some("sky")));
    assert_eq!(on(&p, &area), On::Area { frame: 20, area: [1.0, 2.0, 3.0, 4.0] });
    assert_eq!(on(&p, &before), frames(2, None, None));
    assert_eq!(e.followed().len(), 3);
    // Taken back.
    run(&mut e, serde_json::json!({ "do": "undo" }));
    run(&mut e, serde_json::json!({ "do": "save" }));
    assert_eq!(on(&p, &one), frames(13, None, None));
    // There and back without a save is nothing.
    run(&mut e, serde_json::json!({ "do": "redo" }));
    run(&mut e, serde_json::json!({ "do": "undo" }));
    run(&mut e, serde_json::json!({ "do": "save" }));
    assert_eq!(on(&p, &two), frames(12, Some(15), Some("ball")));
    // Put in and taken out again are the same frames.
    run(&mut e, serde_json::json!({ "do": "add_frames", "count": 7 }));
    run(&mut e, serde_json::json!({ "do": "save" }));
    run(&mut e, serde_json::json!({ "do": "remove_frames", "count": 7 }));
    run(&mut e, serde_json::json!({ "do": "save" }));
    assert_eq!(on(&p, &two), frames(12, Some(15), Some("ball")));
    // Someone else's edit.
    let text = fs::read_to_string(room.0.join(path)).unwrap();
    fs::write(room.0.join(path), text.replace("at: 30", "at: 37")).unwrap();
    e.refresh().unwrap();
    assert_eq!(on(&p, &one), frames(13, None, None));
}

#[test]
fn a_place_in_words() {
    let (room, p) = Room::new("place");
    let says = |path: &str, on| { let id = pins::add(&p, path, on, "you", "Look").unwrap(); pins::place(&p, &pins::get(&p, &id).unwrap()) };
    let w = says("a.md", words("ball falls", "The ", ".", Some(3)));
    assert_eq!((w.says.as_str(), w.lines, w.paragraph.as_deref()), ("a.md, line 3: \"ball falls\"", Some((3, 3)), Some("The ball falls.")));
    assert!(says("a.md", words("quite other words", "", "", None)).gone);
    let scene = "scenes/fall.scene.yaml";
    assert_eq!(says(scene, frames(12, Some(15), Some("ball"))).says, format!("{scene}, frames 12 to 15, layer Ball"));
    assert_eq!(says(scene, On::Area { frame: 13, area: [420.0, 510.0, 180.0, 90.0] }).says, format!("{scene}, frame 13, area 420, 510, 180, 90"));
    assert!(says(scene, frames(99, None, None)).gone);
    let id = pins::add(&p, "a.md", On::File, "you", "x").unwrap();
    fs::remove_file(room.0.join("a.md")).unwrap();
    assert!(pins::place(&p, &pins::get(&p, &id).unwrap()).gone);
}
