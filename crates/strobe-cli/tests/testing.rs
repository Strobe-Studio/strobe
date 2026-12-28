//! strobe test: the real command on small projects made for it.
use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicU32, Ordering};

/// A project in a folder that goes away again.
struct Temp(PathBuf);
impl Drop for Temp { fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); } }
impl Temp {
    fn new(files: &[(&str, &str)]) -> Temp {
        static NEXT: AtomicU32 = AtomicU32::new(0);
        let t = Temp(std::env::temp_dir().join(format!("strobe-test-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed))));
        t.put("strobe.yaml", "strobe: 1\nname: Test\n");
        for (path, text) in files { t.put(path, text); }
        t
    }
    fn put(&self, path: &str, text: &str) { let p = self.0.join(path); fs::create_dir_all(p.parent().unwrap()).unwrap(); fs::write(p, text).unwrap(); }
    /// Runs it in the project's folder. Gives the exit code and all it says, with "T" for the time.
    fn test(&self, args: &[&str]) -> (i32, String) {
        let out = Command::new(env!("CARGO_BIN_EXE_strobe")).arg("test").args(args).current_dir(&self.0).output().unwrap();
        (out.status.code().unwrap(), without_time(&(String::from_utf8(out.stdout).unwrap() + &String::from_utf8(out.stderr).unwrap())))
    }
}

/// "in 1.3 seconds", "mend. 1.3 seconds" and "\"seconds\":1.3" with a T for the number.
fn without_time(text: &str) -> String {
    let mut out = text.to_owned();
    for (before, after) in [("in ", " seconds."), ("mend. ", " seconds."), ("\"seconds\":", "}")] {
        let Some(end) = out.rfind(after) else { continue };
        let Some(start) = out[..end].rfind(before).map(|i| i + before.len()) else { continue };
        if out[start..end].parse::<f64>().is_ok() { out.replace_range(start..end, "T"); }
    }
    out
}

const SCENE: &str = r#"{"strobe":1,"name":"T","size":[100,100],"fps":60,"length":1,"layers":[{"id":"l","name":"l","keys":[{"at":1,"shapes":[]}]}]}"#;
const GOOD: &str = "import { test } from \"node:test\";\nimport assert from \"node:assert/strict\";\ntest(\"one and one\", () => assert.equal(1 + 1, 2));\ntest(\"two and two\", () => assert.equal(2 + 2, 4));\n";

fn good() -> Temp { Temp::new(&[("scenes/main.scene.json", SCENE), ("logic/sums.test.ts", GOOD), ("tests/main.play.yaml", "scene: main\nsteps:\n  - wait: 2\n  - expect: step == 2\n")]) }

#[test]
fn all_well_is_one_line() {
    let t = good();
    assert_eq!(t.test(&[]), (0, "2 rule tests and 1 play script passed in T seconds.\n".into()));
    assert_eq!(t.test(&["--only", "rules"]), (0, "2 rule tests passed in T seconds.\n".into()));
    assert_eq!(t.test(&["--only", "play"]), (0, "1 play script passed in T seconds.\n".into()));
    assert_eq!(t.test(&["--only", "check"]), (0, "Nothing to mend, in T seconds.\n".into()));
    // Words, a folder, and a folder of the project as a word.
    assert_eq!(t.test(&["TWO"]), (0, "1 rule test passed in T seconds.\n".into()));
    assert_eq!(t.test(&["./tests/main.play.yaml"]), (0, "1 play script passed in T seconds.\n".into()));
    assert_eq!(t.test(&["logic"]), (0, "2 rule tests passed in T seconds.\n".into()));
    assert_eq!(t.test(&[".", "sums", "main"]), (0, "2 rule tests and 1 play script passed in T seconds.\n".into()));
    let from = Command::new(env!("CARGO_BIN_EXE_strobe")).args(["test", t.0.to_str().unwrap(), "two"]).output().unwrap();
    assert_eq!(without_time(&String::from_utf8(from.stdout).unwrap()), "1 rule test passed in T seconds.\n");
    t.put("logic/only.test.ts", "import { test } from \"node:test\";\ntest.only(\"a\", () => {});\ntest.skip(\"b\", () => {});");
    assert_eq!(t.test(&[]), (0, "1 of 4 rule tests, because of test.only, and 1 play script passed in T seconds.\n".into()));
    assert_eq!(t.test(&["only.test"]), (0, "1 of 2 rule tests, because of test.only, passed in T seconds.\n".into()));
    fs::write(t.0.join("logic/only.test.ts"), "import { test } from \"node:test\";\ntest(\"a\", () => {});\ntest.skip(\"b\", () => {});").unwrap();
    assert_eq!(t.test(&["only.test"]), (0, "1 rule test passed in T seconds. 1 was skipped.\n".into()));
}

#[test]
fn a_script_with_the_old_name_is_played() {
    let t = Temp::new(&[("scenes/main.scene.json", SCENE), ("tests/main.play.json", r#"{"scene": "main", "steps": [{"wait": 2}, {"expect": "step == 2"}]}"#)]);
    assert_eq!(t.test(&["--only", "play"]), (0, "1 play script passed in T seconds.\n".into()));
    assert_eq!(t.test(&[]), (1, "strobe check: 1 finding\n  tests/main.play.json: play scripts are YAML now. strobe to-yaml changes them over.\nPlay: 1 script, none failed\n1 thing to mend. T seconds.\n".into()));
}

/// A project in which something of each kind is wrong.
fn bad() -> Temp {
    let t = good();
    t.put("docs/hero.md", "[[nobody]]");
    t.put("logic/shooting.ts", "export function burst(s: any) {\n  return s.guns.rifle;\n}\n");
    t.put("logic/tests/rules.test.ts", "import { test } from \"node:test\";\nimport assert from \"node:assert/strict\";\nimport { burst } from \"../shooting.ts\";\ntest(\"each part of the chance to hit\", () => {\n  assert.equal(58, 68);\n});\ntest(\"a burst empties the magazine\", () => {\n  console.log(\"rifle\", 3);\n  burst({});\n});\ntest(\"units\", () => assert.deepEqual([{ health: 55 }], [{ health: 70 }]));\ntest.skip(\"later\", () => {});\n");
    t.put("tests/won.play.yaml", "scene: main\nsteps:\n  - wait: 2\n  - expect: step == 70\n");
    t
}

#[test]
fn what_failed_is_told_shortly() {
    let t = bad();
    assert_eq!(t.test(&[]), (1, "strobe check: 1 finding
  docs/hero.md:1: [[nobody]] leads nowhere
Rules: 6 tests, 3 failed, 1 skipped
  logic/tests/rules.test.ts:5  each part of the chance to hit
    expected 68, came 58
  logic/shooting.ts:2  a burst empties the magazine
    cannot read property 'rifle' of undefined   (from logic/tests/rules.test.ts:9)
    printed: rifle 3
  logic/tests/rules.test.ts:11  units
    at [0].health: expected 70, came 55
Play: 2 scripts, 1 failed
  tests/won.play.yaml:4  step 2  expect step == 70   it is 2
5 things to mend. T seconds.
".into()));
    assert_eq!(t.test(&["--only", "rules", "chance"]), (1, "Rules: 1 test, 1 failed\n  logic/tests/rules.test.ts:5  each part of the chance to hit\n    expected 68, came 58\n1 thing to mend. T seconds.\n".into()));
    let (code, json) = t.test(&["--json"]);
    assert_eq!((code, json.as_str()), (1, concat!(
        r#"{"ok":false,"check":[{"path":"docs/hero.md","line":1,"says":"[[nobody]] leads nowhere"}],"#,
        r#""rules":{"count":6,"skipped":1,"failed":["#,
        r#"{"path":"logic/tests/rules.test.ts","line":5,"name":"each part of the chance to hit","expected":"68","came":"58","says":"expected 68, came 58"},"#,
        r#"{"path":"logic/shooting.ts","line":2,"name":"a burst empties the magazine","says":"cannot read property 'rifle' of undefined","from":"logic/tests/rules.test.ts:9","printed":["rifle 3"]},"#,
        r#"{"path":"logic/tests/rules.test.ts","line":11,"name":"units","expected":"70","came":"55","says":"at [0].health: expected 70, came 55"}]},"#,
        r#""play":{"count":2,"failed":[{"path":"tests/won.play.yaml","wrong":[{"path":"tests/won.play.yaml","line":4,"step":2,"says":"expect step == 70   it is 2"}]}]},"seconds":T}"#, "\n")));
}

#[test]
fn a_project_without_tests_and_calls_that_cannot_start() {
    let t = Temp::new(&[]);
    assert_eq!(t.test(&[]), (0, "This project has no tests yet.\n".into()));
    t.put("docs/hero.md", "[[nobody]]");
    assert_eq!(t.test(&[]), (1, "strobe check: 1 finding\n  docs/hero.md:1: [[nobody]] leads nowhere\nThis project has no tests yet.\n1 thing to mend. T seconds.\n".into()));
    let t = good();
    assert_eq!(t.test(&["shoting"]), (2, "No test has shoting in its path or name.\n".into()));
    assert_eq!(t.test(&["--only", "rule"]).0, 2);
    assert_eq!(t.test(&["--quick"]), (2, "strobe test does not know --quick. It takes --only, --seconds and --json.\n".into()));
    assert_eq!(t.test(&["--json", "--seconds", "x"]), (2, "{\"ok\":false,\"error\":\"--seconds needs a number from 0 to 86400.\"}\n".into()));
    fs::remove_file(t.0.join("strobe.yaml")).unwrap();
    assert_eq!(t.test(&[]).0, 2);
}

#[test]
fn the_time_for_all_of_it() {
    let t = Temp::new(&[("logic/a.test.ts", "import { test } from \"node:test\";\ntest(\"loop\", () => { for (;;) {} });")]);
    assert_eq!(t.test(&["--seconds", "0.5"]), (1, "Rules: 1 test, none failed\nStopped before the end, so these were not run, or not all of them: logic/a.test.ts\n1 thing to mend. T seconds.\n".into()));
}
