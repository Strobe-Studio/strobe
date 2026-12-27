# A wrong name is an error: types from the project
<!-- dangle: depends=527 -->

Read first: `AGENTS.md`, `docs/design/game-code.md`, `docs/design/library.md`, `.agents/skills/verify/SKILL.md`. Names and line positions below are from when this was written. Look at the code as it is now, and keep the behaviour described here when a name has moved.

## Goal

Strobe writes the types of every clip, instance, label, setting and scene, and `strobe check` finds a wrong name in the code before anything runs, with TypeScript's own compiler.

Files: new `crates/strobe-code/types/strobe.d.ts`, `crates/strobe-code/src/types.rs`, `src/checker.rs`, new `tests/types.rs`; `crates/strobe-cli/src/main.rs`; `crates/strobe-core/src/check.rs` and `project.rs` (template); the template skill `game-code` (there since 565), the template's `AGENTS.md` and `check-your-work`.

## The files

In the project, written by Strobe and never by hand:

| File | What |
|---|---|
| `.strobe/types/strobe.d.ts` | what `import … from "strobe"` offers; the same for all projects |
| `.strobe/types/project.d.ts` | this project's names |
| `.strobe/.gitignore` | has the line `types/` |
| `tsconfig.json` | in the top folder, once, when the first `.ts` file is there and none exists. So other editors understand the project too. A user's own is left alone |

```json
{ "compilerOptions": { "strict": true, "target": "es2022", "module": "esnext", "moduleResolution": "bundler", "lib": ["es2023"],
    "types": [], "noEmit": true, "erasableSyntaxOnly": true, "verbatimModuleSyntax": true, "allowImportingTsExtensions": true },
  "include": ["library", "scenes", "logic", ".strobe/types/*.d.ts"] }
```

No `dom` in `lib`: a game has no `document`, and a slip such as `name` or `event` is then an error. `check.rs`: `tsconfig.json` is allowed in the top folder.

They are written by `strobe check`, by `strobe play`, and in the window when a scene or clip was saved (560). Only when the text differs, so that nobody's editor wakes up for nothing.

## strobe.d.ts

By hand, with a doc comment for each thing, in plain words: these show while typing. It has everything of `game-code.md` that works by now; later plans add theirs in the same change. The heart of it, **tried with TypeScript 7.0.2**:

```ts
declare module "strobe" {
  export interface Clips {}                              // project.d.ts fills these
  export interface Scenes {}
  export type ClipName = keyof Clips;
  export interface AnyClip { x: number; y: number; /* … */ play(from?: string | number, how?: { once?: boolean; then?: string }): void; }
  type Own<N> = N extends keyof Clips ? Clips[N] : {};
  export const Clip: { new <N extends ClipName | "" = "">(): AnyClip & Own<N> };
  export type Clip = AnyClip;
  type OwnScene<N> = N extends keyof Scenes ? Scenes[N] : {};
  export const Scene: { new <N extends keyof Scenes | "" = "">(): AnyScene & OwnScene<N> };
  export type Scene = AnyScene;
}
```

`add` gives back the right class: `add<N extends ClipName>(name: N, set?: Place & { set?: Partial<SettingsOf<N>> }): ClassOf<N>`.

## project.d.ts

`pub fn project_types(project: &Project) -> String`:

```ts
// Written by Strobe from the scenes and clips. Do not change it: it is written anew.
import type Ball from "../../library/Ball";
import type { AnyClip } from "strobe";
declare module "strobe" {
  interface Clips {
    "Ball": { readonly scene: AnyScene; readonly eye: Clips["Eye"] & AnyClip; play(from?: "idle" | "squash" | number, how?: { once?: boolean; then?: "idle" | "squash" }): void };
    "Button": { label: string; color: string };
  }
  interface Scenes { "main": { readonly ball: Ball; readonly playButton: AnyClip & Clips["Button"] } }
  interface Classes { "Ball": Ball }
}
```

