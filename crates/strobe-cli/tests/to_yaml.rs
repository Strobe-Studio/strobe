//! strobe to-yaml, through the real command.
use serde_json::Value;
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use strobe_core::{Project, check, project::Together, scene_text::read};

fn strobe(args: &[&str]) -> Output { Command::new(env!("CARGO_BIN_EXE_strobe")).args(args).output().unwrap() }

struct Temp(PathBuf);
impl Drop for Temp { fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); } }
impl Temp {
    fn new(name: &str) -> Temp {
        let t = Temp(std::env::temp_dir().join(format!("strobe-to-yaml-{name}-{}", std::process::id())));
        fs::create_dir_all(&t.0).unwrap();
        t
    }
    fn at(&self) -> &str { self.0.to_str().unwrap() }
    fn put(&self, path: &str, text: &str) { let p = self.0.join(path); fs::create_dir_all(p.parent().unwrap()).unwrap(); fs::write(p, text).unwrap(); }
    fn read(&self, path: &str) -> String { fs::read_to_string(self.0.join(path)).unwrap() }
    /// Every file, hidden ones too, with its bytes.
    fn files(&self) -> BTreeMap<String, Vec<u8>> {
        fn go(dir: &Path, before: &str, out: &mut BTreeMap<String, Vec<u8>>) {
            for e in fs::read_dir(dir).unwrap().flatten() {
                let path = format!("{before}{}", e.file_name().to_string_lossy());
                if e.path().is_dir() { go(&e.path(), &format!("{path}/"), out) } else { out.insert(path, fs::read(e.path()).unwrap()); }
            }
        }
        let mut out = BTreeMap::new();
        go(&self.0, "", &mut out);
        out
    }
    /// What the command says when it goes well.
    fn change(&self, more: &[&str]) -> String {
        let r = strobe(&[&["to-yaml", self.at()], more].concat());
        assert!(r.status.success(), "{}", String::from_utf8_lossy(&r.stderr));
        String::from_utf8(r.stdout).unwrap()
    }
    fn refused(&self) -> String {
        let r = strobe(&["to-yaml", self.at()]);
        assert_eq!((r.status.code(), r.stdout.len()), (Some(1), 0));
        String::from_utf8(r.stderr).unwrap()
    }
    /// A frame of a scene, or None without a graphics card.
    fn picture(&self, scene: &str, frame: &str) -> Option<Vec<u8>> {
        let out = Temp::new(&format!("picture-{}-{frame}", scene.replace('/', "-")));
        let png = out.0.join("out.png");
        let r = strobe(&["render", self.0.join(scene).to_str().unwrap(), png.to_str().unwrap(), "--from", frame]);
        let says = String::from_utf8(r.stderr).unwrap();
        if says.contains("graphics card") { eprintln!("skipped: no graphics card"); return None }
        assert!(r.status.success() && says.is_empty(), "{says}");
        Some(fs::read(png).unwrap())
    }
    fn play(&self, script: &str) -> Value {
        let r = strobe(&["play", self.at(), "--script", self.0.join(script).to_str().unwrap(), "--json"]);
        let mut v: Value = serde_json::from_slice(&r.stdout).unwrap_or_else(|e| panic!("{e}: {}", String::from_utf8_lossy(&r.stderr)));
        // How long it took is another time each time.
        if let Some(o) = v.as_object_mut() { o.retain(|k, _| !matches!(k.as_str(), "seconds" | "took" | "ms" | "time")); }
        v
    }
}

fn copy(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for e in fs::read_dir(from).unwrap().flatten() { if e.path().is_dir() { copy(&e.path(), &to.join(e.file_name())) } else { fs::copy(e.path(), to.join(e.file_name())).unwrap(); } }
}

