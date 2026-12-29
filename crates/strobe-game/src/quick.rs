//! A running game with its code, in QuickJS. All of it lives on the thread that opened it.
use crate::host;
use crate::input::Input;
use crate::sounds::{self, Sound};
use crate::world::{Files, News, World};
use rquickjs::loader::{BuiltinLoader, BuiltinResolver};
use rquickjs::{CatchResultExt, CaughtError, Coerced, Context, Ctx, Function, Module, Object, Persistent, Promise, Runtime, Value};
use std::cell::{Cell, RefCell, RefMut};
use std::collections::{BTreeMap, HashSet};
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};
use strobe_player::{Library, Scene};

const MEMORY: usize = 256 << 20;
const STACK: usize = 1 << 20;
/// How long one call into the game's code may take.
const LIMIT: Duration = Duration::from_secs(2);
/// How many waiting jobs may run after a step. More than these wait for each other in a circle.
const JOBS: usize = 10_000;

/// What the engine lacks, and what a game does not get. `say` is the host's.
const AROUND: &str = r#"(say) => {
  const not = (name) => { globalThis[name] = () => { throw new Error(`${name} is not here, because a paused game would go on. Count time in update.`); }; };
  not("setTimeout");
  not("setInterval");
  const text = (v) => { if (typeof v === "string") return v; try { return JSON.stringify(v) ?? String(v); } catch { return String(v); } };
  const line = (kind) => (...what) => say(kind, what.map(text).join(" "), new Error().stack);
  globalThis.console = { log: line("log"), warn: line("warn"), error: line("error-line") };
  delete globalThis.eval;
}"#;

/// Something is wrong, and where. Line and column are 0 when only the file is known, and the path is empty when not even that.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Trouble { pub path: String, pub line: u32, pub column: u32, pub says: String }

