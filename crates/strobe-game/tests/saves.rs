//! What a game saves, as the Play tab keeps it: in a folder of the project.
mod common;
use common::{class, lines, plain, scene_class, troubles, well};
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};
use strobe_core::{Live, Project, check};
use strobe_game::quick::{Game, Start};

const MAIN: &str = "scenes/main.scene.json";
const SAVES: &str = ".strobe/play/saves";

/// A project with one scene, whose start() runs some code.
struct Room(PathBuf);
impl Drop for Room { fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); } }
impl Room {
    fn new() -> Room {
        static NEXT: AtomicU32 = AtomicU32::new(0);
        let r = Room(std::env::temp_dir().join(format!("strobe-saves-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed))));
        r.put("strobe.yaml", "strobe: 1\nname: Test\n");
        r.put("library/Ball.clip.json", &plain(1).to_text());
        r.put("library/Ball.ts", &class("Ball", ""));
        r.put(MAIN, &common::holding(&[common::on("Ball")]).to_text());
        r
    }
    fn put(&self, path: &str, text: &str) { let p = self.0.join(path); fs::create_dir_all(p.parent().unwrap()).unwrap(); fs::write(p, text).unwrap(); }
    fn read(&self, path: &str) -> String { fs::read_to_string(self.0.join(path)).unwrap() }
    fn project(&self) -> Project { Project::open(self.0.to_str().unwrap()).unwrap() }
    fn files(&self) -> Vec<String> {
        let mut all: Vec<String> = fs::read_dir(self.0.join(SAVES)).into_iter().flatten().flatten().map(|f| f.file_name().into_string().unwrap()).collect();
        all.sort();
        all
    }
    fn game(&self, code: &str) -> Game {
        self.put("scenes/main.ts", &scene_class(&format!("  start() {{\n{code}\n  }}")).replace("{ Scene }", "{ Scene, save }"));
        let p = self.project();
        strobe_code::open_with(&p, Live::new(p.clone()).keeping(), MAIN, Start::default()).unwrap_or_else(|w| panic!("{w:?}"))
    }
    /// What it writes. Nothing may be wrong.
    fn says(&self, code: &str) -> Vec<String> { lines(&well(&mut self.game(code), 1)).into_iter().map(str::to_owned).collect() }
    /// The mistake in it, which stands in line 4.
    fn fails(&self, code: &str) -> String {
        let t = troubles(&self.game(code).step(Default::default()));
        assert_eq!(t.len(), 1, "{code}: {t:?}");
        t[0].strip_prefix("scenes/main.ts:4:").unwrap_or_else(|| panic!("{t:?}")).split_once(' ').unwrap().1.to_owned()
    }
}

#[test]
fn values_are_kept_given_and_forgotten() {
    let r = Room::new();
    let out = r.says("console.log(save.get(\"progress\"), save.get(\"progress\", { level: 1 }), save.names());
      console.log(save.set(\"progress\", { level: 3, list: [1, null, \"a\"], \"__proto__\": 1, none: undefined }), save.set(\"a\", false));
      const p = save.get(\"progress\"); p.level = 9; p.list.push(2);
      console.log(save.get(\"progress\"), save.get(\"a\", 5), save.names());
      save.remove(\"a\"); save.remove(\"never\"); console.log(save.get(\"a\"), save.names());");
    assert_eq!(out, [r#"null {"level":1} []"#, "true true", r#"{"level":3,"list":[1,null,"a"]} false ["a","progress"]"#, r#"null ["progress"]"#]);
}

#[test]
fn too_much_is_a_mistake() {
    let r = Room::new();
    assert_eq!(r.fails("save.set(\"big\", \"x\".repeat(1000000));"), "big is 1.1 MB. One saved value may have 1 MB at most.");
    let five = "for (let i = 0; i < 5; i++) save.set(`n${i}`, \"x\".repeat(999000)); ";
    assert_eq!(r.fails(&format!("{five}save.set(\"more\", \"x\".repeat(200000));")), "With more, all saved values are 5.2 MB. Together they may have 5 MB at most.");
    // One that is there already does not count twice.
    assert_eq!(r.says("console.log(save.set(\"n0\", \"y\".repeat(999000)), save.names().length);"), ["true 5"]);
}

#[test]
fn what_cannot_be_saved_is_told_with_its_place() {
    let r = Room::new();
    let other = "Save text, numbers, true or false, lists and objects.";
    for (code, says) in [
        ("save.set(\"progress\", { hero: this.ball });", "progress.hero is a clip. Save what you need of it, such as its x and y.".to_owned()),
        ("save.set(\"progress\", { list: [1, { \"to do\": () => 1 }] });", format!("progress.list[1][\"to do\"] is a function. {other}")),
        ("save.set(\"progress\", { hp: 0 / 0 });", "progress.hp is NaN. Save a number that can be read again, or null.".into()),
        ("save.set(\"progress\", 1 / 0);", "progress is Infinity. Save a number that can be read again, or null.".into()),
        ("save.set(\"progress\", { n: 1n });", format!("progress.n is a bigint. {other}")),
        ("save.set(\"progress\", { seen: new Set([1]) });", "progress.seen is a Set. Save a list of what is in it: [...it].".into()),
        ("const a = {}; a.a = a; save.set(\"progress\", a);", "progress.a is inside itself. Save each thing once.".into()),
        ("save.set(\"progress\");", "save.set takes a value after the name. To forget it: save.remove(\"progress\").".into()),
        ("save.get();", "save.get takes a name such as \"progress\", not undefined.".into()),
        ("save.set(\"\", 1);", "save.set takes a name such as \"progress\", not \"\".".into()),
    ] { assert_eq!(r.fails(code), says); }
    let deep = "let a = 1; for (let i = 0; i < 100; i++) a = [a]; console.log(save.set(\"deep\", a), JSON.stringify(save.get(\"deep\")).length);";
    assert_eq!(r.says(deep), ["true 201"]);
    assert!(r.fails(&deep.replace("< 100", "< 101")).contains("more than 100 levels deep"));
    assert_eq!(r.files(), ["deep.json"]);
}

#[test]
fn what_cannot_be_kept_gives_false() {
    let r = Room::new();
    // A file stands where the folder should be.
    r.put(SAVES, "");
    let out = r.says("console.log(save.set(\"progress\", 1), save.set(\"progress\", 1), save.get(\"progress\"));");
    assert!(out.len() == 2 && out[0].starts_with("progress was not saved. ") && out[1] == "false false null", "{out:?}");
    // Where nobody says how to keep it.
    let main = scene_class("  start() { console.log(save.set(\"a\", 1), save.get(\"a\"), save.names()); }").replace("{ Scene }", "{ Scene, save }");
    let mut g = common::game(&[("scenes/main", plain(1))], &[("scenes/main.ts", &main)]);
    assert_eq!(lines(&well(&mut g, 1)), ["a was not saved. Nothing can be kept here.", "false null []"]);
}

#[test]
fn it_is_there_when_the_game_is_opened_anew() {
    let r = Room::new();
    let code = "const p = save.get(\"progress\", { level: 1 }); console.log(p.level); save.set(\"progress\", { level: p.level + 1 });";
    let mut g = r.game(code);
    assert_eq!(lines(&well(&mut g, 1)), ["1"]);
    assert_eq!([r.says(code), r.says(code)], [["2"], ["3"]]);
    assert_eq!((r.files(), r.read(".strobe/.gitignore")), (vec!["progress.json".into(), "progress.json.old".into()], "play/\n".into()));
    // It is no file of the project, for nobody.
    let p = r.project();
    assert!(p.list(usize::MAX).iter().all(|f| !f.path.contains("strobe/")));
    assert_eq!(check(&p).iter().map(ToString::to_string).filter(|f| f.contains("progress")).collect::<Vec<_>>(), [""; 0]);
}

#[test]
fn a_running_game_finds_nothing_after_forgetting() {
    let r = Room::new();
    r.says("save.set(\"a\", 1); save.set(\"a\", 2);");
    let mut g = r.game("  this.on(\"look\", () => console.log(save.get(\"a\"), save.names())); }\n  update() { this.tell(\"look\");");
    assert_eq!(lines(&well(&mut g, 1)), [r#"2 ["a"]"#]);
    strobe_core::Saves::of(&r.project()).forget_all().unwrap();
    assert_eq!((lines(&well(&mut g, 1)), r.files()), (vec!["null []"], vec![]));
}

#[test]
fn a_broken_file_gives_the_one_before() {
    let r = Room::new();
    let newest = format!("{SAVES}/a.json");
    r.says("save.set(\"a\", 1); save.set(\"a\", 2);");
    r.put(&newest, "{\"lev");
    assert_eq!(r.says("console.log(save.get(\"a\"), save.names());"), [r#"1 ["a"]"#]);
    // The broken one does not take the place of the good one.
    r.says("save.set(\"a\", 3);");
    assert_eq!((r.read(&newest), r.read(&format!("{newest}.old"))), ("3".into(), "1".into()));
    // It went away in the middle of saving.
    fs::remove_file(r.0.join(&newest)).unwrap();
    assert_eq!(r.says("console.log(save.get(\"a\"), save.names());"), [r#"1 ["a"]"#]);
    // Both are broken, one of them no text at all.
    r.put(&newest, "\0\0");
    fs::write(r.0.join(format!("{newest}.old")), [0xFF, 0xFE]).unwrap();
    let told = "a was saved, but cannot be read any more. It counts as not there.";
    assert_eq!(r.says("console.log(save.get(\"a\", 7), save.get(\"a\")); console.log(save.set(\"a\", 4), save.get(\"a\"));"), [told, "7 null", "true 4"]);
}

#[test]
fn every_name_stays_in_the_folder() {
    let r = Room::new();
    let names = r#"["../../out", "/etc/x", "a/b", "..", "größe", "Save", "save", "C:\\x", "con fig.json"]"#;
    let out = r.says(&format!("const all = {names}; all.forEach((n, i) => save.set(n, i)); console.log(all.map((n) => save.get(n)).join(), save.names().length, save.names().every((n) => all.includes(n)));"));
    assert_eq!(out, ["0,1,2,3,4,5,6,7,8 9 true"]);
    let files = r.files();
    // Also where "A" and "a" are the same file.
    let small: std::collections::BTreeSet<String> = files.iter().map(|f| f.to_lowercase()).collect();
    assert_eq!((files.len(), small.len()), (9, 9), "{files:?}");
    assert!(files.contains(&"gr%C3%B6%C3%9Fe.json".into()) && files.contains(&"%2E%2E.json".into()) && files.contains(&"%53ave.json".into()), "{files:?}");
    let outer: Vec<_> = fs::read_dir(r.0.join(".strobe/play")).unwrap().flatten().map(|f| f.file_name()).collect();
    assert_eq!(outer, ["saves"]);
}

#[test]
fn what_others_wrote_into_gitignore_stays() {
    let r = Room::new();
    r.put(".strobe/.gitignore", "# mine\ntakes/");
    r.says("save.set(\"a\", 1);");
    assert_eq!(r.read(".strobe/.gitignore"), "# mine\ntakes/\nplay/\n");
    // Whoever takes it out again wants that.
    r.put(".strobe/.gitignore", "");
    r.says("save.set(\"a\", 2);");
    assert_eq!(r.read(".strobe/.gitignore"), "");
}
