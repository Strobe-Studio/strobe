//! strobe completions: the scripts in their shells, as far as those are here.
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::process::Command;
use strobe_cli::shell;

const STROBE: &str = env!("CARGO_BIN_EXE_strobe");

struct Room(PathBuf);
impl Drop for Room { fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); } }
impl Room {
    /// With the script of this shell in it.
    fn new(name: &str, shell: &str) -> Room {
        let dir = std::env::temp_dir().join(format!("strobe-completions-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("my film/scenes")).unwrap();
        fs::write(dir.join("script"), script(shell)).unwrap();
        let film = dir.join("my film");
        fs::write(film.join("strobe.yaml"), "strobe: 1\n").unwrap();
        let example = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/first-bounce/scenes/first-bounce.scene.yaml");
        for name in ["hill", "hill at night"] { fs::copy(&example, film.join(format!("scenes/{name}.scene.yaml"))).unwrap(); }
        Room(dir)
    }
    fn command(&self, program: &str) -> Command {
        let mut c = Command::new(program);
        let bin = Path::new(STROBE).parent().unwrap().to_owned();
        let paths = std::env::join_paths([bin].into_iter().chain(std::env::split_paths(&std::env::var_os("PATH").unwrap()))).unwrap();
        c.current_dir(self.0.join("my film")).env("HOME", &self.0).env("PATH", paths).env("STROBE_HISTORY", self.0.join("history")).env("STROBE_CONFIG", self.0.join("config"));
        c
    }
}

fn script(shell: &str) -> String { String::from_utf8(Command::new(STROBE).args(["completions", shell]).output().unwrap().stdout).unwrap() }

#[test]
fn every_command_is_in_every_script() {
    for s in ["bash", "zsh", "fish", "powershell"] {
        let text = script(s);
        for (name, about, _) in shell::all() {
            assert!(text.contains(name), "{s}: {name}");
            if s != "bash" { assert!(text.contains(about.split('\'').next().unwrap()), "{s}: {about}"); }
        }
        for option in ["fail", "no-skill", "text-file", "components"] { assert!(text.contains(option), "{s}: {option}"); }
    }
    let wrong = Command::new(STROBE).args(["completions", "fsh"]).output().unwrap();
    assert_eq!((wrong.status.code(), String::from_utf8(wrong.stderr).unwrap().as_str()), (Some(2), "There is no script for fsh. Did you mean fish? There are bash, zsh, fish and powershell.\n"));
}

#[test]
fn each_shell_can_read_its_script() {
    for s in ["bash", "zsh", "fish"] {
        let r = Room::new(s, s);
        match r.command(s).arg("-n").arg(r.0.join("script")).output() {
            Ok(o) => assert!(o.status.success() && o.stderr.is_empty(), "{s}: {}", String::from_utf8_lossy(&o.stderr)),
            Err(e) if e.kind() == ErrorKind::NotFound => eprintln!("skipped: {s} is not here"),
            Err(e) => panic!("{s}: {e}"),
        }
    }
    let r = Room::new("powershell", "powershell");
    let read = "$e = $null; [void][System.Management.Automation.Language.Parser]::ParseFile('../script', [ref]$null, [ref]$e); $e; exit $e.Count";
    match r.command("pwsh").args(["-NoProfile", "-Command", read]).output() {
        Ok(o) => assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stdout)),
        Err(_) => eprintln!("skipped: pwsh is not here"),
    }
}

#[test]
fn bash_completes() {
    if Command::new("bash").arg("--version").output().is_err() { eprintln!("skipped: bash is not here"); return }
    let r = Room::new("tab", "bash");
    let after = |words: &[&str]| -> Vec<String> {
        let o = r.command("bash").args(["--norc", "-c", "source ../script; COMP_WORDS=(\"$@\"); COMP_CWORD=$(($# - 1)); _strobe; printf '%s\\n' \"${COMPREPLY[@]}\"", "bash"]).args(words).output().unwrap();
        assert!(o.stderr.is_empty(), "{words:?}: {}", String::from_utf8_lossy(&o.stderr));
        String::from_utf8(o.stdout).unwrap().lines().filter(|l| !l.is_empty()).map(str::to_owned).collect()
    };
    assert_eq!(after(&["strobe", "ch"]), ["check", "change"]);
    assert_eq!(after(&["strobe", ""]).iter().filter(|w| !w.starts_with('-')).count(), shell::all().count());
    assert_eq!(after(&["strobe", "doctor", "--f"]), ["--fail"]);
    assert_eq!(after(&["strobe", "files", "--kind", "sc"]), ["scene"]);
    assert_eq!(after(&["strobe", "skill", "in"]), ["install"]);
    assert_eq!(after(&["strobe", "help", "comp"]), ["completions"]);
    // Scenes, also with spaces in their names, and those of another project.
    assert_eq!(after(&["strobe", "look", "sc"]), [r"scenes/hill\ at\ night.scene.yaml", "scenes/hill.scene.yaml"]);
    assert_eq!(after(&["strobe", "render", "scenes/hill."]), ["scenes/hill.scene.yaml"]);
    assert_eq!(after(&["strobe", "--project", "../my film", "look", "scenes/hill."]), ["scenes/hill.scene.yaml"]);
    assert_eq!(after(&["strobe", "--project", r"../my\ film", "look", r"scenes/hill\ at"]), [r"scenes/hill\ at\ night.scene.yaml"]);
    // Files are left to bash, and what is over already is not asked for again.
    for words in [&["strobe", "export", "a", "--out", ""][..], &["strobe", "--project", ""], &["strobe", "skill", "install", "in"], &["strobe", "nothing", ""]] { assert_eq!(after(words), [""; 0], "{words:?}"); }
}