/// What a step gives besides the picture.
#[derive(Clone, Debug, PartialEq)]
pub enum Out {
    /// For whoever plays the sounds. They come after all else.
    Sound(Sound),
    Link(String),
    /// A line for the console, from `console.log`, `warn` or `error`, and where that was called.
    Line { kind: Kind, at: Trouble },
    Trouble(Trouble),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind { Log, Warn, Error }

/// Set from another thread, it stops the game's code wherever it is, also in the middle of opening. Nothing is told of that.
pub type Halt = Arc<AtomicBool>;

/// How a game begins.
#[derive(Default)]
pub struct Start {
    /// Another thread may stop it with this.
    pub halt: Halt,
    /// What the scene is given, as by goto.
    pub data: Option<serde_json::Value>,
    /// Where its chance begins. None: the clock says it, so that every game is another one.
    pub seed: Option<u32> }

/// What the game, the engine and the functions for the code share. Nothing of it is borrowed while code runs.
struct Shared { world: RefCell<World>, input: RefCell<Input>, out: RefCell<Vec<Out>>,
    halt: Halt, limit: Cell<Duration>,
    /// When the call that runs began. None: just now, and nobody has looked at the clock yet.
    since: Cell<Option<Instant>>,
    /// The engine has stopped a call, and where that was.
    stopped: Cell<bool>, stopped_at: RefCell<String>,
    /// Promises that failed while nobody caught it, with the error. Empty between two steps, since these lie in the engine.
    lost: RefCell<Vec<[Persistent<Value<'static>>; 2]>> }

impl Shared {
    fn new(world: World, halt: Halt, limit: Duration) -> Self {
        Shared { world: world.into(), input: Default::default(), out: Default::default(), halt, limit: limit.into(), since: None.into(), stopped: false.into(), stopped_at: Default::default(), lost: Default::default() }
    }

    /// Whether the call that runs has to stop. The engine asks this now and then.
    fn is_over(&self) -> bool {
        if self.is_halted() { self.stopped.set(true); return true }
        let Some(since) = self.since.get() else { self.since.set(Some(Instant::now())); return false };
        if since.elapsed() >= self.limit.get() { self.stopped.set(true); }
        self.stopped.get()
    }

    fn is_halted(&self) -> bool { self.halt.load(Ordering::Relaxed) }

    /// A call begins.
    fn begin(&self) { self.since.set(None); self.stopped.set(false); }

    fn say(&self, kind: &str, text: String, place: &str) {
        let trouble = |says| match host::place(place) {
            Some((path, line, column)) => Trouble { path, line, column, says },
            // Without a place it is the file itself, or a stack that leads nowhere.
            None => Trouble { path: if place.contains(['\n', '(']) { String::new() } else { place.into() }, says, ..Default::default() },
        };
        let out = match kind {
            "late" => Out::Trouble(self.late(&text, place)),
            "log" => Out::Line { kind: Kind::Log, at: trouble(text) },
            "warn" => Out::Line { kind: Kind::Warn, at: trouble(text) },
            "error-line" => Out::Line { kind: Kind::Error, at: trouble(text) },
            _ => Out::Trouble(trouble(text)),
        };
        self.out.borrow_mut().push(out);
    }

    /// A promise has failed and nobody catches it, or somebody does by now.
    fn lose<'js>(&self, ctx: &Ctx<'js>, promise: Value<'js>, error: Value<'js>, caught: bool) {
        let mut lost = self.lost.borrow_mut();
        if caught { lost.retain(|[p, _]| p.clone().restore(ctx).is_ok_and(|p| p != promise)); }
        else { lost.push([promise, error].map(|v| Persistent::save(ctx, v))); }
    }

    /// Tells of the promises that nobody caught.
    fn tell_lost(&self, ctx: &Ctx, tell: &Persistent<Function<'static>>) {
        let lost = self.lost.take();
        let Ok(tell) = tell.clone().restore(ctx) else { return };
        if self.is_halted() { return }
        for [_, error] in lost {
            self.begin();
            let _ = error.restore(ctx).and_then(|e| tell.call::<_, ()>((e,))).catch(ctx);
        }
    }

    /// What to say of a call that was stopped. The place is that where it was just then.
    fn late(&self, call: &str, file: &str) -> Trouble {
        let (path, line, column) = host::place(&self.stopped_at.take()).unwrap_or((file.into(), 0, 0));
        let file = if file.is_empty() { &path } else { file };
        let what = if call.is_empty() { file.to_owned() } else { format!("{call} in {file}") };
        let limit = self.limit.get().as_secs_f32();
        Trouble { says: format!("{what} took longer than {limit} second{}. Is there a loop that never ends?", if limit == 1.0 { "" } else { "s" }), path, line, column }
    }
}

/// An engine that stops code which takes too long. `names` are all modules there will be: each is there before one that
/// needs it, so nothing is ever left to load.
fn engine(shared: &Rc<Shared>, names: impl Iterator<Item = String>) -> rquickjs::Result<(Runtime, Context)> {
    let runtime = Runtime::new()?;
    runtime.set_memory_limit(MEMORY);
    runtime.set_max_stack_size(STACK);
    let clock = shared.clone();
    runtime.set_interrupt_handler(Some(Box::new(move || clock.is_over())));
    let failed = shared.clone();
    runtime.set_host_promise_rejection_tracker(Some(Box::new(move |ctx, promise, error, caught| failed.lose(&ctx, promise, error, caught))));
    let mut known = BuiltinResolver::default();
    for name in names { known.add_module(name); }
    runtime.set_loader(known, BuiltinLoader::default());
    let context = Context::full(&runtime)?;
    Ok((runtime, context))
}

/// A running game with its code.
pub struct Game { shared: Rc<Shared>,
    /// What stands as plain text in its code, some of it names of sounds and clips.
    words: HashSet<String>,
    /// It was told that jobs wait without end.
    endless: bool,
    // The engine goes last: these lie in it.
    step: Persistent<Function<'static>>, tell_lost: Persistent<Function<'static>>, look: Persistent<Function<'static>>, context: Context, runtime: Runtime }

impl Game {
    /// Opens a scene and loads the code. `modules` are names such as `library/Ball` with their JavaScript, each after
    /// those it needs, and `classes` leads from the path of a clip or scene to the module with its class. `step` is how
    /// many steps there are in a second. Its chance is the same each time: the seed is 1.
    pub fn open(files: Box<dyn Files>, modules: Vec<(String, String)>, classes: BTreeMap<String, String>, scene: &str, step: u32) -> Result<Game, Trouble> {
        Self::open_with(files, modules, classes, scene, step, Start { seed: Some(1), ..Default::default() })
    }

