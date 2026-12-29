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

Something went wrong with a file? `strobe history <file>` has the versions before. Put back only what you changed yourself, unless the person asks.

## 2. Draw it and look

```sh
strobe picture scenes/a.scene.yaml --frames 13                          # frame 13. It says where the picture is
strobe picture scenes/a.scene.yaml --frames 11-16 --width 480           # six frames in one picture, with their numbers
strobe picture scenes/a.scene.yaml --frames 1,12,24 --out /tmp/a.png    # these three, into a file you name
strobe render scenes/a.scene.yaml /tmp/a.mp4 --width 960                # the whole scene, with sound
strobe render scenes/a.scene.yaml /tmp/a.mp4 --from 25 --to 72          # a part of it
```

- Open the picture and look at it. A scene that loads can still look wrong.
- Look at every key you changed, one frame in the middle of each tween, and the last frame.
- `strobe look scenes/a.scene.yaml --frame 13` tells in words what is on a frame: every shape with its place, size and colors.
- Is it in the picture, the right way up, in front of what it should be in front of? Do the feet touch the ground? Did a turn go the long way round? Do the colors match `docs/art-style.md`?
- For movement, take six to nine frames in one picture with `--frames`, or make a video if you can watch one.
- Give a picture or video a name outside the project. Only a finished film the person asked for goes in the top folder.

All of these need a graphics card, and a video needs FFmpeg. A video of a scene with captions also gets an `.srt` file beside it. A message about a drawing while rendering means that drawing was left out.

## 3. Look at the open window, if it helps

When the person has Strobe open, you can see what they see, and show them something:

```sh
strobe window                                            # the open files, the frame, what is selected and playing
strobe window open scenes/a.scene.yaml
strobe window frame 13
strobe window picture --of window --out /tmp/window.png  # without --of window, the stage as it is, also what is not saved yet
```

They may be working there, so change what they look at only when it helps them. Strobe is not open? Go on without it: everything else works the same.

## 4. Test it, if it has code

`strobe test` runs the check, the rule tests and every play script in `tests/`, and says what failed, in which line. What to test and how to write it is in `.agents/skills/game-testing/SKILL.md`.

## 5. Say what you did

Name the files you changed, what you looked at, and what you could not check. If `strobe` is not installed or could not draw, say so plainly; do not call the work checked.
