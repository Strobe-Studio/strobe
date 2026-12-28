//! The settings files: which value wins, what a mistake does, and that nobody's change is lost.
use serde_json::json;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};
use strobe_core::settings::{File, From, Home, Kind, Place, ACTIONS, NAMED, SETTINGS, Setting, keep, recall};
use strobe_core::{Drawing, Editor, Project, Settings, check, project::new_scene, yaml};
use strobe_player::Scene;

struct Room { dir: PathBuf, home: Home }
impl Room {
    fn new(name: &str) -> Room {
        let dir = std::env::temp_dir().join(format!("strobe-settings-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("config")).unwrap();
        fs::create_dir_all(dir.join("film")).unwrap();
        fs::write(dir.join("film/strobe.yaml"), "strobe: 1\n").unwrap();
        Room { home: Home { config: dir.join("config"), state: dir.join("state") }, dir }
    }
    fn mine(&self) -> PathBuf { self.home.config.join("preferences.yaml") }
    fn text(&self) -> String { fs::read_to_string(self.mine()).unwrap() }
    fn project(&self) -> Project { Project::open(self.dir.join("film").to_str().unwrap()).unwrap() }
    fn open(&self) -> Settings { Settings::open(&self.home, Some(&self.project())) }
}
impl Drop for Room { fn drop(&mut self) { let _ = fs::remove_dir_all(&self.dir); } }

fn told(s: &Settings) -> Vec<String> { s.wrong().iter().map(|f| f.to_string()).collect() }

/// Looks until the change has been taken.
fn settle(s: &mut Settings) -> bool { let first = s.look(); std::thread::sleep(Duration::from_millis(110)); s.look() | first }

#[test]
fn every_default_is_right() {
    assert_eq!(SETTINGS.len(), 22);
    let r = Room::new("defaults");
    let s = r.open();
    for d in SETTINGS {
        assert!(yaml::read(d.default).is_ok(), "{}", d.name);
        // Its free names are the window's commands: the_keys_of_commands.
        if d.name == "shortcuts.*" { continue }
        let mut again = r.open();
        again.set(d.name, Some(d.usual()), if d.place == Place::Project { Place::Project } else { Place::Mine }).unwrap();
        let g = again.get(d.name).unwrap();
        // An empty name is none: it is the folder's.
        if d.name == "name" { assert_eq!((g.value, g.from), (json!("film"), From::Default)); continue }
        assert!(g.from == From::Mine && g.value == d.usual() && !g.changed, "{g:?}");
        assert!(d.about.ends_with('.') && ["General", "Look", "Stage and grids", "Layouts", "Shortcuts", "Agents", "Models", "Export"].contains(&d.part), "{}", d.name);
        assert_eq!(SETTINGS.iter().filter(|o| o.name == d.name).count(), 1);
    }
    assert!(s.all().iter().all(|g| g.from == From::Default && !g.changed));
    // The names that come with Strobe are right, and nothing in them is out of reach.
    for (name, value) in NAMED {
        r.open().set(name, Some(yaml::read(value).unwrap()), Place::Mine).unwrap();
        assert_eq!(s.get(name).unwrap().value, yaml::read(value).unwrap(), "{name}");
    }
    // A written one stays when its default is put in, and the whole file with explanations is right.
    for file in [File::Preferences, File::Layouts, File::Project] {
        let text = s.explained(file);
        let r = Room::new("explained");
        fs::write(if file == File::Project { r.dir.join("film/strobe.yaml") } else { r.home.config.join(file.name()) }, &text).unwrap();
        let s = r.open();
        assert_eq!(told(&s), Vec::<String>::new(), "{text}");
        let there = SETTINGS.iter().filter(|d| match file { File::Project => d.place != Place::Mine, File::Layouts => d.part == "Layouts", _ => d.place != Place::Project && !["Layouts", "Shortcuts"].contains(&d.part) }).count();
        assert_eq!((s.all().iter().filter(|g| g.from != From::Default && !g.changed).count(), text.matches("It takes").count()), (there - usize::from(file == File::Project), there), "{text}");
    }
}

#[test]
fn the_later_file_wins_value_by_value() {
    let r = Room::new("order");
    fs::write(r.mine(), "# mine\ndrawing:\n  fill: \"#ff0000\"\n  width: 8\n").unwrap();
    fs::write(r.dir.join("film/strobe.yaml"), "strobe: 1\nname: Film\ndrawing: { width: 2 }\n").unwrap();
    let mut s = r.open();
    let of = |s: &Settings, n: &str| { let g = s.get(n).unwrap(); (g.value, g.from, g.line) };
    assert_eq!(of(&s, "drawing.fill"), (json!("#ff0000"), From::Mine, Some(3)));
    assert_eq!(of(&s, "drawing.width"), (json!(2), From::Project, Some(3)));
    assert_eq!(of(&s, "drawing.opacity"), (json!(1), From::Default, None));
    assert_eq!(told(&s), Vec::<String>::new());
    s.set("drawing.width", None, Place::Project).unwrap();
    assert_eq!(of(&s, "drawing.width"), (json!(8), From::Mine, Some(4)));
    assert_eq!(fs::read_to_string(r.dir.join("film/strobe.yaml")).unwrap(), "strobe: 1\nname: Film\n");
    s.set("drawing.width", None, Place::Mine).unwrap();
    s.set("drawing.fill", None, Place::Mine).unwrap();
    assert_eq!((of(&s, "drawing.width").1, r.text().as_str()), (From::Default, "# mine\n"));
    for (name, value, place, says) in [("look.text", json!(20), Place::Project, "each person's own"), ("look.text", json!(99), Place::Mine, "look.text takes a number from 10 to 28, not 99."), ("look.txt", json!(1), Place::Mine, "Did you mean look.text?"), ("look", json!(1), Place::Mine, "is a section"), ("scene.length", json!(1.5), Place::Mine, "whole number")] {
        let e = s.set(name, Some(value), place).unwrap_err();
        assert!(e.contains(says), "{e}");
    }
    // Without strobe.yaml, and without a project.
    fs::remove_file(r.dir.join("film/strobe.yaml")).unwrap();
    assert_eq!(r.open().set("drawing.width", Some(json!(1)), Place::Project).unwrap_err(), "This project has no strobe.yaml yet.");
    assert!(Settings::open(&r.home, None).set("drawing.width", Some(json!(1)), Place::Project).is_err());
}

#[test]
fn one_mistake_leaves_the_rest() {
    let r = Room::new("mistakes");
    fs::write(r.mine(), "look:\n  text: 18\ndrawing:\n  width: wide\n  fill: #ff0000\n  widht: 3\nplayback: { loop: no, captions: maybe }\nsound: 5\nsaving:\ngrids: { size: 1 }\nscene: { size: [1920.0, 1080] }\n").unwrap();
    fs::write(r.dir.join("film/strobe.yaml"), "strobe: 1\nlook: { text: 20 }\n").unwrap();
    let mut s = r.open();
    assert_eq!(told(&s), [
        "preferences.yaml:4: drawing.width is \"wide\". It takes a number from 0 to 200.",
        "preferences.yaml:5: drawing.fill is empty. It takes a color in quotes, such as \"#3b82f6\", or none. Without quotes, # begins a comment.",
        "preferences.yaml:6: drawing.widht is not a setting. Did you mean drawing.width?",
        "preferences.yaml:7: playback.loop takes true or false. Write false.",
        "preferences.yaml:7: playback.captions is \"maybe\". It takes true or false.",
        "preferences.yaml:8: sound is 5, but it is a section. sound.on stands in it.",
        "preferences.yaml:10: grids does nothing here. It belongs in grids.yaml.",
        "strobe.yaml:2: look.text does nothing here. It is each person's own, and belongs in preferences.yaml.",
    ]);
    let v = |n: &str| s.get(n).unwrap().value;
    assert_eq!((v("look.text"), v("drawing.width"), v("playback.loop"), v("playback.captions"), v("scene.size")), (json!(18), json!(4), json!(false), json!(true), json!([1920, 1080])));
    // The project's are told by strobe check, and yours are not.
    assert_eq!(check(&r.project()).iter().map(|f| f.to_string()).filter(|f| f.contains(".yaml")).collect::<Vec<_>>(), ["strobe.yaml:2: look.text does nothing here. It is each person's own, and belongs in preferences.yaml."]);
    // A change beside the mistakes keeps them all.
    s.set("look.text", Some(json!(19)), Place::Mine).unwrap();
    assert!(r.text().starts_with("look:\n  text: 19\ndrawing:\n  width: wide\n") && told(&s).len() == 8);
}

#[test]
fn a_change_from_outside_is_taken_when_it_rests() {
    let r = Room::new("outside");
    fs::write(r.mine(), "look: { text: 18 }\n").unwrap();
    let mut s = r.open();
    assert!(!settle(&mut s));
    // Emptied first, then filled: nothing in between is ever seen.
    fs::write(r.mine(), "").unwrap();
    let start = Instant::now();
    assert!(!s.look());
    assert!(start.elapsed() < Duration::from_millis(60), "look waited");
    fs::write(r.mine(), "look: { text: 20 }\n").unwrap();
    assert!(!s.look() && s.get("look.text").unwrap().value == json!(18));
    std::thread::sleep(Duration::from_millis(110));
    assert!(s.look() && s.get("look.text").unwrap().value == json!(20));
    // Broken: the last good values stay, and nothing is written.
    let broken = "look: { text: 22 }\na: b: c\n";
    fs::write(r.mine(), broken).unwrap();
    assert!(!settle(&mut s));
    assert!(s.get("look.text").unwrap().value == json!(20) && told(&s)[0].starts_with("preferences.yaml:2: There is a second colon"), "{:?}", told(&s));
    let e = s.set("look.text", Some(json!(24)), Place::Mine).unwrap_err();
    assert!(e.starts_with("preferences.yaml:2:") && e.contains("Nothing was changed"), "{e}");
    assert_eq!(r.text(), broken);
    // After a restart, the defaults.
    assert_eq!(r.open().get("look.text").unwrap().value, json!(14));
    fs::write(r.mine(), "look: { text: 22 }\n").unwrap();
    assert!(settle(&mut s) && told(&s).is_empty() && s.get("look.text").unwrap().value == json!(22));
    fs::write(r.mine(), "look: { text: 22 } # the same\n").unwrap();
    assert!(!settle(&mut s));
    fs::write(r.mine(), b"look: \xff").unwrap();
    assert!(!settle(&mut s) && told(&s)[0].contains("UTF-8"));
    fs::remove_file(r.mine()).unwrap();
    assert!(settle(&mut s) && s.get("look.text").unwrap().from == From::Default);
}

#[test]
fn names_that_people_choose() {
    const OWN: &[Setting] = &[
        Setting { name: "layouts.*.width", about: "How wide the panel is.", kind: Kind::Number { min: 200.0, max: 480.0, whole: true }, default: "276", place: Place::Mine, part: "Layouts" },
        Setting { name: "layouts.*.show", about: "What the panel shows.", kind: Kind::Choice(&["files", "both"]), default: "both", place: Place::Mine, part: "Layouts" },
        Setting { name: "name", about: "What the project is called.", kind: Kind::Words, default: "\"\"", place: Place::Project, part: "General" },
        Setting { name: "keys.*", about: "A key.", kind: Kind::Words, default: "\"\"", place: Place::Mine, part: "Models" },
    ];
    let r = Room::new("free");
    fs::write(r.home.config.join("layouts.yaml"), "Night: { width: 300, show: all }\nBy day:\n  widht: 1\n").unwrap();
    fs::write(r.dir.join("film/strobe.yaml"), "strobe: 1\n").unwrap();
    let mut s = Settings::with(OWN, &r.home, Some(&r.project()));
    assert_eq!(told(&s), ["layouts.yaml:1: layouts.Night.show is \"all\". It takes one of files, both.", "layouts.yaml:3: layouts.\"By day\".widht is not a setting."]);
    s.set("layouts.\"By day\".width", Some(json!(320)), Place::Mine).unwrap();
    s.set("layouts.New one.show", Some(json!("files")), Place::Mine).unwrap();
    assert_eq!(fs::read_to_string(r.home.config.join("layouts.yaml")).unwrap(), "Night: { width: 300, show: all }\nBy day:\n  widht: 1\n  width: 320\nNew one:\n  show: files\n");
    let names: Vec<String> = s.all().into_iter().filter(|g| g.from != From::Default).map(|g| format!("{}={}", g.name, g.value)).collect();
    assert_eq!(names, ["layouts.Night.width=300", "layouts.\"By day\".width=320", "layouts.\"New one\".show=\"files\""]);
    assert_eq!(s.get("layouts.Never.width").unwrap().value, json!(276));
    s.set("name", Some(json!("no")), Place::Project).unwrap();
    assert!(s.set("name", Some(json!("x")), Place::Mine).is_err());
    assert_eq!(fs::read_to_string(r.dir.join("film/strobe.yaml")).unwrap(), "strobe: 1\nname: \"no\"\n");
    let text = s.explained(File::Layouts);
    assert_eq!(yaml::read(&text).unwrap(), json!({ "my-own": { "width": 276, "show": "both" } }), "{text}");
    // Only you can read your keys, also when the file was there before.
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let keys = r.home.config.join("keys.yaml");
        let rights = |p: &Path| fs::metadata(p).unwrap().permissions().mode() & 0o777;
        s.set("keys.example", Some(json!("abc")), Place::Mine).unwrap();
        assert_eq!(rights(&keys), 0o600);
        // Others keep the rights they have.
        fs::set_permissions(r.home.config.join("layouts.yaml"), fs::Permissions::from_mode(0o640)).unwrap();
        s.set("layouts.Night.width", Some(json!(301)), Place::Mine).unwrap();
        assert_eq!(rights(&r.home.config.join("layouts.yaml")), 0o640);
    }
}

#[test]
fn two_at_once_lose_nothing() {
    let r = Room::new("two");
    let names = ["look.text", "scene.length"];
    std::thread::scope(|t| for name in names { let r = &r; t.spawn(move || {
        let mut s = Settings::open(&r.home, None);
        // Each writes over its own last one, so a lost change shows at once.
        for i in 0..200 {
            let v = json!(if name == "look.text" { 10 + i % 18 } else { i + 1 });
            s.set(name, Some(v.clone()), Place::Mine).unwrap();
            let now = yaml::read(&r.text()).unwrap();
            let (a, b) = name.split_once('.').unwrap();
            assert_eq!(now[a][b], v, "{name} was lost");
        }
    }); });
    let s = Settings::open(&r.home, None);
    assert_eq!((s.get("look.text").unwrap().value, s.get("scene.length").unwrap().value), (json!(10 + 199 % 18), json!(200)));
    assert!(fs::read_dir(&r.home.config).unwrap().all(|f| !f.unwrap().file_name().to_string_lossy().ends_with(".tmp")));
}

#[cfg(unix)]
#[test]
fn a_link_stays_a_link() {
    let r = Room::new("link");
    fs::create_dir(r.dir.join("dotfiles")).unwrap();
    let real = r.dir.join("dotfiles/strobe.yaml");
    std::os::unix::fs::symlink("../dotfiles/strobe.yaml", r.mine()).unwrap();
    // First to a file that is not there yet.
    for width in [5, 6] {
        r.open().set("drawing.width", Some(json!(width)), Place::Mine).unwrap();
        assert!(r.mine().symlink_metadata().unwrap().is_symlink());
        assert_eq!(fs::read_to_string(&real).unwrap(), format!("drawing:\n  width: {width}\n"));
    }
    // The same inside a project.
    let p = r.project();
    p.write("docs/a.md", "a", None).unwrap();
    std::os::unix::fs::symlink("a.md", p.root().join("docs/b.md")).unwrap();
    p.write("docs/b.md", "b", None).unwrap();
    assert!(p.root().join("docs/b.md").symlink_metadata().unwrap().is_symlink() && p.read("docs/a.md").unwrap().0 == "b");
}

#[test]
fn the_guide_s_examples_are_right() {
    const SKILL: &str = include_str!("../template/.agents/skills/settings/SKILL.md");
    assert!(SKILL.lines().count() <= 60);
    let mut blocks = 0;
    for b in SKILL.split("```yaml\n").skip(1).map(|t| t.split("\n```").next().unwrap()) {
        blocks += 1;
        for file in ["config/preferences.yaml", "film/strobe.yaml"] {
            let r = Room::new("skill");
            fs::write(r.dir.join(file), b).unwrap();
            let s = r.open();
            assert_eq!(told(&s), Vec::<String>::new(), "{b}");
            assert!(s.all().iter().any(|g| g.changed));
        }
    }
    assert!(blocks > 0);
    // The names it uses are there.
    let s = Settings::open(&Home { config: "/nowhere".into(), state: "/nowhere".into() }, None);
    for name in SKILL.lines().filter_map(|l| l.strip_prefix("strobe settings ")).filter_map(|l| l.strip_prefix("get ").or(l.strip_prefix("set ")).or(l.strip_prefix("unset "))) { assert!(s.get(name.split(' ').next().unwrap()).is_ok(), "{name}"); }
}

/// What ships inside people's games knows no YAML and nothing of the editor. Those are the crates under Apache-2.0.
#[test]
fn games_carry_no_yaml() {
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let ships: Vec<String> = fs::read_dir(crates).unwrap().map(|d| d.unwrap().path()).filter(|d| fs::read_to_string(d.join("Cargo.toml")).is_ok_and(|t| t.contains("license = \"Apache-2.0\""))).map(|d| d.file_name().unwrap().to_string_lossy().into_owned()).collect();
    for name in ["strobe-player", "strobe-gpu", "strobe-sound", "strobe-table", "strobe-game"] { assert!(ships.iter().any(|s| s == name), "{name} is not under Apache-2.0"); }
    let mut c = Command::new(env!("CARGO"));
    c.current_dir(crates).args(["tree", "--offline", "-e", "normal", "--prefix", "none", "--all-features"]);
    for s in &ships { c.args(["-p", s]); }
    let out = c.output().unwrap();
    let text = String::from_utf8(out.stdout).unwrap();
    assert!(out.status.success() && text.contains("strobe-player"), "{}", String::from_utf8_lossy(&out.stderr));
    for bad in ["saphyr", "strobe-core"] { assert!(!text.contains(bad), "{bad} would be in every game"); }
}

#[test]
fn layouts_come_with_strobe_and_can_be_written_over() {
    let r = Room::new("layouts");
    let file = r.home.config.join("layouts.yaml");
    let names = |s: &Settings| { let mut n: Vec<String> = s.all().into_iter().filter_map(|g| Some(g.name.strip_prefix("layouts.")?.strip_suffix(".panel")?.to_owned())).collect(); n.dedup(); n };
    let whole = |s: &Settings, n: &str| ["panel", "width", "show", "share", "split", "footer"].map(|f| s.get(&format!("layouts.{n}.{f}")).unwrap().value).to_vec();
    let mut s = r.open();
    assert_eq!(names(&s), ["Drawing", "Code", "Directing"]);
    assert_eq!(whole(&s, "Drawing"), [json!("right"), json!(276), json!("both"), json!(0.45), json!("none"), json!(true)]);
    assert_eq!(whole(&s, "Code"), [json!("left"), json!(260), json!("files"), json!(0.45), json!("none"), json!(true)]);
    assert_eq!(whole(&s, "Directing"), [json!("right"), json!(276), json!("files"), json!(0.45), json!(0.45), json!(true)]);
    fs::write(&file, "# mine\nNight: { split: 0.9 } # dark\nCode:\n  width: 300 # wide\n").unwrap();
    settle(&mut s);
    assert_eq!(told(&s), ["layouts.yaml:2: layouts.Night.split is 0.9. It takes a number from 0.2 to 0.8, or none."]);
    assert_eq!(names(&s), ["Drawing", "Code", "Directing", "Night"]);
    assert_eq!(whole(&s, "Code")[..2], [json!("left"), json!(300)]);
    s.set("layouts.\"Code\".width", Some(json!(320)), Place::Mine).unwrap();
    s.set("layouts.\"Night\".split", Some(json!("none")), Place::Mine).unwrap();
    assert_eq!(fs::read_to_string(&file).unwrap(), "# mine\nNight: { split: \"none\" } # dark\nCode:\n  width: 320 # wide\n");
}

#[test]
fn new_scenes_and_shapes_follow_the_settings() {
    let r = Room::new("new");
    let of = |s: Scene| (s.size, s.fps, s.length);
    assert_eq!(new_scene("A", &r.open()), Scene::new("A"));
    assert_eq!(Drawing::of(&r.open()), Drawing::default());
    fs::write(r.mine(), "scene: { size: [100, 200], speed: 12.5 }\ndrawing: { outline: \"#ff0000\", fill: none, width: 9 }\n").unwrap();
    fs::write(r.dir.join("film/strobe.yaml"), "strobe: 1\nscene: { size: [640, 360], length: 10 }\ndrawing: { opacity: 0.5 }\n").unwrap();
    let scene = new_scene("A", &r.open());
    assert_eq!(of(scene.clone()), ([640.0, 360.0], 12.5, 10));
    let p = r.project();
    p.add("scenes/a.scene.json", &scene.to_text()).unwrap();
    let mut e = Editor::open(p, "scenes/a.scene.json", Drawing::of(&r.open())).unwrap();
    let run = |e: &mut Editor, c: serde_json::Value| e.run(serde_json::from_value(c).unwrap()).unwrap();
    run(&mut e, json!({ "do": "tool", "tool": "ellipse" }));
    for (phase, at) in [("down", 200), ("move", 260), ("up", 260)] { run(&mut e, json!({ "do": "pointer", "phase": phase, "x": at, "y": at, "w": 700, "h": 420, "shift": false })); }
    let shape = &e.scene.layers[0].keys[0].shapes[0];
    assert_eq!((shape.fill.clone(), shape.stroke.as_deref(), shape.width, shape.opacity), (None, Some("#ff0000"), 9.0, 0.5));
}

#[test]
fn what_is_remembered_is_read_back() {
    let r = Room::new("state");
    let file = r.home.project(&r.dir.join("film"));
    assert_eq!(recall(&file), None);
    let what = json!({ "folder": "/x: y", "sides": [{ "tabs": ["docs/a.md", "docs/#b.md"], "on": "docs/a.md" }, { "tabs": [], "on": null }], "front": 0, "folders": { "audio": "closed" }, "loop": true, "export-to": null });
    keep(&file, &what).unwrap();
    assert_eq!(recall(&file), Some(what), "{}", fs::read_to_string(&file).unwrap());
    for bad in ["", "sides: [", "a: b: c"] { fs::write(&file, bad).unwrap(); assert_eq!(recall(&file), None, "{bad}"); }
    // Nobody is told: it is no setting.
    assert_eq!(told(&r.open()), Vec::<String>::new());
}

#[test]
fn the_keys_of_commands() {
    let r = Room::new("keys");
    let file = r.home.config.join("shortcuts.yaml");
    let mut s = r.open();
    let keys = |s: &Settings, id: &str| s.get(&format!("shortcuts.{id}")).unwrap().value;
    assert_eq!((keys(&s, "split"), keys(&s, "redo"), keys(&s, "new-doc")), (json!("ctrl+\\"), json!(["ctrl+shift+z", "ctrl+y"]), json!("none")));
    // Each command stands in the list once, and what it comes with is itself allowed and written the one way.
    for a in ACTIONS.iter() {
        assert_eq!(ACTIONS.iter().filter(|b| b.id == a.id).count(), 1, "{}", a.id);
        let name = format!("shortcuts.{}", a.id);
        s.set(&name, Some(a.keys.clone()), Place::Mine).unwrap();
        assert!(!s.get(&name).unwrap().changed, "{}", a.id);
        s.set(&name, None, Place::Mine).unwrap();
    }
    for (written, counts) in [(json!("Shift+Mod+D"), json!("ctrl+shift+d")), (json!("alt+ctrl+="), json!("ctrl+alt+plus")), (json!(1), json!("1")), (json!(["k", "K"]), json!("k")), (json!([]), json!("none")), (json!(["f", "ctrl+up"]), json!(["f", "ctrl+up"]))] {
        s.set("shortcuts.split", Some(written), Place::Mine).unwrap();
        assert_eq!(keys(&s, "split"), counts);
    }
    let no = "Strobe does not use function keys. Pick another.";
    for (bad, says) in [(json!("f1"), no), (json!("ctrl+F24"), no), (json!(["k", "shift+f5"]), no), (json!(["a", "b", "c", "d"]), "A command has at most 3 of them."), (json!("ctrl++"), "The key + is called plus here."), (json!("hyper+k"), "It takes keys"), (json!("ctrl+"), "It takes keys"), (json!(true), "It takes keys")] {
        let e = s.set("shortcuts.split", Some(bad.clone()), Place::Mine).unwrap_err();
        assert!(e.starts_with(says), "{bad}: {e}");
    }
    assert!(s.set("shortcuts.splt", Some(json!("k")), Place::Mine).unwrap_err().contains("Did you mean split?"));
    // The same in the file, with the line. What is wrong falls back to what comes with Strobe.
    fs::write(&file, "play: p\nsplit: f5 # no\nsplt: k\nredo: [ctrl+y]\nexport-mp4: none\n").unwrap();
    settle(&mut s);
    assert_eq!(told(&s), ["shortcuts.yaml:2: shortcuts.split is \"f5\". Strobe does not use function keys. Pick another.", "shortcuts.yaml:3: There is no command splt in the window. Did you mean split?"]);
    assert_eq!(s.mistakes().iter().map(|m| m.name.clone().unwrap()).collect::<Vec<_>>(), ["shortcuts.split", "shortcuts.splt"]);
    assert_eq!((keys(&s, "play"), keys(&s, "split"), keys(&s, "redo"), keys(&s, "export-mp4")), (json!("p"), json!("ctrl+\\"), json!("ctrl+y"), json!("none")));
    // The whole file with explanations is right, and has every command.
    let text = s.explained(File::Shortcuts);
    fs::write(&file, &text).unwrap();
    assert_eq!((told(&r.open()), yaml::read(&text).unwrap().as_object().unwrap().len()), (vec![], ACTIONS.len()));
}

#[test]
fn what_people_named_can_be_renamed_and_removed() {
    let r = Room::new("rename");
    let file = r.home.config.join("layouts.yaml");
    fs::write(&file, "# mine\nNight: # dark\n  width: 300 # wide\nBy day: { width: 320 }\nCode: { width: 280 }\n").unwrap();
    let mut s = r.open();
    s.rename("layouts.Night", " Late: 2 ").unwrap();
    s.rename("layouts.\"By day\"", "Day").unwrap();
    assert_eq!(fs::read_to_string(&file).unwrap(), "# mine\n\"Late: 2\": # dark\n  width: 300 # wide\nDay: { width: 320 }\nCode: { width: 280 }\n");
    assert_eq!(s.get("layouts.\"Late: 2\".width").unwrap().value, json!(300));
    for (name, to, says) in [("layouts.Day", "Code", "already one"), ("layouts.Day", "Drawing", "already one"), ("layouts.Code", "Mine", "comes with Strobe"), ("layouts.Day", "", "Give it a name"), ("layouts.Gone", "Here", "There is no"), ("drawing.width", "x", "no name that can be changed"), ("shortcuts.play", "x", "no name that can be changed")] {
        let e = s.rename(name, to).unwrap_err();
        assert!(e.contains(says), "{name}: {e}");
    }
    // Taken out whole. One that comes with Strobe is as it came.
    s.set("layouts.\"Late: 2\"", None, Place::Mine).unwrap();
    s.set("layouts.Code", None, Place::Mine).unwrap();
    assert_eq!(s.get("layouts.Code.width").unwrap().value, json!(260));
    assert!(!fs::read_to_string(&file).unwrap().contains("300"));
    assert!(s.set("drawing", None, Place::Mine).is_err(), "a section of Strobe's own is not taken out whole");
}

#[test]
fn your_own_files_as_text() {
    let r = Room::new("text");
    assert_eq!(r.home.read("preferences.yaml").unwrap(), (String::new(), String::new()));
    let stamp = r.home.write("preferences.yaml", "look: { text: 20 }\n", Some("")).unwrap();
    assert_eq!(r.home.read("preferences.yaml").unwrap(), ("look: { text: 20 }\n".into(), stamp.clone()));
    fs::write(r.mine(), "look: { text: 21 } # by hand\n").unwrap();
    assert_eq!(r.home.write("preferences.yaml", "x", Some(&stamp)).unwrap_err(), "changed-on-disk");
    assert!(r.text().contains("by hand"));
    for bad in ["keys.yaml", "strobe.yaml", "../film/strobe.yaml", "other.yaml", ""] { assert!(r.home.read(bad).is_err() && r.home.write(bad, "x", None).is_err() && r.home.stamp(bad).is_err(), "{bad}"); }
}
