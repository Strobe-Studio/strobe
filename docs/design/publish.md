# Publishing

What plans 400 to 490 build. "Game" here also means an animation without code. Everything below was measured or tried in December 2026 where a number or "tried" is given.

## What comes out

| Choice | What you get | Needs |
|---|---|---|
| **Web page** | A folder: `index.html`, `strobe.js`, `game.strobe`. Put it on any web space, or zip it for a games site. | A web server |
| **One file** | `My game.html`. Opens with a double click, from a stick or an e-mail. | Nothing |
| **Windows, Mac, Linux** | A program that plays offline. Made on any computer, for all three. | Nothing |
| **game.strobe** | The game alone, for a page that has `strobe.js` already. | A player |

Video stays `strobe render`.

All of them hold the same `game.strobe` and a ready-built player. Nothing is compiled when a user publishes.

## game.strobe

One file, like a SWF: scenes, clips, art, pictures, sounds, fonts, tables, maps and code.

```
6 bytes   STROBE
2 bytes   format version, little-endian: 1
4 bytes   length of the index, little-endian
          the index: JSON, packed with deflate (no zlib header)
          the parts, one after another
```

```json
{ "game": { "name": "First bounce", "id": "first-bounce", "start": "scenes/first-bounce.scene.json",
            "size": [1280, 720], "background": "#fde7c3", "step": 60 },
  "needs": ["code"],
  "ready": 1,
  "parts": [ { "size": 5120, "raw": 20480 }, { "size": 44144 } ],
  "files": [ ["scenes/first-bounce.scene.json", 0, 0, 2211], ["audio/bounce.wav", 1, 0, 44144] ] }
```

- A file is `[name, part, start, length]`. A part with `raw` is packed with deflate, and `raw` is its size unpacked. A part without it is stored as it is: sounds and pictures are packed already.
- **The order is the order of need.** The index says where everything is before anything else has arrived. The first `ready` parts are enough to begin.
- Files keep the form they have in the project: scene JSON, SVG, PNG, MP3. The player reads them with the same code as the editor, so there is one reader to keep working, not two. Drawings are packed together, 64 KB or more at a time, because that is smaller than each alone.
- TypeScript is turned into JavaScript when the game is packed. Types and comments are not in the file.
- Documents, references, boards, takes and unused files are left out. Publishing lists what it left out.

**The promise.** A `game.strobe` made today plays in every later player. Three things keep it:

1. The scene files inside carry their own version too, and the reader converts old ones.
2. The repository holds one small game of every format version that was ever released, in `crates/strobe-pack/tests/old/`. They are never changed or removed. A test opens and draws each one.
3. A newer game in an older player is not guessed at. `needs` names what the player must be able to do; one it does not know gives "This game was made with a newer Strobe. It needs a newer player."

## The web player

```html
<script src="strobe.js" async></script>
<strobe-player src="game.strobe"></strobe-player>
```

- `strobe.js` is the whole player in one file. The WebAssembly is inside it, packed, so there is no second address to get wrong and no rule about other websites in the way.
- **Sites that strip unknown tags:** any element with `data-strobe="game.strobe"` becomes a player too, and so does a link that ends in `.strobe`. A site that strips scripts can only show a page from somewhere else: publishing also gives the `<iframe>` line for that.
- **Drawing is WebGL 2, and only that.** Every browser since 2021 has it, those with WebGPU too, and flat triangles gain nothing from WebGPU. Measured: the player's engine alone is 148 KB (packed, as downloaded); with WebGPU drawing through `wgpu` 371 KB, and 1,027 KB with the WebGL fallback that other browsers would still need. The shaders are written once, in WGSL, and translated when the player is built. A browser without WebGL 2 shows the first picture and says why.
- **Size is a rule, not a hope.** A test fails when `strobe.js` grows by more than 3 % over the number written in the repository, or over its limit. Growing is allowed; doing so without noticing is not.
- **Two players, chosen by the game.** Laying out text takes about 609 KB, four times the engine.

  | | Without text layout | With it |
  |---|---|---|
  | Engine, packed | 148 KB | about 760 KB |
  | Songs (355) | 53 to 60 KB | the same |
  | Game code (525), a guess | 25 to 45 KB | the same |
  | Limit | 450,000 bytes | 1,000,000 bytes |

  Publishing takes the larger one only when some text must be laid out while the game runs: it shows a value such as `{score}` or a button's `{label}`, or its box depends on the instance. Text that never changes is laid out when publishing, by the same code, and comes as outlines, so it looks exactly the same and needs no font. The maker never chooses; the output says which was taken and why. Programs always carry the larger one.
