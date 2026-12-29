# Settings

Every setting lies in a short YAML file that people and agents can edit. The Preferences page, `strobe settings` and MCP change the same files. Plans 062 to 066 build this; every later plan that brings a feature adds its own settings to the one list.

## What is a setting and what is not

| Kept as | What |
|---|---|
| YAML | settings: yours and the project's. And **everything people or agents write or draw**: scenes, clips, boards, maps, songs, layered sounds, play scripts, text styles, what lies beside a sound, brushes, references, rules |
| JSON | only what programs exchange: commands, answers with `--json`, takes, and what is inside a finished game |
| CSV | tables |
| Markdown | documents |

### Scenes, clips and boards

They are YAML too (056 to 058), so that there is one format to learn, with room for comments. It was tried first:

| | JSON | YAML |
|---|---|---|
| The example scene, in tokens | 1,156 as written now, 895 without `.0` | 1,049 |
| Reading a scene of 650 KB | 5 to 9 ms | 35 ms more |
| Six scenes and clips written by a small model, one try each | all load | all load |

So the reason is not size, speed or fewer mistakes.

- Layers and keys are lists, **each shape is one line** in `{ }`, a shape that holds others is written over several. Colours need quotes, since `#` begins a comment. An empty list is `[]`. The whole form is in plan 057.
- Old `.scene.json` and `.clip.json` files work for good and are saved as they were. `strobe to-yaml` changes a project over, its old `.play.json` scripts too: those are still played, but `strobe check` says once that they are YAML now.
- `strobe-player` reads JSON only. `strobe-core` turns YAML into JSON with each value on its old line, so mistakes name the right one.
- **Plans written before this show shapes as JSON.** That is what the reader gets, and JSON in `{ }` is also YAML; the files themselves have the form of 057.

### YAML files that are part of the work

- **One reader:** `yaml.rs` in `strobe-core` (062). It gives a `serde_json::Value`. The crates that go into games (`strobe-map`, `-sound`, `-player`) know no YAML: their types are made from such a value (`Map::from_value`, `Tuning::from_value`), and give it back.
- **A mistake has a line.** A crate that knows no YAML names the place as a path (`layers`, `ground`, `rows`); `strobe-core` makes the line of it with `yaml::line`: "levels/hill.map.yaml:14 Ground, row 3 has 9 tiles, but the map is 8 wide."
- **Saving changes only what changed,** through `yaml::set`, so comments and order stay. A new file is written whole, in block form, with short lists and entries on one line.
- **Packing (410):** the same path in the pack, but as compact JSON.
- **For small agents:** no quotes needed in ordinary use, rows and longer text as a `|` block, few levels, and an example in the skill that a test reads.
- An old JSON text is also YAML, so nothing breaks when somebody writes JSON into such a file.

A published game holds no YAML. `strobe-player`, `-gpu`, `-sound`, `-game`, `-map` and `-table` never read these files: what a game needs of `strobe.yaml` is packed as before (410).

## The files

| File | What is in it |
|---|---|
| `preferences.yaml` | text size, saving, playing, sound, stage, drawing, new scenes, export, your own agent |
| `grids.yaml` | named grids, snapping, rulers, guides. Comes with grids (132, 134) |
| `layouts.yaml` | named layouts |
| `shortcuts.yaml` | only the keys you changed |
| `models.yaml` | what makes pictures, video, sound, music, voices, cut-outs, in-betweens, lip sync |
| `keys.yaml` | API keys, and nothing else |
| `strobe.yaml` in the project's folder | what goes with the project |

Yours lie in the config folder: `STROBE_CONFIG`, else `$XDG_CONFIG_HOME/strobe`, else `~/.config/strobe` (on a Mac too), on Windows `%APPDATA%\strobe`. No file has to be there.

What Strobe only remembers is not a setting and lies in the state folder: `STROBE_STATE`, else `$XDG_STATE_HOME/strobe`, else `~/.local/state/strobe`, on Windows `%LOCALAPPDATA%\strobe`. There: `window.yaml` (last project, place of the window, the layout as it is now) and `projects/<name>-<number>.yaml` for each project (tabs, open folders, loop, export folder).

The versions before of each project's files (`strobe history`) are neither. They lie in the data folder: `STROBE_HISTORY`, else `$XDG_DATA_HOME/strobe/history`, else `~/.local/share/strobe/history`, on a Mac `~/Library/Application Support/strobe/history`, on Windows `%APPDATA%\strobe\history`.

## The names of settings

A setting has one name everywhere: in the list, the page, the shell and MCP. For `preferences.yaml` and `strobe.yaml` it is the path in the file: `drawing.width`. For the other files the file comes first: `layouts.Drawing.width` is `Drawing: { width: … }` in `layouts.yaml`. A part with a dot or a space stands in quotes: `grids."Pixel 16".size`.

### Now

