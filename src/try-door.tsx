// Strobe's window for Door.test.tsx only. A test can neither start programs nor read files, so it says here what to try, and
// what came of it goes into the app's storage. The test sends { id, ...what } as the event "try"; what it may hold says
// trying in ext/strobe-native/src/door.rs, and besides:
//   { read: "docs/a.md" }          the text of a file of the project
//   { put: "docs/a.md", text }     writes one, as another program would
//   { mine: "home/…", text }       writes a file into the test's state folder
//   { files: true }                what lies in there
//   { mapeditopen: "levels/a.map.yaml" }        opens the map editor and gives its state
//   { mapeditstate: "levels/a.map.yaml" }       gives the state, opening it if it is not open
//   { mapedit: "levels/a.map.yaml", command }   runs one editor command and gives the state
import { host, Storage } from "nsh";
import { Studio } from "strobe-native";
import "../App";
import { editorTake } from "./map.ts";
import { project, refreshFiles } from "./studio";

type Try = { id: number; read?: string; put?: string; mine?: string; text?: string; files?: boolean; mapeditopen?: string; mapeditstate?: string; mapedit?: string; command?: Record<string, unknown> };

async function tried({ id: _, ...what }: Try): Promise<unknown> {
  if (what.read) return { text: JSON.parse(Studio.read(what.read)).text, root: project()!.root };
  if (what.put) return (Studio.write(what.put, what.text!), refreshFiles(), {});
  if (what.mine) return (Studio.testWrite(what.mine, what.text!), {});
  if (what.files) return JSON.parse(Studio.testFiles());
  // The editor calls go through the same state the view draws with, so a test sees what a person would.
  if (what.mapeditopen) { const told = Studio.mapEditOpen(what.mapeditopen); editorTake(told); return JSON.parse(told); }
  if (what.mapeditstate) { const told = Studio.mapEditState(what.mapeditstate); editorTake(told); return JSON.parse(told); }
  if (what.mapedit) { const told = Studio.mapEditDo(what.mapedit, JSON.stringify(what.command)); editorTake(told); return JSON.parse(told); }
  return JSON.parse(await Studio.testDoor(JSON.stringify(what)));
}
host.on<Try>("try", async (what) => {
  const said = await tried(what).catch((e) => ({ failed: String(e) }));
  await Storage.setItem(`tried-${what.id}`, JSON.stringify(said));
});
