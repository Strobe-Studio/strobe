//! The door for agents: a port on this computer only, where a program that knows the secret word asks the window something.
//! One line of JSON in, one out, then closed. Who comes in and how long it may take is decided here; what is asked is done
//! by src/door.ts, which takes it with Studio.asked and answers with Studio.answer. The other side is window.rs in strobe-cli.
use serde_json::{Value, json};
use std::collections::VecDeque;
use std::future::{Future, poll_fn};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{Ipv4Addr, TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering::SeqCst};
use std::sync::mpsc::{Sender, channel};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::task::{Poll, Waker};
use std::time::{Duration, Instant};
use strobe_cli::window::{Door as Known, LARGEST, file};

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> { m.lock().unwrap_or_else(PoisonError::into_inner) }

/// How long the window has for an answer, and a caller for its line.
const ANSWER: Duration = Duration::from_secs(10);
const LINE: Duration = Duration::from_secs(5);
/// How many may be inside at a time.
const MOST: usize = 64;
/// How often a window without the file looks whether the one that has it is gone.
const AGAIN: Duration = Duration::from_secs(1);

// --- What is asked, on its way to the window ---------------------------------------------

struct Ask { id: u64, what: Value, until: Instant, answer: Sender<String> }
/// What waits, and what the window is doing now.
struct Asks { waiting: VecDeque<Ask>, taken: Vec<Ask>, waker: Option<Waker> }
static ASKS: Mutex<Asks> = Mutex::new(Asks { waiting: VecDeque::new(), taken: vec![], waker: None });

/// The next thing that somebody asks the window, as JSON with its number in "ask". Waits until there is one, while the window goes on.
pub async fn asked() -> String {
    STARTED.store(true, SeqCst);
    follow();
    poll_fn(|cx| {
        let mut a = lock(&ASKS);
        // Nobody waits for these any more.
        a.waiting.retain(|w| w.until > Instant::now());
        a.taken.retain(|t| t.until > Instant::now());
        let Some(next) = a.waiting.pop_front() else { a.waker = Some(cx.waker().clone()); return Poll::Pending };
        let mut what = next.what.clone();
        what["ask"] = next.id.into();
        a.taken.push(next);
        Poll::Ready(what.to_string())
    }).await
}

pub fn answer(id: u64, json: String) {
    let mut a = lock(&ASKS);
    if let Some(i) = a.taken.iter().position(|t| t.id == id) { let _ = a.taken.swap_remove(i).answer.send(json); }
}

fn ask_window(what: Value) -> String {
    static NEXT: AtomicU64 = AtomicU64::new(1);
    let (answer, answered) = channel();
    let id = NEXT.fetch_add(1, SeqCst);
    let waker = { let mut a = lock(&ASKS); a.waiting.push_back(Ask { id, what, until: Instant::now() + ANSWER, answer }); a.waker.take() };
    if let Some(w) = waker { w.wake(); }
    answered.recv_timeout(ANSWER).unwrap_or_else(|_| {
        // What the window has not begun, it does not do after we said that it was busy.
        lock(&ASKS).waiting.retain(|w| w.id != id);
        json!({ "error": "busy", "message": "The window is busy or shows a question.", "hint": "Try again in a moment." }).to_string()
    })
}

// --- The door ----------------------------------------------------------------------------

struct Inside { token: String, project: Mutex<Option<PathBuf>>, file: PathBuf, port: u16, ended: AtomicBool, callers: AtomicUsize, turn: Mutex<()> }
pub struct Door(Arc<Inside>);

