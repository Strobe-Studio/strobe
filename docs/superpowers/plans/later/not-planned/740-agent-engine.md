# Start agents and talk to them

<!-- dangle: depends=730,066 -->

> **Put aside on 27 December 2026.** Strobe has no chat; people bring their own agent. Why, and when to take this up again: `docs/design/agents-inside.md`. No other plan may wait for this one. Written before 071 to 074 and the new 770: correct it against the code first.

Carries out "The protocols" of `docs/design/agents.md`: the client's half of ACP, with no window.

**Goal:** a crate that starts any agent that speaks ACP in its own copy of the project, sends messages, keeps what is said and done, and offers its change at the end.

Read first: `AGENTS.md`, `.agents/skills/verify/SKILL.md`, `docs/design/agents.md`, `crates/strobe-core/src/copies.rs` and `change.rs`, https://agentclientprotocol.com and https://docs.rs/agent-client-protocol. The crate's repository has a small client to look at: `src/yopo/src/lib.rs` in github.com/agentclientprotocol/rust-sdk.

## What to use

`agent-client-protocol = { version = "5", features = ["process"] }` (Apache-2.0, official). It needs no tokio: it runs on `async-process`; use `async-io` or `futures-lite` to wait. Version 1 of the protocol only. Do not turn on `unstable_protocol_v2`, and offer **no** file or terminal abilities in `initialize`: version 2 drops them.

## Files

