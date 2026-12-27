//! Runs the real command.
use std::process::{Command, Output};

fn strobe(args: &[&str]) -> Output { Command::new(env!("CARGO_BIN_EXE_strobe")).args(args).output().unwrap() }

#[test]
fn a_new_project_passes_the_check_until_something_is_wrong() {
    let dir = std::env::temp_dir().join(format!("strobe-cli-{}", std::process::id()));
    let project = dir.join("my-game");
    let at = project.to_str().unwrap();
    assert!(strobe(&["new", at]).status.success());
    let ok = strobe(&["check", at]);
    assert_eq!((ok.status.code(), ok.stdout.len()), (Some(0), 0));
    std::fs::write(project.join("docs/hero.md"), "[[nobody]]").unwrap();
    // From a folder inside the project as well.
    let bad = strobe(&["check", project.join("docs").to_str().unwrap()]);
    assert_eq!((bad.status.code(), String::from_utf8(bad.stdout).unwrap().as_str()), (Some(1), "docs/hero.md:1: [[nobody]] leads nowhere\n"));
    assert_eq!(strobe(&["check", dir.to_str().unwrap()]).status.code(), Some(1));
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn a_video_without_ffmpeg_says_what_to_install() {
    let scene = concat!(env!("CARGO_MANIFEST_DIR"), "/../../examples/first-bounce/scenes/first-bounce.scene.json");
    let out = std::env::temp_dir().join(format!("strobe-no-ffmpeg-{}.mp4", std::process::id()));
    let r = Command::new(env!("CARGO_BIN_EXE_strobe")).args(["render", scene, out.to_str().unwrap()]).env("PATH", "").output().unwrap();
    let says = String::from_utf8(r.stderr).unwrap();
    assert!(r.status.code() == Some(1) && says.contains("needs FFmpeg") && says.contains("nstall"), "{says}");
    assert!(!out.exists());
}
