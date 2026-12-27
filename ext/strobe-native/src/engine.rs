//! A trial: scripts in an engine of their own, beside the one the window runs in.
use rquickjs::context::EvalOptions;
use rquickjs::{CatchResultExt, CaughtError, Coerced, Context, Ctx, Promise, Runtime, Value};
use std::cell::Cell;
use std::rc::Rc;
use std::thread;
use std::time::{Duration, Instant};

const MEMORY: usize = 256 * 1024 * 1024;
const LIMIT: Duration = Duration::from_millis(500);

/// Runs code on a thread and in a Runtime of its own, for half a second at most. Answers with its value as text.
/// Of a promise, that is what it resolves to.
pub fn try_it(code: &str) -> Result<String, String> { try_for(code, LIMIT) }

/// The same with another time limit.
pub fn try_for(code: &str, limit: Duration) -> Result<String, String> {
    let code = code.to_owned();
    thread::Builder::new()
        .name("strobe-engine".into())
        .spawn(move || run(&code, limit))
        .map_err(|e| format!("The script's thread did not start: {e}"))?
        .join()
        .unwrap_or_else(|_| Err("The script engine crashed.".into()))
}

/// Does it again and again, each time with a new Runtime. Answers with how often it went well.
pub fn many(rounds: u32) -> Result<String, String> {
    for round in 0..rounds {
        let answer = try_it(&format!("[{round}, 1].map((n) => n + 1).join()"))?;
        if answer != format!("{},2", round + 1) { return Err(format!("Round {round} answered {answer}.")) }
    }
    Ok(rounds.to_string())
}

fn run(code: &str, limit: Duration) -> Result<String, String> {
    let runtime = Runtime::new().map_err(|e| e.to_string())?;
    runtime.set_memory_limit(MEMORY);
    let stopped = Rc::new(Cell::new(false));
    let (end, stop) = (Instant::now() + limit, stopped.clone());
    runtime.set_interrupt_handler(Some(Box::new(move || {
        if Instant::now() >= end { stop.set(true); }
        stop.get()
    })));
    let context = Context::full(&runtime).map_err(|e| e.to_string())?;
    let answer = context.with(|ctx| evaluate(&ctx, code).catch(&ctx).map_err(says));
    if stopped.get() { return Err(format!("The script ran longer than {} seconds and was stopped.", limit.as_secs_f32())) }
    answer
}

fn evaluate(ctx: &Ctx, code: &str) -> rquickjs::Result<String> {
    let mut options = EvalOptions::default();
    options.filename = Some("script".into());
    let mut value: Value = ctx.eval_with_options(code, options)?;
    // finish() runs the waiting jobs until the promise is settled.
    if let Some(promise) = value.as_object().and_then(|o| o.as_promise()) { value = Promise::finish(promise)?; }
    Ok(value.get::<Coerced<String>>()?.0)
}

/// What went wrong, and where: the stack has lines like "at <eval> (script:2:7)".
fn says(error: CaughtError) -> String {
    match error {
        CaughtError::Exception(e) => format!("{}\n{}", e.message().unwrap_or_default(), e.stack().unwrap_or_default()).trim_end().to_string(),
        other => other.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn answers() { assert_eq!(try_it("1 + 1").unwrap(), "2"); }

    #[test]
    fn an_error_has_its_line() {
        let e = try_it("const a = 1;\n\nnothing.here;").unwrap_err();
        assert!(e.contains("nothing is not defined") && e.contains("script:3"), "{e}");
        let e = try_it("1;\nlet = = 2").unwrap_err();
        assert!(e.contains("script:2"), "{e}");
    }

    #[test]
    fn an_endless_script_ends() {
        for code in ["while (true) {}", "Promise.resolve().then(() => { while (true) {} })", "while (true) { try { while (true) {} } catch {} }"] {
            let start = Instant::now();
            let e = try_it(code).unwrap_err();
            assert!(e.contains("longer than 0.5 seconds"), "{e}");
            assert!((LIMIT..LIMIT * 6).contains(&start.elapsed()), "{:?}", start.elapsed());
        }
    }

    #[test]
    fn too_much_memory_is_an_error() {
        let e = try_for("const all = []; while (true) all.push(new Uint8Array(1 << 20).fill(1))", Duration::from_secs(20)).unwrap_err();
        assert!(e.contains("out of memory"), "{e}");
    }

    #[test]
    fn waiting_jobs_resolve_a_promise() {
        assert_eq!(try_it("(async () => { let n = 0; for (let i = 0; i < 5; i++) n += await i; return n; })()").unwrap(), "10");
        assert!(try_it("Promise.reject(new Error('no'))").unwrap_err().contains("no"));
        assert!(try_it("new Promise(() => {})").is_err());
    }

    #[test]
    fn two_at_once() {
        // Each says when it ran, by the same clock.
        const CODE: &str = "const start = Date.now(); while (Date.now() < start + 200); [start, Date.now()].join()";
        let both: Vec<_> = (0..2).map(|_| thread::spawn(|| try_it(CODE))).collect();
        let ran: Vec<Vec<u64>> = both.into_iter().map(|one| one.join().unwrap().unwrap().split(',').map(|t| t.parse().unwrap()).collect()).collect();
        assert!(ran[0][0] < ran[1][1] && ran[1][0] < ran[0][1], "one waited for the other: {ran:?}");
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn a_thousand_runtimes_leave_nothing_behind() {
        // Resident pages of this process. The other tests run beside this one, so it runs in a process of its own.
        fn pages() -> usize { std::fs::read_to_string("/proc/self/statm").unwrap().split(' ').nth(1).unwrap().parse().unwrap() }
        const ALONE: &str = "STROBE_TEST_ALONE";
        if std::env::var_os(ALONE).is_none() {
            let out = std::process::Command::new(std::env::current_exe().unwrap())
                .args(["--exact", "engine::tests::a_thousand_runtimes_leave_nothing_behind", "--nocapture"])
                .env(ALONE, "1").output().unwrap();
            let text = String::from_utf8_lossy(&out.stdout).into_owned() + &String::from_utf8_lossy(&out.stderr);
            assert!(out.status.success() && text.contains("1 passed"), "{text}");
            return;
        }
        many(100).unwrap();
        let before = pages();
        many(1000).unwrap();
        let grown = pages().saturating_sub(before);
        // 2 KB a Runtime would be 500 pages.
        assert!(grown < 500, "grew by {grown} pages");
    }
}
