//! What the games in the Play tab have saved: a file for each name in .strobe/play/saves/ of the project.
use crate::Project;
use crate::project::put_file;
use serde::de::IgnoredAny;
use std::collections::BTreeSet;
use std::fs;
use std::path::PathBuf;
use std::time::SystemTime;

const FOLDER: &str = ".strobe/play/saves";
const IGNORE: &str = ".strobe/.gitignore";
const IGNORED: &str = "play/";
const END: &str = ".json";
/// Behind the name of the one before.
const OLD: &str = ".old";

/// The saved values of a project. It holds nothing itself, so whatever others change counts at once.
#[derive(Clone)]
pub struct Saves { project: Project }

/// One of them, to be listed.
pub struct Saved { pub name: String, pub bytes: u64, pub when: Option<SystemTime> }

/// The file of a name, without its ending. Small letters, digits and dashes stay as they are. Capital ones do not: on some
/// computers "A" and "a" are the same file.
fn file_of(name: &str) -> String {
    name.bytes().map(|b| if matches!(b, b'a'..=b'z' | b'0'..=b'9' | b'-') { char::from(b).to_string() } else { format!("%{b:02X}") }).collect()
}

/// The name that a file has. None: we did not write it.
fn name_of(file: &str) -> Option<String> {
    let mut parts = file.split('%');
    let mut out = parts.next()?.as_bytes().to_vec();
    for p in parts { out.push(u8::from_str_radix(p.get(..2)?, 16).ok()?); out.extend(&p.as_bytes()[2..]); }
    String::from_utf8(out).ok().filter(|n| !n.is_empty() && file_of(n) == file)
}

fn is_whole(text: &str) -> bool { serde_json::from_str::<IgnoredAny>(text).is_ok() }

impl Saves {
    pub fn of(project: &Project) -> Saves { Saves { project: project.clone() } }

    /// The newest file of a name, and the one before.
    fn files(&self, name: &str) -> Result<[PathBuf; 2], String> {
        let newest = format!("{FOLDER}/{}{END}", file_of(name));
        Ok([self.project.resolve(&newest)?, self.project.resolve(&(newest + OLD))?])
    }

    /// Writes it beside and renames it, and keeps the one before.
    pub fn keep(&self, name: &str, text: &str) -> Result<(), String> {
        let [newest, old] = self.files(name)?;
        let was = fs::read_to_string(&newest).ok().filter(|t| is_whole(t));
        if was.as_deref() == Some(text) { return Ok(()) }
        if !self.project.resolve(".strobe/play")?.exists() { self.ignore(); }
        // A broken one never takes the place of a good one.
        if let Some(was) = was { put_file(&old, name, &was, None, false)?; }
        put_file(&newest, name, text, None, false)
    }

    /// Keeps the folder out of version control. Only when it is made: afterwards the file is the person's. A value is saved
    /// without this, too.
    fn ignore(&self) {
        let p = &self.project;
        let Ok(stamp) = p.stamp(IGNORE) else { return };
        let was = if stamp.is_empty() { String::new() } else { match p.read(IGNORE) { Ok((t, _)) => t, Err(_) => return } };
        if was.lines().any(|l| l.trim() == IGNORED) { return }
        let between = if was.is_empty() || was.ends_with('\n') { "" } else { "\n" };
        let _ = p.write(IGNORE, &format!("{was}{between}{IGNORED}\n"), Some(&stamp));
    }

    /// What was kept: the newest that is whole, or else the newest as it is.
    pub fn kept(&self, name: &str) -> Option<String> {
        let mut all = self.files(name).ok()?.into_iter().filter_map(|f| fs::read(f).ok()).map(|b| String::from_utf8_lossy(&b).into_owned());
        let first = all.next()?;
        if is_whole(&first) { return Some(first) }
        Some(all.next().filter(|t| is_whole(t)).unwrap_or(first))
    }

    pub fn names(&self) -> Vec<String> {
        let Ok(folder) = self.project.resolve(FOLDER) else { return vec![] };
        let name = |f: fs::DirEntry| { let f = f.file_name(); let f = f.to_str()?; name_of(f.strip_suffix(OLD).unwrap_or(f).strip_suffix(END)?) };
        fs::read_dir(folder).into_iter().flatten().flatten().filter_map(name).collect::<BTreeSet<_>>().into_iter().collect()
    }

    pub fn list(&self) -> Vec<Saved> {
        self.names().into_iter().map(|name| {
            let about = self.files(&name).ok().and_then(|f| f.iter().find_map(|f| fs::metadata(f).ok()));
            Saved { bytes: about.as_ref().map_or(0, |m| m.len()), when: about.and_then(|m| m.modified().ok()), name }
        }).collect()
    }

    pub fn forget(&self, name: &str) -> Result<(), String> {
        // The one before goes first, or it would come back if this ended in the middle.
        for f in self.files(name)?.iter().rev() {
            match fs::remove_file(f) { Err(e) if e.kind() != std::io::ErrorKind::NotFound => return Err(format!("{name} could not be taken away: {e}")), _ => {} }
        }
        Ok(())
    }

    pub fn forget_all(&self) -> Result<(), String> { self.names().iter().try_for_each(|n| self.forget(n)) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_is_a_file_and_back() {
        for (name, file) in [("progress", "progress"), ("slot-2", "slot-2"), ("../a/b", "%2E%2E%2Fa%2Fb"), ("A", "%41"), ("größe", "gr%C3%B6%C3%9Fe"), ("100%", "100%25")] {
            assert_eq!((file_of(name).as_str(), name_of(file).as_deref()), (file, Some(name)));
        }
        for file in ["", "A", "%", "%4", "%zz", "%61", "%c3%b6", "%FF", "a b", "ö", "%ö"] { assert_eq!(name_of(file), None, "{file}"); }
    }
}