    /// The same, begun in another way.
    pub fn open_with(files: Box<dyn Files>, modules: Vec<(String, String)>, classes: BTreeMap<String, String>, scene: &str, step: u32, start: Start) -> Result<Game, Trouble> {
        let Start { halt, data, seed } = start;
        let words = modules.iter().flat_map(|m| sounds::words(&m.1)).map(str::to_owned).collect();
        let world = World::open(files, scene, step).map_err(|says| Trouble { path: scene.into(), says, ..Default::default() })?;
        let shared = Rc::new(Shared::new(world, halt, LIMIT));
        let names = modules.iter().map(|(name, _)| format!("strobe:{name}")).chain(["strobe".into()]);
        let (runtime, context) = engine(&shared, names).map_err(|e| Trouble { says: format!("The game's code cannot start: {e}"), ..Default::default() })?;
        let loaded = context.with(|ctx| {
            let loaded = load(&ctx, &shared, modules, classes, data, seed);
            match &loaded { Ok([_, tell, _]) => shared.tell_lost(&ctx, tell), Err(_) => { shared.lost.take(); } }
            loaded
        });
        let [step, tell_lost, look] = loaded?;
        Ok(Game { shared, words, endless: false, step, tell_lost, look, context, runtime })
    }

    /// One step, with the code of all clips and whatever waits for a promise.
    pub fn step(&mut self, input: Input) -> Vec<Out> {
        *self.shared.input.borrow_mut() = input;
        self.context.with(|ctx| {
            let Ok(step) = self.step.clone().restore(&ctx) else { return };
            loop {
                self.shared.begin();
                let Err(e) = step.call::<_, ()>(()).catch(&ctx) else { return };
                if self.shared.is_halted() { return }
                // A call was stopped, and the next one goes on behind it.
                if self.shared.stopped.get() { self.shared.stopped_at.replace(stack(&e)); continue }
                return self.shared.out.borrow_mut().push(Out::Trouble(trouble(&e, "")));
            }
        });
        for done in 0.. {
            if self.shared.is_halted() { break }
            if done == JOBS {
                if self.runtime.is_job_pending() && !std::mem::replace(&mut self.endless, true) {
                    let says = "Something waits for itself without end. Is there a loop that awaits nothing, or 0 seconds?".into();
                    self.shared.out.borrow_mut().push(Out::Trouble(Trouble { says, ..Default::default() }));
                }
                break
            }
            self.shared.begin();
            match self.runtime.execute_pending_job() {
                Ok(false) => break,
                Ok(true) => {}
                Err(job) => job.0.with(|ctx| {
                    let e = CaughtError::from_error(&ctx, rquickjs::Error::Exception);
                    let t = if self.shared.stopped.get() { self.shared.stopped_at.replace(stack(&e)); self.shared.late("", "") } else { trouble(&e, "") };
                    self.shared.out.borrow_mut().push(Out::Trouble(t));
                }),
            }
        }
        self.context.with(|ctx| self.shared.tell_lost(&ctx, &self.tell_lost));
        let mut out = self.shared.out.take();
        out.extend(self.shared.world.borrow_mut().sounds().into_iter().map(Out::Sound));
        out
    }

    /// The files of the sounds that the open scene may need: those named as plain text in the code, on a frame or on a
    /// button. To be asked before the first step, and when another scene has opened.
    pub fn soon(&mut self) -> Vec<String> { self.shared.world.borrow_mut().soon(&self.words) }

    /// The world, to draw it and to ask it. Let go of it before the next step.
    pub fn world(&mut self) -> RefMut<'_, World> { self.shared.world.borrow_mut() }

