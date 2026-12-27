// The Play tab: the running game, a thin row to pause it, step it and start it again, its mistakes and its console.
import { computed, effect, gpuView, keymap, type KeyEvent, lifecycle, List, type ListRef, cleanup, platform, Text, untracked, View, type ViewRef, type WheelEvent } from "nsh";
import { badLine, clearConsole, consoleOn, foldConsole, game, gameKeys, input, type Line, lines, pauseGame, type Place, skipMistake, stepGame, wantsKeys } from "./game";
import { Icon } from "./icons";
import { focusMode, nameOf, openAt, playAgain } from "./tabs";
import { Button, IconButton, RING } from "./ui";

const Surface = gpuView("strobe/game", { props: [] });

const placeOf = (at: Place) => (at.line ? `${at.path}:${at.line}` : at.path);
const openPlace = (at: Place) => openAt(at.path, at.line, at.column);
const alike = (a: unknown, b: unknown) => JSON.stringify(a) === JSON.stringify(b);

// ---- the mouse, fingers and keys ----

let area: ViewRef | undefined;
/** The press that is on its way through the window began on the game. */
let onGame = false;
/** A press beside the game takes the keys from it. */
export function pressedAnywhere() {
  if (!onGame && gameKeys()) area?.blur();
  onGame = false;
}

function leave() {
  gameKeys.set(false);
  input({ do: "leave" });
}

/** Keys with Ctrl or Cmd are the window's, but one that is let go is always told: it may have gone down before. */
function key(e: KeyEvent, down: boolean) {
  const { control, platform, alt } = e.modifiers;
  if (down && (control || platform) && e.key !== "Control") return;
  input({ do: "key", code: e.code, key: e.key, typed: down && !alt && [...e.key].length === 1 ? e.key : "", down });
}

// What one notch of a mouse's wheel is: three lines on Windows, elsewhere one. A touchpad tells points.
const NOTCH = { lines: platform.os === "windows" ? 3 : 1, points: 100 };
/** On Windows a pinch on the touchpad comes as the wheel with Ctrl. */
function wheel(e: WheelEvent) {
  if (!e.modifiers.control && e.delta.y) input({ do: "wheel", by: e.delta.y / NOTCH[e.deltaMode] });
}

function Screen() {
  let size = { width: 1, height: 1 };
  let pressed = false;
  // Beside the view a button that was held is let go without a press.
  const point = (x: number, y: number, down: boolean, more: object = {}) => {
    const [px, py] = [x / size.width, y / size.height];
    input({ do: "pointer", id: 0, x: px, y: py, down, here: px >= 0 && px <= 1 && py >= 0 && py <= 1, ...more });
  };
  type Touch = { locationX: number; locationY: number; identifier: number; pointerType: string };
  const touch = (down: boolean) => (e: { changedTouches: Touch[] }) => {
    for (const t of e.changedTouches) {
      const glass = t.pointerType === "touch";
      if (!glass) pressed = down;
      point(t.locationX, t.locationY, down, glass ? { id: t.identifier + 1, touch: true } : {});
    }
  };
  effect(() => {
    wantsKeys();
    setTimeout(() => area?.focus());
  });
  effect(() => {
    if (lifecycle() !== "active") input({ do: "leave" });
  });
  cleanup(leave);
  return (
    <Surface
      ref={(r: ViewRef) => (area = r)}
      testID="game"
      accessibilityLabel="Game"
      accessibilityValue={{ text: `Step ${game().step}` }}
      class="flex-1 min-h-0"
      focusable
      captureKeys="all"
      onFocus={() => gameKeys.set(true)}
      onBlur={leave}
      // The game is something to press. What a press does is the game's, which hears of it as a touch.
      onPress={() => {}}
      onKeyDown={(e) => key(e, true)}
      onKeyUp={(e) => key(e, false)}
      onLayout={({ bounds }) => (size = bounds.size)}
      onTouchStart={(e) => {
        onGame = true;
        if (!untracked(gameKeys)) area?.focus();
        touch(true)(e);
      }}
      onTouchMove={touch(true)}
      onTouchEnd={touch(false)}
      onTouchCancel={(e) => touch(false)({ changedTouches: e.changedTouches.map((t) => ({ ...t, locationX: -1e6, locationY: -1e6 })) })}
      onMouseEnter={(e) => pressed || point(e.position.x, e.position.y, false)}
      onMouseMove={(e) => pressed || point(e.position.x, e.position.y, false)}
      onMouseLeave={() => pressed || point(-1e6, -1e6, false)}
      onWheel={wheel}
    />
  );
}

// ---- when something is wrong ----

