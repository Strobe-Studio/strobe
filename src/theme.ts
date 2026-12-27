// The colours of the window. The page is the lightest dark, the tab strip and the space around the stage the darkest.
import { setColorScheme, setTheme } from "nsh";

export function useTheme() {
  setColorScheme("dark");
  setTheme({
    cssVars: {
      dark: {
        background: "#212226", // a page, the open tab, the timeline
        sidebar: "#17181c", // the tab strip and around the stage; strobe-native's stage has the same one
        card: "#27282d", // the right panel
        muted: "#303137", // section headers, a hovered row
        accent: "#3c3e46", // a chosen row
        popover: "#2b2c32",
        border: "#3d3f47",
        input: "#1b1c20", // where something can be typed
        foreground: "#eae9e5",
        "muted-foreground": "#a3a3a6",
        primary: "#ffcf3f",
        "primary-foreground": "#1d1d1f",
        ring: "#ffcf3f",
        "chart-1": "#46507a", // a drawing with an in-between, and its line
        "chart-2": "#aab6e8",
        "chart-3": "#4c4d55", // a drawing that holds
        "chart-4": "#8fb4ff", // a number that changes by dragging
      },
    },
  });
}
