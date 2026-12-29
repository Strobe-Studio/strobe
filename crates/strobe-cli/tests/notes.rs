//! strobe notes through the real command, with no window. Over MCP: tests/mcp.rs.
use serde_json::Value;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

const SCENE: &str = "scenes/first-bounce.scene.yaml";
const DOC: &str = "docs/game-design.md";

fn copy(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for e in fs::read_dir(from).unwrap().flatten() { if e.path().is_dir() { copy(&e.path(), &to.join(e.file_name())) } else { fs::copy(e.path(), to.join(e.file_name())).unwrap(); } }
}

struct Room(PathBuf);
impl Drop for Room { fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); } }
impl Room {
    fn new(name: &str) -> Room {
        let dir = std::env::temp_dir().join(format!("strobe-notes-cli-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        copy(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/first-bounce"), &dir.join("film"));
        Room(fs::canonicalize(dir).unwrap())
    }
    fn command(&self, args: &[&str]) -> Command {
        let mut c = Command::new(env!("CARGO_BIN_EXE_strobe"));
        c.arg("notes").args(args).current_dir(self.0.join("film")).env("HOME", &self.0).env("TMPDIR", &self.0).env("STROBE_CONFIG", self.0.join("config")).env("STROBE_STATE", self.0.join("state")).env("STROBE_HISTORY", self.0.join("history"));
        c
    }
    #[track_caller]
    fn says(&self, args: &[&str]) -> String { let o = self.command(args).output().unwrap(); let out = String::from_utf8(o.stdout).unwrap(); assert!(o.status.success() && o.stderr.is_empty(), "{args:?} {out} {}", String::from_utf8_lossy(&o.stderr)); out }
    #[track_caller]
    fn refused(&self, args: &[&str]) -> String { let o = self.command(args).output().unwrap(); assert!(!o.status.success() && o.stdout.is_empty(), "{args:?}"); String::from_utf8(o.stderr).unwrap() }
    fn json(&self, args: &[&str]) -> Value { serde_json::from_str(&self.says(&[args, &["--json"]].concat())).unwrap() }
    /// Gives the id.
    #[track_caller]
    fn add(&self, args: &[&str]) -> String { self.says(&[&["add"], args].concat())[5..9].to_owned() }
}

#[test]
fn a_note_from_the_wish_to_done() {
    let r = Room::new("way");
    assert_eq!(r.says(&[]), "No open notes.\n");
    let before = fs::read(r.0.join("film").join(DOC)).unwrap();
    let id = r.add(&[DOC, "Flatter, and hold it one frame longer.", "--words", "It hits the ground and squashes flat."]);
    let list = r.says(&[]);
    assert_eq!(list, format!("{id}   {DOC}, line 8: \"It hits the ground and squashes flat.\"\n       you: Flatter, and hold it one frame longer.\n"));
    assert_eq!(r.says(&[DOC]), list);
    assert_eq!(r.says(&[SCENE]), format!("No open notes on {SCENE}.\n"));
    let show = r.says(&["show", &id]);
    assert!(show.contains("   open   ") && show.contains("you, today ") && show.contains("The paragraph:\n1. **0.0s** The ball hangs in the air.\n2. **0.5s** It hits"), "{show}");

    assert_eq!(r.says(&["answer", &id, "Held for 3 frames. See frames 12 to 15."]), format!("Answered {id}. The person sees it beside the place.\n"));
    assert_eq!(r.says(&[]), "No open notes. Answered: 1. See: strobe notes --state answered\n");
    let all = r.json(&["--state", "answered"]);
    let says = all["notes"][0]["says"].as_array().unwrap();
    assert_eq!((says[1]["who"].as_str(), says[1]["text"].as_str()), (Some("agent"), Some("Held for 3 frames. See frames 12 to 15.")));

    // The person goes on, and it is open again. Somebody with a name answers from a file and from the pipe.
    assert!(r.says(&["add", &id, "One more."]).contains("open again"));
    assert!(r.says(&[]).contains("2 said before"));
    fs::write(r.0.join("answer.md"), "Two\nlines.\n").unwrap();
    r.says(&["answer", &id, "--text-file", "../answer.md", "--as", "Sam"]);
    let mut c = r.command(&["answer", &id, "-"]).stdin(Stdio::piped()).stdout(Stdio::null()).spawn().unwrap();
    c.stdin.take().unwrap().write_all(b"From the pipe.\n").unwrap();
    assert!(c.wait().unwrap().success());
    let says = r.json(&["show", &id])["says"].clone();
    assert_eq!((says[3]["who"].as_str(), says[3]["text"].as_str(), says[4]["text"].as_str()), (Some("Sam"), Some("Two\nlines."), Some("From the pipe.")));

    assert_eq!(r.says(&["done", &id]), "Set to done. Normally the person does this.\n");
    assert_eq!(r.says(&[]), "No open notes.\n");
    assert_eq!(fs::read(r.0.join("film").join(DOC)).unwrap(), before, "the document is not touched");
}

