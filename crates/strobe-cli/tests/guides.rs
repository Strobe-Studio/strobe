//! The guides for agents: what they say is true, their examples run, and older projects get them.
use serde_json::Value;
use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicU32, Ordering};
use strobe_cli::{tools, words};
use strobe_core::project::GUIDES;

const TESTING: &str = ".agents/skills/game-testing/SKILL.md";
fn guide(path: &str) -> &'static str { GUIDES.iter().find(|g| g.0 == path).unwrap_or_else(|| panic!("{path}")).1 }

/// A folder that goes away again.
struct Temp(PathBuf);
impl Drop for Temp { fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); } }
impl Temp {
    fn new() -> Temp {
        static NEXT: AtomicU32 = AtomicU32::new(0);
        let t = Temp(std::env::temp_dir().join(format!("strobe-guides-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed))));
        t.put("strobe.yaml", "strobe: 1\nname: Test\n");
        t
    }
    /// A project as strobe new makes it.
    fn project() -> Temp { let t = Temp::new(); t.says(&["new", "."]); t }
    fn put(&self, path: &str, text: &str) { let p = self.0.join(path); fs::create_dir_all(p.parent().unwrap()).unwrap(); fs::write(p, text).unwrap(); }
    fn read(&self, path: &str) -> String { fs::read_to_string(self.0.join(path)).unwrap() }
    fn has(&self, path: &str) -> bool { self.0.join(path).exists() }
    fn run(&self, args: &[&str]) -> (i32, String) {
        let o = Command::new(env!("CARGO_BIN_EXE_strobe")).args(args).current_dir(&self.0).output().unwrap();
        (o.status.code().unwrap(), String::from_utf8(o.stdout).unwrap() + &String::from_utf8(o.stderr).unwrap())
    }
    #[track_caller]
    fn says(&self, args: &[&str]) -> String { let (code, says) = self.run(args); assert_eq!(code, 0, "{args:?} {says}"); says }
    /// Every file, by its path.
    fn all(&self) -> BTreeMap<PathBuf, Vec<u8>> {
        let (mut out, mut left) = (BTreeMap::new(), vec![self.0.clone()]);
        while let Some(dir) = left.pop() { for e in fs::read_dir(dir).unwrap() { let p = e.unwrap().path(); if p.is_dir() { left.push(p); } else { out.insert(p.clone(), fs::read(p).unwrap()); } } }
        out
    }
}

/// The blocks of code in a guide, each with its language and the line before it.
fn blocks(text: &str) -> Vec<(&str, &str, &str)> {
    text.split("\n```").collect::<Vec<_>>().chunks(2).filter_map(|two| {
        let [before, block] = two else { return None };
        let (language, code) = block.split_once('\n')?;
        Some((language, before.trim_end().rsplit('\n').next()?, code))
    }).collect()
}
/// Those that are files, by the path that the line before them names.
fn files(text: &str) -> Vec<(&str, String)> { blocks(text).into_iter().filter_map(|(_, before, code)| Some((before.strip_prefix('`')?.strip_suffix("`:")?, format!("{code}\n")))).collect() }

/// A scene or clip of one frame.
fn film(size: [u32; 2], shapes: &str) -> String { format!("strobe: 1\nname: T\nsize: {size:?}\nfps: 60\nlength: 1\nlabels:\n  - {{at: 1, name: idle}}\nlayers:\n  - id: l\n    name: l\n    keys:\n      - at: 1\n        shapes: [{shapes}]\n") }

/// A new project with the game that the guide to game code makes, and all examples of the guide to testing.
fn game() -> Temp {
    let t = Temp::project();
    let square = film([100, 100], "{id: s, kind: rect, x: 0, y: 0, w: 100, h: 100, fill: \"#ff0000\"}");
    for clip in ["Hero", "Coin", "Button"] { t.put(&format!("library/{clip}.clip.yaml"), &square); }
    t.put("scenes/level-1.scene.yaml", &film([800, 600], "{id: a, kind: clip, name: hero, x: 150, y: 310, w: 100, h: 100, src: library/Hero.clip.yaml}, {id: b, kind: clip, name: homeButton, x: 0, y: 0, w: 100, h: 100, src: library/Button.clip.yaml}"));
    for scene in ["level-2", "home"] { t.put(&format!("scenes/{scene}.scene.yaml"), &film([800, 600], "")); }
    for guide in [guide(".agents/skills/game-code/SKILL.md"), guide(TESTING)] { for (path, text) in files(guide) { t.put(path, &text); } }
    t
}

#[test]
fn the_rule_and_the_skill_are_found() {
    let agents = guide("AGENTS.md");
    let at = agents.lines().position(|l| l.contains("**There is a test suite.**") && l.contains("`strobe test`") && l.contains(TESTING)).unwrap();
    assert!(at < 15);
    assert!(agents.lines().any(|l| l.starts_with('|') && l.contains(TESTING)));
    let skill = guide(TESTING);
    assert!(skill.lines().count() <= 150);
    let about = skill.lines().find_map(|l| l.strip_prefix("description: ")).unwrap();
    for word in ["logic/", "library/*.ts", "scenes/*.ts", "levels/", "data/", "mending a mistake", "strobe test"] { assert!(about.contains(word), "{word}"); }
    for other in ["game-code", "check-your-work"] { let g = guide(&format!(".agents/skills/{other}/SKILL.md")); assert!(g.contains(TESTING) && g.contains("`strobe test`"), "{other}"); }
}

#[test]
fn every_path_they_name_is_there() {
    let t = game();
    let mut seen = 0;
    for path in ["AGENTS.md", TESTING] {
        let text = guide(path);
        // How files are called is told with files that nobody has.
        for line in text.lines().filter(|l| !l.starts_with("- Name files")) {
            for word in line.split('`').skip(1).step_by(2).flat_map(str::split_whitespace) {
                let is_file = word.contains('/') && !word.contains(['*', '<', '(', ':']) && word.rsplit('/').next().is_some_and(|n| n.contains('.'));
                if is_file { seen += 1; assert!(t.has(word), "{path} names {word}"); }
            }
        }
    }
    assert!(seen > 12, "{seen}");
}

/// What a line for the shell says, without the remark at its end. Quotes hold words together.
fn typed(line: &str) -> Vec<String> {
    let (mut out, mut word, mut quote) = (vec![], String::new(), None);
    for c in line.chars() {
        match quote {
            Some(q) if c == q => quote = None,
            Some(_) => word.push(c),
            None if matches!(c, '\'' | '"') => quote = Some(c),
            None if c == '#' && word.is_empty() => break,
            None if c.is_whitespace() => if !word.is_empty() { out.push(std::mem::take(&mut word)); },
            None => word.push(c),
        }
    }
    if !word.is_empty() { out.push(word); }
    out
}

/// What is wrong with a command, by the program's own lists.
fn wrong(line: &str) -> Option<String> {
    let words = typed(line);
    let name = words.get(1)?.as_str();
    let options: Vec<String> = if let Some(t) = tools::find(name) {
        let schema = (t.input)();
        for (field, word) in t.args.iter().zip(&words[2..]) {
            let of = &schema["properties"][*field]["enum"];
            if of.is_array() && !of.as_array().unwrap().contains(&Value::from(word.as_str())) { return Some(format!("{line}: {field} is not {word}")) }
        }
        schema["properties"].as_object().unwrap().keys().flat_map(|k| [format!("--{k}"), format!("--{k}-file")]).collect()
    } else if let Some(w) = words::find(name) { w.options.iter().map(|o| o.0.to_owned()).collect() } else { return Some(format!("{line}: there is no {name}")) };
    words[2..].iter().filter(|w| w.starts_with("--") && !matches!(w.as_str(), "--json" | "--project")).find(|w| !options.contains(w)).map(|w| format!("{line}: there is no {w}"))
}

#[test]
fn every_command_in_them_is_known() {
    let mut seen = 0;
    for (path, text) in GUIDES {
        for line in blocks(text).iter().filter(|b| b.0 == "sh").flat_map(|b| b.2.lines()).map(str::trim).flat_map(|l| l.split(" | ")).filter(|l| l.starts_with("strobe ")) {
            seen += 1;
            assert_eq!(wrong(line), None, "{path}");
        }
    }
    assert!(seen > 25, "{seen}");
    for bad in ["strobe tset", "strobe test --sed 3", "strobe look a --frme 3", "strobe settings lst"] { assert!(wrong(bad).is_some(), "{bad}"); }
}

#[test]
fn the_examples_of_the_skill_pass_and_notice_a_change() {
    let t = game();
    let says = t.says(&["test"]);
    assert!(says.starts_with("3 rule tests and 2 play scripts passed in ") && says.contains(" 300 games in "), "{says}");
    let turned = |path: &str, from: &str, to: &str, names: &[&str]| {
        let was = t.read(path);
        assert_eq!(was.matches(from).count(), 1, "{path} {from}");
        t.put(path, &was.replace(from, to));
        let (code, says) = t.run(&["test"]);
        assert!(code == 1 && names.iter().all(|n| says.contains(n)), "{to}: {says}");
        t.put(path, &was);
    };
    turned("logic/battle.ts", "force * 2 / 3", "force * 1 / 3", &["armour takes off a third", "expected 20, came 10"]);
    // Health goes below 0, so nobody ever has 0 but by chance.
    turned("logic/battle.ts", "Math.max(0, b.health[other] - damage(roll(b), false))", "b.health[other] - damage(roll(b), false)", &["every battle ends, and health", "Seed 1: turn ", "Again: strobe test tests/battle.test.ts --seed ", "every battle ends\n", "seed 1, turn 100"]);
    turned("logic/rules.ts", "< reach", "> reach", &["tests/level-1.play.yaml:", "expect count(Coin) == 2"]);
    turned("scenes/level-1.ts", "this.coins === 2", "this.coins === 3", &["tests/level-1.play.yaml:", "until scene == level-2"]);
    t.says(&["test"]);
}

#[test]
fn a_new_project_passes() {
    let t = Temp::project();
    assert!(t.read("tests/opens.play.yaml").contains("expect: scene == scene-1"));
    assert!(t.says(&["test"]).starts_with("1 play script passed in "));
    assert_eq!(t.says(&["guides"]), "No guide is missing.\n");
    // One that has scenes gets no script for a scene that is not there.
    let t = Temp::new();
    t.put("scenes/main.scene.yaml", &film([9, 9], ""));
    t.says(&["new", "."]);
    assert!(!t.has("tests") && !t.has("scenes/scene-1.scene.yaml"));
}

const MINE: &str = "# My game\r\n\r\nIt is mine,\r\nand good.  \r\n\r\n## Rules\r\n\r\nÄ rule.\t\r\n\r\n\r\nNo end";

#[test]
fn an_older_project_gets_what_it_lacks() {
    let t = Temp::project();
    fs::remove_dir_all(t.0.join(".agents/skills/game-testing")).unwrap();
    fs::remove_dir_all(t.0.join("tests")).unwrap();
    t.put("AGENTS.md", MINE);
    t.put(".agents/skills/game-code/SKILL.md", "mine");
    let before = t.all();
    assert_eq!(t.says(&["guides"]), format!("{TESTING} is missing.\nAGENTS.md does not say that there are tests.\ngame-code is older or was changed: left as it is.\nPut in what is missing: strobe guides --add\n"));
    assert_eq!(t.all(), before);
    let rule = strobe_core::guides::rule();
    assert_eq!(t.says(&["guides", "--add"]), format!("{TESTING} is there now.\nAGENTS.md has a new paragraph in line 6:\n  {rule}\ngame-code is older or was changed: left as it is.\n"));
    // Byte for byte as it was, but for the paragraph.
    assert_eq!(t.read("AGENTS.md"), MINE.replace("good.  \r\n\r\n", &format!("good.  \r\n\r\n{rule}\r\n\r\n")));
    assert_eq!((t.read(TESTING).as_str(), t.read(".agents/skills/game-code/SKILL.md").as_str()), (guide(TESTING), "mine"));
    assert!(!t.has("tests"));
    assert_eq!(t.all().len(), before.len() + 1);
    // Twice is the same as once.
    let after = t.all();
    let left = "No guide is missing.\nAGENTS.md is older or was changed: left as it is.\ngame-code is older or was changed: left as it is.\n";
    assert_eq!((t.says(&["guides", "--add"]).as_str(), t.says(&["guides"]).as_str()), (left, left));
    assert_eq!(t.all(), after);
}

#[test]
fn a_project_without_agents_md_gets_none() {
    let t = Temp::new();
    let says = t.says(&["guides", "--add"]);
    assert!(says.contains(&format!("{TESTING} is there now.")) && !says.contains("AGENTS.md"), "{says}");
    assert!(!t.has("AGENTS.md") && !t.has("CLAUDE.md") && !t.has("tests") && t.has(TESTING));
    assert_eq!(t.says(&["guides"]), "No guide is missing.\n");
    let json: Value = serde_json::from_str(&t.says(&["guides", "--json"])).unwrap();
    assert_eq!(json, serde_json::json!({ "missing": [], "other": [], "rule": null, "added": false }));
}
