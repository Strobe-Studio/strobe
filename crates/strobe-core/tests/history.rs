//! The version before of every file. The command and two programs at once are in tests/history.rs of strobe-cli.
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, SystemTime};
use strobe_core::Project;
use strobe_core::history::{By, History, New, Rules, Step, is_kept, lost, of_folder, utc};

const RULES: Rules = Rules { on: true, days: 30, room: 2_000_000_000 };

/// A folder for projects, and beside it one for their histories.
struct Room(PathBuf);
impl Drop for Room { fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); } }
impl Room {
    fn new(name: &str) -> Room {
        let dir = std::env::temp_dir().join(format!("strobe-history-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("film")).unwrap();
        let r = Room(fs::canonicalize(dir).unwrap());
        for (path, text) in [("strobe.yaml", "strobe: 1\n"), ("docs/a.md", "# A\n"), ("docs/b.md", "# B\n"), ("docs/c.md", "# C\n"), (".agents/note.md", "hidden\n"), (".git/HEAD", "ref\n"), ("node_modules/x/y.js", "x\n")] { r.write(path, text); }
        r
    }
    fn all(&self) -> PathBuf { self.0.join("histories") }
    fn film(&self) -> PathBuf { self.0.join("film") }
    fn at(&self, path: &str) -> PathBuf { self.film().join(path) }
    fn write(&self, path: &str, text: &str) { let p = self.at(path); fs::create_dir_all(p.parent().unwrap()).unwrap(); fs::write(p, text).unwrap(); }
    fn read(&self, path: &str) -> String { fs::read_to_string(self.at(path)).unwrap() }
    fn open(&self) -> History { self.with(RULES) }
    fn with(&self, rules: Rules) -> History { History::within(&self.all(), &Project::open(self.film().to_str().unwrap()).unwrap(), rules).unwrap() }
    /// The folder of the only history.
    fn own(&self) -> PathBuf { fs::read_dir(self.all()).unwrap().flatten().map(|e| e.path()).find(|p| p.is_dir()).unwrap() }
    fn kept(&self) -> usize { fs::read_dir(self.own().join("kept")).unwrap().count() }
}

/// Everything in a folder but .git and node_modules.
fn files(root: &Path) -> BTreeMap<String, Vec<u8>> {
    fn walk(root: &Path, dir: &Path, out: &mut BTreeMap<String, Vec<u8>>) {
        for p in fs::read_dir(dir).unwrap().flatten().map(|e| e.path()) {
            if p.ends_with(".git") || p.ends_with("node_modules") { continue }
            if p.is_dir() { walk(root, &p, out) } else { out.insert(p.strip_prefix(root).unwrap().to_str().unwrap().into(), fs::read(&p).unwrap()); }
        }
    }
    let mut out = BTreeMap::new();
    walk(root, root, &mut out);
    out
}

/// Until what was written just now is old enough to be looked at.
fn older() { std::thread::sleep(Duration::from_millis(560)); }
fn paths(s: &Step) -> Vec<&str> { s.files.iter().map(|m| m.path.as_str()).collect() }

#[test]
fn one_step_and_back_and_forth() {
    let r = Room::new("step");
    let mut h = r.open();
    assert_eq!(h.look().unwrap(), None);
    assert_eq!(h.count(), 5);
    let before = files(&r.film());
    r.write("docs/a.md", "# Another\n");
    fs::remove_file(r.at("docs/b.md")).unwrap();
    r.write("docs/new.md", "new\n");
    fs::rename(r.at("docs/c.md"), r.at("docs/d.md")).unwrap();
    // Too young to be read, but not lost: the next look has them, in the same step.
    let first = h.look().unwrap().unwrap();
    assert_eq!((paths(&first), &first.by), (vec!["docs/b.md", "docs/c.md"], &By::Outside));
    older();
    let step = h.look().unwrap().unwrap();
    assert_eq!((paths(&step), &step.id), (vec!["docs/a.md", "docs/b.md", "docs/c.md", "docs/d.md", "docs/new.md"], &first.id));
    assert_eq!((step.renamed(), step.gone()), (vec![("docs/c.md", "docs/d.md")], vec!["docs/b.md"]));
    assert_eq!((h.steps(None).len(), h.look().unwrap()), (1, None));
    assert_eq!(h.read(step.files[0].was.as_ref().unwrap()).unwrap(), b"# A\n");
    let after = files(&r.film());

    let back = h.back(&step.id, &[]).unwrap();
    assert_eq!((&back.by, files(&r.film()) == before), (&By::Back { of: step.id.clone() }, true));
    // Nothing is left to do, and that is no step.
    assert!(h.back(&step.id, &[]).unwrap().files.is_empty());
    h.back(&back.id, &[]).unwrap();
    assert!(files(&r.film()) == after);
    // One file. Of a new name also the old one, or the file would be gone altogether.
    h.back(&step.id, &["docs/d.md".into()]).unwrap();
    assert!(r.read("docs/c.md") == "# C\n" && !r.at("docs/d.md").exists() && r.read("docs/a.md") == "# Another\n");
    assert_eq!(h.steps(Some("docs/new.md")).len(), 3);
    assert_eq!((h.look().unwrap(), h.steps(None).len()), (None, 4));
    assert!(h.back("zzz", &[]).unwrap_err().contains("no step zzz") && h.back(&step.id, &["docs/x.md".into()]).unwrap_err().contains("docs/x.md is not in"));
    // What came a moment ago is kept too before something is put over it.
    r.write("docs/a.md", "just now\n");
    h.back(&step.id, &["docs/a.md".into()]).unwrap();
    assert_eq!((r.read("docs/a.md").as_str(), h.steps(Some("docs/a.md")).len()), ("# A\n", 5));
    assert_eq!(h.read(h.steps(None)[0].files[0].was.as_ref().unwrap()).unwrap(), b"just now\n");
}

#[test]
fn a_folder_that_is_gone_comes_back() {
    let r = Room::new("gone");
    r.write("audio/loud.bin", &"\u{1}".repeat(100_000));
    let mut h = r.open();
    h.look().unwrap();
    let (before, stamp) = (files(&r.film()), h_stamp(&r));
    assert!(lost(&r.all()).is_empty());
    fs::remove_dir_all(r.film()).unwrap();
    assert!(h.look().unwrap().is_none() && h.is_folder_gone());
    let gone = lost(&r.all());
    assert_eq!((gone.len(), &gone[0].folder, gone[0].files), (1, &r.film(), 6));
    assert!(of_folder(&r.all(), &r.0).is_none());
    // Into another folder first, which must not have anything in it.
    let mut again = of_folder(&r.all(), &r.film()).unwrap();
    assert!(again.back_folder(Some(&r.all())).unwrap_err().contains("not empty"));
    assert_eq!(again.back_folder(Some(&r.0.join("other"))).unwrap(), (6, vec![]));
    assert!(files(&r.0.join("other")) == before);
    assert_eq!(again.back_folder(None).unwrap(), (6, vec![]));
    assert!(files(&r.film()) == before && lost(&r.all()).is_empty());
    // For who had it open, nothing is different.
    assert_eq!((h_stamp(&r), h.look().unwrap(), h.is_folder_gone()), (stamp, None, false));
    // The folder itself may be left, with .git and folders that are empty.
    for p in ["docs", ".agents", "audio", "strobe.yaml"] { let p = r.at(p); if p.is_dir() { fs::remove_dir_all(p).unwrap() } else { fs::remove_file(p).unwrap() } }
    r.write(".git/HEAD", "ref\n");
    assert!(h.look().unwrap().is_none() && h.is_folder_gone() && lost(&r.all()).len() == 1);
    h.back_folder(None).unwrap();
    assert!(files(&r.film()) == before && h.look().unwrap().is_none() && !h.is_folder_gone());
}
fn h_stamp(r: &Room) -> String { Project::open(r.film().to_str().unwrap()).unwrap().stamp("docs/a.md").unwrap() }

#[test]
fn many_saves_are_one_step() {
    let r = Room::new("saves");
    let mut h = r.open();
    h.look().unwrap();
    for i in 0..50 { r.write("docs/a.md", &format!("typed {i}\n")); h.saved("docs/a.md").unwrap(); }
    let all = h.steps(None);
    assert_eq!((all.len(), &all[0].by), (1, &By::You));
    assert_eq!(h.read(all[0].files[0].now.as_ref().unwrap()).unwrap(), b"typed 49\n");
    r.write("docs/a.md", "outside\n");
    older();
    let step = h.look().unwrap().unwrap();
    assert_eq!((&step.by, h.read(step.files[0].was.as_ref().unwrap()).unwrap()), (&By::Outside, b"typed 49\n".to_vec()));
    // Right before Strobe writes over a file, it is kept whatever its age.
    r.write("docs/a.md", "outside, very young\n");
    h.before("docs/a.md").unwrap();
    r.write("docs/a.md", "typed over it\n");
    h.saved("docs/a.md").unwrap();
    assert_eq!(h.read(h.steps(None)[0].files[0].now.as_ref().unwrap()).unwrap(), b"outside, very young\n");
    // What a look would not find is not kept either.
    r.write("node_modules/z.js", "z\n");
    h.saved("node_modules/z.js").unwrap();
    older();
    assert_eq!((h.look().unwrap(), h.steps(None).len()), (None, 2));
}

#[test]
fn all_files_or_none() {
    let r = Room::new("together");
    let mut h = r.open();
    h.look().unwrap();
    let stamp = |path: &str| Some(Project::open(r.film().to_str().unwrap()).unwrap().stamp(path).unwrap());
    let new = |path: &str, text: Option<&str>, stamp: Option<String>| New { path: path.into(), text: text.map(|t| t.as_bytes().to_vec()), stamp };
    let before = files(&r.film());
    let e = h.together("a take", vec![new("docs/a.md", Some("1"), stamp("docs/a.md")), new("docs/b.md", Some("2"), Some("1-1".into()))]).unwrap_err();
    assert!(e.contains("docs/b.md") && files(&r.film()) == before && h.steps(None).is_empty(), "{e}");
    let three = || vec![new("docs/a.md", Some("1"), stamp("docs/a.md")), new("docs/b.md", None, None), new("docs/n.md", Some("3"), Some(String::new()))];
    let mut seen = 0;
    h.together_until("a take", three(), &mut |i| { seen = i; false }).unwrap_err();
    assert_eq!((seen, r.read("docs/a.md").as_str(), r.read("docs/b.md").as_str()), (0, "1", "# B\n"));
    let mut h = r.open();
    assert!(files(&r.film()) == before && h.steps(None).is_empty());
    // It was stopped, and somebody wrote one of its files: that stays.
    h.together_until("a take", three(), &mut |i| i < 1).unwrap_err();
    r.write("docs/a.md", "mine");
    let mut h = r.open();
    assert_eq!((r.read("docs/a.md").as_str(), r.read("docs/b.md").as_str()), ("mine", "# B\n"));
    r.write("docs/a.md", "# A\n");
    let step = h.together("a take", three()).unwrap();
    assert_eq!((&step.by, step.files.len(), r.read("docs/n.md").as_str()), (&By::Together { what: "a take".into() }, 3, "3"));
    h.back(&step.id, &[]).unwrap();
    assert!(files(&r.film()) == before);
    // Without a history it writes all the same, and nothing is kept.
    let mut off = r.with(Rules { on: false, ..RULES });
    assert!(off.back(&step.id, &[]).unwrap_err().contains("history.on"));
    let n = r.kept();
    off.together("a take", three()).unwrap();
    assert!(r.read("docs/a.md") == "1" && !r.at("docs/b.md").exists() && r.kept() == n && off.look().unwrap().is_none());
    assert!(off.together("a take", vec![new("docs/c.md", Some("x"), None), new("docs/a.md/x", Some("y"), None)]).is_err());
    assert_eq!(r.read("docs/c.md"), "# C\n");
}

#[test]
fn a_new_name_and_a_copy() {
    let r = Room::new("moved");
    let mut h = r.open();
    h.look().unwrap();
    r.write("docs/a.md", "changed\n");
    older();
    let id = h.look().unwrap().unwrap().id;
    // A copy while the first is there begins anew.
    fs::create_dir(r.0.join("copy")).unwrap();
    for (path, bytes) in files(&r.film()) { let p = r.0.join("copy").join(path); fs::create_dir_all(p.parent().unwrap()).unwrap(); fs::write(p, bytes).unwrap(); }
    let open = |name: &str| History::within(&r.all(), &Project::open(r.0.join(name).to_str().unwrap()).unwrap(), RULES).unwrap();
    let mut copy = open("copy");
    assert!(copy.look().unwrap().is_none() && copy.steps(None).is_empty());
    fs::rename(r.film(), r.0.join("a new name")).unwrap();
    let mut moved = open("a new name");
    assert_eq!((moved.steps(None)[0].id.as_str(), moved.look().unwrap(), lost(&r.all()).len()), (id.as_str(), None, 0));
    moved.back(&id, &[]).unwrap();
    assert_eq!(fs::read_to_string(r.0.join("a new name/docs/a.md")).unwrap(), "# A\n");
    // One that has little in common does not take over what another left.
    fs::remove_dir_all(r.0.join("a new name")).unwrap();
    r.write("strobe.yaml", "strobe: 1\n");
    r.write("docs/else.md", "else\n");
    assert!(r.open().steps(None).is_empty() && lost(&r.all()).len() == 1);
}

#[test]
fn a_large_file_is_listed_and_not_kept() {
    let r = Room::new("large");
    let mut h = r.open();
    h.look().unwrap();
    let large = |name: &str, mb: u64| fs::File::create(r.at(name)).unwrap().set_len(mb << 20).unwrap();
    large("film.mp4", 60);
    older();
    let hash = h.look().unwrap().unwrap().files[0].now.clone().unwrap();
    assert!(!is_kept(&hash) && h.read(&hash).unwrap_err().contains("50 MB"));
    assert!(fs::read_dir(r.own().join("kept")).unwrap().flatten().all(|e| e.metadata().unwrap().len() < 1000));
    fs::remove_file(r.at("film.mp4")).unwrap();
    r.write("docs/a.md", "x");
    older();
    let step = h.steps(None)[0].id.clone();
    h.look().unwrap();
    let now = &h.steps(None)[0];
    // It came and went within one step, or was a step of its own on a slow computer.
    if now.id != step { assert!(h.plan(&now.id, &[]).unwrap().iter().any(|w| w.to.as_ref().is_some_and(|h| !is_kept(h)))); }
    large("film.mp4", 60);
    older();
    h.look().unwrap();
    fs::remove_dir_all(r.film()).unwrap();
    assert_eq!(of_folder(&r.all(), &r.film()).unwrap().back_folder(None).unwrap(), (5, vec!["film.mp4".to_owned()]));
}

#[test]
fn the_oldest_go_and_the_last_stays() {
    let r = Room::new("room");
    let mut h = r.open();
    h.look().unwrap();
    // Each is a step of its own, since putting back lies between them.
    for i in 0..4 {
        r.write("docs/a.md", &format!("{i}").repeat(100_000));
        h.before("docs/a.md").unwrap();
        let id = h.steps(None)[0].id.clone();
        h.back(&id, &[]).unwrap();
    }
    let ids = |h: &History| h.steps(None).into_iter().map(|s| s.id).collect::<Vec<_>>();
    let whole = |h: &History| for s in h.steps(None) { for hash in s.files.iter().flat_map(|m| [&m.was, &m.now]).flatten() { h.read(hash).unwrap(); } };
    let all = ids(&h);
    assert_eq!(all.len(), 8);
    // The first two steps are 40 days old.
    let file = r.own().join("steps.jsonl");
    let old = utc(SystemTime::now() - Duration::from_secs(40 * 86400));
    let text: String = fs::read_to_string(&file).unwrap().lines().enumerate().map(|(i, l)| {
        let mut v: serde_json::Value = serde_json::from_str(l).unwrap();
        if i < 2 { v["at"] = old.clone().into(); }
        format!("{v}\n")
    }).collect();
    fs::write(&file, text).unwrap();
    h.clean().unwrap();
    assert_eq!(ids(&h), all[..6]);
    whole(&h);
    // Room for two of the large ones.
    h.rules.room = 250_000;
    h.clean().unwrap();
    assert_eq!(ids(&h), all[..4]);
    whole(&h);
    (h.rules.room, h.rules.days) = (0, 1);
    h.clean().unwrap();
    assert_eq!(ids(&h), all[..1]);
    whole(&h);
    // The five files of the project, and what the last step had put back over.
    assert_eq!((r.kept(), r.open().steps(None).len()), (6, 1));
}

#[test]
fn a_look_at_many_files_is_quick() {
    let r = Room::new("quick");
    for i in 0..2000 { let p = r.at(&format!("data/{}/{i}.csv", i % 40)); if i < 40 { fs::create_dir_all(p.parent().unwrap()).unwrap(); } fs::write(p, format!("{i}\n")).unwrap(); }
    r.open().look().unwrap();
    // The quickest of a few, for other tests run at the same time. Each with all that a command does.
    let took = (0..5).map(|_| { let t = Instant::now(); assert_eq!(r.open().look().unwrap(), None); t.elapsed() }).min().unwrap();
    eprintln!("A look at 2,000 files: {took:?}");
    assert!(took < Duration::from_millis(50), "{took:?}");
}

/// How long the first look takes. Run it by hand: cargo test -p strobe-core --test history first -- --ignored --nocapture
#[test]
#[ignore = "writes 1 GB"]
fn the_first_look_at_a_gigabyte() {
    let r = Room::new("first");
    let mut bytes = vec![7u8; 500_000];
    for i in 0..2000u32 { bytes[..4].copy_from_slice(&i.to_le_bytes()); let p = r.at(&format!("data/{}/{i}.bin", i % 40)); fs::create_dir_all(p.parent().unwrap()).unwrap(); fs::write(p, &bytes).unwrap(); }
    let t = Instant::now();
    r.open().look().unwrap();
    eprintln!("The first look at 2,000 files and 1 GB: {:?}", t.elapsed());
}
