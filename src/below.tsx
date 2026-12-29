// What opens over the footer, whatever is in front: the game's console, and the project's problems.
import { computed, effect, List, type ListRef, Scroll, signal, Text, View } from "nsh";
import { ContextMenu } from "nsh/base";
import { below, clearConsole, type Line, lines } from "./game";
import { CopyItem } from "./hand-over";
import { openPlace, placeOf } from "./play";
import { choose } from "./point";
import { type Mistake, mistakes } from "./settings";
import { type Problem, problems, project, tell } from "./studio";
import { openAt, openMistake } from "./tabs";
import { Handle, IconButton, POPUP, RING } from "./ui";

const height = signal(180);

function ConsoleRow(props: { line: Line }) {
  return (
    <View class="px-4 py-0.5 flex-row items-start gap-3">
      <Text class="flex-1 min-w-0 font-mono text-xs" classList={{ "text-foreground": props.line.kind === "log", "text-primary": props.line.kind === "warn", "text-destructive": props.line.kind === "error" }}>{props.line.says}</Text>
      {props.line.count > 1 ? <Text class="shrink-0 text-xs text-muted-foreground">{`${props.line.count.toLocaleString("en-US")} times`}</Text> : null}
      {props.line.path ? (
        <View role="button" accessibilityLabel={`Open ${placeOf(props.line)}`} onPress={() => openPlace(props.line)} class={`shrink-0 rounded ${RING}`}>
          <Text class="text-xs text-muted-foreground hover:text-foreground">{placeOf(props.line)}</Text>
        </View>
      ) : null}
    </View>
  );
}

function ConsoleLines() {
  let list: ListRef | undefined;
  /** The newest line stays in view, unless someone reads further up. */
  let atEnd = true;
  effect(() => {
    lines();
    if (atEnd) setTimeout(() => list?.scrollToEnd({ animated: false }));
  });
  return (
    <List
      ref={(r: ListRef) => (list = r)}
      testID="console"
      accessibilityLabel="Console lines"
      class="flex-1 min-h-0 pb-1.5"
      each={lines()}
      keyExtractor={(l) => `${l.kind} ${placeOf(l)}:${l.column} ${l.says}`}
      initialScrollAtEnd
      onScroll={(e) => (atEnd = e.offset.y + e.size.height > e.contentSize.height - 24)}
    >
      {(l) => <ConsoleRow line={l()} />}
    </List>
  );
}

const Quiet = (props: { children: string }) => <Text class="px-4 py-1 text-sm text-muted-foreground">{props.children}</Text>;

/** Your own settings files are no files of the project, so their mistakes come beside its problems. */
export const allProblems = computed((): (Problem | Mistake)[] => [...mistakes(), ...problems()]);
function showProblem(p: Problem | Mistake) {
  if ("file" in p) openMistake(p);
  else if (project()?.files.some((f) => f.path === p.path)) openAt(p.path, p.line ?? 0);
  else tell(`${p.path} cannot be opened here.`);
}

/** One of your own files has its whole path. */
const mean = (p: Problem | Mistake) => choose({ is: "problem", path: "file" in p && !p.project ? p.file : p.path, line: p.line, says: p.says });

function ProblemLines() {
  return (
    <Scroll class="flex-1 min-h-0" accessibilityLabel="Problem lines">
      {allProblems().map((p) => (
        <ContextMenu
          popupClass={POPUP}
          trigger={
            <View role="button" accessibilityLabel={`${p.path}: ${p.says}`} onPress={() => (showProblem(p), mean(p))} class={`mx-1.5 px-2.5 py-1 flex-row items-start gap-3 rounded-md hover:bg-accent ${RING}`}>
              <Text class="flex-1 min-w-0 text-sm text-foreground">{p.says}</Text>
              <Text class="shrink-0 text-xs text-muted-foreground">{p.line ? `${p.path}:${p.line}` : p.path}</Text>
            </View>
          }
        >
          <CopyItem first={() => mean(p)} />
        </ContextMenu>
      ))}
    </Scroll>
  );
}

export function Below() {
  const console = () => below() === "console";
  return (
    <View accessibilityLabel={console() ? "The console" : "The problems"} class="bg-background border-t border-border" style={{ height: height() }}>
      <View class="h-8 pl-4 pr-1.5 flex-row items-center gap-1">
        <Text class="flex-1 text-xs font-semibold text-foreground">{console() ? "Console" : "Problems"}</Text>
        {console() && lines().length ? (
          <View role="button" accessibilityLabel="Clear the console" onPress={clearConsole} class={`h-6 px-2 justify-center rounded-md hover:bg-muted ${RING}`}>
            <Text class="text-xs text-muted-foreground">Clear</Text>
          </View>
        ) : null}
        <IconButton small icon="close" label="Close this" side="top" onPress={() => below.set(null)} />
      </View>
      {console() ? (
        lines().length ? <ConsoleLines /> : <Quiet>What the game's code writes with console.log stands here.</Quiet>
      ) : allProblems().length ? (
        <ProblemLines />
      ) : (
        <Quiet>Nothing is wrong: every link and file a scene uses is there.</Quiet>
      )}
      <Handle row label="Resize this" class="left-0 right-0 -top-1 h-2" onMove={(by) => height.update((h) => Math.min(480, Math.max(90, h - by)))} />
    </View>
  );
}
