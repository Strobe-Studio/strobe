//! The example project and the template are right, and say the same.
use std::fs;
use std::path::{Path, PathBuf};
use strobe_core::project::{GUIDES, STARTERS};
use strobe_core::{Project, check};
use strobe_player::{Art, Scene};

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

#[test]
fn examples_are_tidy() {
    let path = Path::new(EXAMPLE).join("scenes/first-bounce.scene.json");
    let tidy = Scene::parse(&fs::read_to_string(&path).unwrap()).unwrap().to_text();
    same(path, &tidy);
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
    let mut known: Vec<_> = GUIDES.iter().chain(STARTERS).map(|(path, _)| path.to_string()).collect();
    files.sort();
    known.sort();
    assert_eq!(files, known, "every file in template/ is listed in project.rs");
    let (mut scenes, mut drawings) = (0, 0);
    for (path, text) in GUIDES {
        // Play scripts are played by a test of the command.
        for b in blocks(text, "json").into_iter().filter(|b| !b.contains("\"steps\"")) { scenes += 1; if let Err(e) = Scene::parse(b) { panic!("{path}: {e}") } }
        for b in blocks(text, "svg") { drawings += 1; if let Err(e) = Art::parse(b) { panic!("{path}: {e}") } }
        if path.ends_with("SKILL.md") {
            let name = path.split('/').nth(2).unwrap();
            assert!(text.starts_with(&format!("---\nname: {name}\ndescription: ")), "{path}");
            assert!(GUIDES[0].1.contains(path), "AGENTS.md does not name {path}");
        }
    }
    assert!(scenes > 0 && drawings > 0);
}
