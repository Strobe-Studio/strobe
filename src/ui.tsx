// The small parts the panels are made of.
import { linkedSignal, signal, Text, View } from "nsh";
import { Input } from "nsh/base";

export function Button(props: { label: string; on?: boolean; off?: boolean; main?: boolean; hint?: string; onPress: () => void }) {
  return (
    <View
      onPress={() => !props.off && props.onPress()}
      role="button"
      accessibilityLabel={props.hint ?? props.label}
      accessibilityState={{ disabled: !!props.off, selected: !!props.on }}
      class="h-8 px-3 items-center justify-center rounded-md hover:bg-muted"
      classList={{ "bg-muted": !!props.on, "opacity-40": !!props.off, "bg-primary hover:bg-primary": !!props.main }}
    >
      <Text class="text-sm" classList={{ "text-primary-foreground": !!props.main, "text-foreground": !props.main }}>{props.label}</Text>
    </View>
  );
}

export function Heading(props: { text: string }) {
  return <Text class="text-xs font-semibold text-muted-foreground">{props.text}</Text>;
}

/** A labelled value that is applied on Enter or when it is left. */
export function Field(props: { label: string; value: string; suffix?: string; onCommit: (value: string) => void }) {
  const draft = linkedSignal(() => props.value);
  const editing = signal(false);
  const commit = () => {
    if (editing() && draft() !== props.value) props.onCommit(draft().trim());
  };
  return (
    <View class="flex-1 min-w-0 gap-1">
      <Text class="text-xs text-muted-foreground">{props.label}</Text>
      <View class="h-8 px-2 flex-row items-center rounded-md border border-border bg-background">
        <Input
          class="flex-1 min-w-0 text-sm text-foreground"
          accessibilityLabel={props.label}
          value={draft()}
          selectTextOnFocus
          onChange={({ value }) => draft.set(value)}
          onFocus={() => editing.set(true)}
          onSubmit={commit}
          onBlur={() => {
            commit();
            editing.set(false);
          }}
        />
        {props.suffix ? <Text class="text-xs text-muted-foreground">{props.suffix}</Text> : null}
      </View>
    </View>
  );
}

/** Two versions exist: ours and the one in the file. */
export function Conflict(props: { what: string; onTheirs: () => void; onMine: () => void }) {
  return (
    <View class="flex-row items-center gap-2 px-3 py-2 border-b border-border bg-muted">
      <Text class="flex-1 text-sm text-foreground">{`This ${props.what} was also changed outside this window. Which version do you want to keep?`}</Text>
      <Button label="Theirs" onPress={props.onTheirs} />
      <Button label="Mine" main onPress={props.onMine} />
    </View>
  );
}
