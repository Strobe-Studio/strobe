// The small parts the window is made of.
import { effect, type InputRef, type JSX, keymap, linkedSignal, signal, Text, View } from "nsh";
import { Input, MenuItem, Tooltip } from "nsh/base";
import { Icon, type IconName } from "./icons";

export const POPUP = "min-w-52 p-1 rounded-lg border border-border bg-popover shadow-lg";
export const RING = "focus-visible:outline-2 focus-visible:-outline-offset-2 focus-visible:outline-ring";

export function Button(props: { label: string; on?: boolean; off?: boolean; main?: boolean; hint?: string; onPress: () => void }) {
  return (
    <View
      onPress={() => !props.off && props.onPress()}
      role="button"
      accessibilityLabel={props.hint ?? props.label}
      accessibilityState={{ disabled: !!props.off, selected: !!props.on }}
      class={`h-7 px-2.5 items-center justify-center rounded-md bg-muted hover:bg-accent ${RING}`}
      classList={{ "bg-accent": !!props.on, "opacity-40": !!props.off, "bg-primary hover:bg-primary/90": !!props.main }}
    >
      <Text class="text-sm" classList={{ "font-medium text-primary-foreground": !!props.main, "text-foreground": !props.main }}>{props.label}</Text>
    </View>
  );
}

/** A button that is only an icon. Its name and shortcut show when the pointer rests on it. */
export function IconButton(props: {
  icon: IconName; label: string; keys?: string; on?: boolean; off?: boolean; strong?: boolean; small?: boolean; side?: "top" | "bottom" | "left" | "right"; onPress: () => void;
}) {
  const name = () => (props.keys ? `${props.label} (${keymap.label(props.keys)})` : props.label);
  return (
    <View
      onPress={() => !props.off && props.onPress()}
      role="button"
      accessibilityLabel={name()}
      accessibilityState={{ disabled: !!props.off, selected: !!props.on }}
      class={`shrink-0 items-center justify-center rounded-md hover:bg-muted ${RING}`}
      classList={{ "h-8 w-8": !props.small, "h-6 w-6": !!props.small, "opacity-35": !!props.off, "bg-accent": !!props.on && !props.strong, "bg-primary hover:bg-primary": !!props.on && !!props.strong }}
      tooltip={
        <Tooltip placement={props.side ?? "bottom"} class="px-2 py-1 rounded-md border border-border bg-popover shadow-md">
          <Text class="text-xs text-foreground">{name()}</Text>
        </Tooltip>
      }
    >
      <Icon name={props.icon} size={props.small ? 14 : 16} class={props.on ? (props.strong ? "tint-primary-foreground" : "tint-foreground") : "tint-muted-foreground"} />
    </View>
  );
}

/** A line of a menu. */
export function Item(props: { label: string; keys?: string; off?: boolean; onSelect: () => void }) {
  return (
    <MenuItem disabled={!!props.off} onSelect={props.onSelect} class="h-7 px-2.5 flex-row items-center gap-8 rounded-md hover:bg-accent focus:bg-accent disabled:opacity-40">
      <Text class="flex-1 text-sm text-foreground">{props.label}</Text>
      {props.keys ? <Text class="text-xs text-muted-foreground">{keymap.label(props.keys)}</Text> : null}
    </MenuItem>
  );
}

/** A part of the right panel under its own header. A press on the header folds it. */
export function Section(props: { title: string; note?: string; children?: JSX.Element }) {
  const open = signal(true);
  return (
    <View>
      <View
        onPress={() => open.update((o) => !o)}
        role="button"
        accessibilityLabel={`${props.title} section`}
        accessibilityState={{ expanded: open() }}
        class={`h-7 pl-1.5 pr-3 flex-row items-center gap-1 bg-muted ${RING}`}
      >
        <Icon name={open() ? "down" : "right"} size={14} />
        <Text class="text-xs font-semibold text-foreground">{props.title}</Text>
        <Text class="flex-1 min-w-0 text-xs text-right text-muted-foreground truncate">{props.note ?? ""}</Text>
      </View>
      <View class="px-3 pt-2.5 pb-3.5 gap-2" classList={{ hidden: !open() }}>{props.children}</View>
    </View>
  );
}

/** A label with something to set at its right. */
export function Line(props: { label: string; children?: JSX.Element }) {
  return (
    <View class="min-h-7 flex-row items-center gap-2">
      <Text class="w-[82px] text-sm text-muted-foreground">{props.label}</Text>
      <View class="flex-1 min-w-0 flex-row items-center gap-2">{props.children}</View>
    </View>
  );
}