    /// The value that names lead to, from the scene on: an instance, then a number of it, a setting or a field of its
    /// class. Only text, numbers, yes or no, and null for nothing. Ask between two steps.
    pub fn look(&mut self, names: &[String]) -> Result<serde_json::Value, String> {
        #[derive(serde::Deserialize)]
        #[serde(untagged)]
        enum Found { Value { value: serde_json::Value }, None { error: String, missing: String, names: Vec<String> }, Error { error: String } }
        self.shared.begin();
        let text = self.context.with(|ctx| {
            let names = serde_json::json!(names).to_string();
            self.look.clone().restore(&ctx).and_then(|f| f.call::<_, String>((names,))).catch(&ctx).map_err(|e| if self.shared.stopped.get() { "This took too long.".into() } else { trouble(&e, "").says })
        })?;
        match serde_json::from_str(&text).map_err(|e| e.to_string())? {
            Found::Value { value } => Ok(value),
            Found::None { error, missing, names } => Err(error + &crate::words::hint(&missing, names.iter().map(String::as_str))),
            Found::Error { error } => Err(error),
        }
    }

    /// How long one call into the code may take before it is stopped: 2 seconds, if nothing else is set.
    pub fn set_limit(&mut self, limit: Duration) { self.shared.limit.set(limit); }

