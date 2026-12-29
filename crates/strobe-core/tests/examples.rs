//! The example project and the template are right, and say the same.
use std::fs;
use std::path::{Path, PathBuf};
use strobe_core::project::{FONT, GUIDES, STARTERS, read_styles};
use strobe_core::maps::{map_text, read_map};
use strobe_core::{Project, check, scene_text};
use strobe_player::Art;

const EXAMPLE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../examples/first-bounce");
const TEMPLATE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/template");

/// The example is in the form Strobe itself writes. STROBE_TIDY=1 makes it so.
fn same(path: PathBuf, want: &str) {
    if std::env::var_os("STROBE_TIDY").is_some() { fs::create_dir_all(path.parent().unwrap()).unwrap(); fs::write(path, want).unwrap(); }
    else { assert_eq!(fs::read_to_string(&path).unwrap_or_default(), want, "{}: run the tests once with STROBE_TIDY=1", path.display()); }
}

fn all(dir: &Path) -> Vec<PathBuf> { fs::read_dir(dir).unwrap().flat_map(|e| { let p = e.unwrap().path(); if p.is_dir() { all(&p) } else { vec![p] } }).collect() }

/// What stands in a document's code blocks of one language.
fn blocks<'a>(text: &'a str, language: &str) -> Vec<&'a str> { text.split(&format!("```{language}\n")).skip(1).map(|t| t.split("\n```").next().unwrap()).collect() }

/// A scene or a clip in the form Strobe writes, with its comments.
fn tidy(text: &str) -> Result<String, String> { scene_text::open("a.scene.yaml", text).map(|(scene, notes)| scene_text::write("a.scene.yaml", &scene, &notes)) }

/// A whole scene around an example that shows only shapes, or only some fields of the file. The shapes may be tied to okLabel and color.
fn whole(block: &str) -> String {
    let head = if block.starts_with("strobe:") { "" } else { "strobe: 1\nname: Part\nsize: [1280, 720]\nfps: 24\nlength: 24\n" };
    if block.contains("\nlayers:\n") { block.to_string() + "\n" }
    else if block.starts_with("- ") { format!("{head}settings:\n  - {{name: okLabel, type: text, value: OK}}\n  - {{name: color, type: color, value: \"#ffcf3f\"}}\nlayers:\n  - id: layer-1\n    name: Part\n    keys:\n      - at: 1\n        shapes:\n{}", block.lines().map(|l| format!("          {l}\n")).collect::<String>()) }
    else { format!("{head}{block}\nlayers:\n  - id: layer-1\n    name: Part\n    keys:\n      - at: 1\n        shapes: []\n") }
}

#[test]
fn examples_are_tidy() {
    for path in ["scenes/first-bounce.scene.yaml", "library/Hero.clip.yaml", "library/Coin.clip.yaml", "library/tiles/Water.clip.yaml"].map(|p| Path::new(EXAMPLE).join(p)) {
        same(path.clone(), &tidy(&fs::read_to_string(&path).unwrap()).unwrap());
    }
    // The map, its kinds and the tile set are those of the guide.
    let guide = GUIDES.iter().find(|g| g.0.contains("/maps/")).unwrap().1;
    for (language, n, path) in [("yaml", 0, "levels/hill.map.yaml"), ("yaml", 1, "levels/kinds.yaml"), ("csv", 0, "levels/meadow.tiles.csv")] { same(Path::new(EXAMPLE).join(path), &format!("{}\n", blocks(guide, language)[n])); }
}

#[test]
fn the_example_has_the_template_s_guides() {
    for (path, text) in GUIDES { same(Path::new(EXAMPLE).join(path), text); }
    assert_eq!(all(&Path::new(EXAMPLE).join(".agents")).len(), all(&Path::new(TEMPLATE).join(".agents")).len(), "the example has other skills than the template");
    assert_eq!(check(&Project::open(EXAMPLE).unwrap()), []);
}

#[test]
fn the_template_is_whole_and_its_examples_work() {
    let mut files: Vec<_> = all(Path::new(TEMPLATE)).iter().map(|p| p.strip_prefix(TEMPLATE).unwrap().to_string_lossy().replace('\\', "/")).collect();
    let mut known: Vec<_> = GUIDES.iter().chain(STARTERS).map(|(path, _)| *path).chain([FONT.0]).map(str::to_owned).collect();
    files.sort();
    known.sort();
    assert_eq!(files, known, "every file in template/ is listed in project.rs");
    let (mut scenes, mut drawings) = (0, 0);
    for (path, text) in GUIDES {
        // The settings in their own guide are read in settings.rs. Play scripts are played by a test of the command.
        for b in blocks(text, "yaml").into_iter().filter(|b| !path.contains("/settings/") && !b.contains("\nsteps:\n")) {
            // The settings of a sound, in the guide to where files go.
            if path.contains("/project-layout/") { assert!(!strobe_sound::Tuning::from_value(&strobe_core::yaml::read(b).unwrap()).unwrap().is_plain()); continue }
            if b.starts_with("strobe: 1\nkinds:\n") { assert!(strobe_core::yaml::read(b).unwrap()["kinds"].is_object()); continue }
            if b.starts_with("strobe: 1\nstyles:\n") { let (s, wrong) = read_styles(b).unwrap(); assert!(s.list.len() == 2 && wrong.is_empty()); continue }
            if path.contains("/maps/") { assert_eq!(map_text(&read_map(b).unwrap(), None).unwrap().trim_end(), b); continue }
            scenes += 1;
            let text = whole(b);
            assert_eq!(tidy(&text).unwrap_or_else(|e| panic!("{path}: {e}\n{text}")), text, "{path}: not in the form that Strobe writes");
        }
        assert_eq!(blocks(text, "json"), [""; 0], "{path}: what people write is YAML");
        for b in blocks(text, "svg") { drawings += 1; if let Err(e) = Art::parse(b) { panic!("{path}: {e}") } }
        if path.ends_with("SKILL.md") {
            let name = path.split('/').nth(2).unwrap();
            assert!(text.starts_with(&format!("---\nname: {name}\ndescription: ")), "{path}");
            assert!(GUIDES[0].1.contains(path), "AGENTS.md does not name {path}");
        }
    }
    assert!(scenes > 0 && drawings > 0);
}
