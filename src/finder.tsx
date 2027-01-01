// What opens over the window: the finder, a name to give, and the list of shortcuts.
import { computed, keymap, signal, Text, View } from "nsh";
import { Command, type CommandItem, Dialog, Input } from "nsh/base";
import { everyCommand, FIXED, keyOf, keysOf, labelOf } from "./commands";
import { Icon, type IconName } from "./icons";
import { layouts } from "./settings";
import { project } from "./studio";
import { saveStamp } from "./map.ts";
import { add, finderOn, keysOn, kindOf, nameOf, naming, open, openPreferences, saveLayout } from "./tabs";
import { Button } from "./ui";

const BOX = "mx-auto rounded-xl border border-border bg-popover shadow-2xl";

export function Finder() {
  const items = computed<CommandItem[]>(() => [
    ...(project()?.files ?? []).map((f) => ({ id: `file:${f.path}`, label: nameOf(f.path), keywords: [f.path], group: "Files" })),
    ...everyCommand().filter((c) => c.id !== "find" && !c.off?.()).map((c) => ({ id: c.id, label: labelOf(c), keywords: [c.menu], group: "Commands", shortcut: keyOf(c.id) })),
  ]);
  const iconOf = (id: string): IconName => (id.startsWith("file:") ? kindOf(id.slice(5)) : "right");
  const folderOf = (id: string) => (id.startsWith("file:") ? id.slice(5).split("/").slice(0, -1).join("/") : "");
  return (
    <Dialog open={finderOn()} onOpenChange={({ open: on }) => finderOn.set(on)} animation="none" accessibilityLabel="Finder" class={`mt-[72px] mb-auto w-[560px] overflow-hidden ${BOX}`}>
      {finderOn() ? (
        <Command
          items={items()}
          autoFocus
          placeholder="Find a file or a command"
          accessibilityLabel="Results"
          searchAccessibilityLabel="Find"
          onCancel={() => finderOn.set(false)}
          onSelect={({ id }) => {
            finderOn.set(false);
            if (id.startsWith("file:")) open(id.slice(5));
            else everyCommand().find((c) => c.id === id)?.run();
          }}
          searchPrefix={<Icon name="search" />}
          searchBarClass="px-4 flex-row items-center gap-3"
          searchClass="h-12 flex-1 text-base text-foreground placeholder:text-muted-foreground"
          listClass="max-h-[380px] px-1.5 pb-1.5"
          groupClass="px-2.5 pt-2 pb-1 text-xs text-muted-foreground"
          separator={false}
          itemClass="group h-8 px-2.5 flex-row items-center rounded-md focus:bg-accent"
          empty={<Text class="px-4 py-6 text-sm text-center text-muted-foreground">Nothing has that name.</Text>}
          renderItem={(e) => (
            <View class="flex-1 flex-row items-center gap-2.5">
              <Icon name={iconOf(e.id)} size={15} />
              <Text class="shrink-0 text-sm text-foreground">{e.label}</Text>
              <Text class="flex-1 min-w-0 text-xs text-muted-foreground truncate">{folderOf(e.id)}</Text>
              <Text class="text-xs text-muted-foreground">{e.shortcutLabel ?? ""}</Text>
            </View>
          )}
        />
      ) : null}
    </Dialog>
  );
}

export function NameDialog() {
  const name = signal("");
  const layout = computed(() => naming() === "layout");
  const title = computed(() => (layout() ? "Save this layout" : naming() === "scene" ? "New scene" : naming() === "stamp" ? "Save as stamp" : "New document"));
  const leave = () => {
    naming.set(null);
    name.set("");
  };
  const done = () => {
    const kind = naming();
    if (kind && name().trim() && (kind === "layout" ? saveLayout(name()) : kind === "stamp" ? saveStamp(name()) : add(kind, name()))) leave();
  };
  return (
    <Dialog open={!!naming()} onOpenChange={({ open: on }) => !on && leave()} animation="none" accessibilityLabel={title()} class={`mt-[120px] mb-auto w-[380px] p-4 gap-3 ${BOX}`}>
      <Text class="text-sm font-semibold text-foreground">{title()}</Text>
      <Input
        autoFocus
        testID="new-name"
        class="h-9 px-2.5 rounded-md bg-input text-sm text-foreground"
        accessibilityLabel={layout() ? "Name of the layout" : naming() === "stamp" ? "Name of the stamp" : `Name of the ${title().toLowerCase()}`}
        placeholder="Name"
        submitBehavior="submit"
        value={name()}
        onChange={({ value }) => name.set(value)}
        onSubmit={done}
      />
      <View class="flex-row justify-end gap-2">
        {layout() && layouts().some((l) => l.name === name().trim()) ? <Text class="flex-1 self-center text-sm text-muted-foreground">Replaces the one there is.</Text> : null}
        <Button label="Cancel" onPress={leave} />
        <Button label={layout() ? "Save" : "Make"} main off={!name().trim()} onPress={done} />
      </View>
    </Dialog>
  );
}

export function KeysDialog() {
  const rows = computed(() => FIXED.filter((c) => keyOf(c.id)));
  const half = () => Math.ceil(rows().length / 2);
  return (
    <Dialog open={keysOn()} onOpenChange={({ open: on }) => keysOn.set(on)} animation="none" accessibilityLabel="Keyboard shortcuts" class={`my-auto w-[680px] p-5 gap-4 ${BOX}`}>
      <View class="flex-row items-center">
        <Text class="flex-1 text-base font-semibold text-foreground">Keyboard shortcuts</Text>
        <View class="mr-2"><Button label="Change…" hint="Change the shortcuts" onPress={() => (keysOn.set(false), openPreferences("Shortcuts"))} /></View>
        <Button label="Close" hint="Close the shortcuts" onPress={() => keysOn.set(false)} />
      </View>
      <View class="flex-row gap-8">
        {[rows().slice(0, half()), rows().slice(half())].map((list) => (
          <View class="flex-1">
            {list.map((c) => (
              <View class="h-7 flex-row items-center">
                <Text class="flex-1 text-sm text-foreground">{labelOf(c)}</Text>
                <Text class="text-sm text-muted-foreground">{keysOf(c.id).map((k) => keymap.label(k)).join(", ")}</Text>
              </View>
            ))}
          </View>
        ))}
      </View>
    </Dialog>
  );
}
