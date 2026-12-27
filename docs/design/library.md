# Clips, buttons, pixel layers and code

What the library, vector and game logic steps build. File names and field names here are the starting point; the plan that builds each part fixes the details.

## One thing: the clip

A clip is a drawing with its own size, layers and timeline, saved as `library/<Name>.clip.yaml`. It uses the same layers, keys and shapes as a scene. A scene places **instances** of it: a shape of kind `clip` with a `src`, its own position, turn, tint and opacity, and an instance name such as `ball` that code can use.

Flash had three kinds of symbol. Here they are three ways to use one clip, so nothing has to be converted later:

| In Flash | Here |
|---|---|
| Movie clip | An instance that plays on its own. The default. |
| Graphic | An instance set to follow the timeline it sits on, or to hold one frame. Good for mouth shapes, and it scrubs. |
| Button | A clip with frame labels `up`, `over`, `down`, and optionally `off`. When it has them, the player switches between them by itself, for mouse, touch, keyboard and gamepad. A layer named `hit` sets the area that can be pressed. |

A clip cannot contain itself, directly or through others. Opening one shows it alone, with a way back to where it was opened from. Editing it changes every instance.

## Settings: one button, many labels

In Flash a button could not hold code, and its text could not differ from one copy to the next. Here any clip can have **settings**, which each instance fills in for itself. One `Button` clip serves the whole game.

The clip lists them, with a type and a default:

```json
"settings": [
  { "name": "label", "type": "text", "value": "Button" },
  { "name": "color", "type": "color", "value": "#ffcf3f" },
  { "name": "icon", "type": "clip", "value": null }
]
```

An instance keeps only what it changes: `"set": { "label": "Play" }`.

- **Types:** `text`, `number`, `yesno`, `color`, `choice` (with a list), `picture`, `clip` (a slot another clip is shown in) and `sound`.
- **Using one inside the clip:** text shows it as `{label}`. A fill, outline, picture, clip, opacity or visibility can be tied to a setting instead of a fixed value. All of it holds in every frame, so `up`, `over` and `down` show the same label.
- **In the window:** select an instance and its settings are ordinary fields in Properties, with a way back to the default. Typing a label changes the stage at once.
- **In code:** they are the clip's own typed properties, and can change while playing: `this.scene.playButton.label = "Resume"`. A label can also show live data.
- **Passing them on:** a clip inside a clip can take its setting from the one around it, so a dialog can name its own buttons.
- **Room for longer words:** a shape in a clip can be pinned to its edges, and a clip can grow to fit its text with a set margin. The button's background stretches, its corners and icon do not. Translations need this as well.
- Changing the clip changes every instance, except for what an instance set itself. Removing or renaming a setting tells which instances used it.

**Buttons hold code** like every other clip, in `library/Button.ts`, for what all of them do, such as a click sound. What one button does belongs to the scene: `this.playButton.on("press", () => this.goto("level-1"))`. Simple cases need no code: an instance can name a method or a scene to go to when it is pressed. Buttons can hold moving clips, be switched off, be reached with the keyboard or a gamepad, and carry a name for screen readers, which is the label unless set.

## Layers, groups and masks

- A shape can be a `group`, which holds other shapes in order. Groups can hold groups.
- Any shape can **clip** the shapes placed inside it: they show only within its outline, as in Affinity. This is a `inside` list on the shape, drawn over its fill and under its outline.
- A shape of kind `pixels` is a PNG in the project. Put inside a vector shape, it gives hand-painted shading or texture with a clean, sharp edge. It can be painted on in place.
- Every shape and group has an opacity and a blend mode.
- Pixel layers have a set resolution. The rest stays sharp at any size, the pixels do not, and the editor says so when they are enlarged.
- What is inside moves, turns and tweens with the shape that holds it.

## Code

TypeScript, one file beside each clip or scene that needs one: `library/Ball.ts` next to `library/Ball.clip.yaml`.

```ts
import { Clip } from "strobe";

export default class Ball extends Clip {
  speed = 4;

  start() { this.play("idle"); }              // once, when it appears
  update(dt: number) { this.x += this.speed; } // every frame
  onPress() { this.bounce(); }                 // mouse, touch or gamepad

  bounce() {                                   // your own methods
    this.play("squash");
    this.sound("bounce");
  }
}
```

- **Calling other clips:** by instance name, as in Flash: `this.scene.ball.bounce()`, or `this.eye.stop()` for a clip inside this one. Strobe writes the types from the project, so a wrong name is an error while typing.
- **Frame calls:** a frame on the timeline can call one of the clip's methods by name, such as `land` on frame 13. The timeline shows the name. Code stays in the file; frames hold only a name, never code. This keeps it findable, unlike code hidden in frames in Flash.
- **From Flash:** `play()`, `stop()`, `goto("label")`, `frame`, `visible`, `alpha`, `x`, `y`, `scale`, `turn`. An agent converting ActionScript should find a match for the common calls.
- The game runs at a fixed step, so the same input gives the same result and an agent can test it without a screen.

## 3D files

Strobe makes 2D games. A `.glb` can be placed in `references/` and opened to look at and turn, as a pose or angle to draw from, or rendered to a set of pictures that become a clip. Finished games contain only the pictures. There is no 3D scene, camera or physics.