#[test]
fn the_example_becomes_yaml_and_shows_the_same() {
    let t = Temp::new("example");
    copy(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/first-bounce"), &t.0);
    // The example itself is YAML, so an old one is made of it.
    let (old, new) = ("scenes/first-bounce.scene.json", "scenes/first-bounce.scene.yaml");
    t.put(old, &read(new, &t.read(new)).unwrap().to_text());
    fs::remove_file(t.0.join(new)).unwrap();
    let scene = read(old, &t.read(old)).unwrap();
    let see = |path: &str| ["1", "10", "20"].map(|f| t.picture(path, f));
    // So is an old play script, the one that the example had.
    let (played, plays) = ("tests/bounce.play.json", "tests/bounce.play.yaml");
    let script = t.read(plays);
    t.put(played, "{ \"scene\": \"first-bounce\", \"steps\": [\n  { \"expect\": \"frame == 1\" },\n  { \"wait\": 33 },\n  { \"expect\": \"frame == 14\" },\n  { \"until\": \"frame == 28\", \"most\": 60 },\n  { \"expect\": \"step == 68\" }\n] }\n");
    fs::remove_file(t.0.join(plays)).unwrap();
    let was = (see(old), t.play(played));
    let says = t.change(&[]);
    assert!(says.starts_with("Changed 1 scene and 1 play script to YAML"), "{says}");
    assert!(!t.0.join(old).exists() && !t.0.join(played).exists());
    assert_eq!(read(new, &t.read(new)).unwrap(), scene);
    assert_eq!(t.read(plays), script);
    assert_eq!((see(new), t.play(plays)), was);
    assert_eq!(was.1["ok"], true, "{:#}", was.1);
    assert_eq!(check(&Project::open(t.at()).unwrap()), []);
    let after = t.files();
    assert_eq!(t.change(&[]), "Nothing to change.\n");
    assert!(t.files() == after);
}

const CLIP: &str = r##"{"strobe":1,"name":"NAME","size":[100,100],"fps":24,"length":1,"layers":[{"id":"l","name":"L","keys":[{"at":1,"shapes":[{"id":"r","kind":"ellipse","x":0,"y":0,"w":100,"h":100,"fill":"#ef4444"}]}]}]}"##;
const SLOT: &str = r##"{"strobe":1,"name":"Slot","size":[100,100],"fps":24,"length":1,"settings":[{"name":"icon","type":"clip","value":"library/Ball.clip.json"}],"layers":[{"id":"l","name":"L","keys":[{"at":1,"shapes":[{"id":"i","kind":"clip","x":0,"y":0,"w":50,"h":50,"src":"library/Ball.clip.json","tie":{"src":"icon"}}]}]}]}"##;
const SCENE: &str = r##"{"strobe":1,"name":"A","size":[200,100],"fps":24,"length":1,"background":"#ffffff","layers":[{"id":"l","name":"L","keys":[{"at":1,"shapes":[{"id":"g","kind":"group","x":10,"y":10,"w":90,"h":90,"inside":[{"id":"s","kind":"clip","x":1.239,"y":0,"w":50,"h":50,"src":"library/Slot.clip.json","set":{"icon":"library/hero/Big arm.clip.json"}}]}]}]}]}"##;
/// One that somebody wrote by hand in the new form.
const HAND: &str = "# Mine\nstrobe: 1\nname: B\nsize: [200, 100]\nfps: 24\nlength: 1\nlayers:\n  - id: l\n    name: L\n    keys:\n      - at: 1\n        shapes:\n          - {id: b, kind: clip, x: 0, y: 0, w: 50, h: 50, src: library/Ball.clip.json} # the ball\n";

fn made(name: &str) -> Temp {
    let t = Temp::new(name);
    t.put("strobe.yaml", "strobe: 1\n");
    for (path, name) in [("library/Ball.clip.json", "Ball"), ("library/hero/Big arm.clip.json", "Big arm")] { t.put(path, &CLIP.replace("NAME", name)); }
    for (path, text) in [("library/Slot.clip.json", SLOT), ("scenes/a.scene.json", SCENE), ("scenes/b.scene.yaml", HAND)] { t.put(path, text); }
    t.put("logic/list.ts", "// library/Ball.clip.json, and not library/Hat.clip.json\nexport const arm = \"library/hero/Big arm.clip.json\";\n");
    t.put("docs/hero.md", "The [arm](../library/hero/Big%20arm.clip.json) of [[a.scene.json]].\n");
    t.put("data/clips.csv", "name,file\r\nBall,library/Ball.clip.json\r\n");
    t.put("data/more.yaml", "# kept\nball: library/Ball.clip.json # here\n");
    t.put("data/more.json", "{\"a\": \"Ball.clip.json\", \"b\": \"data.json\"}");
    t.put(".agents/skills/mine/SKILL.md", "Look at scenes/a.scene.json first. A clip is library/<name>.clip.json.\n");
    t.put("AGENTS.md", "Start with `library/Slot.clip.json`.\n");
    t.put("notes.txt", "library/Ball.clip.json\n");
    fs::write(t.0.join("data/old.csv"), b"caf\xe9,library/Ball.clip.json\n").unwrap();
    t
}

#[test]
fn everything_that_names_a_file_follows() {
    let t = made("names");
    let (was, picture) = (t.files(), t.picture("scenes/a.scene.json", "1"));
    let tried = t.change(&["--try"]);
    for says in ["library/hero/Big arm.clip.json becomes library/hero/Big arm.clip.yaml\n", "scenes/b.scene.yaml: 1 mention\n", "docs/hero.md: 2 mentions\n", "This would change 3 clips and 1 scene to YAML, and 10 mentions in 8 other files. Nothing was changed.\n", "data/old.csv could not be read as text."] { assert!(tried.contains(says), "{tried}"); }
    assert!(t.files() == was);

    assert!(t.change(&[]).starts_with("Changed 3 clips and 1 scene to YAML, and 10 mentions in 8 other files.\ndata/old.csv could not be read"));
    let now = t.files();
    assert_eq!(now.keys().filter(|p| p.contains(".clip.") || p.contains(".scene.")).collect::<Vec<_>>(), ["library/Ball.clip.yaml", "library/Slot.clip.yaml", "library/hero/Big arm.clip.yaml", "scenes/a.scene.yaml", "scenes/b.scene.yaml"]);
    let hand = t.read("scenes/b.scene.yaml");
    assert_eq!(hand, HAND.replace("Ball.clip.json", "Ball.clip.yaml"));
    let scene = t.read("scenes/a.scene.yaml");
    assert!(scene.contains("{id: s, kind: clip, x: 1.24, y: 0, w: 50, h: 50, src: library/Slot.clip.yaml, set: {icon: library/hero/Big arm.clip.yaml}}\n"), "{scene}");
    let slot = t.read("library/Slot.clip.yaml");
    assert!(slot.contains("  - {name: icon, type: clip, value: library/Ball.clip.yaml}\n") && !slot.contains("json"), "{slot}");
    assert_eq!(t.read("logic/list.ts"), "// library/Ball.clip.yaml, and not library/Hat.clip.json\nexport const arm = \"library/hero/Big arm.clip.yaml\";\n");
    assert_eq!(t.read("docs/hero.md"), "The [arm](../library/hero/Big%20arm.clip.yaml) of [[a.scene.yaml]].\n");
    assert_eq!(t.read("data/clips.csv"), "name,file\r\nBall,library/Ball.clip.yaml\r\n");
    assert_eq!(t.read("data/more.yaml"), "# kept\nball: library/Ball.clip.yaml # here\n");
    assert_eq!(t.read("data/more.json"), "{\"a\": \"Ball.clip.yaml\", \"b\": \"data.json\"}");
    assert_eq!(t.read(".agents/skills/mine/SKILL.md"), "Look at scenes/a.scene.yaml first. A clip is library/<name>.clip.json.\n");
    assert_eq!(t.read("AGENTS.md"), "Start with `library/Slot.clip.yaml`.\n");
    for same in ["strobe.yaml", "notes.txt", "data/old.csv"] { assert_eq!(now[same], was[same], "{same}"); }
    assert_eq!(t.picture("scenes/a.scene.yaml", "1"), picture);
    assert_eq!(t.change(&[]), "Nothing to change.\n");
    assert!(t.files() == now);
}

#[test]
fn it_is_all_or_nothing() {
    let t = made("nothing");
    // One that cannot be read, though all others can.
    t.put("library/Oops.clip.json", "{");
    let was = t.files();
    let e = t.refused();
    assert!(e.starts_with("library/Oops.clip.json: ") && e.contains("Nothing was changed."), "{e}");
    assert!(t.files() == was);
    // The same clip in both forms.
    t.put("library/Oops.clip.json", CLIP);
    t.put("library/Oops.clip.yaml", CLIP);
    let was = t.files();
    let e = t.refused();
    assert!(e.contains("library/Oops.clip.json and library/Oops.clip.yaml are the same clip twice. Keep one."), "{e}");
    assert!(t.files() == was);
    fs::remove_file(t.0.join("library/Oops.clip.yaml")).unwrap();

    // Somebody writes one between reading and writing: a scene, a text, or the new file itself.
    let project = Project::open(t.at()).unwrap();
    for (path, new) in [("library/Slot.clip.json", SLOT.replace("Slot", "Theirs")), ("docs/hero.md", "Theirs, longer than before: library/Ball.clip.json".into()), ("library/Ball.clip.yaml", CLIP.into())] {
        let mut all = Together::read(&project).unwrap();
        all.to_yaml().unwrap();
        let text = all.text("docs/hero.md").unwrap().unwrap();
        all.texts.insert("docs/hero.md".into(), text + "more");
        t.put(path, &new);
        let was = t.files();
        let e = all.write().unwrap_err();
        assert!(e.starts_with(&format!("{path} was changed by someone else just now. Nothing was changed here.")), "{e}");
        assert!(t.files() == was);
    }
    fs::remove_file(t.0.join("library/Ball.clip.yaml")).unwrap();
    assert!(t.change(&[]).starts_with("Changed 4 clips and 1 scene to YAML"));
    // Another word is no way to use it.
    assert!(!strobe(&["to-yaml", t.at(), "--all"]).status.success());
}

/// Every step there is, and values that YAML would take for something else.
const EVERY: &str = r#"{
	"scene": "b", "seed": 4294967295, "data": { "lives": 3, "fast": 1e3, "name": "no", "code": "010", "list": [1, [2.50]], "none": null, "empty": {} },
	"steps": [ { "wait": 30 }, { "for": 60, "hold": ["right", "1"] }, { "press": "ball" }, { "press": [640, 360.5] },
		{ "drag": [[100, 100], [400, 100]], "for": 20 }, { "tap": "1" }, { "type": "true" }, { "type": " a: b # c\n\"d\" \ud83d\ude00" },
		{ "until": "scene == b", "most": 600 }, { "until": "step > 3" }, { "expect": "\"a, b\" == 'a, b'" }, { "expect": "ball.src != \"library/Ball.clip.json\"" },
		{ "say": "step" }, { "picture": "/tmp/end.png" }, { "goto": "a" } ]
}"#;