impl Door {
    /// Listens on a free port. The file tells it to others, unless another window has it that still answers: then this one
    /// waits until that is gone.
    pub fn open(file: PathBuf, project: Option<PathBuf>) -> std::io::Result<Door> {
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))?;
        let me = Arc::new(Inside { token: word()?, project: Mutex::new(project), file, port: listener.local_addr()?.port(), ended: AtomicBool::new(false), callers: AtomicUsize::new(0), turn: Mutex::new(()) });
        let door = me.clone();
        std::thread::spawn(move || for stream in listener.incoming() {
            if door.ended.load(SeqCst) { break }
            // When no more can be opened, the next one may work.
            let Ok(stream) = stream else { std::thread::sleep(Duration::from_millis(50)); continue };
            if door.callers.fetch_add(1, SeqCst) >= MOST { door.callers.fetch_sub(1, SeqCst); continue }
            let door = door.clone();
            std::thread::spawn(move || { let _ = door.serve(stream); door.callers.fetch_sub(1, SeqCst); });
        });
        let door = me.clone();
        std::thread::spawn(move || while !door.ended.load(SeqCst) { if !door.has_file() && door.is_free() { door.write(); } std::thread::sleep(AGAIN); });
        Ok(Door(me))
    }

    pub fn project(&self, project: Option<PathBuf>) {
        *lock(&self.0.project) = project;
        if self.0.has_file() { self.0.write(); }
    }
}

impl Drop for Door {
    fn drop(&mut self) {
        let me = &self.0;
        {
            let _turn = lock(&me.turn);
            me.ended.store(true, SeqCst);
            if me.has_file() { let _ = std::fs::remove_file(&me.file); }
        }
        // It waits for somebody to come. Then it ends, and the port is closed.
        let _ = TcpStream::connect((Ipv4Addr::LOCALHOST, me.port));
    }
}

impl Inside {
    fn has_file(&self) -> bool { Known::read(&self.file).is_some_and(|d| d.token == self.token) }
    fn is_free(&self) -> bool { Known::read(&self.file).is_none_or(|d| !matches!(d.ask(json!({ "do": "ping" }), Duration::from_secs(1)), Some(Ok(_)))) }
    fn write(&self) {
        let _turn = lock(&self.turn);
        if self.ended.load(SeqCst) { return }
        let _ = strobe_core::settings::keep_private(&self.file, &json!({ "port": self.port, "token": self.token, "pid": std::process::id(), "project": *lock(&self.project) }));
    }

    /// One caller. Who does not know the word hears nothing at all.
    fn serve(&self, stream: TcpStream) -> std::io::Result<()> {
        let mut line = vec![];
        let mut from = BufReader::new(Timed { stream: &stream, until: Instant::now() + LINE }.take(LARGEST + 1));
        from.read_until(b'\n', &mut line)?;
        if line.last() != Some(&b'\n') || line.len() as u64 > LARGEST { return Ok(()) }
        let Ok(Value::Object(mut what)) = serde_json::from_slice::<Value>(&line) else { return Ok(()) };
        if !what.remove("token").is_some_and(|t| t.as_str().is_some_and(|t| same(t, &self.token))) { return Ok(()) }
        let reply = if what.get("do").is_some_and(|d| d == "ping") { json!({ "pid": std::process::id(), "project": *lock(&self.project) }).to_string() } else { ask_window(what.into()) };
        stream.set_write_timeout(Some(LINE))?;
        (&stream).write_all(format!("{reply}\n").as_bytes())
    }
}

/// A caller that sends a letter now and then does not stay longer than others.
struct Timed<'a> { stream: &'a TcpStream, until: Instant }
impl Read for Timed<'_> {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        let left = self.until.saturating_duration_since(Instant::now());
        if left.is_zero() { return Err(std::io::ErrorKind::TimedOut.into()) }
        self.stream.set_read_timeout(Some(left))?;
        (&mut &*self.stream).read(buf)
    }
}

/// How long it takes says nothing about where two words differ.
fn same(a: &str, b: &str) -> bool { a.len() == b.len() && a.bytes().zip(b.bytes()).fold(0, |all, (a, b)| all | (a ^ b)) == 0 }

/// 32 random letters.
fn word() -> std::io::Result<String> {
    let mut out = String::new();
    while out.len() < 32 {
        let mut some = [0u8; 64];
        getrandom::fill(&mut some).map_err(std::io::Error::other)?;
        // 208 is 8 times 26, so that no letter comes more often than others.
        out.extend(some.iter().filter(|b| **b < 208).map(|b| char::from(b'a' + b % 26)));
    }
    out.truncate(32);
    Ok(out)
}

