//! Texts in a project: its styles, its fonts and what is wrong with them.
use std::fs;
use std::path::PathBuf;
use std::sync::Arc;
use strobe_core::project::{FONT, STYLES, library, read_styles, usual_styles};
use strobe_core::{Editor, Live, Project, check, scene_text};
use strobe_game::Files;
use strobe_player::text::Fit;
use strobe_player::{Kind, Letters, Scene, Shape, Styles};

const SCENE: &str = "scenes/scene-1.scene.yaml";
const CLIP: &str = "library/Button.clip.yaml";

struct Dir(PathBuf);
impl Dir {
    fn new(name: &str) -> (Dir, Project) {
        let d = std::env::temp_dir().join(format!("strobe-text-{name}-{}", std::process::id()));
        fs::create_dir_all(&d).unwrap();
        let p = Project::create(d.to_str().unwrap()).unwrap();
        (Dir(d), p)
    }
}
impl Drop for Dir { fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); } }

fn words(id: &str, text: &str, style: Option<&str>) -> Shape { Shape { text: Some(text.into()), style: style.map(Into::into), fill: Some("#000000".into()), ..Shape::new(id, Kind::Text, 0.0, 0.0, 300.0, 60.0) } }
fn put(p: &Project, path: &str, shapes: Vec<Shape>) {
    let mut s = Scene::new("Test");
    s.layers[0].keys[0].shapes = shapes;
    p.write(path, &scene_text::write(path, &s, &Default::default()), None).unwrap();
}
fn says(p: &Project) -> Vec<String> { check(p).iter().map(ToString::to_string).collect() }

#[test]
fn a_new_project_can_write() {
    let (d, p) = Dir::new("new");
    assert_eq!(fs::read(d.0.join(FONT.0)).unwrap(), FONT.1);
    assert!(d.0.join("fonts/Inter-OFL.txt").exists());
    let styles = p.styles().unwrap().unwrap();
    assert!(styles.1.is_empty() && styles.0 == usual_styles() && styles.0.list[0].name == "Text");
    // YAML and JSON say the same.
    assert_eq!(read_styles(&styles.0.to_text()).unwrap().0, styles.0);
    // What is there stays, and a project with styles of its own gets no font.
    fs::remove_file(d.0.join(FONT.0)).unwrap();
    p.write(STYLES, "strobe: 1\nstyles: []\n", None).unwrap();
    Project::create(d.0.to_str().unwrap()).unwrap();
    assert!(!d.0.join(FONT.0).exists() && p.read(STYLES).unwrap().0.ends_with("[]\n"));
}

#[test]
fn words_in_a_scene_file() {
    let (_d, p) = Dir::new("file");
    let two = Shape { letters: Some(Box::new(Letters { size: Some(14.0), ..Default::default() })), fit: Fit::Shrink, ..words("a", "Press Play\nto begin: 1, 2", Some("Title")) };
    put(&p, SCENE, vec![two.clone(), words("b", "7", None)]);
    let text = p.read(SCENE).unwrap().0;
    assert!(text.contains("style: Title, letters: {size: 14}, fit: shrink, fill:") && text.contains("text: \"7\""), "{text}");
    assert_eq!(p.scene(SCENE).unwrap().0.layers[0].keys[0].shapes, [two, words("b", "7", None)]);
    let e = p.write(SCENE, &text.replace("\"7\"", "7"), None).and_then(|_| p.scene(SCENE).map(|_| ())).unwrap_err();
    assert!(e.contains("Line") && e.contains("write \"7\" in quotes"), "{e}");
    let e = p.write(SCENE, &text.replace("size: 14", "size: 14, align: justify"), None).and_then(|_| p.scene(SCENE).map(|_| ())).unwrap_err();
    assert!(e.contains("line 13") && e.contains("justify"), "{e}");
}

