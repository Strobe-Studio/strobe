---
name: settings
description: Use when reading or changing a setting of Strobe or of this project - the color and line of new drawings, the size and speed of new scenes, saving, playing, sound, export, or what makes pictures, video and sound.
---

# Settings

Settings lie in short YAML files. A later one wins, value by value: Strobe's default, then the person's own, then this project's, then what a scene says for itself.

| File | What is in it |
|---|---|
| `preferences.yaml` in the person's config folder | how Strobe looks, saves, plays and draws for this person, in every project |
| `strobe.yaml` in the project's folder | what goes with this project: its `name`, `drawing`, `scene` and `export` |

`strobe settings files` says where they are. Only `strobe.yaml` has to be there. What is left out has its default.

## Look first, then change

Do not guess a name. Look it up:

```sh
strobe settings                          # what is not the default, and where it is written
strobe settings list drawing             # all with this word in the name or explanation
strobe settings get drawing.width
strobe settings set drawing.width 6 --here    # for this project
strobe settings set drawing.width 6      # for this person, in every project
strobe settings unset drawing.width --here    # back to the person's own, or the default
```

- Change with the command. It keeps comments and order, and refuses what cannot be right.
- For the project, use `--here`. Change the person's own settings only when they asked for it.
- `scene.*` counts for new scenes only. A scene that is there keeps its size and speed in its own file.

## By hand

`strobe settings example preferences` prints a whole file with explanations. Write only the lines that differ:

```yaml
# Thick lines for this film
drawing:
  fill: "#ffd166"       # a color needs quotes: # begins a comment
  outline: none
  width: 6
scene:
  size: [1920, 1080]
```

- Two spaces for each level. No tabs, and no name twice.
- Quotes go round colors (`"#ffd166"`), versions (`"1.10"`, or it is the number 1.1) and words with a colon and a space (`"Part 2: the hill"`).
- Yes and no are `true` and `false`.

Then run `strobe settings check`. It names the file, the line and what is allowed. Work is done when it prints nothing.

## Models and keys

What makes pictures, video and sound for the person stands in their own `models.yaml`; `strobe settings example models` explains it. A project only names one of theirs: `strobe settings set models.image drawings --here`. Never put an address, a program or a key into a project.

- `strobe settings try models.image.drawings` sends one real request. It may cost something, so only when the person asked for it.
- Never ask for an API key. The person types `strobe settings set keys.example -` themselves, or uses the page Keys in Preferences.
