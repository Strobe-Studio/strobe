# The same commands over MCP

<!-- dangle: depends=700 -->

Carries out "MCP" in `docs/design/agents.md`.

**Goal:** `strobe mcp` is an MCP server on stdin and stdout, so Claude Code, Codex, opencode and every other MCP client can use Strobe's tools, and see pictures.

Read first: `AGENTS.md`, `.agents/skills/verify/SKILL.md`, `docs/design/agents.md`, `crates/strobe-cli/src/tools.rs`, and the crate's own pages: https://docs.rs/rmcp and https://modelcontextprotocol.io/specification/2026-07-28.

## What to use

`rmcp = { version = "3", features = ["server", "transport-io"] }` (Apache-2.0, the official crate) and `tokio` with `rt`, `io-std`, `macros`. It answers clients of the version 2026-07-28, which has no opening handshake, and of 2025-11-25 and before, which have one. Do not write the protocol by hand.

The crate's macros make one tool out of one function. We have a list already, so implement `ServerHandler` by hand with `get_info`, `list_tools` and `call_tool`, filled from `tools::TOOLS`. A tool added to that list later is then there by itself.

## Files

`crates/strobe-cli/Cargo.toml`, new `crates/strobe-cli/src/mcp.rs`, `src/main.rs`, new `crates/strobe-cli/tests/mcp.rs`, `crates/strobe-core/template/.mcp.json` and `opencode.json` (see below), `crates/strobe-core/src/project.rs` (`GUIDES`), the template's `AGENTS.md`, `README.md`.

## Behaviour

```sh
strobe mcp                                   # the project around the current folder
strobe mcp --project /path                   # that one
strobe mcp --project /copy --home /path --agent bounce-timing     # how Strobe starts it for its own agents
```

- Tool names: `strobe_project`, `strobe_look` and so on; `about` is the description; the schema is `input()`. In a fixed order.
- Marks: `readOnlyHint` for tools that do not change anything (`changes: false`), `openWorldHint: false` for all.
- `text` is a text block. Each picture is an image block (PNG, base64) of at most 1568 pixels on the longer side; larger ones are made smaller before sending. `data` is `structuredContent`.
- Something the agent can fix, such as a wrong id, is a tool result with `isError: true` and our sentence. Only an unknown tool or a broken request is a protocol error.
- The instructions sent with the server's info, at most 8 lines: what Strobe is, start with `strobe_project`, read `AGENTS.md`, use `strobe_change` for scenes and ordinary editing for text, look at `strobe_picture` before saying it is done, and run `strobe_test` after changing code, a level or a table.
- Work runs in `spawn_blocking`, one call at a time for each file. A panic becomes an error result; the server lives on.
- **Nothing but the protocol goes to stdout.** Search `tools.rs` and `render.rs` for `println!` and turn what is reached from tools into `text` or `eprintln!`.
- The graphics card is opened at the first picture, not at the start, so the server starts in under 100 ms.

## So that agents find it

New projects get, from the template:

`.mcp.json` (Claude Code reads this):

```json
{ "mcpServers": { "strobe": { "command": "strobe", "args": ["mcp"] } } }
```

`opencode.json`:

```json
{ "$schema": "https://opencode.ai/config.json", "mcp": { "strobe": { "type": "local", "command": ["strobe", "mcp"], "enabled": true } } }
```

Codex keeps its servers in the user's own settings, so `AGENTS.md` in the template says: `codex mcp add strobe -- strobe mcp`. These three were written from memory: check each against that tool's current documentation before you use it, and say in your report where you looked. Names that start with a dot are skipped by `strobe check` already; make sure `misplaced` does not complain about `opencode.json`.

Add both files to `GUIDES` and update the copy in `examples/first-bounce` (`crates/strobe-core/tests/examples.rs` says how).

## Tests

`crates/strobe-cli/tests/mcp.rs` starts the real program with `env!("CARGO_BIN_EXE_strobe")` in a copy of the example:

1. With `rmcp`'s client (dev-dependency, features `client` and `transport-child-process`), once with the old handshake and once in `Discover` mode: the tools are listed, each has a description under 400 characters and a schema of type object.
2. `strobe_look` gives the text `strobe look` gives. `strobe_test` passes on the example, and with a test that fails gives its file and line; a failed test is an ordinary result, not `isError`.
3. `strobe_change` changes the file; a wrong id gives `isError` and leaves it.
4. `strobe_picture` gives a PNG that opens and is no larger than asked.
5. Twenty calls at once all come back, and stdout holds only lines that are JSON.
6. Closing stdin ends the program within a second.

By hand, if they are installed: `npx @modelcontextprotocol/inspector --cli strobe mcp --method tools/list`, and one question to an agent in the example project: "What happens on frame 13?" Say in the report which you tried and which not.

## Left out

HTTP, resources and prompts of MCP, tasks, a running window that answers for the server: the files are what they share.

Done when: `cargo test -q -p strobe-cli` and `scripts/test.sh`
