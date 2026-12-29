// The thin row at the bottom: about the file in front, and what can be done with it.
import { computed, Text, View } from "nsh";
import { openPath } from "nsh/desktop";
import { allProblems } from "./below";
import { copyPath, openOutside, reveal } from "./files";
import { below, game, lines, showBelow } from "./game";
import { Icon } from "./icons";
import { isMapText } from "./map.ts";
import { mapFacts } from "./map.tsx";
import { standing } from "./notes.ts";
import { caret, sized } from "./pages";
import { pictureSize } from "./picture";
import { copied } from "./point";
import { cancelExport, captionsOn, infoOf, isDrawing, job, scene, sizeOf, tell, textOf } from "./studio";
import { inFront as front, isFile, isMine, isUnsaved, kindOf, nameOf, NOTES, open, PLAY } from "./tabs";
import { IconButton, RING } from "./ui";

/** The file in front, of the project or one of your own settings files. The game is none. */
const inFront = () => (front() && (isFile(front()!) || isMine(front()!)) ? front() : null);

const Quiet = (props: { children: string }) => <Text class="shrink-0 text-xs text-muted-foreground">{props.children}</Text>;

function Small(props: { label: string; name?: string; on?: boolean; onPress: () => void }) {
  return (
    <View role="button" accessibilityLabel={props.name ?? props.label} accessibilityState={{ selected: !!props.on }} onPress={props.onPress} class={`shrink-0 h-5 px-1.5 justify-center rounded hover:bg-muted ${RING}`} classList={{ "bg-muted": !!props.on }}>
      <Text class="text-xs text-foreground">{props.label}</Text>
    </View>
  );
}

/** Where the file is, and whether it is saved. */
function Trail() {
  const parts = () => inFront()?.split("/") ?? [];
  const state = () => {
    const path = inFront();
    if (!path) return "";
    if (textOf(path)?.conflict() || (scene()?.path === path && scene()?.conflict)) return "Changed on both sides";
    if (!textOf(path) && !isDrawing(kindOf(path))) return "";
    return isUnsaved(path) ? "Saving" : "Saved";
  };
  return (
    <View class="min-w-0 shrink flex-row items-center gap-3">
      <View class="min-w-0 shrink flex-row items-center">
        {parts().map((part, i, all) => (
          <View class="min-w-0 flex-row items-center" classList={{ shrink: i === all.length - 1 }}>
            {i ? <Icon name="right" size={12} /> : null}
            <Text class="min-w-0 text-xs truncate" classList={{ "text-foreground": i === all.length - 1, "text-muted-foreground": i < all.length - 1 }}>{i === all.length - 1 ? nameOf(part) : part}</Text>
          </View>
        ))}
      </View>
      <Quiet>{state()}</Quiet>
    </View>
  );
}

const count = (n: number, one: string) => `${n.toLocaleString("en-US")} ${one}${n === 1 ? "" : "s"}`;