- **Starting early.** The first picture shows as soon as the ready parts are there. Sound and art that come later join in. A sound on the timeline that arrives late starts at the right place in its middle, so it stays in step. One that should be heard within the first second is waited for, but never longer than 3 seconds after the tap.
- **Sound needs a tap.** Browsers allow no sound before one. A game or film with sound shows its first picture and a play button; the tap starts both. One without sound starts by itself when it is on the screen.
- **Out of sight, it stops.** A hidden tab or a player scrolled away uses no power.
- Browsers without a mouse, keyboard or perfect sight: captions can be turned on, and buttons are real buttons to a screen reader.

## The single .html

Browsers treat a page opened by double click as a stranger to every other file, itself included. Tried in Chromium 159 on a `file://` page:

| Works | Does not |
|---|---|
| WebAssembly from bytes in the page | `fetch` of a file beside it |
| Code from a `blob:` address, also when one imports another | `<script type="module" src>` and imports from files |
| WebGL 2, unpacking, saving in `localStorage` and IndexedDB | Audio worklets from a `blob:` address |

So the page holds the player and the game as text (base64), and plays sound without worklets. It is about a third larger than the parts, since text holds less per byte: The Ultimate Showdown is 6.2 MB as `game.strobe` and about 8.6 MB as one page. Firefox and Safari follow the same rules on paper and have to be tried by hand before a release.

Saved games on a `file://` page share one drawer in some browsers, so every key starts with the game's `id`.

## Programs

- **Ready-built players** for five systems ship with Strobe: Windows x64, Mac Apple silicon and Intel, Linux x64 and arm64. Each is the same Rust player with a window, graphics card, sound and gamepad.
- Publishing copies the player and adds the game. No Rust, no compiler, no internet.
- **Windows and Linux:** the game is written behind the program's last byte, and 16 bytes more at the very end say where it begins. Systems ignore what follows a program. On Windows the icon and name are changed first.
- **Mac:** nothing may be added behind a signed program, so the result is a `.app` with the game in `Contents/Resources`, signed again without a name (ad hoc). Apple silicon does not start a program without that.
- **What people will see.** Windows SmartScreen warns about programs from unknown makers. A Mac refuses at first, and the user has to allow it in System Settings. Only a paid certificate changes that, and it is the maker's own. Publishing says this in one sentence. If the maker has a certificate, they sign the result as usual.
- A Mac program is packed as `.zip` with its permissions, or it would not start after being made on Windows.
- Saves go to the user's data folder, under the game's `id`.

## In Strobe

**File > Publish** opens a page, not a dialog. Three large choices (Web page, One file, Programs), the scene to start with, name and icon. **Publish** writes to `published/` in the project and shows the size, what takes the most room, and what was left out. **Try it** opens the result. The same from the shell: `strobe publish <folder> --to web|html|windows|mac|linux|strobe`.

`published/` is hidden from Files, from `strobe check` and from agents' copies.

Settings live in `strobe.yaml` (`docs/design/settings.md`), and only what differs from the default is written. The packed game carries what it needs of them in its own index, never the YAML:

```yaml
strobe: 1
name: First bounce
game:
  start: scenes/title.scene.json
  id: first-bounce
  step: 60
  icon: library/icon.png
```

`start` left out: the scene called `main`, `title`, or the first by name. `id` left out: made from the name. It should never change once people have saves.

## What is where

| Crate | Licence | Job |
|---|---|---|
| `strobe-pack` | Apache-2.0 | Reads and writes `game.strobe`. Knows nothing about drawing. |
| `strobe-web` | Apache-2.0 | The WebAssembly and `js/`, from which `strobe.js` is built. |
| `strobe-desktop` | Apache-2.0 | The ready-built program. |
| `strobe-publish` | AGPL-3.0 | Collects a project's files, and makes pages and programs. Used by the command line and the window. |

The editing half of `strobe-map` is only for the editor. No player carries it.

## Measured

The Ultimate Showdown, 5,196 frames, 911 drawings: 16.2 MB as project text, 4.9 MB packed, plus 1.3 MB of music. In WebAssembly it is read in 0.4 seconds, and a frame at 1920 wide takes 0.25 ms on average, 3.4 ms for the slowest hundredth, 24 ms for the worst (drawings cut for the first time).

## Left out

Phones and app stores, updating a program by itself, signing with a certificate, protecting a game from being opened, ads and counting visitors.