    /// The bytes that the code uses now, after what nobody needs was cleared away.
    pub fn memory(&self) -> usize { self.runtime.run_gc(); self.runtime.memory_usage().memory_used_size as usize }
}

fn stack(e: &CaughtError) -> String { if let CaughtError::Exception(e) = e { e.stack().unwrap_or_default() } else { String::new() } }

/// An error with its place. `path` is the file when it does not say one itself.
fn trouble(e: &CaughtError, path: &str) -> Trouble {
    let says = match e {
        CaughtError::Exception(e) => e.message().unwrap_or_default(),
        CaughtError::Value(v) => v.get::<Coerced<String>>().map(|s| s.0).unwrap_or_default(),
        CaughtError::Error(e) => e.to_string(),
    };
    let (path, line, column) = host::place(&stack(e)).unwrap_or((path.into(), 0, 0));
    Trouble { path, line, column, says }
}

/// The object that js/strobe.js works with.
fn host_object<'js>(ctx: &Ctx<'js>, shared: &Rc<Shared>, classes: Object<'js>, data: Option<serde_json::Value>, seed: Option<u32>) -> rquickjs::Result<Object<'js>> {
    let host = Object::new(ctx.clone())?;
    let s = shared.clone();
    host.set("num", Function::new(ctx.clone(), move |id: u32, prop: u32| host::num(&s.world.borrow(), id, prop))?)?;
    let s = shared.clone();
    host.set("setNum", Function::new(ctx.clone(), move |id: u32, prop: u32, to: f64| host::set_num(&mut s.world.borrow_mut(), id, prop, to))?)?;
    let s = shared.clone();
    host.set("ask", Function::new(ctx.clone(), move |text: String| host::ask(&mut s.world.borrow_mut(), &text))?)?;
    let s = shared.clone();
    host.set("search", Function::new(ctx.clone(), move |text: String, own: Option<Function<'js>>| match own {
        Some(own) => host::search(&s.world, &text, Some(&mut |[a, b, c, d, e]| own.call::<_, f64>((a, b, c, d, e)))),
        None => host::search(&s.world, &text, None),
    })?)?;
    let s = shared.clone();
    host.set("step", Function::new(ctx.clone(), move || {
        let (text, news) = host::step(&mut s.world.borrow_mut(), &s.input.take());
        s.out.borrow_mut().extend(news.into_iter().filter_map(|n| match n {
            News::Link(address) => Some(Out::Link(address)),
            News::Trouble(says) => Some(Out::Trouble(Trouble { says, ..Default::default() })),
            _ => None,
        }));
        text
    })?)?;
    let s = shared.clone();
    host.set("say", Function::new(ctx.clone(), move |kind: String, text: String, place: String| s.say(&kind, text, &place))?)?;
    let s = shared.clone();
    host.set("begin", Function::new(ctx.clone(), move || s.begin())?)?;
    let class_of: Function = ctx.eval::<Function, _>("(classes) => (file) => classes[file]")?.call((classes,))?;
    host.set("classOf", class_of)?;
    if let Some(data) = data { host.set("data", ctx.json_parse(data.to_string())?)?; }
    // As a u32 the engine would take a large one for a negative number.
    if let Some(seed) = seed { host.set("seed", f64::from(seed))?; }
    Ok(host)
}

/// The library, whose `api` is what "strobe" gives to a game.
fn library<'js>(ctx: &Ctx<'js>, host: Object<'js>) -> rquickjs::Result<Object<'js>> {
    ctx.eval::<Function, _>(AROUND)?.call::<_, ()>((host.get::<_, Function>("say")?,))?;
    let (library, done) = Module::declare(ctx.clone(), "strobe.js", host::LIBRARY)?.eval()?;
    done.finish::<()>()?;
    library.get::<_, Function>("strobe")?.call((host,))
}

/// Makes a module of what is in an object. It is put where only this module sees it, for the moment it takes.
fn module<'js>(ctx: &Ctx<'js>, name: &str, exports: Object<'js>) -> rquickjs::Result<()> {
    let mut names: Vec<String> = exports.keys::<String>().collect::<rquickjs::Result<_>>()?;
    let default = names.iter().position(|n| n == "default").map(|i| { names.remove(i); "export default globalThis.strobe.default;" });
    ctx.globals().set("strobe", exports)?;
    Module::evaluate(ctx.clone(), name, format!("export const {{ {} }} = globalThis.strobe; {}", names.join(", "), default.unwrap_or("")))?.finish::<()>()?;
    ctx.globals().remove("strobe")
}

/// Loads the library and the game's modules. Gives the library's `step`, `lost` and `look`.
fn load(ctx: &Ctx, shared: &Rc<Shared>, modules: Vec<(String, String)>, classes: BTreeMap<String, String>, data: Option<serde_json::Value>, seed: Option<u32>) -> Result<[Persistent<Function<'static>>; 3], Trouble> {
    let own = |e: CaughtError| Trouble { says: format!("The game's code cannot start: {}", trouble(&e, "").says), ..Default::default() };
    let known = Object::new(ctx.clone()).catch(ctx).map_err(own)?;
    let start = || -> rquickjs::Result<[Function; 3]> {
        let library = library(ctx, host_object(ctx, shared, known.clone(), data, seed)?)?;
        module(ctx, "strobe", library.get("api")?)?;
        Ok([library.get("step")?, library.get("lost")?, library.get("look")?])
    };
    let calls = start().catch(ctx).map_err(own)?;
    for (name, code) in modules {
        shared.begin();
        let file = format!("{name}.ts");
        let run = || -> rquickjs::Result<()> {
            let (module, done) = Module::declare(ctx.clone(), format!("strobe:{name}"), code.as_str())?.eval()?;
            done.finish::<()>()?;
            for (owner, _) in classes.iter().filter(|c| *c.1 == name) { known.set(owner.as_str(), module.get::<_, Value>("default")?)?; }
            Ok(())
        };
        run().catch(ctx).map_err(|e| {
            if shared.stopped.get() { shared.stopped_at.replace(stack(&e)); return shared.late("", &file) }
            trouble(&e, &file)
        })?;
    }
    Ok(calls.map(|f| Persistent::save(ctx, f)))
}

/// What a file of rule tests can import besides the project's files, and the names in it. js/test.js makes them.
pub const TEST_MODULES: &[(&str, &[&str])] = &[
    ("node:test", &["default", "test", "it", "describe", "before", "after", "beforeEach", "afterEach"]),
    ("node:assert/strict", ASSERT),
    ("node:assert", ASSERT),
    ("node:fs", &["readFileSync"]),
    ("strobe/test", &["near", "many"]),
];
const ASSERT: &[&str] = &["default", "ok", "equal", "notEqual", "deepEqual", "notDeepEqual", "strictEqual", "deepStrictEqual", "match", "doesNotMatch", "throws", "doesNotThrow", "rejects", "fail"];
/// How the name of a file with rule tests ends.
pub const TEST_END: &str = ".test.ts";

/// A test in a file. Its name begins with those of the `describe` around it.
#[derive(Clone, Debug, PartialEq)]
pub struct Found { pub name: String, pub line: u32, pub skip: bool, pub only: bool, pub limit: Option<Duration>,
    /// It is a `many`: a game that is played so many times, with the seeds from 1 on.
    pub games: Option<u32> }

/// Why a test or its file failed, and where. `from` is the test's own place when the error came from the game's code.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Fault { pub path: String, pub line: u32, pub from: Option<(String, u32)>, pub says: String, pub expected: Option<String>, pub came: Option<String> }

/// A file with rule tests, loaded into an engine of its own, without a scene. For each test it is loaded again.
pub struct Tests<'a> { shared: Rc<Shared>, file: &'a str,
    // The engine goes last: these lie in it.
    run: Persistent<Function<'static>>, tell: Persistent<Function<'static>>, list: Persistent<Function<'static>>, context: Context, runtime: Runtime }

/// The project's files, for code that has no scene.
struct NoScene(Box<dyn Files>);
impl Files for NoScene {
    fn scene(&mut self, _: &str) -> Result<Arc<Scene>, String> { Ok(Scene::new("").into()) }
    fn find(&mut self, _: &str, _: &str) -> Option<String> { None }
    fn library(&mut self, path: &str) -> &Library { self.0.library(path) }
    fn text(&mut self, path: &str) -> Result<String, String> { self.0.text(path) }
    fn tables(&mut self) -> Option<Vec<String>> { self.0.tables() }
    fn keep(&mut self, name: &str, text: Option<&str>) -> Result<(), String> { self.0.keep(name, text) }
    fn kept(&mut self, name: &str) -> Option<String> { self.0.kept(name) }
    fn kept_names(&mut self) -> Vec<String> { self.0.kept_names() }
}

/// What js/test.js says of an error.
#[derive(serde::Deserialize)]
struct Told { says: String, stack: String, expected: Option<String>, came: Option<String>, #[serde(default)] assertion: bool }

impl Told {
    /// `line` is that of the test in its file, or 0.
    fn fault(self, file: &str, line: u32) -> Fault {
        let first = host::place(&self.stack).map(|p| (p.0, p.1));
        let own = host::places(&self.stack).find(|p| p.0 == file).map(|p| p.1);
        let at = (file.to_owned(), own.unwrap_or(line));
        let ((path, line), from) = match first {
            Some(f) if !self.assertion && !f.0.ends_with(TEST_END) => (f, (at.1 > 0).then_some(at)),
            // In a helper, and behind an await nobody knows any more who called it.
            Some(f) if own.is_none() => if line == 0 { (f, None) } else { (at, Some(f)) },
            _ => (at, None),
        };
        Fault { path, line, from, says: self.says, expected: self.expected, came: self.came }
    }
}

fn seconds(limit: Duration) -> String { let s = limit.as_secs_f32(); format!("{s} second{}", if s == 1.0 { "" } else { "s" }) }

impl<'a> Tests<'a> {
    /// Loads `file` with the modules it needs, each after those it needs itself.
    pub fn load(files: Box<dyn Files>, modules: &[&(String, String)], file: &'a str, limit: Duration, halt: Halt) -> Result<Self, Fault> {
        let start = |says: String| Fault { path: file.into(), says: format!("The test cannot start: {says}"), ..Default::default() };
        let world = World::open(Box::new(NoScene(files)), "", 60).map_err(start)?;
        let shared = Rc::new(Shared::new(world, halt, limit));
        let names = modules.iter().map(|m| format!("strobe:{}", m.0)).chain(["strobe".into()]).chain(TEST_MODULES.iter().map(|m| m.0.into()));
        let (runtime, context) = engine(&shared, names).map_err(|e| start(e.to_string()))?;
        let calls = context.with(|ctx| {
            let begin = || -> rquickjs::Result<[Function; 3]> {
                let host = host_object(&ctx, &shared, Object::new(ctx.clone())?, None, Some(1))?;
                let s = shared.clone();
                host.set("text", Function::new(ctx.clone(), move |path: String| text(&mut *s.world.borrow_mut().files, &path))?)?;
                host.set("names", ctx.json_parse(serde_json::Value::from_iter(TEST_MODULES.iter().map(|(m, names)| (*m, *names))).to_string())?)?;
                let api: Object = library(&ctx, host.clone())?.get("api")?;
                let (js, done) = Module::declare(ctx.clone(), "test.js", TESTS)?.eval()?;
                done.finish::<()>()?;
                let tests: Object = js.get::<_, Function>("tests")?.call((host, api))?;
                for one in tests.get::<_, Object>("modules")?.props::<String, Object>() { let (name, exports) = one?; module(&ctx, &name, exports)?; }
                Ok([tests.get("run")?, tests.get("tell")?, tests.get("list")?])
            };
            let calls = begin().catch(&ctx).map_err(|e| start(trouble(&e, "").says))?;
            for (name, code) in modules {
                shared.begin();
                let run = || -> rquickjs::Result<()> {
                    let module = Module::declare(ctx.clone(), format!("strobe:{name}"), code.as_str())?;
                    let path = format!("{name}.ts");
                    if path.ends_with(TEST_END) { module.meta()?.set("url", format!("file:///{}", encoded(&path)))?; }
                    module.eval()?.1.finish::<()>()
                };
                run().catch(&ctx).map_err(|e| shared.fault(&ctx, &calls[1], &e, file, 0, &format!("{name}.ts")))?;
            }
            shared.lost_fault(&ctx, &calls[1], file, 0).map_or(Ok(()), Err)?;
            Ok(calls.map(|f| Persistent::save(&ctx, f)))
        });
        // What was kept of the engine has to go before it does.
        if calls.is_err() { shared.lost.take(); }
        let [run, tell, list] = calls?;
        Ok(Tests { shared, file, run, tell, list, context, runtime })
    }

