// Strobe's window: documents on the left, the stage and its timeline on the right.
import { computed, keymap, mount, setColorScheme, Text, View } from "nsh";
import { ResizablePanel, ResizablePanelGroup } from "nsh/base";
import { Application, Window } from "nsh/desktop";
import { Doc } from "./src/doc";
import { Files } from "./src/files";
import { Stage, Toolbar, TOOLS } from "./src/stage";
import { StylePanel } from "./src/style";
import { doc, message, pickProject, project, run, saveAll, scene, start, togglePlay } from "./src/studio";
import { Timeline } from "./src/timeline";
import { Button } from "./src/ui";

function Welcome() {
  return (
    <View class="flex-1 items-center justify-center gap-3">
      <Text class="text-2xl font-semibold text-foreground">Strobe</Text>
      <Text class="mb-3 text-sm text-muted-foreground">A project is a folder with your documents and scenes.</Text>
      <View class="flex-row gap-2">
        <Button label="New project" main onPress={() => void pickProject(true)} />
        <Button label="Open project" onPress={() => void pickProject(false)} />
      </View>
    </View>
  );
}

function SceneSide() {
  return (
    <View class="flex-1 min-w-0 flex-row">
      <View class="flex-1 min-w-0 overflow-hidden">
        <Toolbar />
        <Stage />
        <Timeline />
      </View>
      <StylePanel />
    </View>
  );
}

// Whether something is open, apart from what is in it: these views stay while it changes.
const hasProject = computed(() => !!project());
const hasScene = computed(() => !!scene());
const hasDoc = computed(() => !!doc());

function Workspace() {
  return (
    <View class="flex-1 min-h-0 flex-row">
      <Files />
      {hasDoc() || hasScene() ? (
        <ResizablePanelGroup class="flex-1" handleClass="bg-border" handleAccessibilityLabel="Resize the document">
          <ResizablePanel size={360} minSize={260} fixed visible={hasDoc()}><Doc /></ResizablePanel>
          <ResizablePanel minSize={400} visible={hasScene()}>{hasScene() ? <SceneSide /> : null}</ResizablePanel>
        </ResizablePanelGroup>
      ) : (
        <View class="flex-1 items-center justify-center">
          <Text class="text-sm text-muted-foreground">Open a document or a scene, or make a new one.</Text>
        </View>
      )}
    </View>
  );
}

function App() {
  const plain = { when: "notEditing" } as const;
  keymap.bind("mod+s", saveAll, { when: "always" });
  keymap.bind({ "mod+z": () => run({ do: "undo" }), "mod+shift+z": () => run({ do: "redo" }), "mod+y": () => run({ do: "redo" }) }, plain);
  for (const t of TOOLS) keymap.bind(t.key, () => run({ do: "tool", tool: t.id }), plain);
  keymap.bind("space", togglePlay, { ...plain, overFocused: "pointer" });
  const step = (by: number) => () => run({ do: "set_frame", frame: Math.max(1, (scene()?.frame ?? 1) + by) });
  keymap.bind({ left: step(-1), right: step(1) }, { ...plain, repeat: true });
  keymap.bind({ delete: () => run({ do: "delete" }), backspace: () => run({ do: "delete" }), f6: () => run({ do: "add_key" }), f7: () => run({ do: "add_key", empty: true }), escape: () => run({ do: "select", ids: [] }) }, plain);
  return (
    <View class="flex-1 bg-background">
      {hasProject() ? <Workspace /> : <Welcome />}
      {message() ? (
        <View class="px-3 py-2 flex-row items-center border-t border-border bg-muted">
          <Text class="flex-1 text-sm text-foreground">{message()!}</Text>
          <Button label="Dismiss" onPress={() => message.set(null)} />
        </View>
      ) : null}
    </View>
  );
}

setColorScheme("dark");
Application.on("quit", saveAll);
mount(() => <Window id="main" title={project() ? `${project()!.name} - Strobe` : "Strobe"}>{App}</Window>);
void start();