| Name | Default | Allowed | Where |
|---|---|---|---|
| `look.text` | 14 | 10 to 28 | yours |
| `saving.after` | 0.8 | 0.2 to 60 seconds | yours |
| `playback.loop` | true | true, false | yours |
| `playback.captions` | true | true, false | yours |
| `sound.on` | true | true, false | yours |
| `outside.window` | true | true, false | yours |
| `history.on` | true | true, false | yours |
| `history.days` | 30 | 1 to 3650 days | yours |
| `history.room` | 2 | 0.1 to 1000 GB for one project | yours |
| `stage.around` | "#17181c" | a color | yours |
| `drawing.fill` | "#3b82f6" | a color or none | both |
| `drawing.outline` | none | a color or none | both |
| `drawing.width` | 4 | 0 to 200 | both |
| `drawing.opacity` | 1 | 0 to 1 | both |
| `scene.size` | [1280, 720] | two whole numbers, 1 to 8192 | both |
| `scene.speed` | 24 | 1 to 120 frames a second | both |
| `scene.length` | 48 | 1 to 100000 frames | both |
| `export.width` | 1920 | 16 to 7680 | both |
| `agent.run` | nothing: the button asks | a command, such as `claude` | yours |
| `agent.terminal` | the computer's own terminal | the terminal's command with `{folder}` and `{run}`, such as `foot -D {folder} {run}` | yours |
| `layouts.*.panel` | right | right, left, hidden | yours |
| `layouts.*.width` | 276 | 200 to 480 | yours |
| `layouts.*.show` | files | files, properties, both | yours |
| `layouts.*.share` | 0.45 | 0.2 to 0.8, the files' part of the height with both | yours |
| `layouts.*.split` | none | 0.2 to 0.8, the left side's part of the width, or none | yours |
| `layouts.*.footer` | true | true, false | yours |
| `models.<slot>.use` | the first | the name of an entry; in a project `models.<slot>` itself | both |
| `models.<slot>.<name>.*` | | see "models.yaml" | yours |
| `keys.*` | none | a key in one line, never shown | yours |
| `shortcuts.*` | what the command comes with | keys, a list of at most 3, or none | yours |
| `name` | the folder's name | words | project |

In `agent.*` a word with spaces stands in quotes: `"/home/me/my tools/agent" --continue`. `{run}` is a word of its own there.

`scene.*` counts for new scenes only. Colors have quotes, because `#` begins a comment in YAML.

### With later plans

`grids.*`, `grid` (132) and snapping (134); `game.start`, `game.id`, `game.step`, `game.icon`, `game.bundle`, `lang` (410, 480, 460); `try` (990). A language for the window and a light look have no plan yet. **A setting enters the list only when it does something.**

## Which one wins

Strobe's default, then yours, then the project's, then what the open scene says for itself. The later one wins, value by value: a project that sets `drawing.width` leaves your `drawing.fill` alone. A scene keeps its size, speed and grid in its own file, so it travels with the drawing.

A setting "where: yours" in `strobe.yaml`, or the other way round, does nothing and is told as a mistake. **A project never says what to run, where to send something, or which key to use:** it only names one of your models, such as `models.image: drawings`. Is there none of that name on this computer, yours is used and Strobe says so.

## strobe.yaml

```yaml
strobe: 1
name: First bounce
scene:
  size: [1280, 720]
  speed: 24
grid: Isometric 64 x 32       # a name from grids.yaml (132)
models:
  image: drawings
game:                         # 410
  start: scenes/title.scene.yaml
```

Only `strobe` has to be there. A folder with `strobe.json` is changed over once when it is opened, by the window or the command: the new file is written, read back and compared, and only then the old one goes.

## layouts.yaml

```yaml
Drawing: { panel: right, width: 276, show: both, share: 0.45, split: none, footer: true }
Night:
  panel: left                 # right, left or hidden
  width: 320                  # 200 to 480
  show: files                 # files, properties or both
  split: 0.6                  # the left side's part of the width, 0.2 to 0.8, or none
```

Drawing, Code and Directing come with Strobe and can be overwritten. Dragging a border changes only what is remembered; **Save this layout** writes here. What a layout leaves out has the default above. The three that come with Strobe are in `NAMED`, beside `SETTINGS`.

## shortcuts.yaml

```yaml
play: space
split: ctrl+shift+d
export-mp4: none              # no key
redo: [ctrl+shift+z, ctrl+y]
```

The names are the commands of the window, listed in `crates/strobe-core/src/window.json`: `strobe settings list shortcuts` shows them (069 builds `strobe commands` on it). `ctrl`, `shift`, `alt`, then one key; `ctrl` is Cmd on a Mac. `+` is called `plus`, and `-` `minus`. Function keys are refused.

## models.yaml

Slots: `image`, `video`, `sound`, `music`, `voice`, `cutout`, `between`, `lipsync`. In each, `use` names the usual one; left out, the first. An entry has exactly one of `url`, `comfy` and `run`.

```yaml
image:
  use: drawings
  drawings:
    url: https://api.example.com/v1/images
    model: some-image-model
    key: example
    send:
      model: "{model}"
      prompt: "{prompt}"
      n: "{count}"
      size: "{width}x{height}"
    result: data.*.b64_json
  at-home:
    comfy: http://127.0.0.1:8188
    workflow: flat-drawing.json          # beside this file
    fill: { prompt: 6.text, width: 5.width, height: 5.height, seed: 3.seed, images: [12.image] }
cutout:
  mine:
    run: [/home/me/tools/cutout.py]
```

