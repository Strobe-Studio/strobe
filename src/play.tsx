// The Play tab: the running game, a thin row to pause it, step it and start it again, and its mistakes.
import { computed, effect, gpuView, type KeyEvent, lifecycle, List, cleanup, platform, Text, untracked, View, type ViewRef, type WheelEvent } from "nsh";
import { Menu } from "nsh/base";
import { badLine, forgetSaves, game, gameKeys, hasSaves, input, pauseGame, type Place, skipMistake, stepGame, wantsKeys } from "./game";
import { Icon } from "./icons";
import { setSetting, setting } from "./settings";
import { attempt, isBlank } from "./studio";
import { focusMode, nameOf, openAt, playAgain } from "./tabs";
import { Button, IconButton, Item, POPUP, RING } from "./ui";

const Surface = gpuView("strobe/game", { props: [] });

export const placeOf = (at: Place) => (at.line ? `${at.path}:${at.line}` : at.path);
export const openPlace = (at: Place) => openAt(at.path, at.line, at.column);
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

/** Nothing is drawn in the scene, so nothing can be seen. That is no mistake, but one wonders. */
function Blank() {
  return (
    <View class="absolute left-0 right-0 top-0 bottom-0 items-center justify-center" style={{ pointerEvents: "none" }}>
      <View class="max-w-[460px] px-5 py-4 gap-1 rounded-lg border border-border bg-popover">
        <Text class="text-sm font-semibold text-foreground">{`${nameOf(game().scene)} is still empty.`}</Text>
        <Text class="text-sm text-muted-foreground">Nothing is drawn in it and it has no code, so there is nothing to play yet.</Text>
      </View>
    </View>
  );
}

export function PlayPage() {
  // The game's state comes ten times a second, and this reads the scene's file: asked only for another scene or a new start.
  const name = computed(() => game().scene);
  const blank = computed(() => (wantsKeys(), !!name() && isBlank(name())));
  const stuck = computed(() => game().wrong.length > 0);
  const wrong = computed(() => !!game().trouble || !!game().error);
  const still = computed(() => game().paused);
  // The same for all of Strobe, and it stays so.
  const hears = computed(() => setting<boolean>("sound.on") !== false);
  // Behind a mistake it goes on from there.
  const off = computed(() => !game().on || !!game().error);
  return (
    <View class="flex-1 min-h-0">
      {focusMode() ? null : (
        <View role="toolbar" accessibilityLabel="The game" class="h-10 px-2 flex-row items-center gap-0.5">
          <IconButton icon="again" label="Start again" onPress={playAgain} />
          <IconButton icon={still() ? "play" : "pause"} label={still() ? "Go on" : "Pause"} off={off()} onPress={() => pauseGame(!still())} />
          <IconButton icon="step" label="One step" off={off()} onPress={stepGame} />
          <IconButton icon={hears() ? "sound" : "silent"} label={hears() ? "Sound off" : "Sound on"} onPress={() => attempt(() => setSetting("sound.on", !hears()))} />
          <Text class="flex-1 min-w-0 pl-2 text-sm text-muted-foreground truncate">{nameOf(game().scene)}</Text>
          <Menu
            popupClass={POPUP}
            align="end"
            offset={4}
            trigger={
              <View role="button" accessibilityLabel="More" class={`shrink-0 h-8 w-8 items-center justify-center rounded-md hover:bg-muted aria-expanded:bg-muted ${RING}`}>
                <Icon name="dots" />
              </View>
            }
          >
            <Item label="Forget saved values" off={!hasSaves()} onSelect={() => attempt(forgetSaves)} />
          </Menu>
        </View>
      )}
      {stuck() ? (
        <Wrongs />
      ) : (
        <View class="flex-1 min-h-0">
          <Screen />
          {blank() && !wrong() ? <Blank /> : null}
          {wrong() ? <Trouble /> : null}
        </View>
      )}
    </View>
  );
}
