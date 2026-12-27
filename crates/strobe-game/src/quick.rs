//! A running game with its code, in QuickJS. All of it lives on the thread that opened it.
use crate::host;
use crate::input::Input;
use crate::world::{Files, News, World};
use rquickjs::loader::{BuiltinLoader, BuiltinResolver};
use rquickjs::{CatchResultExt, CaughtError, Coerced, Context, Ctx, Function, Module, Object, Persistent, Runtime, Value};
use std::cell::{Cell, RefCell, RefMut};
use std::collections::BTreeMap;
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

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
    /// A sound file's name without folder and ending.
    Sound { name: String, volume: f32 },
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

/// A running game with its code.
pub struct Game { shared: Rc<Shared>,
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
        let world = World::open(files, scene, step).map_err(|says| Trouble { path: scene.into(), says, ..Default::default() })?;
        let shared = Rc::new(Shared { world: world.into(), input: Default::default(), out: Default::default(), halt, limit: LIMIT.into(), since: None.into(), stopped: false.into(), stopped_at: Default::default(), lost: Default::default() });
        let engine = |e: rquickjs::Error| Trouble { says: format!("The game's code cannot start: {e}"), ..Default::default() };
        let runtime = Runtime::new().map_err(engine)?;
        runtime.set_memory_limit(MEMORY);
        runtime.set_max_stack_size(STACK);
        let clock = shared.clone();
        runtime.set_interrupt_handler(Some(Box::new(move || clock.is_over())));
        let failed = shared.clone();
        runtime.set_host_promise_rejection_tracker(Some(Box::new(move |ctx, promise, error, caught| failed.lose(&ctx, promise, error, caught))));
        // Every module is there before one that needs it, so nothing is ever left to load.
        let mut names = BuiltinResolver::default();
        names.add_module("strobe");
        for (name, _) in &modules { names.add_module(format!("strobe:{name}")); }
        runtime.set_loader(names, BuiltinLoader::default());
        let context = Context::full(&runtime).map_err(engine)?;
        let loaded = context.with(|ctx| {
            let loaded = load(&ctx, &shared, modules, classes, data, seed);
            match &loaded { Ok([_, tell, _]) => shared.tell_lost(&ctx, tell), Err(_) => { shared.lost.take(); } }
            loaded
        });
        let [step, tell_lost, look] = loaded?;
        Ok(Game { shared, endless: false, step, tell_lost, look, context, runtime })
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
        self.shared.out.take()
    }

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
    host.set("step", Function::new(ctx.clone(), move || {
        let (text, news) = host::step(&mut s.world.borrow_mut(), &s.input.take());
        s.out.borrow_mut().extend(news.into_iter().filter_map(|n| match n {
            News::Sound { name, volume } => Some(Out::Sound { name, volume }),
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

/// Loads the library and the game's modules. Gives the library's `step`, `lost` and `look`.
fn load(ctx: &Ctx, shared: &Rc<Shared>, modules: Vec<(String, String)>, classes: BTreeMap<String, String>, data: Option<serde_json::Value>, seed: Option<u32>) -> Result<[Persistent<Function<'static>>; 3], Trouble> {
    let own = |e: CaughtError| Trouble { says: format!("The game's code cannot start: {}", trouble(&e, "").says), ..Default::default() };
    let known = Object::new(ctx.clone()).catch(ctx).map_err(own)?;
    let start = || -> rquickjs::Result<[Function; 3]> {
        let host = host_object(ctx, shared, known.clone(), data, seed)?;
        ctx.eval::<Function, _>(AROUND)?.call::<_, ()>((host.get::<_, Function>("say")?,))?;
        let library = Module::declare(ctx.clone(), "strobe.js", host::LIBRARY)?;
        let (library, done) = library.eval()?;
        done.finish::<()>()?;
        let library: Object = library.get::<_, Function>("strobe")?.call((host,))?;
        // What "strobe" exports is put where only this module sees it, for the moment it takes.
        let api: Object = library.get("api")?;
        let names: Vec<String> = api.keys::<String>().collect::<rquickjs::Result<_>>()?;
        ctx.globals().set("strobe", api)?;
        Module::evaluate(ctx.clone(), "strobe", format!("export const {{ {} }} = globalThis.strobe;", names.join(", ")))?.finish::<()>()?;
        ctx.globals().remove("strobe")?;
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
