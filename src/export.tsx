// Making a picture or a video of a scene: what to make, and where it goes.
import { computed, signal, Text, untracked, View } from "nsh";
import { Dialog } from "nsh/base";
import { FileDialog } from "nsh/desktop";
import { exists } from "fs/promises";
import { isWritten, setting } from "./settings";
import { job, playFrame, playing, project, scene, sizeOf, startExport, tell, useScene } from "./studio";
import { exportDir, nameOf, playable, remember } from "./tabs";
import { Button, Line, Scrub } from "./ui";

export type Format = "mp4" | "png";
/** What the open dialog makes. */
export const exporting = signal<Format | null>(null);

const BOXES = [
  { label: "HD", w: 1280, h: 720 },
  { label: "Full HD", w: 1920, h: 1080 },
  { label: "4K", w: 3840, h: 2160 },
];
/** Video needs even sizes. */
const even = (n: number) => Math.max(2, Math.round(n / 2) * 2);
const cut = (path: string) => Math.max(path.lastIndexOf("/"), path.lastIndexOf("\\"));

function Form(props: { format: Format; path: string }) {
  const video = props.format === "mp4";
  const [w, h] = sizeOf(props.path);
  const s = untracked(scene)!;
  const fit = (b: { w: number; h: number }) => even(w * Math.min(b.w / w, b.h / h));
  const sizes = [{ label: "As drawn", width: even(w) }, ...BOXES.map((b) => ({ label: b.label, width: fit(b) })).filter((b) => b.width !== even(w))];
  // A width somebody asked for counts as it is. Otherwise it is Full HD, whichever way up the scene is.
  const width = signal(isWritten("export.width") ? even(setting<number>("export.width")) : fit(BOXES[1]));
  const here = untracked(() => (playing() ? playFrame() : s.frame));
  const from = signal(1);
  const to = signal(s.length);
  const out = signal("");
  /** Whether the file is there already and would be replaced. */
  const over = signal(false);
  const ending = `.${props.format}`;
  void (async () => {
    const folder = exportDir() ?? project()!.root;
    const name = `${folder}/${nameOf(props.path)}${video ? "" : `-${here}`}`;
    let free = name + ending;
    for (let n = 2; n < 100 && (await exists(free).catch(() => false)); n++) free = `${name}-${n}${ending}`;
    if (!out()) out.set(free);
  })();
  const choose = async () => {
    try {
      const path = await FileDialog.saveFile({
        title: video ? "Save the video" : "Save the picture",
        fileName: out().slice(cut(out()) + 1),
        directory: out().slice(0, cut(out())),
        filters: [{ name: video ? "Video" : "Picture", extensions: [props.format] }],
      });
      if (!path) return;
      const full = path.toLowerCase().endsWith(ending) ? path : path + ending;
      // The system's dialog asked already, but not about the ending added here.
      over.set(full !== path && (await exists(full).catch(() => false)));
      out.set(full);
    } catch (e) {
      tell(e instanceof Error ? e.message : String(e));
    }
  };
  const go = () => {
    if (!startExport({ path: props.path, out: out(), from: video ? from() : here, to: video ? to() : here, width: width() })) return;
    exportDir.set(out().slice(0, cut(out())) || "/");
    remember();
    exporting.set(null);
  };
  const seconds = () => ((to() - from() + 1) / s.fps).toFixed(1);
  return (
    <View class="gap-3">
      <Text class="text-base font-semibold text-foreground">{video ? "Export a video" : "Export this frame as a picture"}</Text>
      <Text class="-mt-2 text-sm text-muted-foreground">{video ? `${nameOf(props.path)}, as an MP4 with its sound` : `${nameOf(props.path)}, frame ${here}, as a PNG`}</Text>
      <Line label="Size">
        {sizes.map((b) => <Button label={b.label} on={width() === b.width} onPress={() => width.set(b.width)} />)}
      </Line>
      <Line label="Width">
        <Scrub label="Width in pixels" value={width()} min={16} max={7680} step={2} onCommit={(v) => width.set(even(v))} />
        <Text class="flex-[2] text-sm text-muted-foreground">{`${width()} by ${even((width() * h) / w)} pixels`}</Text>
      </Line>
      {video ? (
        <Line label="Frames">
          <Scrub label="From frame" value={from()} min={1} max={to()} onCommit={(v) => from.set(Math.round(v))} />
          <Text class="text-sm text-muted-foreground">to</Text>
          <Scrub label="To frame" value={to()} min={from()} max={s.length} onCommit={(v) => to.set(Math.round(v))} />
          <Text class="flex-[2] text-sm text-muted-foreground">{`${seconds()} seconds`}</Text>
        </Line>
      ) : null}
      <Line label="Save as">
        <View class="flex-1 min-w-0">
          <Text class="text-sm text-foreground truncate" accessibilityLabel="File to save">{out().slice(cut(out()) + 1)}</Text>
          <Text class="text-xs text-muted-foreground truncate">{out().slice(0, cut(out()))}</Text>
        </View>
        <Button label="Change" onPress={() => void choose()} />
      </Line>
      {over() ? <Text class="text-sm text-primary">A file with this name is there already. It will be replaced.</Text> : null}
      <View class="mt-1 flex-row justify-end gap-2">
        <Button label="Cancel" onPress={() => exporting.set(null)} />
        <Button label="Export" hint="Start the export" main off={!out() || !!job()?.busy} onPress={go} />
      </View>
      {job()?.busy ? <Text class="text-sm text-right text-muted-foreground">Another export is still running.</Text> : null}
    </View>
  );
}

export function ExportDialog() {
  /** The scene used last. It becomes the engine's current one when none is yet. */
  const path = computed(() => {
    if (!exporting()) return null;
    const p = untracked(playable);
    return p && untracked(() => scene()?.path === p || useScene(p)) ? p : null;
  });
  return (
    <Dialog open={!!path()} onOpenChange={({ open }) => !open && exporting.set(null)} animation="none" accessibilityLabel="Export" class="my-auto mx-auto w-[500px] p-5 rounded-xl border border-border bg-popover shadow-2xl">
      {path() ? <Form format={untracked(exporting)!} path={path()!} /> : null}
    </Dialog>
  );
}
