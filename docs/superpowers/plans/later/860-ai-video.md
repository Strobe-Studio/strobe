# Video as a background, and video cut into sprite frames

<!-- dangle: depends=840 -->

> **Find out first:** (a) How does a video get into a finished web game? Compare the browser's own `<video>` drawn as a texture with a row of pictures, in size and in how well it keeps step; and see what the native player can do without `ffmpeg`. (b) Cut a walking figure out of 48 frames with the `cutout` slot (rembg or BiRefNet, both MIT): does the edge flicker? If it does, try SAM 2 (Apache-2.0), which follows a figure through a video.

Carries out "AI video" of `docs/design/directed-animation.md`.

**Goal:** a video, made by a model or filmed, plays in a scene as part of the work, or becomes a clip with a few clean frames.

Read first: `AGENTS.md`, `.agents/skills/verify/SKILL.md`, `docs/design/directed-animation.md`, `docs/design/publish.md`, plan 785's code (`kind: "video"`, `video.rs`), `crates/strobe-core/src/slots.rs`, plan 680's code (sheets).

## Files

`crates/strobe-player/src/format.rs`, `art.rs`; `crates/strobe-core/src/video.rs`, new `sprites.rs`; `crates/strobe-cli/src/render.rs`, `tools.rs`; `crates/strobe-pack`, `crates/strobe-web` and `js/`, `crates/strobe-publish`; `src/video.tsx`, `src/pages.tsx`; tests; the template's `making-with-models` skill.

## Part 1: as background or cutscene

- `kind: "video"` is allowed on every layer now. On ordinary layers it is part of the work. Files belong in `library/video/`; `misplaced` says so. `"sound": true` on the shape plays the video's own sound, with `volume`; for this the sound is taken out once into `audio/<name>.ogg` and put on the scene as ordinary sound, so there is one way for sound.
- **`strobe render`:** exact pictures for each frame, at full size, waiting for each.
- **Published:** when publishing, the stretch that is used is made anew with `ffmpeg`: H.264 in MP4, no sound, the size it is shown at (at most 1920), a key picture every half second. Without `ffmpeg`: publishing stops with a sentence that names the scene.
- **Web:** an unseen `<video>` element from a `blob:` address, copied to a texture when it has a new picture. The timeline leads: if the video is off by more than 80 ms, change its speed by up to 5%; by more than half a second, jump. Paused with the game. If the browser refuses to play: the first picture, and the game goes on.
- **Native:** by what you found in (a). If there is no small way with a fitting licence, a row of JPEG or WebP pictures at 12 to 15 a second is packed for native players only, and publishing says how large it is.
- `needs` gets `video`.

A `.mp4`, `.webm` or `.mov` opens as a page: the video, play, the time, two handles for the stretch, and at the right **Use as**: Background, Guide, Sprite frames.

## Part 2: into sprite frames

`strobe sprites library/video/walk.mp4 --from 1.2 --to 2.0 --frames 8 --cut --name Walk`, or **Sprite frames…** on the page:

1. **Which frames:** the number, spread evenly. **Find a loop** looks for the stretch near the handles whose first and last picture are most alike (compare pictures of 64 by 64, over lengths of 0.4 to 2.5 seconds) and offers the best three.
2. **Cut out** with the slot: all frames at once, if it takes a list, so that it can follow. Without a slot: a plain ground color can be taken away (pick it), as in 840.
3. **Hold it still:** the figure's foot, the lowest rows of what is not see-through, is laid on the same place in every frame; a switch for up and down, one for left and right.
4. **Size and style:** height in pixels; **Pixel art** scales down by areas, puts it to a palette of at most 32 colors (the project's or found from the frames; no dither) and removes single stray pixels.
5. A strip of the frames: leave some out, change the order, play at a chosen speed, see the outlines of all over each other.
6. The result is a sheet and a clip that shows it (plan 680), delivered as a take.

## Making the video itself

In the Library's **Make with a model…** (790): `video` with words, seconds, a first and last picture from the project, and a guide video. The result is a take in `library/video/`, with **Use as** right under it.

## Tests

1. The render: a video whose color changes each second is right on every frame of a scene that starts in its middle at speed 0.5.
2. Published for the web and played in a browser without a window: the color is the timeline's after 1, 2 and 3 seconds, and after a pause.
3. `Find a loop` on a made video of a circle that goes around in 0.8 seconds: finds 0.8.
4. The foot stays on one row over 8 frames of a figure that was moved by hand.
5. The pixel way gives at most 32 colors and only full or empty pixels.
6. The page and the strip, with `scripts/hidden.sh`. The walk in a scene: watch it, and say how it looks.

## Left out

Editing videos (cuts, effects), several videos at once in one web scene (allowed, not tested), finding poses and putting them on a figure.

Done when: `scripts/test.sh`