/** What keeps the game from starting, a row for each. */
function Wrongs() {
  const all = computed(() => game().wrong, { equals: alike });
  return (
    <View role="alert" class="flex-1 min-h-0 px-6 py-5 gap-3">
      <Text class="text-sm font-semibold text-foreground">The game cannot start yet.</Text>
      <List class="flex-1 min-h-0" each={all()} keyExtractor={(w) => `${placeOf(w)}:${w.column} ${w.says}`}>
        {(w) => (
          <View class="py-1.5 flex-row items-start gap-4">
            <View class="flex-1 min-w-0 gap-0.5">
              <Text class="text-sm font-semibold text-foreground">{placeOf(w())}</Text>
              <Text class="text-sm text-muted-foreground">{w().says}</Text>
            </View>
            {w().path ? <Button label="Open" hint={`Open ${placeOf(w())}`} onPress={() => openPlace(w())} /> : null}
          </View>
        )}
      </List>
    </View>
  );
}

/** What went wrong while it runs, over the lower edge of the game. */
function Trouble() {
  const error = computed(() => game().error, { equals: alike });
  return (
    <View role="alert" class="absolute left-0 right-0 bottom-0 px-4 py-2.5 flex-row items-center gap-4 bg-popover">
      {error() ? (
        <View class="flex-1 min-w-0 gap-1">
          <View class="flex-row items-start gap-2.5">
            <Text class="shrink-0 text-sm font-semibold text-foreground">{placeOf(error()!)}</Text>
            <Text class="flex-1 min-w-0 text-sm text-foreground">{error()!.says}</Text>
          </View>
          {badLine() ? <Text class="font-mono text-xs text-muted-foreground truncate">{badLine()}</Text> : null}
        </View>
      ) : (
        <Text class="flex-1 min-w-0 text-sm text-foreground">{game().trouble ?? ""}</Text>
      )}
      <View class="shrink-0 flex-row gap-2">
        {error() ? <Button label="Open" onPress={() => openPlace(error()!)} /> : null}
        {error() ? <Button label="Go on" onPress={skipMistake} /> : null}
        <Button label="Start again" onPress={playAgain} />
      </View>
    </View>
  );
}

// ---- the console ----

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
      class="h-36 pb-1.5"
      each={lines()}
      keyExtractor={(l) => `${l.kind} ${placeOf(l)}:${l.column} ${l.says}`}
      initialScrollAtEnd
      onScroll={(e) => (atEnd = e.offset.y + e.size.height > e.contentSize.height - 24)}
    >
      {(l) => <ConsoleRow line={l()} />}
    </List>
  );
}

/** The row below the game, and the console under it. */
function Below() {
  const some = computed(() => lines().length > 0);
  return (
    <View>
      <View class="h-8 px-2 flex-row items-center">
        <View class="flex-1 flex-row">
          <View role="button" accessibilityLabel="Console" accessibilityState={{ expanded: consoleOn() }} onPress={foldConsole} class={`h-6 pl-1 pr-2 flex-row items-center gap-1 rounded-md hover:bg-muted ${RING}`}>
            <Icon name={consoleOn() ? "down" : "right"} size={14} />
            <Text class="text-xs text-muted-foreground">Console</Text>
          </View>
        </View>
        <Text class="text-xs text-muted-foreground">{`${keymap.label("mod+enter")} goes back.`}</Text>
        <View class="flex-1 flex-row justify-end">
          {some() ? (
            <View role="button" accessibilityLabel="Clear the console" onPress={clearConsole} class={`h-6 px-2 justify-center rounded-md hover:bg-muted ${RING}`}>
              <Text class="text-xs text-muted-foreground">Clear</Text>
            </View>
          ) : null}
        </View>
      </View>
      {consoleOn() ? <ConsoleLines /> : null}
    </View>
  );
}

export function PlayPage() {
  const stuck = computed(() => game().wrong.length > 0);
  const wrong = computed(() => !!game().trouble || !!game().error);
  const still = computed(() => game().paused);
  // Behind a mistake it goes on from there.
  const off = computed(() => !game().on || !!game().error);
  return (
    <View class="flex-1 min-h-0">
      {focusMode() ? null : (
        <View role="toolbar" accessibilityLabel="The game" class="h-10 px-2 flex-row items-center gap-0.5">
          <IconButton icon="again" label="Start again" onPress={playAgain} />
          <IconButton icon={still() ? "play" : "pause"} label={still() ? "Go on" : "Pause"} off={off()} onPress={() => pauseGame(!still())} />
          <IconButton icon="step" label="One step" off={off()} onPress={stepGame} />
          <Text class="flex-1 min-w-0 pl-2 text-sm text-muted-foreground truncate">{nameOf(game().scene)}</Text>
        </View>
      )}
      {stuck() ? (
        <Wrongs />
      ) : (
        <View class="flex-1 min-h-0">
          <Screen />
          {wrong() ? <Trouble /> : null}
        </View>
      )}
      {focusMode() ? null : <Below />}
    </View>
  );
}
