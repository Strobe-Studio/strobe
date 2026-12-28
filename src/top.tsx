// The top row: the menu, the tabs, Play, Export and the panel button.
import { computed, effect, keymap, Scroll, type ScrollRef, signal, Text, untracked, View } from "nsh";
import { ContextMenu, Menu, MenuItem, MenuSeparator, Toolbar } from "nsh/base";
import { titleBar } from "nsh/desktop";
import { command, everyCommand, keyOf, labelOf, MENUS } from "./commands";
import { copyPath } from "./files";
import { Icon } from "./icons";
import { project } from "./studio";
import { close, closeOthers, inFront, isFile, isUnsaved, kindOf, menuOn, move, nameOf, open, openToSide, panelOn, panelSide, panelWidth, panes, PLAY, playable, ratio } from "./tabs";
import { IconButton, Item, POPUP, RING } from "./ui";

export const TOP = 40;
/** A tab stands on the page. The room below its name puts the name in the middle of the whole row. */
const TAB = 36;
const LIFT = 4;
/** Tabs get no narrower than this. Then the row scrolls. */
const NARROW = 134;
const WIDE = 220;
/** What a tab carries while it is dragged. */
export const tabIn = (value: unknown) => (value as { tab?: string } | null)?.tab;
/** Where a dragged tab would land in the row. */
const landing = signal<{ pane: number; at: number } | null>(null);
/** About how wide a tab wants to be. */
const wants = (path: string) => Math.min(WIDE, 70 + nameOf(path).length * 7.6);
/** The widest a tab may be so that all of them fit. */
function fitting(paths: string[], room: number) {
  let left = room;
  const all = paths.map(wants).sort((a, b) => a - b);
  for (let i = 0; i < all.length; i++) {
    const share = left / (all.length - i);
    if (all[i] > share) return Math.max(NARROW, Math.floor(share));
    left -= all[i];
  }
  return WIDE;
}

function TabView(props: { path: string; pane: number; max: number }) {
  const tabs = () => panes()[props.pane]?.tabs ?? [];
  const on = computed(() => panes()[props.pane]?.on === props.path);
  const at = computed(() => tabs().indexOf(props.path));
  const unsaved = computed(() => isUnsaved(props.path));
  /** A thin line between two tabs that both lie back. */
  const line = computed(() => !on() && at() < tabs().length - 1 && tabs()[at() + 1] !== panes()[props.pane]?.on);
  const mark = (side: number) => landing()?.pane === props.pane && landing()?.at === at() + side;
  const over = (x: number, width: number) => at() + (x > width / 2 ? 1 : 0);
  return (
    <ContextMenu
      popupClass={POPUP}
      trigger={
        <View
          role="tab"
          accessibilityLabel={nameOf(props.path)}
          accessibilityState={{ selected: on() }}
          class={`group pl-3 pr-1.5 flex-row items-center gap-2 rounded-t-lg data-dragging:opacity-50 ${RING}`}
          classList={{ "bg-background": on(), "hover:bg-card": !on() }}
          style={{ height: TAB, paddingBottom: LIFT, width: wants(props.path) > props.max ? props.max : undefined }}
          onPress={() => open(props.path)}
          onAuxClick={(e) => e.button === "middle" && close(props.path)}
          dragValue={{ tab: props.path }}
          dragPreview={
            <View class="h-8 px-3 flex-row items-center gap-2 rounded-md border border-border bg-popover shadow-lg">
              <Icon name={kindOf(props.path)} size={15} />
              <Text class="text-sm text-foreground">{nameOf(props.path)}</Text>
            </View>
          }
          canDrop={(v) => !!tabIn(v)}
          onDragOver={({ x, width }) => landing.set({ pane: props.pane, at: over(x, width) })}
          onDragLeave={() => landing.set(null)}
          onDrop={({ value, x, width }) => {
            landing.set(null);
            move(tabIn(value)!, props.pane, over(x, width));
          }}
        >
          <Icon name={kindOf(props.path)} size={15} class={on() ? "tint-foreground" : "tint-muted-foreground"} />
          <Text class="flex-1 min-w-0 text-sm truncate" classList={{ "text-foreground": on(), "text-muted-foreground": !on() }}>{nameOf(props.path)}</Text>
          <View
            role="button"
            accessibilityLabel={`Close ${nameOf(props.path)}`}
            onPress={() => close(props.path)}
            class="shrink-0 h-5 w-5 items-center justify-center rounded hover:bg-accent"
            classList={{ "opacity-0 group-hover:opacity-100": !on() && !unsaved() }}
          >
            <Icon name={unsaved() ? "dot" : "close"} size={14} class={unsaved() ? "tint-foreground" : "tint-muted-foreground"} />
          </View>
          {line() ? <View class="absolute w-px bg-border" style={{ right: 0, top: 8, height: 16 }} /> : null}
          {mark(0) ? <View class="absolute w-0.5 rounded-full bg-primary" style={{ left: 0, top: 5, bottom: 5 }} /> : null}
          {mark(1) && at() === tabs().length - 1 ? <View class="absolute w-0.5 rounded-full bg-primary" style={{ right: 0, top: 5, bottom: 5 }} /> : null}
        </View>
      }
    >
      <Item label="Close" keys={keyOf("close")} onSelect={() => close(props.path)} />
      <Item label="Close others" off={tabs().length < 2} onSelect={() => closeOthers(props.path)} />
      <Item label="Open to the side" onSelect={() => openToSide(props.path)} />
      {isFile(props.path) ? <Item label="Copy path" onSelect={() => copyPath(props.path)} /> : null}
    </ContextMenu>
  );
}