    /// The tests in the order in which the file has them.
    pub fn list(&self) -> Result<Vec<Found>, String> {
        #[derive(serde::Deserialize)]
        struct One { name: String, stack: String, skip: bool, only: bool, timeout: Option<f64>, games: Option<u32> }
        let text = self.context.with(|ctx| self.list.clone().restore(&ctx).and_then(|f| f.call::<_, String>(())).catch(&ctx).map_err(|e| trouble(&e, "").says))?;
        let all: Vec<One> = serde_json::from_str(&text).map_err(|e| e.to_string())?;
        Ok(all.into_iter().map(|t| Found {
            line: host::places(&t.stack).find(|p| p.0 == self.file).map_or(0, |p| p.1),
            name: t.name, skip: t.skip, only: t.only, limit: t.timeout.map(|ms| Duration::from_secs_f64(ms / 1000.0)), games: t.games,
        }).collect())
    }

    /// Runs one of them, by its place in the list. It may take as long as `limit` says. Of a `many` it is the game with
    /// this seed. What the games before it printed is forgotten.
    pub fn run(&mut self, index: usize, test: &Found, seed: Option<u32>, limit: Duration) -> Result<(), Fault> {
        self.shared.limit.set(limit);
        self.shared.begin();
        if seed.is_some() {
            self.shared.out.borrow_mut().clear();
            // Each game begins with nothing saved, whichever were played before it.
            let files = &mut self.shared.world.borrow_mut().files;
            for name in files.kept_names() { let _ = files.keep(&name, None); }
        }
        let (file, line) = (self.file, test.line);
        let promise = self.context.with(|ctx| {
            let tell = self.tell.clone().restore(&ctx);
            let run = self.run.clone().restore(&ctx).and_then(|f| match seed {
                // As a u32 the engine would take a large one for a negative number.
                Some(seed) => f.call::<_, Promise>((index as u32, test.name.as_str(), f64::from(seed))),
                None => f.call((index as u32, test.name.as_str())),
            });
            run.map(|p| Persistent::save(&ctx, p)).catch(&ctx).map_err(|e| self.shared.fault_of(&ctx, tell.ok().as_ref(), &e, file, line))
        })?;
        // All that waits, also what the test itself does not wait for.
        loop {
            match self.runtime.execute_pending_job() {
                Ok(true) => {}
                Ok(false) => break,
                Err(job) => return Err(job.0.with(|ctx| {
                    drop(promise.clone().restore(&ctx));
                    self.shared.fault_of(&ctx, None, &CaughtError::from_error(&ctx, rquickjs::Error::Exception), file, line)
                })),
            }
        }
        self.context.with(|ctx| {
            let fault = |says: String| Fault { path: file.into(), line, says, ..Default::default() };
            let tell = self.tell.clone().restore(&ctx).map_err(|e| fault(e.to_string()))?;
            match promise.restore(&ctx).map_err(|e| fault(e.to_string()))?.result::<String>() {
                None => return Err(fault("The test waits for something that never comes.".into())),
                Some(Ok(says)) if says.is_empty() => {}
                Some(Ok(says)) => return Err(serde_json::from_str::<Told>(&says).map_or_else(|e| fault(e.to_string()), |t| t.fault(file, line))),
                Some(Err(e)) => return Err(fault(e.to_string())),
            }
            self.shared.lost_fault(&ctx, &tell, file, line).map_or(Ok(()), Err)
        })
    }