#[test]
fn a_script_with_every_step_says_the_same() {
    use strobe_core::script;
    let t = made("steps");
    t.put("tests/sub/every.play.json", EVERY);
    t.put("docs/tests.md", "Look at `tests/sub/every.play.json`.\n");
    let was = t.files();
    let tried = t.change(&["--try"]);
    assert!(tried.contains("tests/sub/every.play.json becomes tests/sub/every.play.yaml\n") && tried.contains("This would change 3 clips, 1 scene and 1 play script to YAML"), "{tried}");
    assert!(t.files() == was);
    t.change(&[]);
    assert!(!t.0.join("tests/sub/every.play.json").exists());
    let new = t.read("tests/sub/every.play.yaml");
    println!("{new}");
    // The clip has another file now, and the rest is as it was.
    let old: Value = serde_json::from_str(&EVERY.replace("Ball.clip.json", "Ball.clip.yaml")).unwrap();
    assert_eq!(strobe_core::yaml::read(&new).unwrap(), old);
    let s = script::read(&new, &Project::open(t.at()).unwrap().list(usize::MAX)).unwrap();
    assert_eq!((s.steps.len(), s.seed), (15, Some(u32::MAX)));
    assert_eq!(t.read("docs/tests.md"), "Look at `tests/sub/every.play.yaml`.\n");
    assert_eq!(t.change(&[]), "Nothing to change.\n");
}

