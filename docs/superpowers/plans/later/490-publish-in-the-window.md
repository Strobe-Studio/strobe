# Publishing from the window
<!-- dangle: depends=480 -->

Read first: `AGENTS.md`, `docs/design/publish.md`, `.agents/skills/verify/SKILL.md`. Names and line positions below are from when this was written. Look at the code as it is now, and keep the behaviour described here when a name has moved. Also read `docs/design/window.md` and `.agents/skills/nsh-window/SKILL.md`.

## Goal

**File > Publish** opens a page that makes the web page, the one file or the programs, shows the result and its size, and opens it. It uses `strobe-publish`, so the window and `strobe publish` always give the same.

Files: new `src/publish.tsx`; `src/studio.ts` or a small new `src/publishing.ts` for the calls, `src/commands.ts`, `src/tabs.ts` and `src/pages.tsx` (one more kind of tab); new `ext/strobe-native/src/publish.rs`, `ext/strobe-native/src/lib.rs`, `Cargo.toml`, `Cargo.lock`; `crates/strobe-core/src/project.rs` (nothing for settings: 062 writes them); `docs/design/window.md`; new `Publish.test.tsx`.

## The page

A tab called "Publish", with the icon of a paper plane drawn like the others in `src/icons.tsx`. One column, 640 wide at most, from top to bottom:

1. **Three cards** in a row, each with a drawing, a name and one line. Several can be chosen.
   - **Web page** "For your site or a games site."
   - **One file** "Opens with a double click."
   - **Programs** "Play offline." When chosen, three switches under it: Windows, Mac, Linux. This computer's own is on at first.
2. **Name**, **Starts with** (a list of the scenes), **Icon** (a PNG of the project, or none). These are `name`, `game.start` and `game.icon` of `strobe.yaml`.
3. **Publish**, the large button. Shortcut on this page: Ctrl+Enter. While it works: "Packing…", "Making the Windows program…", and **Cancel**.
4. **The result**, one row for each thing made: name, size, **Try it**, **Show in folder**. For the web page also **Copy the line for a site**, which copies the two lines of HTML.
5. Below, folded: **What takes the most room** (the ten largest files with bars), **Left out because nothing uses it**, and warnings in full, such as a large WAV.

An error is a sentence at the place of the result, with **Open** when it is about a file.

The last result is shown again when the page is opened later (read `published/`; keep nothing else).

Words: no "export", "build", "bundle", "artifact" or "target" anywhere.

## Calls

Publishing takes seconds, so it runs on its own thread. In `publish.rs`:

```rust
/// Starts it. "what" is JSON: {"to":["web","html","windows"],"zip":false}. One at a time.
pub fn publish(what: String) -> Result<(), String>
/// JSON: {"step":"Packing","of":3,"at":1,"done":[{"to","path","size"}],"report":{…}|null,"error":null}
pub fn published() -> String
pub fn cancel_publish()
```

Asked every 200 ms while it runs, in the way `studio.ts` looks for outside changes. If nsh lets a native module send events by now, use that. Cancel is looked at between steps and between files; what was finished stays, what was not is removed. In `strobe-publish` this is `pub struct Job { … }` with `fn run(&self, tell: impl Fn(&str) -> bool)`, which stops when `tell` answers false; the command line uses the same one and prints what it is told.

Before it starts: `saveAll()`. With something unsaved in conflict: "Something is not saved yet. Choose which version to keep first."

The page changes `strobe.yaml` with `Studio.set_setting(name, value, true)` (064), which keeps comments, order and what it does not know. A field set back to its default is taken out. `game.id` is written the first time something is published, so that a later change of the name does not lose people's saves. The menu entry's `outside` is `tool:publish` (069).

**Try it**: the web page needs a server, so a small one starts on `127.0.0.1`, port 0, for that folder only (about 60 lines with `std::net`; the small server crates are no longer looked after: GET only, names checked, `Content-Type` for html, js and strobe, `Cache-Control: no-store`). It ends with the project. Open the address or the file with nsh's `openUrl`, or `Application`'s way of opening a file that `src/files.tsx` uses. The program for this system is started as its own process; for another system Try it is not shown. In tests (`STROBE_HIDDEN`) nothing is opened outside: the call only notes what it would open and `published()` tells it.

The players: the packaged app must carry `players/`, `strobe.js` and `strobe-text.js`. Look at how `nsh package` adds files (`nsh package --help`, `nsh.json`), add them there, and say so in the README. If it cannot, say so in your report.

## Tests (`Publish.test.tsx`)

Run with `scripts/hidden.sh nsh test --target linux Publish.test.tsx`, on a copy of the example.

- File > Publish by its menu, and by the finder.
- Choose Web page and One file, change the name to "Bounce!", press Publish, wait for both rows. `scripts/test.sh` checks afterwards that `published/Bounce!.html` and `published/web/game.strobe` exist and `strobe.yaml` has the name and the id.
- Pressing Publish twice quickly starts it once. Cancel gives "Cancelled" and leaves no half files.
- A project whose start scene is broken: the sentence names the file, and Open opens it.
- Pictures before, during and after, at 1500 by 920 and 1000 by 640. Nothing is cut off, and the page looks calm: compare it with `docs/design/ui-mockup.html`.
- `cargo test`: publishing keeps comments and unknown names in `strobe.yaml`; the server refuses `/../strobe.yaml`.

## Left out

Uploading to a site, video, choosing another folder for the result, remembering the choice of cards.

## When you are done

- Quick check while working: `nsh check && scripts/hidden.sh nsh test --target linux Publish.test.tsx`.
- Every test above exists and passes. Look at the pictures you made.
- Say plainly what you did not test. Do nothing from "Left out".

Done when: `scripts/test.sh`
