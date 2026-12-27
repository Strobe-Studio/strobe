# Agents, models and keys: their files and their page
<!-- dangle: depends=065 -->

Read first: `AGENTS.md`, `docs/design/settings.md` ("agents.yaml", "models.yaml", "keys.yaml"), `docs/design/agents.md`, `.agents/skills/nsh-window/SKILL.md`, `.agents/skills/verify/SKILL.md`. Names and line positions below are from when this was written. Look at the code as it is now, and keep the behaviour described here when a name has moved.

## Goal

A person writes down once which agents they have, what makes their pictures, video and sound, and their keys. **What works when this lands:** the three files with their checks, the page, `strobe settings` for all of it, finding out whether an agent's program is there, and trying a model behind a web address with one real request. **What does not work yet:** Strobe starts no agent (740), and programs and ComfyUI are only checked, not run (790).

Files: `crates/strobe-core/Cargo.toml`, `src/settings.rs`, new `src/keys.rs`, new `src/web.rs`, new `tests/web.rs`; `crates/strobe-cli/src/settings.rs`; `ext/strobe-native/src/lib.rs`; `src/preferences.tsx`, `src/settings.ts`; `Preferences.test.tsx`; the template's `settings` skill.

## The files

`SETTINGS` gets the names of `settings.md`: `agents.use`, `agents.*.run`, `.model`, `.keep`, `.env`; `models.<slot>.use` and the fields of an entry; `keys.*`. New kinds: `Command` (words, or a list), `Pairs` (names with words), `Free` (any value, for `send`), `Key`. In the project only `agents.use` and `models.<slot>` with a name as its value. Anything else of these in `strobe.yaml`: "strobe.yaml:7: an address does not belong in a project. Put it into your own models.yaml, and only its name here."

Checks that need more than one value: `use` names an entry that is there; an entry has one of `url`, `comfy`, `run`; `key` is a name in `keys.yaml` or the environment (a remark, not a mistake); `{words}` in `send` are known ones; `workflow` is a file that is there. An entry with a mistake is not used; the others are.

## Keys (`keys.rs`)

`pub fn key(name) -> Option<Secret>`. `Secret` shows `•••` in `Debug` and `Display`, is no `Serialize`, and gives its text only through `secret.for_sending()`. `Settings::get("keys.x")` answers "set, in keys.yaml", "set, in STROBE_KEY_X" or "not set". `pub fn hide(text) -> String` puts ••• in place of every known key of 6 letters or more; run every error, log line and answer of a service through it before it leaves `web.rs`.

`strobe settings set keys.example -` reads the key from the pipe or asks for it without showing it, so that it is not kept in the shell's history. A key given as an argument works, with a remark about that.

## A web address (`web.rs`)

With `ureq` 3 (MIT or Apache-2.0), blocking, on the caller's thread:

```rust
pub struct Ask { pub prompt: String, pub size: Option<[u32; 2]>, pub count: Option<u32>, pub seed: Option<u64>, pub seconds: Option<f64>, pub text: Option<String>, pub language: Option<String>, pub images: Vec<PathBuf> }
pub fn send(entry: &Web, ask: &Ask, into: &Path, tell: &dyn Fn(&str) -> bool) -> Result<Vec<PathBuf>, String>;   // tell answers false to stop
```

Do what "A web address" in `settings.md` says, field by field. Then: the kind of a file comes from its first bytes (PNG, JPEG, WEBP, GIF, MP4, WEBM, WAV, MP3, OGG, FLAC), not from its name or what the service says; an answer that is none of these is an error with its first 200 letters. 60 seconds to connect and answer, 10 minutes for `later`. At most 200 MB. The status 401 and 403: "The service refused the key \"example\"."; others: the status and the service's own words. Following an address in an answer: without the key and without `headers`, unless it has the same scheme, host and port as `url`.

790 uses this file as it is, so keep it free of slots and takes.

## The page

**Agents:** a row for each entry: name, its command, model, "Keep by itself", which is the usual one, Remove. **Add** offers the known ones and "Another command". The known ones are a list in `settings.rs` (name, command, the program to look for), the table in plan 740; check the commands against https://cdn.agentclientprotocol.com/registry/v1/latest/registry.json and say in the report what you found. **Is it there?** looks for the program on the PATH and says "Found: /usr/bin/opencode" or "opencode is not on this computer." It does not say that it works. Above the rows, one line: "Strobe does not start agents yet. Agents in a terminal can use it today."; 740 takes the line away.

**Models:** the eight slots, each with one line on what it is for, its entries, the usual one, **Add** (Web address, ComfyUI, Program). A web address is a form: address, model, key (a menu of names, and "New key…"), and folded: how to send, where the result is, later. **Try it** is there for a web address only: it sends "a red ball on a white ground" (for sound "a short knock", for voice the text "Hello"), and shows the picture, plays the sound or shows the error, with "Copy the answer" for finding out `result`. It says before the first time that this asks the service and may cost something. ComfyUI and a program say "Checked: the file is there." 790 adds their Try it.

**Keys:** names with "set" and where, Replace, Remove. The field for a key shows dots and is empty again after Enter.

`explained("models")` ends with three examples as comments, with `example.com`; no service is named.

## Tests

- `tests/web.rs` with a small server of `std::net` in the test: `{count}` arrives as a number, an unknown value is left out, a picture in a form and in JSON; the result as base64, as `data:` address, as an address on another port (**the key does not arrive there**), as body; `*` with 3; `later` with two rounds, a failure with its reason, Stop; an answer without `result` gives the sentence with the line to write; a service that sends the key back in its error: ••• is shown.
- **No key comes out:** set one, then search the output of every `strobe settings` command with and without `--json`, `Studio::settings()`, the messages, and all files of a project for it. The file's rights are 0600.
- The environment wins over the file. Checks: each one named above, with its line.
- `strobe.yaml` with `models: {image: drawings}` on a computer that has it and on one that does not.
- The page with a server of the test: add an address, a key, Try it, the picture is shown; and one that fails. `Is it there?` with a program made for the test. Pictures at both sizes.

## Left out

Starting agents, making things into takes, `strobe make`, ComfyUI and programs (740, 790), prices, picking a model by itself.

## When you are done

- Quick check while working: `cargo test -q -p strobe-core && scripts/hidden.sh nsh test --target linux Preferences.test.tsx`.
- Every test above exists and passes. Look at the pictures you made.
- Say plainly what you did not test. Do nothing from "Left out".

Done when: `scripts/test.sh`