function Tabs(props: { pane: number }) {
  let scroll: ScrollRef | undefined;
  const places = new Map<string, { x: number; width: number }>();
  const view = { left: 0, width: 0 };
  const room = signal(1000);
  const tabs = computed(() => panes()[props.pane]?.tabs ?? []);
  const on = computed(() => panes()[props.pane]?.on);
  const max = computed(() => fitting(tabs(), room()));
  /** Even the narrowest tabs do not fit. */
  const crowded = computed(() => tabs().reduce((sum, t) => sum + Math.min(NARROW, wants(t)), 0) > room());
  const reveal = () => {
    const p = places.get(untracked(on) ?? "");
    if (!p || !view.width) return;
    if (p.x < view.left) scroll?.scrollTo({ x: p.x, animated: false });
    else if (p.x + p.width > view.left + view.width) scroll?.scrollTo({ x: p.x + p.width - view.width, animated: false });
  };
  effect(() => {
    on();
    setTimeout(reveal, 0);
  });
  return (
    <View
      class="flex-1 min-w-0 flex-row items-end"
      onLayout={({ bounds }) => room.set(bounds.size.width)}
      canDrop={(v) => !!tabIn(v)}
      onDragOver={() => landing.set({ pane: props.pane, at: tabs().length })}
      onDragLeave={() => landing.set(null)}
      onDrop={({ value }) => {
        landing.set(null);
        move(tabIn(value)!, props.pane);
      }}
    >
      <Scroll
        horizontal
        scrollbar={false}
        class="shrink min-w-0"
        style={{ height: TAB }}
        role="tablist"
        accessibilityLabel={props.pane ? "Tabs at the right" : "Tabs"}
        ref={(r: ScrollRef) => (scroll = r)}
        onScroll={(e) => (view.left = e.offset.x)}
        onLayout={({ bounds }) => {
          view.width = bounds.size.width;
          reveal();
        }}
        onWheel={(e) => scroll?.scrollTo({ x: Math.max(0, view.left + (e.delta.x || e.delta.y) * (e.deltaMode === "lines" ? 40 : 1)), animated: false })}
      >
        <View class="flex-row">
          <Each of={tabs()}>
            {(t) => (
              <View onLayout={({ bounds }) => {
                places.set(t(), { x: bounds.origin.x, width: bounds.size.width });
                if (t() === untracked(on)) reveal();
              }}>
                <TabView path={t()} pane={props.pane} max={max()} />
              </View>
            )}
          </Each>
        </View>
      </Scroll>
      {crowded() ? (
        <View class="shrink-0 px-1 justify-center" style={{ height: TOP }}>
          <Menu
            popupClass={POPUP}
            align="end"
            offset={4}
            trigger={<View role="button" accessibilityLabel="All open tabs" class={`h-8 w-7 items-center justify-center rounded-md hover:bg-muted aria-expanded:bg-muted ${RING}`}><Icon name="down" size={16} /></View>}
          >
            <Scroll class="max-h-[532px] min-w-[240px]">
              {tabs().map((t) => (
                <MenuItem onSelect={() => open(t)} class="h-7 px-2.5 flex-row items-center gap-2 rounded-md hover:bg-accent focus:bg-accent">
                  <Icon name={kindOf(t)} size={15} />
                  <Text class="flex-1 text-sm" classList={{ "text-foreground": t === on(), "text-muted-foreground": t !== on() }}>{nameOf(t)}</Text>
                  {isUnsaved(t) ? <Icon name="dot" size={14} /> : null}
                </MenuItem>
              ))}
            </Scroll>
          </Menu>
        </View>
      ) : null}
    </View>
  );
}

/** When a press closed the menu. The same press on the menu's button must not open it again. */
let closed = 0;
const toggleMenu = () => (menuOn() || Date.now() - closed > 300) && menuOn.update((on) => !on);