#[test]
fn a_style_changed_outside_changes_the_stage() {
    let (d, p) = Dir::new("stage");
    put(&p, CLIP, vec![words("label", "OK", Some("Title"))]);
    put(&p, SCENE, vec![words("a", "Hello", None), Shape { src: Some(CLIP.into()), ..Shape::new("button", Kind::Clip, 0.0, 0.0, 90.0, 90.0) }]);
    let mut e = Editor::open(p.clone(), SCENE, Default::default()).unwrap();
    let size = |e: &Editor| { let s = &e.scene.layers[0].keys[0].shapes[0]; e.art.lay(s).unwrap().size };
    assert_eq!(size(&e), 24.0);
    let laid = e.art.lay(&words("a", "Hello", None)).unwrap();
    assert!(!e.refresh().unwrap() && Arc::ptr_eq(&laid, &e.art.lay(&words("a", "Hello", None)).unwrap()));
    p.write(STYLES, "strobe: 1\nstyles:\n  - {name: Text, font: fonts/Inter.ttf, size: 30}\n  - {name: Title, font: fonts/Big.ttf, size: 50}\n", None).unwrap();
    assert!(e.refresh().unwrap());
    assert_eq!(size(&e), 30.0);
    // The clip's text has a font of its own once it is there, and goes without until then.
    let label = words("label", "OK", Some("Title"));
    assert!(e.art.lay(&label).is_some() && !e.art.fonts().has("fonts/Big.ttf"));
    assert!(library(&p, &e.scene).1.iter().any(|w| w.starts_with("fonts/Big.ttf: ")));
    fs::copy(d.0.join(FONT.0), d.0.join("fonts/Big.ttf")).unwrap();
    assert!(e.refresh().unwrap() && e.art.fonts().has("fonts/Big.ttf") && !e.refresh().unwrap());
    // A broken file is told with its line, and the words are still there.
    p.write(STYLES, "strobe: 1\nstyles:\n  - {name: Text, size: 0}\n", None).unwrap();
    let (l, wrong) = library(&p, &e.scene);
    assert_eq!(wrong, ["fonts/styles.yaml: Line 3: The style Text: \"size\" has to be above 0."]);
    assert_eq!(l.lay(&words("a", "Hello", None)).unwrap().size, 24.0);
}

#[test]
fn a_project_without_styles_has_the_usual_ones() {
    let (d, p) = Dir::new("older");
    fs::remove_dir_all(d.0.join("fonts")).unwrap();
    put(&p, SCENE, vec![words("a", "Hello", None)]);
    assert_eq!(says(&p), [""; 0]);
    let mut e = Editor::open(p.clone(), SCENE, Default::default()).unwrap();
    assert!(!e.art.lay(&words("a", "Hello", None)).unwrap().lines.is_empty() && !d.0.join("fonts").exists());
    // With styles of its own the font has to be there.
    p.write(STYLES, "strobe: 1\nstyles:\n  - {name: Text, font: fonts/Inter.ttf}\n", None).unwrap();
    assert!(e.refresh().unwrap() && e.art.lay(&words("a", "Hello", None)).is_none());
    assert_eq!(says(&p), ["fonts/styles.yaml:3: The style Text uses fonts/Inter.ttf, which does not exist"]);
    // Nothing of it is read for a scene without words.
    let (l, wrong) = library(&p, &Scene::new("Bare"));
    assert!(wrong.is_empty() && l.styles == Styles::default());
}

#[test]
fn check_looks_at_texts() {
    let (d, p) = Dir::new("check");
    p.write(STYLES, "strobe: 1\nstyles:\n  - {name: Text, font: fonts/Inter.ttf}\n  - name: Title\n    size: 40\n    also: [fonts/gone.ttf]\n  - {name: Bad, font: fonts/bad.ttf}\n  - {name: Text, size: 3}\n", None).unwrap();
    fs::write(d.0.join("fonts/bad.ttf"), "no font").unwrap();
    let own = Shape { letters: Some(Box::new(Letters { font: Some("fonts/lost.ttf".into()), ..Default::default() })), ..words("d", "a", None) };
    put(&p, SCENE, vec![words("shape-4", "a", Some("Headline")), words("b", "漢 a", None), words("c", "字漢\n", None), own, words("e", "é漢", Some("Title"))]);
    assert_eq!(says(&p), [
        "fonts/bad.ttf: is no font that can be read. Use a .ttf or .otf file.",
        "fonts/styles.yaml:6: The style Title uses fonts/gone.ttf, which does not exist",
        "fonts/styles.yaml:8: Two styles are called Text. Give one another name.",
        "scenes/scene-1.scene.yaml: d uses fonts/lost.ttf, which does not exist",
        "scenes/scene-1.scene.yaml: shape-4 uses the style Headline, which fonts/styles.yaml does not have",
        "scenes/scene-1.scene.yaml: the fonts of the style Text do not have 字 漢. Add a font that does to its \"also\"",
        "scenes/scene-1.scene.yaml: the fonts of the style Title do not have 漢. Add a font that does to its \"also\"",
    ]);
}

#[test]
fn a_game_has_the_letters_of_its_scene_and_clips() {
    let (_d, p) = Dir::new("game");
    put(&p, CLIP, vec![words("label", "OK", None)]);
    put(&p, SCENE, vec![Shape { src: Some(CLIP.into()), ..Shape::new("button", Kind::Clip, 0.0, 0.0, 90.0, 90.0) }]);
    let mut live = Live::new(p.clone());
    let l = live.library(SCENE).clone();
    assert!(l.lay(&words("label", "OK", None)).is_some());
    // A clip that only code brings in gives its letters to a scene that has none.
    let mut bare = strobe_player::Library::default();
    assert!(bare.lay(&words("label", "OK", None)).is_none());
    bare.letters_from(&l);
    bare.letters_from(&bare.clone());
    assert!(bare.lay(&words("label", "OK", None)).is_some());
}
