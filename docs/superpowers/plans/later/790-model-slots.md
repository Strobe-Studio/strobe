# Slots for models that make pictures, video, sound and music

<!-- dangle: depends=785 -->

> **Find out first:** run one real program for `image` and one for `cutout` by hand with the request below (rembg, MIT, is small enough for `cutout`; ComfyUI for `image` if there is one on this machine). If a field is missing for real use, add it before the format is fixed.

Carries out "Models" of `docs/design/agents.md`.

**Goal:** `strobe make image "a red rubber ball, flat colors"` runs whatever the user has put into that slot, on this computer or elsewhere, and delivers takes. No company is named, and no model comes with Strobe.

Read first: `AGENTS.md`, `.agents/skills/verify/SKILL.md`, `docs/design/agents.md`, `crates/strobe-core/src/takes.rs`, `references.rs`, `crates/strobe-cli/src/tools.rs`.

## Files

New `crates/strobe-core/src/slots.rs`, `comfy.rs`, `tests/slots.rs`; `crates/strobe-core/Cargo.toml` (`ureq` 3, MIT or Apache-2.0, if it is not there; `base64`); `crates/strobe-cli/src/tools.rs`; `ext/strobe-native/src/lib.rs`; new `src/models.tsx`; the template's skill `making-with-models`; tests.

## The slots

`image`, `cutout`, `between`, `video`, `sound`, `music`, `voice`, `lipsync`. Set up per computer in `<config folder>/strobe/models.json`, never in a project:

```json
{ "strobe": 1, "slots": {
  "cutout": [ { "name": "On this computer", "run": ["/home/me/tools/cutout.py"] } ],
  "image": [ { "name": "Drawings", "comfy": "http://127.0.0.1:8188", "workflow": "flat-drawing.json",
               "fill": { "prompt": "6.text", "width": "5.width", "height": "5.height", "seed": "3.seed", "images": ["12.image"] } } ] } }
```

The first in a list is used unless one is named. A program that needs a key takes it from its own settings or the environment; Strobe does not ask for keys and does not store them.

## A program

Started in an empty folder with `request.json` in it, and the path of that file as its last argument:

```json
{ "strobe": 1, "slot": "image", "prompt": "a red rubber ball, flat colors", "size": [1024, 1024], "count": 4, "seed": 7,
  "images": [ { "path": "/…/ball.png", "as": "reference", "note": "colors" } ], "out": "/…/out" }
```

| Slot | Also in the request | Delivers |
|---|---|---|
| `image` | `size`, `count`, `clear` (see-through ground) | PNG |
| `cutout` | one image or a list of frames; `parts`: names, or left out for the main figure | PNG with see-through ground, for parts `<name>.png` of the same size |
| `between` | images `first` and `last`, `frames` | `0001.png` … |
| `video` | `size`, `seconds`, `fps`, images `first`, `last`, `reference`, a video `guide` | MP4 |
| `sound`, `music` | `seconds`, `loop`; an audio `like` | WAV, OGG, MP3; `music` also MID |
| `voice` | `text`, `who`, `language` | WAV |
| `lipsync` | an audio, `text` | `mouth.json`, see 820 |

Every line on stdout that is JSON is news: `{"done":0.4,"says":"Step 12 of 30"}`. Everything else goes to the log. Exit code 0 and files in `out` are a success; `out/result.json` may name a title, model and seed for each file. Otherwise the last lines of stderr are the message. Stop ends the program and its children.

## ComfyUI

Over HTTP only, nothing of it is copied or shipped: pictures with `POST /upload/image`; the workflow, saved by the user in API form, with the values of `fill` put in (`"6.text"` is input `text` of node 6), with `POST /prompt`; then ask `GET /history/{id}` every second; fetch results with `GET /view`. Workflow files lie beside `models.json`. A missing node or input is an error that names it.

## make

```sh
strobe make image "a red rubber ball" --for library/Ball.clip.json --size 512x512 --count 4 --like references/ball.png
strobe make cutout library/hero.png --parts head,body,arm-left
strobe make --list
```

- Each result is a take `for` what was named (or `library/<name from the prompt>.png`), with prompt, model, seed and references. `--out folder` writes plain files instead.
- `--again <take>` uses its request, with what is given changed.
- As the tool `make` over MCP it answers at once with a number when it takes longer than 20 seconds; `make {job}` then says how far it is. At most two at once per slot, others wait.
- An empty slot: "No model for images on this computer. Add one under Agents, Models." In a project with agents, the skill says what to do then: draw it as vector shapes.

## In the window

Menu Agents, **Models…**: a page with the eight slots as rows, what each is for in one line, what is in it, **Add**: a program (choose a file, name it) or ComfyUI (address, workflow; then a list of its nodes' inputs to connect each value by menu). **Try it** makes one small thing and shows it or the error with its log. A running `make` shows as a button in the agents' row with its progress.

In the Library's Add menu: **Make with a model…**: slot, words, references that apply (ticked), count. Results open in the takes page (775).

## Tests

1. A small shell script as a program: success, news, failure with a sentence, Stop (no process left), a file of the wrong kind.
2. A small HTTP server in the test that answers as ComfyUI does: the workflow it receives has the values in the right places; pictures come back; a missing node.
3. `make --again` repeats the request with a new seed.
4. `models.json` with an unknown slot or field: a sentence, and the other slots work.
5. Nothing of `models.json` gets into the project: search the copy of the project for the program's path after a run.
6. The page, with one filled slot, with `scripts/hidden.sh`.

## Left out

Shipping or downloading models, prices, choosing the best model by itself.

Done when: `scripts/test.sh`
