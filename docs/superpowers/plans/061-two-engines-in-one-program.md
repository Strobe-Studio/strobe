# A trial: two script engines in one program
<!-- dangle: depends=060 -->

Read first: `AGENTS.md`, `.agents/skills/nsh-window/SKILL.md`, `.agents/skills/verify/SKILL.md`. Names and line positions below are from when this was written. Look at the code as it is now, and keep the behaviour described here when a name has moved.

## Goal

Find out whether a game's code can run inside Strobe's window. The window itself runs in `quickjs-jit`; a game needs a **Runtime of its own** of the same engine, on a thread of its own. Everything in "Play" rests on this. So: the smallest thing that proves it, or a clear no.

Files: `ext/strobe-native/Cargo.toml`, `Cargo.lock`, new `ext/strobe-native/src/engine.rs`, `src/lib.rs`; `src/studio.ts` (one line); new `Engine.test.tsx`.

## What to do

1. In `ext/strobe-native/Cargo.toml`:

   ```toml
   # nsh carries this engine too. Two builds of it in one program would clash, so this must be the
   # version nsh uses (Cargo.toml of nsh-js). They change together.
   rquickjs = { package = "quickjs-jit", version = "=0.15.3", default-features = false, features = ["std", "loader"] }
   ```

   Compare with `~/.cargo/registry/src/*/nsh-js-*/Cargo.toml` of the nsh that is in use. If that has another version, take that one. `cargo tree -i quickjs-jit` in `ext/strobe-native` must show **one** version. Do not use its JIT.
2. `engine.rs`: `pub fn try_it(code: &str) -> Result<String, String>` starts a thread, makes a `Runtime` and a `Context` there with a memory limit of 256 MB, an interrupt handler that stops after half a second, evaluates the code, and hands the result back as text. `pub fn many(rounds: u32) -> Result<String, String>` does it again and again, each with a new Runtime.
3. `Studio.tryEngine(code)` in the native module, for the test only for now; 550 takes it out.

## Tests

In Rust: `1 + 1`; an error with its line; `while (true) {}` ends; a promise that is resolved by running the waiting jobs; 1,000 Runtimes one after another, memory does not grow.

In `Engine.test.tsx`, inside the real window (`scripts/hidden.sh`):

- `tryEngine("1 + 1")` gives 2, before and after the window did something of its own.
- While a second thread runs a script for 2 seconds, the window still reacts to a press and draws.
- 200 rounds, then the window still works; closing it ends the program with exit code 0.
- Two Runtimes on two threads at once.

Then build the app as a program (`nsh build`, or what the skill says), start it through `scripts/hidden.sh` with `STROBE_TRY_ENGINE=1`, which prints the answer of `tryEngine`, and see that it runs there too: a release build can link differently.

## If it does not work

**Stop.** Do not try another version, another engine or a second process. Leave the tests that fail out of the gate, and write into the report: does it fail at linking, at the start or while running; which symbols are there twice; what `cargo tree` says. The person then decides. 500 and 551 do not need this and can go on; 515 and all after it cannot.

## Left out

Modules, TypeScript, the `Clip` class, drawing.

## When you are done

- Quick check while working: `scripts/hidden.sh nsh test --target linux Engine.test.tsx`.
- Every test above exists and passes. Look at the pictures you made.
- Say plainly what you did not test. Do nothing from "Left out".

Done when: `scripts/test.sh`
