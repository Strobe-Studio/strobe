//! The keys for services: keys.yaml in your config folder, or the environment, which wins. Nothing here shows one. What a
//! door may say is only whether it is there and where from. See docs/design/settings.md, "keys.yaml".
use crate::settings::{File, Home};
use crate::yaml;
use serde_json::Value;
use std::collections::BTreeSet;
use std::fmt;
use std::sync::{LazyLock, Mutex, PoisonError};

/// What stands in the place of a key.
const HIDDEN: &str = "•••";
/// A shorter key is not looked for in texts: it would be found inside of ordinary words.
const SHORTEST: usize = 6;
const BEFORE: &str = "STROBE_KEY_";

/// A key. It shows itself to nobody, and cannot be written into JSON by accident.
#[derive(Clone, PartialEq, Eq)]
pub struct Secret(String);

impl Secret {
    pub fn new(key: impl Into<String>) -> Secret { let key = key.into(); know(&key); Secret(key) }
    /// The key itself, only to be sent to the service it belongs to.
    pub fn for_sending(&self) -> &str { &self.0 }
}
impl fmt::Debug for Secret { fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result { f.write_str(HIDDEN) } }
impl fmt::Display for Secret { fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result { f.write_str(HIDDEN) } }

/// The key with this name: from the environment, or else from keys.yaml.
pub fn key(name: &str) -> Option<Secret> { key_of(&Home::here(), name) }

/// The same with the files in another place.
pub fn key_of(home: &Home, name: &str) -> Option<Secret> {
    from_environment(name).or_else(|| written(home).into_iter().find(|(n, _)| n == name).map(|(_, k)| Secret::new(k)))
}

/// The variable that wins over the file: STROBE_KEY_EXAMPLE for example.
pub fn variable(name: &str) -> String { BEFORE.chars().chain(name.chars().map(|c| if c.is_ascii_alphanumeric() { c.to_ascii_uppercase() } else { '_' })).collect() }

pub(crate) fn from_environment(name: &str) -> Option<Secret> { std::env::var(variable(name)).ok().map(|k| k.trim().to_owned()).filter(|k| !k.is_empty()).map(Secret::new) }

/// The names of keys in the environment, as one would write them in a file.
pub(crate) fn in_environment() -> Vec<String> {
    let mut names: Vec<String> = std::env::vars_os().filter(|(_, v)| !v.is_empty()).filter_map(|(n, _)| Some(n.to_str()?.strip_prefix(BEFORE).filter(|n| !n.is_empty())?.to_ascii_lowercase())).collect();
    names.sort();
    names
}

/// A key as it counts. It goes into one line of a request, so it is one line itself.
pub(crate) fn whole(key: &str) -> Option<&str> { let key = key.trim(); (!key.contains(|c: char| c.is_control())).then_some(key) }

/// The names and keys in keys.yaml. One that cannot be read has none.
fn written(home: &Home) -> Vec<(String, String)> {
    let Some(Value::Object(all)) = std::fs::read_to_string(home.config.join(File::Keys.name())).ok().and_then(|t| yaml::read(&t).ok()) else { return vec![] };
    all.into_iter().filter_map(|(n, v)| Some((n, whole(v.as_str()?).filter(|k| !k.is_empty())?.to_owned()))).collect()
}

/// Every key that came by, in each way that a service may write it in its answer.
static KNOWN: LazyLock<Mutex<BTreeSet<String>>> = LazyLock::new(Default::default);

/// From now on this text is hidden everywhere.
pub(crate) fn know(key: &str) {
    if key.chars().count() < SHORTEST { return }
    let mut known = KNOWN.lock().unwrap_or_else(PoisonError::into_inner);
    if known.contains(key) { return }
    let json = Value::from(key).to_string();
    let json = &json[1..json.len() - 1];
    known.extend([key.to_owned(), json.to_owned(), json.replace('/', "\\/"), encoded(key, "")]);
}

/// A text for an address. What stands in `and` stays, too.
pub(crate) fn encoded(text: &str, and: &str) -> String {
    text.bytes().map(|b| { let c = b as char; if b.is_ascii_alphanumeric() || "-._~".contains(c) || (b.is_ascii() && and.contains(c)) { c.to_string() } else { format!("%{b:02X}") } }).collect()
}

/// The text with ••• in the place of every known key.
pub fn hide(text: &str) -> String {
    for (_, k) in written(&Home::here()) { know(&k); }
    for n in in_environment() { from_environment(&n); }
    let known = KNOWN.lock().unwrap_or_else(PoisonError::into_inner);
    // A key may have a shorter one in it.
    let mut all: Vec<&String> = known.iter().filter(|k| text.contains(k.as_str())).collect();
    all.sort_by_key(|k| std::cmp::Reverse(k.len()));
    all.into_iter().fold(text.to_owned(), |t, k| t.replace(k.as_str(), HIDDEN))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_key_shows_itself_to_nobody() {
        let s = Secret::new("abc/def\"ghi");
        assert_eq!((format!("{s} {s:?} {:?}", Some(&s)), s.for_sending()), ("••• ••• Some(•••)".into(), "abc/def\"ghi"));
        Secret::new("abc/def");
        assert_eq!(hide(r#"a abc/def"ghi b {"k":"abc\/def\"ghi"} ?k=abc%2Fdef%22ghi abc/def"#), r#"a ••• b {"k":"•••"} ?k=••• •••"#);
        Secret::new("short");
        assert_eq!(hide("a short one"), "a short one");
    }

    #[test]
    fn a_name_has_a_variable() { assert_eq!(["example", "my key-2"].map(variable), ["STROBE_KEY_EXAMPLE", "STROBE_KEY_MY_KEY_2"]); }
}