/** What there is to know about this kind of file. */
function Facts() {
  const words = computed(() => textOf(inFront() ?? "")?.text().match(/[\p{L}\p{N}][\p{L}\p{N}'’-]*/gu)?.length ?? 0);
  const facts = computed((): string[] => {
    if (front() === PLAY) return [];
    const path = inFront();
    if (!path) return [];
    const kind = kindOf(path);
    if (kind === "map" && !isMapText(path)) return mapFacts(path);
    if (kind === "doc") return [count(words(), "word")];
    if (textOf(path)) return [caret()?.path === path ? `Line ${caret()!.line}, column ${caret()!.column}` : count(textOf(path)!.text().split("\n").length, "line")];
    if (isDrawing(kind)) {
      const s = scene();
      if (s?.path !== path) return [];
      const chosen = s.selected ? (s.selected === 1 ? "1 shape selected" : `${s.selected} shapes selected`) : "";
      return [chosen, sizeOf(path).join(" × "), count(s.length, "frame"), `${s.fps} fps`, `${(s.length / s.fps).toFixed(1)} seconds`].filter(Boolean);
    }
    const bytes = infoOf(path)?.bytes;
    return [kind === "image" ? pictureSize(path) : "", bytes === undefined ? "" : sized(bytes)].filter(Boolean);
  });
  const running = computed(() => front() === PLAY && game().on);
  return (
    <View class="shrink-0 flex-row items-center gap-3">
      {/* These change all the time, so their texts change and not the views. */}
      {running() ? (
        <View class="flex-row items-center gap-3">
          <Quiet>{game().paused ? "Paused" : "Running"}</Quiet>
          <Quiet>{`Step ${game().step}`}</Quiet>
          <Quiet>{`${Math.min(100, Math.round(game().used * 100))}% of the time used`}</Quiet>
        </View>
      ) : null}
      {facts().map((f) => <Quiet>{f}</Quiet>)}
    </View>
  );
}

function Problems() {
  const n = () => allProblems().length;
  return (
    <View testID="problems" role="button" accessibilityLabel={n() ? count(n(), "problem") : "No problems"} accessibilityState={{ expanded: below() === "problems" }} onPress={() => showBelow("problems")} class={`h-5 px-1.5 flex-row items-center gap-1 rounded hover:bg-muted ${RING}`} classList={{ "bg-muted": below() === "problems" }}>
      <Icon name="warn" size={13} class={n() ? "tint-primary" : "tint-muted-foreground"} />
      <Text class="text-xs" classList={{ "text-foreground": !!n(), "text-muted-foreground": !n() }}>{String(n())}</Text>
    </View>
  );
}

/** How the export goes, and then what to do with it. */
function Export() {
  const share = () => (job()?.total ? Math.min(1, job()!.done / job()!.total) : 0);
  const failed = computed(() => !!job()?.error);
  const busy = computed(() => !!job()?.busy);
  /** All frames are drawn, and the file is being closed. */
  const finishing = () => !!job()?.total && job()!.done >= job()!.total;
  const name = () => (job()?.out ?? "").split("/").pop() ?? "";
  const full = () => job()?.out ?? "";
  return (
    <View role="status" accessibilityLabel="Export" class="min-w-0 flex-row items-center gap-2">
      <Text class="min-w-0 shrink text-xs text-foreground truncate">{failed() ? `The export failed: ${job()?.error}` : busy() ? `${finishing() ? "Finishing" : "Exporting"} ${name()}` : `Exported ${name()}`}</Text>
      {busy() ? (
        <View class="shrink-0 flex-row items-center gap-2">
          <View class="h-1 w-[120px] rounded-full bg-muted"><View class="h-1 rounded-full bg-primary" style={{ width: `${Math.round(share() * 100)}%` }} /></View>
          <Quiet>{`${Math.floor(share() * 100)}%`}</Quiet>
          <Small label="Cancel" name="Cancel the export" onPress={cancelExport} />
        </View>
      ) : (
        <View class="shrink-0 flex-row items-center">
          {failed() ? null : <Small label="Show in file manager" onPress={() => reveal(full())} />}
          {failed() ? null : <Small label="Open" name="Open the export" onPress={() => void openPath(full()).catch(() => tell(`No app on this computer opens ${name()}.`))} />}
          <IconButton small icon="close" label="Put this away" side="top" onPress={() => job.set(null)} />
        </View>
      )}
    </View>
  );
}

export function Footer() {
  const captions = computed(() => scene()?.path === inFront() && !!scene()?.captions.length);
  const going = computed(() => !!job());
  const pinned = computed(() => standing().length > 0);
  const file = computed(() => !!front() && isFile(front()!));
  const errors = computed(() => lines().filter((l) => l.kind === "error").length);
  const button = (label: string, icon: "outside" | "copy", act: (path: string) => void) => <IconButton small icon={icon} label={label} side="top" onPress={() => inFront() && act(inFront()!)} />;
  return (
    <View accessibilityLabel="Footer" class="h-7 pl-3 pr-1.5 flex-row items-center gap-4 bg-sidebar">
      {/* The agents get their place here, before the file's. */}
      <Trail />
      {going() ? <Export /> : null}
      {copied() ? <Text role="status" class="shrink-0 text-xs text-foreground">Copied for AI</Text> : null}
      {pinned() ? <Small label={count(standing().length, "note")} name="Notes" on={front() === NOTES} onPress={() => open(NOTES)} /> : null}
      <View class="flex-1" />
      <Facts />
      <View class="shrink-0 flex-row items-center gap-0.5">
        {captions() ? <Small label="Captions" on={captionsOn()} onPress={() => captionsOn.update((on) => !on)} /> : null}
        {file() ? button("Copy path", "copy", copyPath) : null}
        {file() ? button("Open in another app", "outside", openOutside) : null}
        <Small label={errors() ? `Console: ${count(errors(), "error")}` : lines().length ? `Console (${lines().length})` : "Console"} name="Console" on={below() === "console"} onPress={() => showBelow("console")} />
        <Problems />
      </View>
    </View>
  );
}