// --- The door of this window -------------------------------------------------------------

/// Whether the window takes what is asked, and whether the setting outside.window lets it.
static STARTED: AtomicBool = AtomicBool::new(false);
static WANTED: AtomicBool = AtomicBool::new(true);
static DOOR: Mutex<Option<Door>> = Mutex::new(None);

pub fn wanted(yes: bool) { WANTED.store(yes, SeqCst); follow(); }

/// Opens or closes it, as it should be now. A test's start has a home folder of its own, which may be another one now.
fn follow() {
    let mut door = lock(&DOOR);
    let file = if STARTED.load(SeqCst) && WANTED.load(SeqCst) { crate::memory::user_home().map(|h| file(&h)) } else { None };
    if door.as_ref().map(|d| &d.0.file) == file.as_ref() { return }
    *door = None;
    if let Some(file) = file { *door = Door::open(file, crate::project().ok().map(|p| p.root().to_owned())).inspect_err(|e| eprintln!("Agents cannot use the window: {e}")).ok(); }
}

pub fn project(root: &Path) { if let Some(d) = &*lock(&DOOR) { d.project(Some(root.to_owned())); } }
/// At the end of the program.
pub fn close() { STARTED.store(false, SeqCst); follow(); }

// --- Work beside the window --------------------------------------------------------------

/// Does something on a thread of its own, while the window goes on.
pub fn beside<T: Send + 'static>(work: impl FnOnce() -> T + Send + 'static) -> impl Future<Output = Option<T>> {
    /// What came of it, whether it is at an end, and who waits.
    type Shared<T> = Arc<Mutex<(Option<T>, bool, Option<Waker>)>>;
    struct End<T>(Shared<T>);
    // Also when the work fails with a panic.
    impl<T> Drop for End<T> { fn drop(&mut self) { let waker = { let mut s = lock(&self.0); s.1 = true; s.2.take() }; if let Some(w) = waker { w.wake(); } } }
    let shared: Shared<T> = Arc::new(Mutex::new((None, false, None)));
    let end = End(shared.clone());
    std::thread::spawn(move || { let done = work(); lock(&end.0).0 = Some(done); });
    poll_fn(move |cx| { let mut s = lock(&shared); if s.1 { Poll::Ready(s.0.take()) } else { s.2 = Some(cx.waker().clone()); Poll::Pending } })
}

/// The whole window as it is now, as a PNG in this file.
#[cfg(target_os = "linux")]
pub async fn window_picture(out: PathBuf) -> Result<(), String> {
    let png = nsh_core::prelude::run_on_main_thread(drawn).await.map_err(|e| e.to_string())??;
    beside(move || std::fs::write(&out, png).map_err(|e| format!("{} could not be written: {e}", out.display()))).await.unwrap_or(Err("The picture could not be written.".into()))
}
#[cfg(not(target_os = "linux"))]
pub async fn window_picture(_: PathBuf) -> Result<(), String> { Err("The whole window cannot be pictured on this system yet. Ask for the stage.".into()) }

/// Has GTK draw what is in the window once more, into a picture. It works while the window is covered, too.
#[cfg(target_os = "linux")]
fn drawn() -> Result<Vec<u8>, String> {
    use gtk4::{gdk, graphene, prelude::*};
    // Menus and tooltips may be windows as well.
    let window = gtk4::Window::list_toplevels().into_iter().filter_map(|w| w.downcast::<gtk4::Window>().ok()).filter(|w| w.is_mapped()).max_by_key(|w| w.width() * w.height()).ok_or("There is no window to picture.")?;
    let child = window.child().ok_or("The window shows nothing.")?;
    // After a change of its size it has to be laid out before it can be drawn.
    window.allocate(window.width(), window.height(), -1, None);
    let scale = window.scale_factor().max(1) as f32;
    let area = graphene::Rect::new(0.0, 0.0, child.width() as f32 * scale, child.height() as f32 * scale);
    let snapshot = gtk4::Snapshot::new();
    snapshot.append_color(&gdk::RGBA::BLACK, &area);
    snapshot.scale(scale, scale);
    // Without what the system draws around it.
    if let Some(at) = child.compute_point(&window, &graphene::Point::zero()) { snapshot.translate(&graphene::Point::new(-at.x(), -at.y())); }
    window.snapshot_child(&child, &snapshot);
    let node = snapshot.to_node().ok_or("The window shows nothing.")?;
    let renderer = window.renderer().ok_or("The window has nothing to draw with.")?;
    Ok(renderer.render_texture(&node, Some(&area)).save_to_png_bytes().to_vec())
}

