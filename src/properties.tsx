// The selected shape, the drawing it is in and the scene, laid out as in Flash.
import { computed, Scroll, Text, View } from "nsh";
import { ColorArea, ColorPicker, ColorSlider, Popover } from "nsh/base";
import { Icon } from "./icons";
import { type Ease, run, scene } from "./studio";
import { nameOf } from "./tabs";
import { Button, Field, IconButton, Line, Scrub, Section } from "./ui";

const COLORS = ["#1f2430", "#6b7280", "#ffffff", "#ef4444", "#f97316", "#facc15", "#22c55e", "#14b8a6", "#3b82f6", "#8b5cf6", "#ec4899", "#92400e"];
const EASES: { id: Ease | null; label: string }[] = [
  { id: null, label: "Hold" },
  { id: "linear", label: "Steady" },
  { id: "smooth", label: "Smooth" },
  { id: "in", label: "Speed up" },
  { id: "out", label: "Slow down" },
];

type ColourProps = { label: string; value: string | null; onPick: (color: string) => void; canBeNone?: boolean };
/** A colour with its name before it. */
const Colour = (props: ColourProps) => <Line label={props.label}><Swatch label={props.label} value={props.value} onPick={props.onPick} canBeNone={props.canBeNone} /></Line>;

/** A colour to press, which opens the picker, and its code. */
export function Swatch(props: ColourProps) {
  const none = () => props.value === null;
  const THUMB = "size-3.5 rounded-full border-2 border-white shadow";
  return (
    <View class="flex-1 min-w-0 flex-row items-center gap-2">
      <Popover
        placement="left"
        align="start"
        offset={8}
        popupClass="p-3 rounded-lg border border-border bg-popover shadow-lg"
        trigger={
          <View role="button" accessibilityLabel={`${props.label} colour`} class="h-7 w-9 items-center justify-center rounded-md border border-border focus-visible:outline-2 focus-visible:outline-ring" style={{ backgroundColor: props.value ?? "transparent" }}>
            {none() ? <Icon name="none" size={18} /> : null}
          </View>
        }
      >
        <ColorPicker class="w-[204px] gap-3" value={props.value ?? "#808080"} onChangeEnd={({ formatted }) => props.onPick(formatted)}>
          <ColorArea class="h-32" panelClass="rounded-md" thumbClass={THUMB} fillThumb accessibilityLabel="Shade" />
          <ColorSlider class="h-3.5" trackClass="h-3 rounded-full" thumbClass={THUMB} fillThumb accessibilityLabel="Hue" />
          <View class="flex-row flex-wrap gap-1.5">
            {COLORS.map((c) => (
              <View
                onPress={() => props.onPick(c)}
                role="button"
                accessibilityLabel={`${props.label} ${c}`}
                class="h-7 w-7 rounded-md border"
                classList={{ "border-border": props.value !== c, "border-2 border-primary": props.value === c }}
                style={{ backgroundColor: c }}
              />
            ))}
          </View>
        </ColorPicker>
      </Popover>
      <Field label={`${props.label} code`} value={props.value ?? "none"} onCommit={(v) => props.onPick(v || "none")} />
      {props.canBeNone ? <IconButton small icon="none" label={`No ${props.label.toLowerCase()}`} on={none()} side="top" onPress={() => props.onPick("none")} /> : null}
    </View>
  );
}

/** Where the one selected shape is. */
function Place() {
  const shape = () => scene()?.shape;
  const cell = (label: string, name: "x" | "y" | "w" | "h" | "rot", title: string, suffix?: string) => (
    <View class="flex-1 min-w-0 flex-row items-center gap-2">
      <Text class="w-[34px] text-sm text-muted-foreground">{label}</Text>
      <Scrub label={title} value={shape()?.[name] ?? 0} suffix={suffix} min={name === "w" || name === "h" ? 1 : undefined} onCommit={(v) => run({ do: "place", [name]: v })} />
    </View>
  );
  return (
    <Section title="Position and size">
      <View class="flex-row gap-2">{cell("X", "x", "Left")}{cell("Y", "y", "Top")}</View>
      <View class="flex-row gap-2">{cell("W", "w", "Width")}{cell("H", "h", "Height")}</View>
      <View class="flex-row gap-2">{cell("Turn", "rot", "Turn", "°")}<View class="flex-1" /></View>
    </Section>
  );
}

export function Properties() {
  const style = () => scene()?.style;
  const one = computed(() => !!scene()?.shape);
  const any = computed(() => !!scene()?.selected);
  const can = computed(() => !!scene()?.canTween);
  const what = () => {
    const n = scene()?.selected ?? 0;
    return n === 0 ? "Next drawing" : n === 1 ? "Selected shape" : `${n} shapes`;
  };
  return (
    <Scroll class="flex-1">
      {one() ? <Place /> : null}
      <Section title="Fill and outline" note={what()}>
        <Colour label="Fill" canBeNone value={style()?.fill ?? null} onPick={(fill) => run({ do: "style", fill })} />
        <Colour label="Outline" canBeNone value={style()?.stroke ?? null} onPick={(stroke) => run({ do: "style", stroke })} />
        <Line label="Width"><Scrub label="Outline width" value={style()?.width ?? 4} min={0} step={0.5} onCommit={(width) => run({ do: "style", width })} /></Line>
        <Line label="Opacity"><Scrub label="Opacity" suffix="%" value={(style()?.opacity ?? 1) * 100} min={0} max={100} onCommit={(v) => run({ do: "style", opacity: v / 100 })} /></Line>
        {any() ? (
          <View class="pt-1 flex-row gap-1.5">
            <Button label="To front" onPress={() => run({ do: "order", front: true })} />
            <Button label="To back" onPress={() => run({ do: "order", front: false })} />
            <Button label="Delete" onPress={() => run({ do: "delete" })} />
          </View>
        ) : null}
      </Section>
      <Section title="In between">
        {can() ? (
          <View class="flex-row flex-wrap gap-1.5">
            {EASES.map((e) => <Button label={e.label} hint={`In between: ${e.label}`} on={scene()?.tween === e.id} onPress={() => run({ do: "set_tween", tween: e.id })} />)}
          </View>
        ) : (
          <Text class="text-sm text-muted-foreground">Go to a later frame and change the drawing. Then choose how it gets there.</Text>
        )}
      </Section>
      <Section title="Scene" note={nameOf(scene()?.path ?? "")}>
        <Line label="Frames"><Scrub label="Frames" value={scene()?.length ?? 1} min={1} onCommit={(v) => run({ do: "set_length", length: Math.round(v) })} /></Line>
        <Line label="Speed"><Scrub label="Frames per second" suffix=" fps" value={scene()?.fps ?? 24} min={1} onCommit={(v) => run({ do: "set_fps", fps: Math.round(v) })} /></Line>
        <Colour label="Background" value={scene()?.background || null} onPick={(color) => run({ do: "set_background", color })} />
      </Section>
    </Scroll>
  );
}
