//! The example scenes are in the form Strobe itself writes.
use strobe_player::Scene;

#[test]
fn examples_are_tidy() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../examples/first-bounce/scenes/first-bounce.scene.json");
    let text = std::fs::read_to_string(path).unwrap();
    let tidy = Scene::parse(&text).unwrap().to_text();
    if std::env::var_os("STROBE_TIDY").is_some() { std::fs::write(path, &tidy).unwrap(); } else { assert_eq!(text, tidy, "run the tests once with STROBE_TIDY=1"); }
}