    /// What the code has printed, a line for each call.
    pub fn printed(&self) -> Vec<String> { self.shared.out.borrow().iter().filter_map(|o| if let Out::Line { at, .. } = o { Some(at.says.clone()) } else { None }).collect() }
}

impl Drop for Tests<'_> { fn drop(&mut self) { self.shared.lost.take(); } }

impl Shared {
    /// What to say of an error that ended the code of a test, with its place from js/test.js.
    fn fault_of<'js>(&self, ctx: &Ctx<'js>, tell: Option<&Function<'js>>, e: &CaughtError<'js>, file: &str, line: u32) -> Fault {
        if self.stopped.get() {
            return Told { says: format!("longer than {}. Is there a loop that never ends?", seconds(self.limit.get())), stack: stack(e), expected: None, came: None, assertion: false }.fault(file, line)
        }
        let error = match e { CaughtError::Exception(e) => Some(e.as_value().clone()), CaughtError::Value(v) => Some(v.clone()), CaughtError::Error(_) => None };
        let told = error.zip(tell).and_then(|(e, tell)| tell.call::<_, String>((e,)).catch(ctx).ok()).and_then(|t| serde_json::from_str(&t).ok());
        told.unwrap_or_else(|| Told { says: trouble(e, "").says, stack: stack(e), expected: None, came: None, assertion: false }).fault(file, line)
    }