// --- For tests ---------------------------------------------------------------------------

/// What Door.test.tsx cannot do itself: programs that knock from outside, each on a thread of its own.
/// {"run":["window"],"from":"/"} starts the strobe program, with nothing but HOME and PATH in its environment.
/// {"remove":["docs"],"in":"/a/folder"} takes files and folders away, and "." all of it. {"raw":"text","leave":true}
/// sends just this, "$" being the word. {"png":"/a/file"} says how large a picture is and how many colours it has. {"times":200,"pause":10,"ask":{...}} asks so often, with so many ms between, and "after" so many ms. {"second":true} is another window.
pub async fn trying(what: String) -> Result<String, String> {
    if !crate::memory::testing() { return Err("This is only for tests.".into()) }
    let what: Value = serde_json::from_str(&what).map_err(|e| e.to_string())?;
    let home = crate::memory::user_home().ok_or("There is no home folder.")?;
    beside(move || tried(&what, &home)).await.unwrap_or(Err("The try ended by itself.".into()))
}

fn tried(what: &Value, home: &Path) -> Result<String, String> {
    let why = |e: std::io::Error| e.to_string();
    let here = file(home);
    if let Some(args) = what["run"].as_array() {
        let program = std::env::var("STROBE_PROGRAM").map_err(|_| "STROBE_PROGRAM has to name the strobe program. bin/test does that.")?;
        let mut c = std::process::Command::new(program);
        c.args(args.iter().filter_map(Value::as_str)).current_dir(what["from"].as_str().unwrap_or("/")).env_clear().env("HOME", home).env("PATH", std::env::var_os("PATH").unwrap_or_default());
        // It is the history of the window that it shows.
        c.env("STROBE_HISTORY", crate::memory::history());
        // For a server: these lines go in, and its answers come out until there are as many.
        let lines = what["lines"].as_array().cloned().unwrap_or_default();
        c.stdin(std::process::Stdio::piped()).stdout(std::process::Stdio::piped()).stderr(std::process::Stdio::piped());
        let mut child = c.spawn().map_err(why)?;
        let mut stdin = child.stdin.take().ok_or("no stdin")?;
        for l in &lines { writeln!(stdin, "{l}").map_err(why)?; }
        let mut out = String::new();
        if !lines.is_empty() {
            let mut from = BufReader::new(child.stdout.take().ok_or("no stdout")?);
            // Only those with an id are answered.
            for _ in lines.iter().filter(|l| !l["id"].is_null()) { from.read_line(&mut out).map_err(why)?; }
        }
        drop(stdin);
        let end = child.wait_with_output().map_err(why)?;
        out += &String::from_utf8_lossy(&end.stdout);
        return Ok(json!({ "code": end.status.code(), "out": out, "err": String::from_utf8_lossy(&end.stderr) }).to_string())
    }
    if let Some(all) = what["remove"].as_array() {
        let folder = Path::new(what["in"].as_str().ok_or("It needs the folder.")?);
        for name in all.iter().filter_map(Value::as_str) {
            let full = if name == "." { folder.to_owned() } else { folder.join(name) };
            if full.is_dir() { std::fs::remove_dir_all(full) } else { std::fs::remove_file(full) }.map_err(why)?;
        }
        return Ok("{}".into())
    }
    // What a picture has in it, for a test that cannot open one.
    if let Some(path) = what["png"].as_str() {
        let picture = strobe_player::Picture::parse(&std::fs::read(path).map_err(why)?)?;
        let colours: std::collections::HashSet<&[u8]> = picture.levels[0].chunks_exact(4).collect();
        // The colours at some places of it.
        let at: Vec<_> = what["at"].as_array().into_iter().flatten().map(|p| { let n = |i: usize| p[i].as_u64().unwrap_or(0) as usize; let i = (n(1) * picture.size[0] as usize + n(0)) * 4; picture.levels[0].get(i..i + 3).map(<[u8]>::to_vec) }).collect();
        return Ok(json!({ "width": picture.size[0], "height": picture.size[1], "colours": colours.len(), "at": at }).to_string())
    }
    if what["second"] == true {
        let first = Known::read(&here).ok_or("The first window has no file.")?;
        let second = Door::open(here.clone(), None).map_err(why)?;
        std::thread::sleep(AGAIN * 2);
        let kept = Known::read(&here).is_some_and(|d| d == first);
        // When it goes, the file stays with the first.
        drop(second);
        return Ok(json!({ "kept": kept && Known::read(&here).is_some_and(|d| d == first) }).to_string())
    }
    let door = Known::read(&here).ok_or("There is no file.")?;
    if let Some(text) = what["raw"].as_str() {
        let began = Instant::now();
        let mut s = TcpStream::connect((Ipv4Addr::LOCALHOST, door.port)).map_err(why)?;
        s.write_all(text.replace('$', &door.token).as_bytes()).map_err(why)?;
        if let Some(n) = what["more"].as_u64() { let _ = s.write_all(&vec![b'x'; n as usize]); }
        let mut said = vec![];
        if what["leave"] != true { let _ = s.set_read_timeout(Some(ANSWER)).and_then(|()| s.read_to_end(&mut said)); }
        return Ok(json!({ "said": String::from_utf8_lossy(&said), "ms": began.elapsed().as_millis() as u64 }).to_string())
    }
    std::thread::sleep(Duration::from_millis(what["after"].as_u64().unwrap_or(0)));
    let began = Instant::now();
    let times = what["times"].as_u64().unwrap_or(1);
    let pause = Duration::from_millis(what["pause"].as_u64().unwrap_or(0));
    let right = (0..times).inspect(|_| std::thread::sleep(pause)).filter(|_| matches!(door.ask(what["ask"].clone(), ANSWER), Some(Ok(_)))).count();
    Ok(json!({ "right": right, "ms": began.elapsed().as_millis() as u64 }).to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn soon(is: impl Fn() -> bool) { let until = Instant::now() + Duration::from_secs(5); while !is() { assert!(Instant::now() < until); std::thread::sleep(Duration::from_millis(20)); } }

    #[test]
    fn the_file_is_the_first_window_s_until_it_goes() {
        let dir = std::env::temp_dir().join(format!("strobe-door-{}", std::process::id()));
        let at = file(&dir);
        // Left behind by a crash: nobody listens there.
        strobe_core::settings::keep_private(&at, &json!({ "port": 1, "token": "old", "pid": 1, "project": null })).unwrap();
        let first = Door::open(at.clone(), Some("/a".into())).unwrap();
        soon(|| first.0.has_file());
        #[cfg(unix)] { use std::os::unix::fs::PermissionsExt; assert_eq!(std::fs::metadata(&at).unwrap().permissions().mode() & 0o777, 0o600); }
        let known = Known::read(&at).unwrap();
        assert!(known.token.len() == 32 && known.project.as_deref() == Some(Path::new("/a")));
        let second = Door::open(at.clone(), None).unwrap();
        std::thread::sleep(AGAIN + AGAIN / 2);
        assert!(first.0.has_file() && !second.0.has_file());
        drop(first);
        soon(|| second.0.has_file());
        drop(second);
        assert!(!at.exists() && TcpStream::connect((Ipv4Addr::LOCALHOST, known.port)).is_err());
        std::fs::remove_dir_all(dir).unwrap();
    }
}
