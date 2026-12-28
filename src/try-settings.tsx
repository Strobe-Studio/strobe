// Strobe's window for Settings.test.tsx only, which can neither read nor write files. What lies in the state folder of the
// test goes into the app's storage under "files", where the test can read it, and keys write the files below into it.
import { keymap, Storage } from "nsh";
import { Studio } from "strobe-native";
import "../App";

const MINE = "config/preferences.yaml";
const LAYOUTS = "config/layouts.yaml";
/** What Ctrl+Shift and a number writes. */
const writes: Record<string, [string, string]> = {
  1: [MINE, 'look: { text: 20 }\nplayback: { loop: false }\nstage: { around: "#0f3d2e" }\nexport: { width: 640 }\n'],
  2: [MINE, 'look: { text: 11 }\nstage: { around: "#5b2140" }\n'],
  3: [MINE, 'stage: { around: "#5b2140" }\na: b: c\n'],
  4: [MINE, "look: { text: 99 }\n"],
  5: [LAYOUTS, "# mine\nNight: { panel: hidden } # dark\n"],
};
const always = { when: "always", overFocused: true } as const;
const files = () => JSON.parse(Studio.testFiles()) as Record<string, string>;
for (const [key, [path, text]] of Object.entries(writes)) keymap.bind(`mod+shift+${key}`, () => Studio.testWrite(path, text), always);
// Nothing is remembered of any project any more.
keymap.bind("mod+shift+9", () => Object.keys(files()).filter((f) => f.startsWith("projects/")).forEach((f) => Studio.testWrite(f, "")), always);

let last = "";
setInterval(() => {
  const now = JSON.stringify(files());
  if (now !== last) void Storage.setItem("files", (last = now));
}, 100);