New crate `crates/strobe-agents` (AGPL-3.0, depends on `strobe-core` and `strobe-code`): `lib.rs` (`Agents`), `run.rs` (one agent's thread), `talk.rs` (what was said), `known.rs` (how to start the known ones), `src/bin/fake-agent.rs` (for tests), `tests/agents.rs`. `crates/strobe-cli/src/main.rs`: `strobe agent`.

## From outside

All calls return at once; the work is on one thread for each agent.

```rust
impl Agents {
    pub fn open(home: Project) -> Agents;                    // also those from before
    pub fn start(&mut self, how: &Launch, task: &str, message: Message) -> Result<String, String>;   // its id
    pub fn send(&mut self, id: &str, message: Message) -> Result<(), String>;
    pub fn stop(&mut self, id: &str);                        // session/cancel; ends the program after 5 s
    pub fn answer(&mut self, id: &str, question: &str, option: Option<&str>);
    pub fn set(&mut self, id: &str, option: &str, value: &str);     // model, mode …
    pub fn keep(&mut self, id: &str, picks: &HashMap<String, Pick>) -> Result<Kept, String>;
    pub fn drop_change(&mut self, id: &str) -> Result<(), String>;
    pub fn remove(&mut self, id: &str, even_so: bool) -> Result<(), String>;
    pub fn since(&self, turn: u64) -> News;                  // what is new since that number
}
pub struct Message { pub text: String, pub about: Vec<About> }      // About: a file, a frame, an area, a picture
pub struct Launch { pub name: String, pub command: Vec<String>, pub env: Vec<(String, String)> }
pub enum State { Starting, Working, Asks, Done, Failed(String) }
```

`News { turn, agents: Vec<Short>, talk: Vec<(String, usize, Entry)> }`: the short state of all, and the entries that are new or changed. An `Entry` is one of `You`, `Says` (Markdown, grows while it comes), `Did { title, kind, state, files }`, `Plan`, `Asks { id, title, options }`, `Change { files, state }`, `Note`. Thoughts (`agent_thought_chunk`) are kept as `Did` with the kind `think`.

## Starting

1. `Work::start(home, id)`. The id is made from the task: `bounce-timing`, with a number if it is taken.
2. The command runs with the copy as its folder. Its stderr goes into `log.txt` in the work folder, at most 1 MB.
3. `initialize` with version 1, our name and version.
4. `session/new` with `cwd` (the copy, a full path) and one MCP server: `strobe mcp --project <copy> --home <project> --agent <id>`. `strobe` is looked for beside the running program, then in `STROBE_CLI`, then on the PATH.
5. The first message begins with a short part of our own: which project, that this is a copy and that the person keeps or drops the change, what file and frame were open, and that `AGENTS.md` is to be read.

An agent that wants a sign-in (`authMethods`, error -32000): state `Failed("Sign in first: run `…` in a terminal, then try again.")` with the method's own words if it has some.

**Known ones** (`known.rs`), offered only if their command is found on the PATH (for `npx` ones: the agent's own command and `npx`):

| Name | Command |
|---|---|
| Claude Code | `npx -y @agentclientprotocol/claude-agent-acp` |
| Codex | `npx -y @agentclientprotocol/codex-acp` |
| opencode | `opencode acp` |
| Gemini CLI | `gemini --acp` |
| Copilot CLI | `copilot --acp --stdio` |

The list is there since 066, in `settings.rs`: use it, do not keep a second one here. What the person has is `agents.yaml` (`docs/design/settings.md`): `Launch` is made from an entry, with `env` filled from `keys.rs`, `model` sent as the agent's config option if it offers one of that name, and `keep: itself` as "keep by itself". A new talk uses `agents.use`, the project's first. Put 066's line "Strobe does not start agents yet" away and add **Try it** on the page: starts the agent in an empty folder, `initialize` and `session/new`, and says its name and version or what went wrong; nothing is sent to it. `STROBE_AGENT` replaces the list, for tests. The entry `agent` in `TOOLS` (067) does start, send, stop, keep and drop for outside agents. Check the five commands against the registry (https://cdn.agentclientprotocol.com/registry/v1/latest/registry.json) before you write them down.

## Talking

- `session/prompt` takes text, pictures when `promptCapabilities.image` is there (else the picture's path in the text), and files as links. An area or a frame is sent as words and as a picture of it.
- Before each message but the first: `work.freshen()`, and a line about what happened: "You kept the change." or "They changed docs/story.md meanwhile."
- `session/request_permission`: the state is `Asks`; the answer goes back with the option's id, or `cancelled` on Stop. Strobe adds no questions of its own.
- Config options (model, mode) are passed through as they are.
- At the end of a turn: `work.change()`. If it is not empty, a `Change` entry. `refusal`, `max_tokens` and the like become a `Note` in plain words.
- **Tests after a change.** When the change holds code (`logic/`, `library/**/*.ts`, `scenes/*.ts`), something in `levels/`, `data/` or `tests/`, and the project has tests, `strobe_code::tests::run` (566) runs **in the agent's copy**, on a thread of its own with one processor left free, for at most 120 seconds. The entry is there at once and is told anew when the answer comes: `Change { files, state, tests: Option<Tests> }`, `enum Tests { Running, Passed(u32), Failed { count: u32, of: u32, says: String }, Stopped(String) }`; `says` is the short answer of the tool `test` (566). It informs only: the state stays `Done`, and `keep` never waits for it. A new message, Keep or Drop: a run that is still going is ended; what was found stays. The next message tells the agent nothing by itself. `pub fn send_failures(&mut self, id: &str)` sends `says` with the sentence "These tests failed after your change. Mend the game, not the tests, unless the rule was meant to change."
- An agent set to keep by itself: `keep` at once if nothing clashes.

**After a restart:** `talk.jsonl` in the work folder holds the entries, one a line, written as they are finished. The program starts again only at the next message: with `session/load` if `loadSession` is there (throw away the replayed entries), else a new session with a summary: the task, the last 20 entries.

At most 8 programs run at once; a ninth says so. When Strobe quits, all are ended, children too (a process group on Unix, a job on Windows).

## In the shell

`strobe agent "Make the squash flatter" --with opencode` prints what is said and done, then the change, and asks Keep or Drop; `--keep` does it without asking.

## The fake agent

Speaks real ACP and does what the message says: `say hello`, `write docs/a.md text`, `change scenes/x.scene.yaml {…}` (through the MCP server it was given), `ask`, `slow 3`, `crash`, `garbage`. Later plans test with it.

## Tests

1. Start, say, write, change; keep; the project has it; `take_back`.
2. Ask, answer, go on. Stop during `slow`: the state is `Done` within 6 seconds, no process is left.
3. `crash` and `garbage`: `Failed` with a sentence and the last lines of the log; the next message starts it again.
4. Two at once on one scene, both kept.
5. Open `Agents` anew: the talk is there, and a message goes on.
6. `since` gives each entry once, and a growing one again with its new length.
7. The fake agent changes a rule: `Running`, then `Failed` with the test's name; the person's project is untouched by the run; `send_failures` reaches it; it mends the rule: `Passed`. It changes a document only: no tests. `keep` while they run works.
8. By hand with one real agent, if one is installed. Say which, and what did not work.
9. `agents.yaml` with the fake agent and an `env` from a key: it arrives there, and is in no log, talk or answer.

## Left out

The window (750), comments, takes, agents on other computers, ACP 2.
