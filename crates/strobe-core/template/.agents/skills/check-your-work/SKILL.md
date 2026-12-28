---
name: check-your-work
description: Use before saying that any work in a Strobe project is done - runs strobe check, draws frames or a video, and looks at them.
---

# Checking your work

## 1. Run the check

```sh
strobe check
```

It prints one line for each thing that is wrong, such as `scenes/a.scene.yaml: uses audio/hit.wav, which does not exist`, and nothing when all is well. Fix what you caused. Tell the person about the rest.

## 2. Draw it and look

```sh
strobe render scenes/a.scene.yaml /tmp/a-13.png --from 13               # frame 13 as a picture
strobe render scenes/a.scene.yaml /tmp/a.mp4 --width 960                # the whole scene, with sound
strobe render scenes/a.scene.yaml /tmp/a.mp4 --from 25 --to 72          # a part of it
```

- Open the picture and look at it. A scene that loads can still look wrong.
- Look at every key you changed, one frame in the middle of each tween, and the last frame.
- Is it in the picture, the right way up, in front of what it should be in front of? Do the feet touch the ground? Did a turn go the long way round? Do the colours match `docs/art-style.md`?
- For movement, make a video, or five or six frames in a row if you cannot watch one.
- Give a picture or video a name outside the project. Only a finished film the person asked for goes in the top folder.

Both need a graphics card, and a video needs FFmpeg. A video of a scene with captions also gets an `.srt` file beside it. A message about a drawing while rendering means that drawing was left out.

## 3. Play it, if it has code

`strobe play --all` plays every script in `tests/` and says what failed, in which line. How to write one is in `.agents/skills/game-code/SKILL.md`.

## 4. Say what you did

Name the files you changed, what you looked at, and what you could not check. If `strobe` is not installed or could not draw, say so plainly; do not call the work checked.
