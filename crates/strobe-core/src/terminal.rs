//! Opens the person's own terminal with their own agent in it, in the project's folder. What runs there is free of Strobe.
//! The folder and the words are handed over as arguments. No shell ever reads them in one line.
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

const NONE: &str = "No terminal was found. Set agent.terminal in Preferences, such as: foot -D {folder} {run}";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum System { Linux, Mac, Windows }

impl System {
    fn here() -> System { if cfg!(windows) { System::Windows } else if cfg!(target_os = "macos") { System::Mac } else { System::Linux } }
}

/// One way to open it.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Way {
    /// A program, and what it is given.
    Words(Vec<String>),
    /// The text of a small file, for a program that takes nothing else. The file is its last word.
    File(Vec<String>, String),
}

/// Starts these words in a terminal, in this folder. `terminal` is the person's own command for one, with {folder} and {run}.
pub fn open(folder: &Path, run: &[String], terminal: Option<&str>) -> Result<(), String> {
    if !folder.is_dir() { return Err(format!("There is no folder {}.", folder.display())) }
    let own = std::env::var("TERMINAL").ok();
    for way in ways(System::here(), &folder.to_string_lossy(), run, terminal, own.as_deref())? {
        let words = match way { Way::Words(w) => w, Way::File(mut w, text) => { w.push(file(&text)?.to_string_lossy().into_owned()); w } };
        match start(folder, &words) {
            Ok(()) => return Ok(()),
            Err(e) if e.kind() == ErrorKind::NotFound => {}
            Err(e) => return Err(format!("{} could not be started: {e}. Look at agent.terminal in Preferences.", words[0])),
        }
    }
    Err(NONE.into())
}

/// The program that would open a terminal here. Nothing is started.
pub fn which(terminal: Option<&str>) -> Result<String, String> {
    let own = std::env::var("TERMINAL").ok();
    let all = ways(System::here(), ".", &["agent".into()], terminal, own.as_deref())?;
    all.into_iter().filter_map(|w| match w { Way::Words(w) | Way::File(w, _) => w.into_iter().next() }).find(|p| program(p).is_some()).ok_or_else(|| NONE.into())
}

/// Where a program is: by its path, or by its name on the PATH.
pub fn program(name: &str) -> Option<PathBuf> { crate::models::program(Path::new(""), name) }