/** Text that is applied on Enter or when it is left. Escape takes it back. */
export function Field(props: { label: string; value: string; autoFocus?: boolean; /** Whether it should get the cursor now. */ wanted?: boolean; onCommit: (value: string) => void; onLeave?: () => void }) {
  const draft = linkedSignal(() => props.value);
  let open = false;
  let field: InputRef | undefined;
  effect(() => {
    if (props.wanted) setTimeout(() => field?.focus(), 50);
  });
  const leave = (keep: boolean) => {
    if (!open) return;
    open = false;
    const value = draft().trim();
    if (keep && value !== props.value) props.onCommit(value);
    else draft.set(props.value);
    props.onLeave?.();
  };
  return (
    <Input
      ref={(r: InputRef) => (field = r)}
      class="h-7 flex-1 min-w-0 px-2 rounded-md bg-input text-sm text-foreground"
      accessibilityLabel={props.label}
      value={draft()}
      autoFocus={props.autoFocus}
      selectTextOnFocus
      onChange={({ value }) => draft.set(value)}
      onKeyPress={({ key }) => key === "Escape" && leave(false)}
      onFocus={() => (open = true)}
      onSubmit={() => leave(true)}
      onBlur={() => leave(true)}
    />
  );
}

/** A number, as in Flash: drag it left or right, or press it to type. Shift goes ten times as fast. */
export function Scrub(props: { label: string; value: number; suffix?: string; min?: number; max?: number; step?: number; /** After the point: 1 unless told. */ digits?: number; onCommit: (value: number) => void }) {
  const draft = signal<number | null>(null);
  const editing = signal(false);
  const tidy = (n: number) => Number(n.toFixed(props.digits ?? 1));
  const fit = (n: number) => tidy(Math.min(props.max ?? Infinity, Math.max(props.min ?? -Infinity, n)));
  let from = { x: 0, value: 0 };
  let moved = false;
  const shown = () => String(tidy(draft() ?? props.value));
  return (
    <View class="flex-1 min-w-0 h-7 flex-row items-center">
      {editing() ? (
        <Field
          label={props.label}
          value={shown()}
          autoFocus
          onCommit={(v) => v !== "" && Number.isFinite(Number(v)) && props.onCommit(fit(Number(v)))}
          onLeave={() => editing.set(false)}
        />
      ) : (
        <View
          role="button"
          accessibilityLabel={props.label}
          accessibilityValue={{ text: shown() }}
          class={`h-7 min-w-8 flex-row items-center rounded ${RING}`}
          style={{ cursor: "ew-resize" }}
          onTouchStart={(e) => {
            from = { x: e.pageX, value: props.value };
            moved = false;
          }}
          onTouchMove={(e) => {
            const by = Math.round((e.pageX - from.x) / 2);
            if (by) moved = true;
            if (moved) draft.set(fit(from.value + by * (props.step ?? 1) * (e.modifiers.shift ? 10 : 1)));
          }}
          onTouchEnd={() => {
            const to = draft();
            draft.set(null);
            if (to !== null && to !== tidy(props.value)) props.onCommit(to);
          }}
          onTouchCancel={() => draft.set(null)}
          onPress={() => !moved && editing.set(true)}
        >
          <Text class="text-sm text-chart-4 underline decoration-dotted">{shown()}</Text>
          {props.suffix ? <Text class="text-sm text-muted-foreground">{props.suffix}</Text> : null}
        </View>
      )}
    </View>
  );
}

/** Two versions exist: ours and the one in the file. */
export function Conflict(props: { what: string; onTheirs: () => void; onMine: () => void }) {
  return (
    <View class="flex-row items-center gap-2 px-4 py-2 bg-muted">
      <Text class="flex-1 text-sm text-foreground">{`This ${props.what} was also changed outside this window. Which version do you want to keep?`}</Text>
      <Button label="Theirs" onPress={props.onTheirs} />
      <Button label="Mine" main onPress={props.onMine} />
    </View>
  );
}

/** A thin strip to drag. It reports how far the pointer went since the last report. */
export function Handle(props: { label: string; row?: boolean; class?: string; style?: { left?: number | `${number}%`; right?: number; top?: `${number}%` }; onMove: (by: number) => void }) {
  let last = 0;
  return (
    <View
      accessibilityLabel={props.label}
      class={`absolute z-10 hover:bg-primary/40 ${props.class ?? ""}`}
      style={{ ...props.style, cursor: props.row ? "row-resize" : "col-resize" }}
      onTouchStart={(e) => (last = props.row ? e.pageY : e.pageX)}
      onTouchMove={(e) => {
        const at = props.row ? e.pageY : e.pageX;
        props.onMove(at - last);
        last = at;
      }}
    />
  );
}
