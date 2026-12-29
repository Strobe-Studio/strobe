// Strobe's window. Its parts are in src/; docs/design/window.md says how it should behave.
import { computed, effect, keymap, mount, signal, Text, View } from "nsh";
import { Application, currentWindow, Window } from "nsh/desktop";
import { bindKeys, keyOf, recording, tellCommands } from "./src/commands";
import { Below } from "./src/below";
import { answerAgents, closeDoor } from "./src/door";
import { ExportDialog } from "./src/export";
import { below, gameKeys } from "./src/game";
import { Finder, KeysDialog, NameDialog } from "./src/finder";
import { Footer } from "./src/footer";
import { holdingC } from "./src/notes.ts";
import { NoteBox } from "./src/notes.tsx";
import { Panel, PanelEdge } from "./src/panel";
import { Panes } from "./src/panes";
import { pressedAnywhere } from "./src/play";
import { keepNow, message, project, saveAll } from "./src/studio";
import { focusMode, footerOn, menuOn, panelOn, panelSide, panes, pickProject, placed, quit, start, startPlace } from "./src/tabs";
import { useTheme } from "./src/theme";
import { TOP, TopRow } from "./src/top";
import { Button } from "./src/ui";

function Welcome() {
  return (
    <View class="flex-1 items-center justify-center gap-3 bg-background">
      <Text class="text-2xl font-semibold text-foreground">Strobe</Text>
      <Text class="mb-3 text-sm text-muted-foreground">A project is a folder with your documents and scenes.</Text>
      <View class="flex-row gap-2">
        <Button label="New project" main onPress={() => void pickProject(true)} />
        <Button label="Open project" onPress={() => void pickProject(false)} />
      </View>
    </View>
  );
}

function Message() {
  return (
    <View class="absolute left-0 right-0 bottom-10 items-center" style={{ pointerEvents: "box-none" }}>
      <View class="max-w-[680px] pl-4 pr-2 py-2 flex-row items-center gap-2 rounded-lg border border-border bg-popover shadow-xl">
        <Text class="shrink pr-2 text-sm text-foreground">{message()?.text ?? ""}</Text>
        {message()?.run ? <Button label={message()!.label ?? ""} onPress={() => message()?.run?.()} /> : null}
        <Button label={message()?.leave?.label ?? "Dismiss"} onPress={() => (message()?.leave ? message()!.leave!.run() : message.set(null))} />
      </View>
    </View>
  );
}

/** Says for a moment how to leave focus mode. */
function FocusHint() {
  const on = signal(true);
  setTimeout(() => on.set(false), 2500);
  return on() ? (
    <View class="absolute left-0 right-0 top-4 items-center" style={{ pointerEvents: "none" }}>
      <Text class="px-3 py-1.5 rounded-lg border border-border bg-popover text-sm text-foreground">{`${keyOf("focus") ? keymap.label(keyOf("focus")!) : "Escape"} shows everything again`}</Text>
    </View>
  ) : null;
}

// Whether something is open, apart from what is in it: these views stay while it changes.
const hasProject = computed(() => !!project());
/** Without a project only the Preferences and your own settings files can be open. */
const hasPage = computed(() => hasProject() || panes().some((p) => p.tabs.length));
const hasPanel = computed(() => hasProject() && panelOn() && !focusMode());
const hasMessage = computed(() => !!message());
const belowOn = computed(() => !!below());

function App() {
  bindKeys();
  const own = currentWindow();
  own.on("closePress", quit);
  const place = startPlace();
  if (place) own.setPlacement(place);
  const moved = () => placed(own.state()?.placement);
  own.on("boundsChange", moved);
  own.on("modeChange", moved);
  effect(() => own.set({ title: project() ? `${project()!.name} - Strobe` : "Strobe" }));
  // Alt on its own opens and closes the menu.
  let alone = false;
  return (
    <View
      class="flex-1 bg-background"
      onKeyDown={(e) => {
        alone = e.key === "Alt" && !e.repeat && !gameKeys() && !recording();
        if (e.key === "c" && !e.modifiers.control && !e.modifiers.platform && !e.modifiers.alt) holdingC.set(true);
      }}
      onKeyUp={(e) => {
        if (e.key.toLowerCase() === "c") holdingC.set(false);
        if (e.key === "Alt" && alone) menuOn.update((on) => !on);
        alone = false;
      }}
      onTouchStart={pressedAnywhere}
      onTouchStartCapture={(e) => menuOn() && e.pageY > TOP && menuOn.set(false)}
    >
      {focusMode() ? null : <TopRow />}
      <View class="flex-1 min-h-0" classList={{ "flex-row": panelSide() === "right", "flex-row-reverse": panelSide() === "left" }}>
        {hasPage() ? <Panes /> : <Welcome />}
        {hasPanel() ? <Panel /> : null}
        {hasPanel() ? <PanelEdge /> : null}
      </View>
      {hasProject() && !focusMode() && belowOn() ? <Below /> : null}
      {hasProject() && footerOn() && !focusMode() ? <Footer /> : null}
      {focusMode() ? <FocusHint /> : null}
      {hasMessage() ? <Message /> : null}
      {hasProject() ? <NoteBox /> : null}
      <Finder />
      <NameDialog />
      <ExportDialog />
      <KeysDialog />
    </View>
  );
}

useTheme();
tellCommands();
Application.on("quitRequest", quit);
Application.on("quit", () => (closeDoor(), saveAll(), void keepNow()));
mount(() => <Window id="main" title="Strobe" titleBar={{ style: "hidden", height: TOP }} closeOnPress={false}>{App}</Window>);
// A project that is slow to open does not keep agents out.
void start();
void answerAgents();
