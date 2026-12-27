// The Play tab: the running game, and a thin row to pause it, step it and start it again.
import { computed, gpuView, keymap, Text, View } from "nsh";
import { game, pauseGame, stepGame } from "./game";
import { focusMode, nameOf, playAgain } from "./tabs";
import { Button, IconButton } from "./ui";

const Surface = gpuView("strobe/game", { props: [] });

/** What went wrong, over the lower edge of the game. */
function Trouble() {
  return (
    <View role="alert" class="absolute left-0 right-0 bottom-0 px-4 py-2.5 flex-row items-center gap-3 bg-popover">
      <Text class="flex-1 min-w-0 text-sm text-foreground">{game().trouble ?? ""}</Text>
      <Button label="Start again" onPress={playAgain} />
    </View>
  );
}

export function PlayPage() {
  const wrong = computed(() => !!game().trouble);
  const still = computed(() => game().paused);
  const off = computed(() => !game().on);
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
      <View class="flex-1 min-h-0">
        <Surface testID="game" accessibilityLabel="Game" accessibilityValue={{ text: `Step ${game().step}` }} class="flex-1 min-h-0" />
        {wrong() ? <Trouble /> : null}
      </View>
      {focusMode() ? null : (
        <View class="h-8 items-center justify-center">
          <Text class="text-xs text-muted-foreground">{`${keymap.label("mod+enter")} goes back.`}</Text>
        </View>
      )}
    </View>
  );
}