#[test]
fn what_is_wrong_is_said() {
    let r = Room::new("wrong");
    let id = r.add(&[DOC, "Hello"]);
    for (args, says) in [
        (&["answer", "zzzz", "x"][..], "There is no note zzzz."),
        (&["answer", &id], "a text"),
        (&["show"], "the id of a note"),
        (&["done", &id, "--text", "x"], "does not take text"),
        (&["add", DOC, "x", "--words", "no such words anywhere"], "is not in docs/game-design.md"),
        (&["add", DOC, "x", "--frame", "3"], "not a scene"),
        (&["add", SCENE, "x", "--frame", "900"], "no frame 900"),
        (&["add", SCENE, "x", "--frame", "3", "--layer", "bal"], "There is no layer bal."),
        (&["add", SCENE, "x", "--frame", "3", "--area", "1,2,3"], "four numbers"),
        (&["add", SCENE, "x", "--area", "1,2,3,4"], "goes with frame"),
        (&["add", SCENE, "x", "--frame", "3", "--shot", "a"], "one place"),
        (&["add", "docs/nothing.md", "x"], "There is no docs/nothing.md."),
        (&["docs/nothing.md"], "There is no docs/nothing.md."),
    ] { let e = r.refused(args); assert!(e.contains(says), "{args:?}: {e}"); }
    assert_eq!(r.json(&["--state", "all"])["total"], 1);
}

/// How many pixels of a picture are the yellow of a note.
fn yellow(png: &Path) -> (usize, u32) {
    let mut d = png::Decoder::new(std::io::BufReader::new(fs::File::open(png).unwrap())).read_info().unwrap();
    let mut b = vec![0; d.output_buffer_size().unwrap()];
    let i = d.next_frame(&mut b).unwrap();
    let n = i.color_type.samples();
    (b[..i.buffer_size()].chunks(n).filter(|c| (c[0], c[1], c[2]) == (255, 207, 63)).count(), i.width)
}

/// The picture of an area has its outline, and the render of that frame has none.
#[test]
fn an_area_is_outlined_only_in_its_picture() {
    let r = Room::new("area");
    let id = r.add(&[SCENE, "Too big.", "--frame", "13", "--area", "420,510,180,90"]);
    assert!(r.says(&[]).contains(&format!("{SCENE}, frame 13, area 420, 510, 180, 90\n")));
    let v = r.json(&["show", &id]);
    let Some(picture) = v["picture"].as_str() else { let says = r.says(&["show", &id]); assert!(says.contains("graphics card"), "{says}"); eprintln!("skipped: no graphics card"); return };
    let (n, wide) = yellow(Path::new(picture));
    assert!(n > 1000 && wide == 1280, "{n} yellow of {wide}");
    let out = r.0.join("frame.png");
    let done = Command::new(env!("CARGO_BIN_EXE_strobe")).args(["render", SCENE, out.to_str().unwrap(), "--from", "13"]).current_dir(r.0.join("film")).env("HOME", &r.0).output().unwrap();
    assert!(done.status.success(), "{}", String::from_utf8_lossy(&done.stderr));
    assert!(yellow(&out).0 < 20, "{:?}", yellow(&out));
    // Several frames come in one picture.
    let id = r.add(&[SCENE, "Slower.", "--frame", "11", "--to", "16", "--layer", "Ball"]);
    assert!(r.says(&["show", &id]).contains("frames 11 to 16, layer Ball"));
    assert!(r.json(&["show", &id])["picture"].as_str().is_some());
}

/// strobe change moves notes along like the window does.
#[test]
fn frames_put_in_by_the_command() {
    let r = Room::new("frames");
    r.add(&[SCENE, "Too big.", "--frame", "13"]);
    let c = Command::new(env!("CARGO_BIN_EXE_strobe")).args(["change", SCENE, r#"{"do":"set_frame","frame":4}"#, r#"{"do":"add_frames","count":7}"#]).current_dir(r.0.join("film")).env("HOME", &r.0).env("STROBE_HISTORY", r.0.join("history")).output().unwrap();
    assert!(c.status.success(), "{}", String::from_utf8_lossy(&c.stderr));
    assert!(r.says(&[]).contains("frame 20\n"), "{}", r.says(&[]));
}