#[test]
fn a_script_that_cannot_change_over_stops_all_of_it() {
    let t = made("stuck");
    t.put("tests/a.play.json", "{ \"scene\": \"a\",\n \"steps\": [ }");
    let was = t.files();
    let e = t.refused();
    assert!(e.starts_with("tests/a.play.json:2: ") && e.contains("Nothing was changed."), "{e}");
    assert!(t.files() == was);
    t.put("tests/a.play.json", "{ \"scene\": \"a\", \"steps\": [] }");
    t.put("tests/a.play.yaml", "scene: a\nsteps: []\n");
    let was = t.files();
    let e = t.refused();
    assert!(e.contains("tests/a.play.json and tests/a.play.yaml are the same play script twice. Keep one. Nothing was changed."), "{e}");
    assert!(t.files() == was);
    fs::remove_file(t.0.join("tests/a.play.yaml")).unwrap();
    // Somebody writes it between reading and writing.
    let mut all = Together::read(&Project::open(t.at()).unwrap()).unwrap();
    all.to_yaml().unwrap();
    t.put("tests/a.play.json", "{ \"scene\": \"a\", \"steps\": [ { \"wait\": 1 } ] }");
    let was = t.files();
    assert!(all.write().unwrap_err().starts_with("tests/a.play.json was changed by someone else just now."));
    assert!(t.files() == was);
}