/// What to try, one after the other, until there is such a program. The person's own command is the only one when it is set.
fn ways(system: System, folder: &str, run: &[String], terminal: Option<&str>, own: Option<&str>) -> Result<Vec<Way>, String> {
    if run.is_empty() { return Err("agent.run is empty. Set it in Preferences, such as: claude".into()) }
    let and_run = |before: &[&str]| Way::Words(before.iter().map(|w| w.to_string()).chain(run.iter().cloned()).collect());
    if let Some(terminal) = terminal.filter(|t| !t.trim().is_empty()) {
        let given = words(terminal).map_err(|e| format!("agent.terminal {e}"))?;
        if !given.iter().any(|w| w == "{run}") { return Err("agent.terminal needs {run} as a word of its own, such as: foot -D {folder} {run}".into()) }
        return Ok(vec![Way::Words(given.into_iter().flat_map(|w| if w == "{run}" { run.to_vec() } else { vec![w.replace("{folder}", folder)] }).collect())])
    }
    Ok(match system {
        System::Linux => {
            let mut all = vec![and_run(&["xdg-terminal-exec", &format!("--dir={folder}")])];
            if let Some(mut w) = own.and_then(|t| words(t).ok()).filter(|w| !w.is_empty()) { w.push("-e".into()); w.extend(run.iter().cloned()); all.push(Way::Words(w)); }
            all
        }
        System::Mac => vec![Way::File(vec!["open".into()], format!("#!/bin/sh\nrm -f -- \"$0\"\ncd {} && exec {}\n", quoted(folder), run.iter().map(|w| quoted(w)).collect::<Vec<_>>().join(" ")))],
        System::Windows => {
            // The long form of a path is not known to everyone, and in wt a ; begins another tab.
            let folder = folder.strip_prefix(r"\\?\").filter(|f| !f.starts_with("UNC")).unwrap_or(folder);
            let split = |w: &str| w.replace(';', r"\;");
            let wt = ["wt".into(), "-d".into(), split(folder)].into_iter().chain(run.iter().map(|w| split(w))).collect();
            vec![Way::Words(wt), and_run(&["cmd", "/c", "start", "", "cmd", "/k"])]
        }
    })
}

/// The words of a command as a person writes it. What has spaces stands in quotes. A \ is a letter like any other, for
/// paths on Windows.
pub fn words(line: &str) -> Result<Vec<String>, String> {
    let (mut out, mut word, mut quote) = (vec![], None::<String>, None);
    for c in line.chars() {
        match quote {
            Some(q) if c == q => quote = None,
            None if c == '"' || c == '\'' => { quote = Some(c); word.get_or_insert_default(); }
            None if c.is_whitespace() => out.extend(word.take()),
            _ => word.get_or_insert_default().push(c),
        }
    }
    if let Some(q) = quote { return Err(format!("has a {q} without a second one.")) }
    out.extend(word);
    Ok(out)
}

/// One word for a shell, whatever is in it.
fn quoted(word: &str) -> String { format!("'{}'", word.replace('\'', r"'\''")) }

/// A file of its own that may be started.
fn file(text: &str) -> Result<PathBuf, String> {
    let now = std::time::UNIX_EPOCH.elapsed().map_or(0, |t| t.as_nanos());
    let path = std::env::temp_dir().join(format!("strobe-agent-{}-{now}.command", std::process::id()));
    let mut new = std::fs::OpenOptions::new();
    new.write(true).create_new(true);
    #[cfg(unix)] { use std::os::unix::fs::OpenOptionsExt; new.mode(0o700); }
    new.open(&path).and_then(|mut f| std::io::Write::write_all(&mut f, text.as_bytes())).map_err(|e| format!("{} could not be written: {e}", path.display()))?;
    Ok(path)
}

fn start(folder: &Path, words: &[String]) -> std::io::Result<()> {
    let mut c = Command::new(&words[0]);
    c.args(&words[1..]).current_dir(folder).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
    // In a group of its own, what ends Strobe does not end it.
    #[cfg(unix)] { use std::os::unix::process::CommandExt; c.process_group(0); }
    let mut child = c.spawn()?;
    // While Strobe goes on, somebody has to hear that it ended.
    std::thread::spawn(move || child.wait());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const ODD: &str = r#"/home/me/my "odd" $film's"#;
    fn list(words: &[&str]) -> Vec<String> { words.iter().map(|w| w.to_string()).collect() }
    fn all(system: System, folder: &str, run: &[&str], terminal: Option<&str>, own: Option<&str>) -> Vec<Vec<String>> {
        ways(system, folder, &list(run), terminal, own).unwrap().into_iter().map(|w| match w { Way::Words(w) => w, Way::File(mut w, text) => { w.push(text); w } }).collect()
    }

    #[test]
    fn what_is_started_on_each_system() {
        let run = ["my agent", "--say", "it's $HOME; \"now\""];
        let mut linux = vec![vec!["xdg-terminal-exec", "--dir=/home/me/my \"odd\" $film's", run[0], run[1], run[2]]];
        assert_eq!(all(System::Linux, ODD, &run, None, None), linux);
        linux.push(vec!["kitty", "--single-instance", "-e", run[0], run[1], run[2]]);
        assert_eq!(all(System::Linux, ODD, &run, None, Some("kitty --single-instance")), linux);
        assert_eq!(all(System::Mac, ODD, &run, None, Some("kitty")), [["open", concat!("#!/bin/sh\nrm -f -- \"$0\"\n", r#"cd '/home/me/my "odd" $film'\''s' && exec 'my agent' '--say' 'it'\''s $HOME; "now"'"#, "\n")]]);
        assert_eq!(all(System::Windows, r"\\?\C:\my film; 2", &run, None, None), [
            vec!["wt", "-d", r"C:\my film\; 2", run[0], run[1], r#"it's $HOME\; "now""#],
            vec!["cmd", "/c", "start", "", "cmd", "/k", run[0], run[1], run[2]],
        ]);
    }

    #[test]
    fn the_own_terminal_is_the_only_one() {
        for system in [System::Linux, System::Mac, System::Windows] {
            assert_eq!(all(system, ODD, &["claude", "-c"], Some("foot -D {folder} --title='At {folder}' {run}"), Some("kitty")), [["foot", "-D", ODD, &format!("--title=At {ODD}"), "claude", "-c"]]);
        }
        // An empty one is none.
        assert_eq!(all(System::Linux, "/a", &["claude"], Some(" "), None), [["xdg-terminal-exec", "--dir=/a", "claude"]]);
        for bad in ["foot -D {folder}", "sh -c '{run} now'"] { assert!(ways(System::Linux, "/a", &list(&["claude"]), Some(bad), None).unwrap_err().contains("{run} as a word of its own"), "{bad}"); }
        assert!(ways(System::Linux, "/a", &[], None, None).unwrap_err().contains("agent.run is empty"));
    }

    #[test]
    fn words_are_split_at_spaces_outside_quotes() {
        assert_eq!(words(r#"  "C:\My agents\a.exe"  --say 'one two'"three" '' "#).unwrap(), [r"C:\My agents\a.exe", "--say", "one twothree", ""]);
        assert_eq!(words(" ").unwrap(), [] as [&str; 0]);
        assert!(words("claude 'a").unwrap_err().contains("without a second one"));
    }

    #[test]
    fn a_program_that_is_not_there_is_told() {
        let here = std::env::temp_dir();
        assert_eq!(open(&here, &list(&["claude"]), Some("strobe-no-such-terminal {run}")).unwrap_err(), NONE);
        assert!(open(&here.join("strobe-no-such-folder"), &list(&["claude"]), Some("true {run}")).unwrap_err().contains("There is no folder"));
    }

    #[test]
    #[cfg(unix)]
    fn quotes_hold_in_a_real_shell() {
        let out = Command::new("sh").args(["-c", &format!("printf %s {}", quoted(ODD))]).output().unwrap();
        assert_eq!(String::from_utf8(out.stdout).unwrap(), ODD);
    }
}
