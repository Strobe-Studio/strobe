// What one gives to an agent: the plate with a few words to paste into a talk, and the line of a menu that copies what is meant.
import { Clipboard, type Point, signal, Text, View } from "nsh";
import { Menu } from "nsh/base";
import { command, keyOf } from "./commands";
import { copyForAi, openAgent } from "./point";
import { Button, Item, POPUP } from "./ui";

/** For a right click menu. first is what has to be chosen before it. */
export function CopyItem(props: { first?: () => void }) {
  return <Item label="Copy for AI" keys={keyOf("copy-for-ai")} onSelect={() => (props.first?.(), void copyForAi())} />;
}

/** The same for a note on it. */
export const NoteItem = () => <Item label="Note" keys={keyOf("note")} off={!!command("note").off?.()} onSelect={command("note").run} />;

/**
 * The right click menu of the stage, the timeline and texts, which have to know where the press was: a ContextMenu does not say,
 * and an editor keeps the press to itself. at is that place in the view around this menu, or nothing while it is closed.
 * The keys go to the menu, so onClose gives them back.
 */
export function CopyMenu(props: { at: Point | null; onClose: () => void }) {
  return (
    <Menu
      popupClass={POPUP}
      open={!!props.at}
      onOpenChange={({ open }) => !open && props.onClose()}
      offset={0}
      class="absolute w-px h-px"
      style={{ left: props.at?.x ?? 0, top: props.at?.y ?? 0, pointerEvents: "none" }}
      trigger={<View class="w-px h-px" />}
    >
      <NoteItem />
      <CopyItem />
    </Menu>
  );
}

/** Give this to your agent: a text to copy, and the way to the agent. */
export function HandOver(props: { text: string }) {
  const copied = signal(false);
  const copy = async () => {
    await Clipboard.writeText(props.text);
    copied.set(true);
  };
  return (
    <View testID="hand-over" accessibilityLabel="Give this to your agent" class="p-3 gap-2.5 rounded-lg bg-input">
      <Text class="text-xs font-semibold text-muted-foreground">Give this to your agent</Text>
      <View selectable><Text class="text-sm text-foreground">{props.text}</Text></View>
      <View class="flex-row flex-wrap items-center gap-2">
        <Button label="Copy" main hint="Copy this for your agent" onPress={() => void copy()} />
        <Button label="Open my agent" off={!!command("open-agent").off?.()} onPress={() => void copy().then(openAgent)} />
        {copied() ? <Text role="status" class="pl-1 text-sm text-muted-foreground">Paste it into your agent.</Text> : null}
      </View>
    </View>
  );
}
