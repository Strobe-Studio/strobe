// The panel at the right or left: the files, what is selected, or both at once.
import { Text, View } from "nsh";
import { Files } from "./files";
import { Properties } from "./properties";
import { fitPanel, panelBoth, panelShare, panelSide, panelTab, panelWidth, remember, stageOn } from "./tabs";
import { Handle, IconButton, RING } from "./ui";

/** The border between the panel and the page. */
export function PanelEdge() {
  return (
    <Handle
      label="Resize the panel"
      class="top-0 bottom-0 w-2"
      style={{ [panelSide()]: panelWidth() - 4 }}
      onMove={(by) => {
        panelWidth.update((w) => fitPanel(w + (panelSide() === "left" ? by : -by)));
        remember();
      }}
    />
  );
}

export function Panel() {
  let height = 1;
  const both = () => panelBoth() && stageOn();
  const files = () => both() || panelTab() === "files" || !stageOn();
  const properties = () => stageOn() && (both() || panelTab() === "properties");
  const tab = (id: "files" | "properties", label: string, on: () => boolean) => (
    <View
      role="tab"
      accessibilityLabel={label}
      accessibilityState={{ selected: on() }}
      class={`h-7 px-2.5 justify-center rounded-md ${RING}`}
      classList={{ "bg-accent": on(), "hover:bg-muted": !on() }}
      onPress={() => {
        panelTab.set(id);
        panelBoth.set(false);
        remember();
      }}
    >
      <Text class="text-sm" classList={{ "text-foreground": on(), "text-muted-foreground": !on() }}>{label}</Text>
    </View>
  );
  return (
    <View testID="panel" class="bg-card" style={{ width: panelWidth() }}>
      <View class="h-10 px-1.5 flex-row items-center gap-1 border-b border-sidebar">
        <View role="tablist" accessibilityLabel="Panel" class="flex-1 flex-row gap-1">
          {tab("files", "Files", files)}
          {stageOn() ? tab("properties", "Properties", properties) : null}
        </View>
        {stageOn() ? (
          <IconButton
            icon="both"
            label={panelBoth() ? "Show one at a time" : "Show both at once"}
            on={panelBoth()}
            onPress={() => {
              panelBoth.update((on) => !on);
              remember();
            }}
          />
        ) : null}
      </View>
      <View class="flex-1 min-h-0" onLayout={({ bounds }) => (height = bounds.size.height)}>
        <View class="min-h-0" classList={{ hidden: !files() }} style={{ flexGrow: both() ? panelShare() : 1, flexShrink: 1, flexBasis: 0 }}><Files /></View>
        {properties() ? <View class="min-h-0" style={{ flexGrow: both() ? 1 - panelShare() : 1, flexShrink: 1, flexBasis: 0 }}><Properties /></View> : null}
        {both() ? (
          <Handle
            row
            label="Resize files and properties"
            class="left-0 right-0 h-2 -mt-1"
            style={{ top: `${panelShare() * 100}%` }}
            onMove={(by) => {
              panelShare.update((s) => Math.min(0.8, Math.max(0.2, s + by / height)));
              remember();
            }}
          />
        ) : null}
      </View>
    </View>
  );
}