- **Named instances** by name: the class when the clip has a `.ts` with a default class, else `AnyClip & Clips["…"]`. Those that are on every frame are plain; those that come and go are `Ball | undefined`, so the code has to ask.
- **Settings** by type: text, color, picture, clip, sound: `string`; choice: a union of its values; number; yesno: `boolean`.
- **Labels:** if there are none, `play` takes only a number.
- **`scene`:** when a clip is used in exactly one scene, that scene's type, else `AnyScene`. **`parent`** in the same way.
- Shapes of kind `map` (920): `MapInstance`, if that type is there.
- `goto` of a scene: the union of scene names.
- Names that are no valid word in code get no property, only the comment `// "my ball" has a space, so code cannot reach it`.
- Two things whose types ask for each other in a circle (Ball's scene has a Ball) are fine for interfaces; test it.
- The order is always the same: by path.

## The compiler

`checker.rs`: TypeScript 7.0.2, one program without Node, from the package `@typescript/typescript-<system>` at registry.npmjs.org (Apache-2.0, about 10 MB). The names and sha512 sums are listed in nsh's `crates/nsh-cli/src/check.rs`; take the sums from the registry's own page for each package (`dist.integrity`) and compare.

- Where it is: `STROBE_TSC`, then Strobe's own cache folder (`dirs`-like: `XDG_CACHE_HOME`, `~/Library/Caches`, `LOCALAPPDATA`), then nsh's cache if the same version lies there. Missing: fetch it once with a line "Fetching TypeScript (10 MB, once)". The hash is checked before unpacking. The request holds nothing about the user or the project.
- No internet: "The types could not be checked: TypeScript is not here yet and there is no internet." This is a note, not a finding, and the exit code stays that of the rest.
- `pub fn check(project: &Project, tsc: &Path) -> Result<Vec<Wrong>, String>` runs `tsc -p . --pretty false` and reads `library/Ball.ts(12,9): error TS2551: …`. One run takes under 0.2 seconds. Add to the most frequent ones a plain sentence: TS2551 and TS2339 about a clip: "Ball has no bonce. Did you mean bounce?"; TS18048: "eye is not on every frame. Write this.eye?.stop()."

`strobe check` prints first what `strobe_code::program` finds, then the types. Only when the project has `.ts` files. `--no-types` leaves the second out. `strobe publish` does the same and stops at errors; `--anyway` goes on after type errors only.

## The skill game-code

`crates/strobe-core/template/.agents/skills/game-code/SKILL.md` is there since 565. Correct and complete it, at most 180 lines: where files go, one full example of a clip and of a scene, the tables of `game-code.md` in short, `press` and `calls` without code, the rules (no `Date`, no `setTimeout`, multiply by `dt`, no two files that import each other, values over scenes in `logic/`), and "run `strobe check` after every change". Add the row in `AGENTS.md`, and "Game code: beside its clip or scene, or in logic/".

## Tests (`tests/types.rs`)

- `project_types` of a project with every case above, compared with a text file.
- With the compiler (skipped with a printed line when it cannot be had): the project has no error; `this.scene.ball.bonce()`, `playButton.labl = "x"`, `play("sqash")`, `playButton.label = 3`, `goto("levle-2")`, `add("Bal")` give exactly one each, at the right line and column.
- Every export of `strobe.js` is in `strobe.d.ts` and the other way round: read `Object.keys(api)` and the members of `Clip.prototype` through QuickJS, and compare with the names found by `swc_ecma_parser` in the `.d.ts`.
- The example in the skill passes the check: the test takes its code blocks out and runs them.
- A second `strobe check` writes no file.

## Left out

Completion and marks in the window (560), types of tables (547), our own type checker, types for old browsers.

## When you are done

- Quick check while working: `cargo test -q -p strobe-code -p strobe-core`.
- Every test above exists and passes. Look at the pictures you made.
- Say plainly what you did not test. Do nothing from "Left out".

Done when: `scripts/test.sh`
