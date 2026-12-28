//! What is set for a sound, in the file beside it.
use std::fs;
use std::path::PathBuf;
use strobe_core::{Project, check};
use strobe_sound::Tuning;

struct Dir(PathBuf);
impl Drop for Dir { fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); } }
fn project(name: &str) -> (Dir, Project) {
    let d = std::env::temp_dir().join(format!("strobe-tuning-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&d);
    fs::create_dir_all(d.join("audio")).unwrap();
    fs::create_dir_all(d.join("music")).unwrap();
    fs::write(d.join("strobe.yaml"), "strobe: 1\n").unwrap();
    fs::write(d.join("audio/a.wav"), "x").unwrap();
    let p = Project::open(d.to_str().unwrap()).unwrap();
    (Dir(d), p)
}
const FILE: &str = "audio/a.wav.yaml";

#[test]
fn it_is_written_changed_and_taken_away() {
    let (_d, p) = project("write");
    let there = || p.read(FILE).ok().map(|r| r.0);
    assert!(p.tuning("audio/a.wav").unwrap().is_plain());
    p.tune("audio/a.wav", &Tuning::default()).unwrap();
    assert_eq!(there(), None);
    let mut t = Tuning { start: 0.02, end: Some(0.58), volume: 0.8, ..Tuning::default() };
    p.tune("audio/a.wav", &t).unwrap();
    assert_eq!(there().unwrap(), "strobe: 1\nstart: 0.02\nend: 0.58\nvolume: 0.8\n");
    assert_eq!(p.tuning("audio/a.wav").unwrap(), t);
    // Somebody writes into it: their words stay.
    p.write(FILE, "# the soft one\nstrobe: 1\nstart: 0.02 # a click\nend: 0.58\nvolume: 0.8\n", None).unwrap();
    (t.end, t.volume, t.pitch) = (None, 0.5, -2.0);
    p.tune("audio/a.wav", &t).unwrap();
    assert_eq!(there().unwrap(), "# the soft one\nstrobe: 1\nstart: 0.02 # a click\nvolume: 0.5\npitch: -2\n");
    // What cannot be read back is not written, and what cannot be read is left alone.
    assert!(p.tune("audio/a.wav", &Tuning { volume: 9.0, ..t }).unwrap_err().contains("0 to 4"));
    p.write(FILE, "volume: loud\n", None).unwrap();
    assert!(p.tune("audio/a.wav", &t).unwrap_err().contains("Mend this first"));
    p.write(FILE, "volume: 0.5\n", None).unwrap();
    p.tune("audio/a.wav", &Tuning::default()).unwrap();
    assert_eq!(there(), None);
    assert!(p.tune("strobe.yaml", &t).is_err());
}

#[test]
fn it_is_part_of_the_sound_in_the_list_and_checked() {
    let (_d, p) = project("check");
    assert_eq!(["audio/a.wav", "music/a.mid", "a.ts"].map(Project::beside), [Some(FILE.to_owned()), Some("music/a.mid.yaml".into()), None]);
    for (path, text) in [(FILE, "strobe: 1\nvolume: 0.5\n"), ("audio/gone.mp3.yaml", "strobe: 1\n"), ("music/a.mid", "x"), ("music/a.mid.yaml", "plays: square\n"), ("audio/list.yaml", "x: 1\n")] { p.write(path, text, None).unwrap(); }
    assert_eq!(p.files().iter().map(|f| f.path.as_str()).collect::<Vec<_>>(), ["audio/a.wav", "audio/gone.mp3.yaml", "audio/list.yaml", "music/a.mid", "strobe.yaml"]);
    let says = || check(&p).iter().map(|f| f.to_string()).collect::<Vec<_>>();
    assert_eq!(says(), ["audio/gone.mp3.yaml: holds the settings of gone.mp3, which does not exist"]);
    fs::remove_file(p.root().join("audio/gone.mp3.yaml")).unwrap();
    for (text, wants) in [("strobe: 1\n\nvolume: 9\n", "audio/a.wav.yaml:3: volume is 9."), ("strobe: 1\nloud: 1\n", "audio/a.wav.yaml:2: loud is not a setting of a sound."), ("strobe: 1\nstart: 2\nend: 1\n", "audio/a.wav.yaml:2: start is 2"), ("volume: [\n", "audio/a.wav.yaml:")] {
        p.write(FILE, text, None).unwrap();
        let found = says();
        assert!(found.len() == 1 && found[0].starts_with(wants), "{found:?}");
        assert_eq!(p.tuning("audio/a.wav").unwrap_err(), found[0]);
    }
}
