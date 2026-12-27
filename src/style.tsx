// How the selection looks and where it is. With nothing selected, how the next drawing will look.
import { computed, Scroll, Text, View } from "nsh";
import { run, scene } from "./studio";
import { InBetween, SceneFields } from "./timeline";
import { Button, Field, Heading } from "./ui";

const COLORS = ["#1f2430", "#6b7280", "#ffffff", "#ef4444", "#f97316", "#facc15", "#22c55e", "#14b8a6", "#3b82f6", "#8b5cf6", "#ec4899", "#92400e"];
const tidy = (n: number) => String(Math.round(n * 10) / 10);

function Colors(props: { label: string; value: string | null; onPick: (color: string) => void }) {
  return (
    <View class="gap-2">
      <Heading text={props.label} />
      <View class="flex-row flex-wrap gap-1.5">
        {COLORS.map((c) => (
          <View
            onPress={() => props.onPick(c)}
            role="button"
            accessibilityLabel={`${props.label} ${c}`}
            class="h-7 w-7 rounded-md border"
            classList={{ "border-border": props.value !== c, "border-2 border-foreground": props.value === c }}
            style={{ backgroundColor: c }}
          />
        ))}
      </View>
      <View class="flex-row items-end gap-2">
        <Field label="Colour code" value={props.value ?? "none"} onCommit={(v) => props.onPick(v || "none")} />
        <Button label="None" hint={`No ${props.label.toLowerCase()}`} on={props.value === null} onPress={() => props.onPick("none")} />
      </View>
    </View>
  );
}

export function StylePanel() {
  const style = () => scene()?.style;
  const one = computed(() => !!scene()?.shape);
  const any = computed(() => !!scene()?.selected);
  const place = (name: string) => (v: string) => v !== "" && Number.isFinite(Number(v)) && run({ do: "place", [name]: Number(v) });
  const number = (name: string, by = 1) => (v: string) => v !== "" && Number.isFinite(Number(v)) && run({ do: "style", [name]: Number(v) * by });
  return (
    <View class="w-[240px] border-l border-border">
      <Scroll class="flex-1" contentClass="p-4 gap-5">
        <Text class="text-sm font-semibold text-foreground">{scene()?.selected ? (scene()!.selected === 1 ? "Selected shape" : `${scene()!.selected} shapes`) : "Next drawing"}</Text>
        <InBetween />
        <Colors label="Fill" value={style()?.fill ?? null} onPick={(fill) => run({ do: "style", fill })} />
        <Colors label="Outline" value={style()?.stroke ?? null} onPick={(stroke) => run({ do: "style", stroke })} />
        <View class="flex-row gap-2">
          <Field label="Outline width" value={tidy(style()?.width ?? 4)} onCommit={number("width")} />
          <Field label="Opacity" suffix="%" value={tidy((style()?.opacity ?? 1) * 100)} onCommit={number("opacity", 0.01)} />
        </View>
        {one() ? (
          <View class="gap-3">
            <Heading text="Place" />
            <View class="flex-row gap-2">
              <Field label="Left" value={tidy(scene()?.shape?.x ?? 0)} onCommit={place("x")} />
              <Field label="Top" value={tidy(scene()?.shape?.y ?? 0)} onCommit={place("y")} />
            </View>
            <View class="flex-row gap-2">
              <Field label="Width" value={tidy(scene()?.shape?.w ?? 0)} onCommit={place("w")} />
              <Field label="Height" value={tidy(scene()?.shape?.h ?? 0)} onCommit={place("h")} />
            </View>
            <Field label="Turn" suffix="degrees" value={tidy(scene()?.shape?.rot ?? 0)} onCommit={place("rot")} />
          </View>
        ) : null}
        {any() ? (
          <View class="flex-row flex-wrap gap-1">
            <Button label="To front" onPress={() => run({ do: "order", front: true })} />
            <Button label="To back" onPress={() => run({ do: "order", front: false })} />
            <Button label="Delete" onPress={() => run({ do: "delete" })} />
          </View>
        ) : (
          <View class="gap-3">
            <Heading text="Scene" />
            <SceneFields />
          </View>
        )}
      </Scroll>
    </View>
  );
}
