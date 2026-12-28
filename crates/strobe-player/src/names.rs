//! How the files of scenes and clips are called. Nothing else in Strobe knows their endings.
//! They are YAML, or JSON as before. What is in them is read elsewhere.

const ENDS: [&str; 4] = [".scene.yaml", ".scene.json", ".clip.yaml", ".clip.json"];

/// Whether a name ends so. Capital letters do not count.
fn ends(path: &str, end: &str) -> bool { path.len().checked_sub(end.len()).is_some_and(|i| path.as_bytes()[i..].eq_ignore_ascii_case(end.as_bytes())) }

pub fn is_scene(path: &str) -> bool { ENDS[..2].iter().any(|e| ends(path, e)) }
pub fn is_clip(path: &str) -> bool { ENDS[2..].iter().any(|e| ends(path, e)) }
pub fn is_map(path: &str) -> bool { ends(path, ".map.yaml") }
pub fn is_yaml(path: &str) -> bool { ends(path, ".yaml") }

/// The path without its ending: "library/hero/Arm.clip.yaml" gives "library/hero/Arm".
pub fn stem(path: &str) -> &str { ENDS.iter().find(|e| ends(path, e)).map_or(path, |e| &path[..path.len() - e.len()]) }

/// The files that a "scene" or "clip" can have. The first one there counts.
pub fn both(stem: &str, what: &str) -> [String; 2] { ["yaml", "json"].map(|end| format!("{stem}.{what}.{end}")) }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn endings_are_known_in_one_place() {
        assert!(is_scene("scenes/a.scene.yaml") && is_scene("a.SCENE.Json") && !is_scene("a.clip.yaml") && !is_scene("scene.yaml") && !is_scene("a.scene.yml"));
        assert!(is_clip("library/é.clip.json") && is_clip("A.Clip.YAML") && !is_clip("a.scene.json") && !is_clip("é"));
        assert!(is_map("levels/A.Map.yaml") && !is_map("a.map.json") && !is_map("a.clip.yaml"));
        assert!(is_yaml("a.scene.yaml") && !is_yaml("a.scene.json"));
        assert_eq!(["library/hero/Arm.clip.yaml", "a.b.scene.JSON", "a.json", "é"].map(stem), ["library/hero/Arm", "a.b", "a.json", "é"]);
        assert_eq!(both("library/A", "clip"), ["library/A.clip.yaml", "library/A.clip.json"]);
    }
}