    /// The same for a module that could not be loaded. `path` is its file.
    fn fault<'js>(&self, ctx: &Ctx<'js>, tell: &Function<'js>, e: &CaughtError<'js>, file: &str, line: u32, path: &str) -> Fault {
        let mut fault = self.fault_of(ctx, Some(tell), e, file, line);
        if !self.stopped.get() && matches!(e, CaughtError::Error(rquickjs::Error::WouldBlock)) { fault.says = "The file waits for something that never comes.".into(); }
        // "Could not find export 'x' in module 'strobe:logic/rules'"
        fault.says = fault.says.replace("strobe:", "");
        if fault.line == 0 { fault.path = path.into(); }
        fault
    }

    /// The first promise that failed while nobody caught it.
    fn lost_fault<'js>(&self, ctx: &Ctx<'js>, tell: &Function<'js>, file: &str, line: u32) -> Option<Fault> {
        let [_, error] = self.lost.take().into_iter().next()?;
        let text = error.restore(ctx).and_then(|e| tell.call::<_, String>((e,))).ok()?;
        Some(serde_json::from_str::<Told>(&text).ok()?.fault(file, line))
    }
}

/// The library of rule tests. It exports `tests(host, api)`.
const TESTS: &str = include_str!("../js/test.js");

/// Answers readFileSync: `{"ok":…}`, or `{"error":…}`, with "missing" when there is no such file.
fn text(files: &mut dyn Files, path: &str) -> String {
    match files.text(path) { Ok(t) => serde_json::json!({ "ok": t }), Err(e) => serde_json::json!({ "error": e, "missing": e.contains("could not be read") }) }.to_string()
}

/// A path as it stands in an address.
fn encoded(path: &str) -> String {
    path.bytes().map(|b| if b.is_ascii_alphanumeric() || b"-._~!$&'()*+,;=:@/".contains(&b) { char::from(b).to_string() } else { format!("%{b:02X}") }).collect()
}
