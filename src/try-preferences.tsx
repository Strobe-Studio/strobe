// Strobe's window for Preferences.test.tsx only, which can neither read nor write files. What lies in the state folder of the
// test, and the project's strobe.yaml, go into the app's storage under "files", where the test can read them. Keys write the
// files below into the state folder, or have others pressed.
import { keymap, Storage } from "nsh";
import { Studio } from "strobe-native";
import "../App";
import { readSettings } from "./settings";
import { project } from "./studio";

const MINE = "config/preferences.yaml";
const SHORTCUTS = "config/shortcuts.yaml";
/** What Ctrl+Shift and a number writes. */
const writes: Record<string, [string, string]> = {
  1: [MINE, "# mine\nlook: { text: 14 } # letters\nplayback:\n  # again and again\n  loop: false\n"],
  2: [MINE, "# mine\n\nlook:\n  text: 99\n"],
  3: [MINE, "look: a: b\n"],
  4: [SHORTCUTS, "# keys\nsplit: f5\npanel: ctrl+shift+u\n"],
  5: [MINE, "look: { text: 14 }\n"],
};
const always = { when: "always", overFocused: true } as const;
for (const [key, [path, text]] of Object.entries(writes)) keymap.bind(`mod+shift+${key}`, () => Studio.testWrite(path, text), always);
/** What Ctrl+Alt and a number has pressed as from a keyboard: see bin/hidden. The keys of a test reach only shortcuts and fields. */
const presses = ["ctrl+shift+d", "ctrl+b", "F5", "Escape", "BackSpace"];
presses.forEach((keys, i) => keymap.bind(`mod+alt+${i + 1}`, () => Studio.write("press-keys.txt", keys), always));
// A longer list, with one more setting of each kind.
keymap.bind("mod+shift+8", () => (Studio.testList(), readSettings()), always);

// A service on this computer, as a model for pictures under its two addresses: one that works, and one that fails and says the
// key. No test sees a key in what the window was told.
keymap.bind("mod+shift+9", () => {
  const at = Studio.testService();
  Studio.testWrite("config/models.yaml", `# mine\nimage:\n  bad: { url: "${at}/no", key: example }\n`);
  void Storage.setItem("service", at);
}, always);

let last = "";
setInterval(() => {
  const now = JSON.stringify({ ...JSON.parse(Studio.testFiles()), told: Studio.settings(), "strobe.yaml": project() ? JSON.parse(Studio.read("strobe.yaml")).text : "" });
  if (now !== last) void Storage.setItem("files", (last = now));
}, 100);