/** The menu, in the place of the tabs while it is open. The first one is open at once, and the pointer opens the others. */
function MenuRow() {
  const at = signal<string | null>(null);
  // Later, when the names have their places.
  setTimeout(() => at.set(MENUS[0]));
  /** When the pointer opened a menu. Whoever presses the name too, out of habit, wants it open. */
  let slid = 0;
  const slide = (m: string) => {
    if (!at() || at() === m) return;
    slid = Date.now();
    at.set(m);
  };
  const leave = () => {
    at.set(null);
    closed = Date.now();
    menuOn.set(false);
  };
  return (
    <Toolbar accessibilityLabel="Menu bar" class="flex-1 flex-row items-center gap-0.5">
      {MENUS.map((m) => (
        <Menu
          popupClass={POPUP}
          offset={4}
          open={at() === m}
          onOpenChange={({ open, reason }) => (open ? at.set(m) : at() === m && !(reason === "triggerPress" && Date.now() - slid < 600) && leave())}
          trigger={<View role="button" accessibilityLabel={m} onMouseEnter={() => slide(m)} class={`h-8 px-2.5 justify-center rounded-md hover:bg-muted aria-expanded:bg-muted ${RING}`}><Text class="text-sm text-foreground">{m}</Text></View>}
        >
          {everyCommand().filter((c) => c.menu === m).map((c) => (
            <View>
              {c.line ? <MenuSeparator class="my-1 h-px bg-border" /> : null}
              <Item label={c.short ?? labelOf(c)} keys={keyOf(c.id)} off={c.off?.()} onSelect={c.run} />
            </View>
          ))}
        </Menu>
      ))}
    </Toolbar>
  );
}

/** A button with a word beside its icon. */
const WORD = `h-8 px-2.5 flex-row items-center gap-1.5 rounded-md hover:bg-muted aria-expanded:bg-muted ${RING}`;

export function TopRow() {
  const two = computed(() => panes().length > 1 && !menuOn());
  const none = computed(() => !project());
  const buttons = signal(220);
  /** How wide the panel is at this side. The tabs stand over the pages, not over the panel. */
  const panel = (side: "left" | "right") => (panelOn() && !none() && panelSide() === side ? panelWidth() : 0);
  /** Room for the row's buttons, which stand over a panel at the right. */
  const right = () => Math.max(panel("right"), buttons());
  const row = signal(0);
  /** With two sides, where the right one begins. Its tabs always keep a little room. */
  const middle = () => Math.max(panel("left") + NARROW, Math.min(panel("left") + ratio() * (row() - panel("left") - panel("right")), row() - right() - NARROW));
  return (
    <View desktop={{ windowDrag: true }} class="flex-row bg-sidebar" style={{ height: TOP, paddingRight: right() }} onLayout={({ bounds }) => row.set(bounds.size.width)}>
      <View class="min-w-0 flex-row" style={{ flexGrow: two() ? 0 : 1, flexShrink: 1, flexBasis: two() ? middle() : 0 }}>
        <View class="shrink-0 pr-1.5 flex-row items-center" style={{ paddingLeft: titleBar().left + 6, minWidth: menuOn() ? 0 : panel("left") }}>
          <IconButton icon="menu" label="Menu" on={menuOn()} onPress={toggleMenu} />
        </View>
        {menuOn() ? <MenuRow /> : <Tabs pane={0} />}
      </View>
      {two() ? <View class="min-w-0 flex-row" style={{ flexGrow: 1, flexShrink: 1, flexBasis: 0 }}><Tabs pane={1} /></View> : null}
      <View class="absolute top-0 bottom-0 right-0 pl-1.5 flex-row items-center gap-1" style={{ paddingRight: titleBar().right + 6 }} onLayout={({ bounds }) => buttons.set(bounds.size.width)}>
        <View
          role="button"
          accessibilityLabel={`${labelOf(command("game"))}${keyOf("game") ? ` (${keymap.label(keyOf("game")!)})` : ""}`}
          accessibilityState={{ disabled: !!command("game").off?.() }}
          onPress={() => !command("game").off?.() && command("game").run()}
          class={WORD}
          classList={{ "opacity-40": !!command("game").off?.() }}
        >
          <Icon name={inFront() === PLAY ? "stop" : "play"} size={14} class="tint-foreground" />
          <Text class="w-8 text-sm text-foreground">{labelOf(command("game"))}</Text>
        </View>
        <Menu
          popupClass={POPUP}
          align="end"
          offset={4}
          trigger={
            <View role="button" accessibilityLabel="Export" class={WORD} classList={{ "opacity-40": !playable() }}>
              <Icon name="export" size={15} class="tint-foreground" />
              <Text class="text-sm text-foreground">Export</Text>
            </View>
          }
        >
          <Item label="This frame as a picture (PNG)" off={!playable()} onSelect={command("export-png").run} />
          <Item label="Video (MP4)" keys={keyOf("export-mp4")} off={!playable()} onSelect={command("export-mp4").run} />
        </Menu>
        <IconButton icon="panel" label={labelOf(command("panel"))} keys={keyOf("panel")} on={panelOn()} onPress={command("panel").run} />
      </View>
    </View>
  );
}
