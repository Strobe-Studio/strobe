# The code page: completion, marks, and going to a name
<!-- dangle: depends=555 -->

Read first: `AGENTS.md`, `docs/design/game-code.md`, `docs/design/library.md`, `.agents/skills/verify/SKILL.md`. Names and line positions below are from when this was written. Look at the code as it is now, and keep the behaviour described here when a name has moved. Also `docs/design/window.md` and `.agents/skills/nsh-window/SKILL.md`.

## Goal

Writing TypeScript in Strobe helps as a good editor does: names of clips, instances, settings and labels while typing, wrong names marked at once, what a thing is on hover, and Ctrl+click to where it is written.

Files: new `crates/strobe-code/src/server.rs`, `Cargo.toml`; `ext/strobe-native/src/lib.rs`, new `src/code.rs`; new `src/code.tsx` (the `Code` component out of `src/pages.tsx`), `src/pages.tsx`, new `src/language.ts`; `docs/design/window.md`; new `crates/strobe-code/tests/server.rs`, new `Code.test.tsx`.

## The language server

TypeScript 7 answers editors itself: `tsc --lsp --stdio` (tried with 7.0.2). It is the program from 530. `server.rs`: one for the open project, begun when the first code page opens, ended with the project.

```rust
pub struct Server { /* child, writer, waiting answers */ }
impl Server {
    pub fn open(tsc: &Path, folder: &Path) -> Result<Server, String>;   // initialize, initialized
    pub fn text(&self, path: &str, text: &str);                         // didOpen, then didChange with the whole text
    pub fn close(&self, path: &str);
    pub fn ask(&self, kind: Ask, path: &str, line: u32, column: u32) -> u64;
    pub fn answers(&self) -> Vec<Answer>;                               // those that came since the last call
}
pub enum Ask { Complete, Resolve(Value), Hover, Definition, Signature }
```

- Messages are JSON with a `Content-Length` line before. Write this by hand with `serde_json` (about 200 lines); no crate. Read on a thread of its own.
- Positions count from 0, columns in UTF-16 units; ask for that in `initialize` (`general.positionEncodings: ["utf-16"]`). nsh's `Editor` counts in the same way, so nothing is turned over.
- Marks: the server may send them by itself (`textDocument/publishDiagnostics`) or wait to be asked (`textDocument/diagnostic`). Look at what it says in its `capabilities` and do both.
- Requests that come `workspace/configuration` and the like get a polite `null`.
- It dies: start it once more; the second time within a minute: "Help while writing stopped." with **Start again**.
- It must not stay behind when Strobe ends or crashes: it ends when its input closes; test that.
- After a scene or clip was saved, `project.d.ts` is written anew (530) and the server is told (`workspace/didChangeWatchedFiles`).
- No TypeScript here and no internet: the page works as a plain editor with 510's findings, and one quiet line says so.

## The page

nsh's `Editor` has what is needed (`.nsh/types/nsh/base.d.ts`): `onCompletionRequest` with `presentCompletions(id, items)`, `diagnostics`, `onHover`, `onDefinitionRequest`, `definitionLink`. Its items have the shape of a language server's.

- **Completion:** ask on typing and on `.`, `"`, `/` and Ctrl+Space. Late answers for an older `id` are dropped. Keep the server's order by `sortText`; put first what comes from the project's own clips: instances, settings, labels. At most 200 items. Documentation is asked for when an item stands selected for 100 ms. `additionalTextEdits` (an import that is added) go along.
- **Marks** 300 ms after the last letter, from two sources: 510's `strip` and import rules, then the types. The same place told by both: only ours. Under the text a row at the bottom: "2 to fix" with next and previous.
- **Hover:** the type in the code font, then the text from the `.d.ts` as short Markdown. Marks at the place come first.
- **Ctrl+click, Ctrl+Enter is taken, so also "Go to where it is written" in the right-click menu:** a `.ts` file opens at the place. A name of an instance, setting or label lies in `project.d.ts`: there open the **scene or clip** instead, with that shape selected. Put a comment with file and id behind each line of `project.d.ts` (`// scenes/main.scene.json#shape-7`) and read it. Something of Strobe's own opens `strobe.d.ts`, to read only.
- **Signature** of the function one is in: a line above the cursor.
- **Colours** are those the editor has for TypeScript. Tab width 2. Ctrl+/ for a comment, if the editor does it by itself.
- `openAt(path, line, column)` from 550 puts the cursor there and marks the line for a second.
- Beside the file's name: a small button to the clip or scene it belongs to, and from there back.
- `.js` and `.json` stay as they are now.

`src/language.ts` holds the talk with the native module: `code_text`, `code_ask`, `code_answers`, asked each 30 ms while something is awaited and each 300 ms otherwise, only while a code page can be seen. If nsh lets the module tell the window by itself, use that.

## Tests

- `tests/server.rs` with the real compiler (skipped with a line when it is not there): completion after `this.scene.` has `ball`; after `this.play("` it has the labels; `bonce` is marked at its line and column; hover; definition; an umlaut and an emoji before the place; the server ends when its input closes.
- With a made-up server (a small Rust program among the tests): answers in the wrong order, one that is cut in two pieces, one that dies.
- `Code.test.tsx`: type `this.scene.ba`, Enter gives `ball`; a wrong setting gets a mark and "1 to fix"; rename an instance in the scene, and the mark comes in the open code page; Ctrl+click on `playButton` opens the scene with it selected.
- Pictures of the list, a mark and the hover card, at both sizes.
- From a letter to the list: write down the time. Under 100 ms is the aim.

## Left out

Renaming everywhere, putting code in order by itself, help from an agent while writing, stopping at a line, languages other than TypeScript.

## When you are done

- Quick check while working: `cargo test -q -p strobe-code --test server && scripts/hidden.sh nsh test --target linux Code.test.tsx`.
- Every test above exists and passes. Look at the pictures you made.
- Say plainly what you did not test. Do nothing from "Left out".

Done when: `scripts/test.sh`