### A web address

| Field | Meaning | Left out |
|---|---|---|
| `url` | where to send | |
| `model`, `key` | the model's name; the name of a key in `keys.yaml` | none |
| `headers` | lines sent along | `Authorization: Bearer {key}` when there is a key |
| `as` | `json`, or `form` for fields and files | json |
| `send` | what is sent, at any depth | `model` and `prompt` |
| `result` | where the result lies in the answer: names and numbers with dots, `*` for every one in a list; or `body`, the answer itself is the file | body, unless the answer is JSON |
| `later` | for a service that answers with a number first | |

- In `send`, `url` and `headers`: `{prompt}`, `{model}`, `{key}`, `{width}`, `{height}`, `{count}`, `{seed}`, `{seconds}`, `{text}`, `{language}`, `{image}` (the first one; `{image:2}`). A value that is nothing but one of them keeps its kind, so `"{count}"` is the number 4. A field whose value is not known in this request is left out. A picture is a file in a form, and base64 in JSON; `{image:url}` makes it a `data:` address.
- What stands at `result` may be base64, a `data:` address, or an address to fetch from. **The key goes only to the host in `url`**, never to another one that an answer names.
- JSON without `result`: Strobe says what the answer holds, so that the line can be written: "The answer has data, a list of 1, with b64_json (text). Add result: data.*.b64_json".

```yaml
video:
  clips:
    url: https://api.example.com/v1/videos
    key: example
    send: { prompt: "{prompt}", seconds: "{seconds}" }
    later:
      id: id                             # where the number lies in the first answer
      ask: https://api.example.com/v1/videos/{id}
      done: status = finished            # one place in the answer, and its value
      failed: status = failed
      why: error.message
      every: 5                           # seconds
    result: output.url
```

An entry with a mistake is not used, and the others are. A key that is not there yet is only a remark. `strobe settings try models.image.drawings`, or **Try it** on the page, sends one real request and shows the files, or the error with the answer.

## keys.yaml

```yaml
example: the-key-itself
```

- A name and a key, nothing else. The environment wins: `STROBE_KEY_EXAMPLE` for `example` (capital letters, everything else becomes `_`).
- The file is written with the rights 0600. **No door shows a key:** the page, `strobe settings` and MCP say "set, in keys.yaml", "set, in STROBE_KEY_EXAMPLE" or "not set". Setting and removing works everywhere.
- `strobe settings set keys.example -` asks for the key without showing it, or takes it from the pipe, so that it stands in no shell's history.
- Before a message, a log line or an answer from a service is shown, every known key in it is replaced by •••.

## How the files behave

- **Only what you changed is written.** Setting a value to its default still writes it, because you may want it to win over a later default; **put back** takes the line out. `strobe settings example preferences` prints the whole list with explanations.
- **Comments, order, empty lines and names Strobe does not know stay,** letter for letter. Every change is read back before it is saved; if it does not say what was meant, nothing is written.
- **An edit from outside counts within a second.** A file is taken when it looked the same twice, 100 ms apart, because some editors empty a file before they fill it.
- **A mistake never stops Strobe.** A file that is not YAML: the last good values stay (after a restart, the defaults), and Strobe does not write to it until it is mended. A single wrong value: only that one falls back. Strobe says file, line and what is allowed: `preferences.yaml:4: drawing.width is "wide". It takes a number from 0 to 200.`
- An unknown name is told with the nearest known one, and kept.
- A link to a file elsewhere (dotfiles kept in a repository) stays a link: the file behind it is written.

### Traps of YAML, and what counts here

Written plainly, `no`, `yes`, `on`, `off` are words; only `true` and `false` are yes and no, but where a setting takes yes or no, those words are understood and told to be written as true or false. `010` and `1e3` are words, not 8 and 1000. `1.10` is the number 1.1: a version or a name like it needs quotes. `a: b`, ` #` and a colon at the end need quotes. Strobe puts quotes round all of these when it writes. Marks (`&`, `*`, `!`, `<<`), a second `---`, tabs and a name used twice are mistakes, with the line.

## Adding a setting or a command

One entry in one list each, and nothing else:

- **A setting:** `SETTINGS` in `crates/strobe-core/src/settings.rs`: name, one sentence, kind, default, where, part of the page. The file, the check, the shell, MCP, the printed list and the page follow from it.
- **A command on a drawing:** `Command` in `editor.rs` and its line in `EXAMPLES` (067).
- **Any other command:** `TOOLS` in `crates/strobe-cli/src/tools.rs` (067). The shell, its help, completions and MCP follow from it. How it speaks: `command-line.md`.
- **A menu entry:** `COMMANDS` in `src/commands.ts`, and its copy in `window.json`, which `bin/test` asks for, with `outside`: which command does the same without a window (069). A test fails when it is missing.
