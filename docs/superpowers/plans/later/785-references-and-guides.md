# References, and video as a guide under the drawing

<!-- dangle: depends=780 -->

> **Find out first:** how fast `ffmpeg` gives single frames of a 1080p video on this machine, near each other and far apart. The numbers decide how many frames are fetched ahead.

Carries out "References and video guides" of `docs/design/agents.md`.

**Goal:** drop in pictures, videos, sounds and links with a note on what to take from each; agents get only those that apply; a picture or video lies under the drawing in step with the timeline and is never exported.

Read first: `AGENTS.md`, `.agents/skills/verify/SKILL.md`, `docs/design/agents.md`, `.agents/skills/scene-format/SKILL.md`, plan 185's code (`mark: "reference"`, `Painter.finished`), `crates/strobe-cli/src/render.rs` (how `ffmpeg` is called today), `src/timeline.tsx`.

## Files

New `crates/strobe-core/src/references.rs`, `video.rs`; `crates/strobe-player/src/format.rs`, `paint.rs`, `art.rs`; `crates/strobe-core/src/editor.rs`, `check.rs`, `jobs.rs`; `crates/strobe-cli/src/tools.rs`; `src/references.tsx`, `src/timeline.tsx`, `src/properties.tsx`; tests; the template's `AGENTS.md` and `scenes` skill.

## The list

`references/references.json`:

```json
{ "strobe": 1, "references": [
  { "id": "real-ball", "src": "references/real-ball.mp4", "take": "timing", "note": "The squash at 0:02", "from": 1.5, "to": 3.0, "for": ["scenes/bounce.scene.json", "library/Ball.clip.json"] },
  { "id": "mood", "src": "https://example.com/film", "take": "mood" } ] }
```

- `take` is free text; the window suggests `colors, shapes, movement, timing, mood, sound, story`. `for` is a list of paths or paths with `#id`; left out: the whole project.
- `pub fn that_apply(p, path) -> Vec<Reference>`: those for the project, for the file, for clips it uses, and for its shot. The tool `references {path}` gives them with ready pictures: a picture as it is, a video as a sheet of 8 frames over `from` to `to` with their times. The brief of 780 and an agent's first message about a file use the same.
- Files in `references/` that are not on the list are found too and count for the project, without a note. `strobe check` reports entries without a file.

**The page:** `references.json` opens as a wall of plates: picture, note below, what to take and for what as small buttons. Drop files or a link anywhere on it. In the Properties of a scene or clip: a section **References** with the ones that apply, and **Add**.

## Guides in a scene

A guide is a shape on a layer with `"mark": "reference"` (plan 185: shown while editing, never in finished work). A picture is an ordinary `pixels` shape. New is the video:

```json
{"id":"shape-3","kind":"video","src":"references/real-ball.mp4","x":0,"y":0,"w":1280,"h":720,"from":1.5,"speed":1}
```

- Shown at scene frame `f` of a key that begins at `k`: the picture at `from + (f - k) / fps * speed` seconds. `speed` 0 holds it. Past the end: the last picture. Left out: `from` 0, `speed` 1. Everything else is as for `pixels`.
- This plan allows `video` **only on reference layers**; anywhere else `strobe check` and the editor say "A video that is part of the film comes later." Plan 860 lifts that.
- `mark` from 185 already keeps it out of `strobe render`; make sure that `strobe publish` leaves the video file out too.

**Getting the pictures.** `video.rs` in `strobe-core` (the player never reads videos): `ffprobe` gives size, length and rate; `ffmpeg -ss … -i … -frames:v 48 -vf scale=…` writes raw pictures to a pipe, on a thread, at most 960 wide. Kept in memory up to 256 MB, those near the playhead longest; and as JPEG under the user's cache folder, up to 2 GB, so the second time is quick. Ask for 1 second before and 2 after the playhead. A picture that is not ready yet: the nearest one there is, never a wait. `Library` gets `videos`: a small trait `fn at(&self, src, seconds) -> Option<Arc<Picture>>`, which the editor fills in.

Without `ffmpeg`: the guide shows a grey plate with "Videos need ffmpeg. Install it, then open this again."

**In the timeline:** Layer menu, **Guide layer…**, chooses a reference or a file (which is copied to `references/`). Its name is blue, with a small eye beside it that is remembered. Along its frames thin pictures of the video, one every 60 points. Dragging the row's block moves its key; dragging inside it with Alt changes `from`. Properties: From (seconds), Speed, Opacity (new guides get 50%), **Fit to the length** (sets `speed`). New guide layers go to the back and are locked.

Dropping a video on the stage asks nothing: it becomes a guide layer.

## Tests

1. The second for a frame, as a table with `from`, `speed` and keys.
2. A test video made with `ffmpeg -f lavfi -i testsrc` of 3 seconds: the picture at 1.0 and at 2.0 are the right ones (read a pixel of a known color; make a video whose color changes each second). Skip with a clear line when there is no `ffmpeg`.
3. `strobe render` and a published game: no guide in the picture, no video in the file.
4. `that_apply`: project, file, clip in it, shot.
5. Scrubbing quickly over 10 seconds of 1080p: the stage never waits longer than 20 ms. Playing at 24: at least 9 of 10 frames show their own picture on the second time round.
6. The window: drop a video, see it under a drawing, move it by a second. Pictures with `scripts/hidden.sh`.

## Left out

Finding poses in a video by a model, video in finished work (860), downloading from links, sound of the video.

Done when: `scripts/test.sh`
