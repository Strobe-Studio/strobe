//! strobe prime, on copies of the example.
use serde_json::Value;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};
use strobe_cli::skill;

mod pretended;
use pretended::Window;

fn copy(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for e in fs::read_dir(from).unwrap().flatten() { if e.path().is_dir() { copy(&e.path(), &to.join(e.file_name())) } else { fs::copy(e.path(), to.join(e.file_name())).unwrap(); } }
}

struct Room(PathBuf);
impl Drop for Room { fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); } }
impl Room {
    fn new(name: &str) -> Room {
        let dir = std::env::temp_dir().join(format!("strobe-prime-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        copy(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/first-bounce"), &dir.join("film"));
        Room(fs::canonicalize(dir).unwrap())
    }
    #[track_caller]
    fn says(&self, from: &str, args: &[&str]) -> String {
        let o = Command::new(env!("CARGO_BIN_EXE_strobe")).current_dir(self.0.join(from)).env_clear().env("HOME", &self.0).env("PATH", std::env::var_os("PATH").unwrap_or_default()).args(args).output().unwrap();
        assert!(o.status.success() && o.stderr.is_empty(), "{args:?} {}", String::from_utf8_lossy(&o.stderr));
        String::from_utf8(o.stdout).unwrap()
    }
    /// What it says, which is never long and never takes long.
    #[track_caller]
    fn prime(&self, from: &str, args: &[&str]) -> String {
        let args = [&["prime"], args].concat();
        let (mut says, mut best) = (String::new(), Duration::MAX);
        // Other tests may keep the computer busy.
        for _ in 0..3 { let began = Instant::now(); says = self.says(from, &args); best = best.min(began.elapsed()); }
        assert!(best < Duration::from_millis(500), "{best:?}");
        assert!(says.lines().count() <= 160 && says.chars().count() < 10_000, "{says}");
        says
    }
    fn note(&self, text: &str) -> String { serde_json::from_str::<Value>(&self.says("film", &["notes", "add", "docs/ball.md", text, "--json"])).unwrap()["id"].as_str().unwrap().into() }
}

#[test]
fn it_says_how_the_project_stands() {
    let r = Room::new("stands");
    let says = r.prime("film/docs", &[]);
    let (skill, now) = says.split_once("\n# This project now\n\n").unwrap();
    assert_eq!(skill, skill::TEXT);
    assert!(now.starts_with("First bounce, in ") && now.contains("scenes/first-bounce.scene.yaml   First bounce, 1280 by 720") && now.contains("Nothing is wrong.") && now.ends_with("## Open notes\n\nNo open notes.\n"), "{now}");
    assert_eq!(r.prime("film", &["--no-skill"]), format!("# This project now\n\n{now}"));
    // No window, and nothing that waits.
    assert!(!says.contains("## In the window") && !says.contains("## Waits"));
}

#[test]
fn notes_the_window_and_what_waits() {
    let r = Room::new("notes");
    let ids: Vec<String> = (0..12).map(|i| r.note(&format!("Wish {i}. {}", "Rounder. ".repeat(60)))).collect();
    let says = r.prime("film", &[]);
    assert_eq!(ids.iter().filter(|id| says.contains(&format!("\n{id}   "))).count(), 10);
    assert!(says.contains("\n10 of 12. All: strobe notes --all\n"), "{says}");
    r.says("film", &["notes", "answer", &ids[0], "Done."]);
    let _window = Window::willing(&r.0, &r.0.join("film"));
    let says = r.prime("film", &["--no-skill"]);
    assert!(says.contains("\n10 of 11. All: strobe notes --all\n"), "{says}");
    assert!(says.contains("\n## In the window\n\nIn front: scenes/first-bounce.scene.yaml, frame 13 of 48, layer layer-3, selected: ball.\nWhat the person points at: "), "{says}");
    assert!(says.ends_with("\n## Waits for the person\n\n1 note answered. The person looks at them and sets them to done. See: strobe notes --state answered\n"), "{says}");
    let v: Value = serde_json::from_str(&r.says("film", &["prime", "--json"])).unwrap();
    assert_eq!((v["skill"].as_str(), v["project"]["name"].as_str(), v["notes"]["total"].as_u64(), v["waits"].as_array().unwrap().len()), (Some(skill::TEXT), Some("First bounce"), Some(11), 1));
}

#[test]
fn a_large_project_stays_short() {
    let r = Room::new("large");
    for i in 0..60 {
        fs::write(r.0.join(format!("film/docs/{i}.md")), format!("# {}\n", "A long title ".repeat(8))).unwrap();
        fs::copy(r.0.join("film/scenes/first-bounce.scene.yaml"), r.0.join(format!("film/scenes/{i}.scene.yaml"))).unwrap();
    }
    for i in 0..12 { r.note(&format!("Wish {i}. {}", "Rounder. ".repeat(60))); }
    // How long this takes is the project's own check.
    let says = r.says("film", &["prime"]);
    assert!(says.lines().count() <= 160 && says.chars().count() < 10_000, "{says}");
    assert!(says.contains("  10 of 65. All: strobe files --kind doc\n") && says.contains("  10 of 61. All: strobe files --kind scene\n") && says.contains("10 of 12. All: strobe notes --all"), "{says}");
}

#[test]
fn outside_of_a_project() {
    let r = Room::new("outside");
    assert_eq!(r.prime("", &[]), format!("{}\nNo project here.\n", skill::TEXT));
    assert_eq!(r.prime("", &["--no-skill"]), "No project here.\n");
}

#[test]
fn the_lines_for_agents_are_json() {
    let r = Room::new("setup");
    for (args, ends) in [(&["prime", "--setup"][..], "strobe prime"), (&["prime", "--setup", "--no-skill"], "strobe prime --no-skill")] {
        let says = r.says("", args);
        let blocks: Vec<Value> = says.split("\n\n").map(|b| serde_json::from_str(&b.lines().filter(|l| !l.starts_with('#')).collect::<Vec<_>>().join("\n")).unwrap_or_else(|e| panic!("{e}: {b}"))).collect();
        assert_eq!(blocks.len(), 2, "{says}");
        assert!(says.contains(".claude/settings.json") && says.contains(".codex/hooks.json"), "{says}");
        for b in &blocks {
            let hook = &b["hooks"]["SessionStart"][0]["hooks"][0];
            assert!(hook["type"] == "command" && hook["command"].as_str().unwrap().ends_with(ends), "{b}");
        }
        let v: Value = serde_json::from_str(&r.says("", &[args, &["--json"]].concat())).unwrap();
        for (a, b) in v["agents"].as_array().unwrap().iter().zip(&blocks) { assert_eq!(serde_json::from_str::<Value>(a["lines"].as_str().unwrap()).unwrap(), *b); }
    }
    // It is only shown.
    assert_eq!(fs::read_dir(&r.0).unwrap().count(), 1);
}
