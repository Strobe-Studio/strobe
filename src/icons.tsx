// The line icons, drawn on a 24 by 24 grid.
import { Image } from "nsh";

const PATHS = {
  menu: "M4 7h16M4 12h16M4 17h16",
  panel: "M3 5h18v14H3zM15 5v14",
  play: "M7 4l13 8-13 8z",
  stop: "M6 6h12v12H6z",
  pause: "M6 5h4v14H6zM14 5h4v14h-4z",
  step: "M6 5v14M10 5l9 7-9 7z",
  again: "M19 12a7 7 0 11-2.5-5.4M17 2.5v4.3h-4.3",
  close: "M7 7l10 10M17 7L7 17",
  plus: "M12 5v14M5 12h14",
  minus: "M5 12h14",
  down: "M7 10l5 5 5-5",
  right: "M10 7l5 5-5 5",
  folder: "M3 6h6l2 2h10v11H3z",
  doc: "M6 3h8l4 4v14H6zM9 12h6M9 16h6",
  scene: "M3 5h18v14H3zM10 9l5 3-5 3z",
  clip: "M4 4h11v11H4zM9 15v5h11V9h-5",
  text: "M5 7h14M5 12h14M5 17h8",
  code: "M8 7l-5 5 5 5M16 7l5 5-5 5",
  table: "M3 5h18v14H3zM3 10h18M3 14.5h18M9 5v14M15 5v14",
  map: "M12 4l9 5-9 5-9-5zM3 14l9 5 9-5",
  tiles: "M4 4h7v7H4zM13 4h7v7h-7zM4 13h7v7H4zM13 13h7v7h-7z",
  image: "M3 5h18v14H3zM3 16l5-5 4 4 3-3 6 6",
  sound: "M4 10v4h4l5 4V6L8 10zM16 9a4 4 0 010 6M18.5 6.5a8 8 0 010 11",
  silent: "M4 10v4h4l5 4V6L8 10zM16.5 9.5l5 5M21.5 9.5l-5 5",
  music: "M9 18V6l10-2v12M9 18a2.5 2.5 0 11-5 0 2.5 2.5 0 015 0zM19 16a2.5 2.5 0 11-5 0 2.5 2.5 0 015 0z",
  font: "M4 19L10 5l6 14M6.5 14h7M18 13v6M21 13v6M18 16h3",
  video: "M3 5h18v14H3zM7 5v14M17 5v14M3 12h4M17 12h4",
  model: "M12 3l8 4.5v9L12 21l-8-4.5v-9zM12 12l8-4.5M12 12L4 7.5M12 12v9",
  other: "M6 3h8l4 4v14H6zM14 3v4h4",
  select: "M5 3l6 16 2.5-6.5L20 10z",
  rect: "M4 6h16v12H4z",
  ellipse: "M12 5a9 7 0 100 14 9 7 0 000-14z",
  line: "M5 19L19 5",
  pencil: "M4 20l1-5L16 4l4 4L9 19z",
  eye: "M2 12s4-7 10-7 10 7 10 7-4 7-10 7S2 12 2 12zM12 9a3 3 0 100 6 3 3 0 000-6z",
  hidden: "M4 4l16 16M9.5 5.3A10 10 0 0112 5c6 0 10 7 10 7a17 17 0 01-3.3 4M6 7.5A17 17 0 002 12s4 7 10 7a10 10 0 004-.8",
  lock: "M6 11h12v9H6zM8.5 11V8a3.5 3.5 0 017 0v3",
  unlock: "M6 11h12v9H6zM8.5 11V8a3.5 3.5 0 016.7-1.4",
  preferences: "M4 7h9M17 7h3M4 17h3M11 17h9M15 5a2 2 0 100 4 2 2 0 000-4zM9 15a2 2 0 100 4 2 2 0 000-4z",
  key: "M4 5h16v14H4zM12 9.5a2.5 2.5 0 100 5 2.5 2.5 0 000-5z",
  blank: "M4 5h16v14H4z",
  unkey: "M4 5h16v14H4zM9 12h6",
  more: "M3 7h10v10H3zM15 12h6M18 9v6",
  fewer: "M3 7h10v10H3zM15 12h6",
  captions: "M3 5h18v14H3zM7 15h6M15 15h2M7 11h2M11 11h6",
  trash: "M4 7h16M9 7V4h6v3M6 7l1 13h10l1-13M10 11v5M14 11v5",
  front: "M9 9h11v11H9zM4 15V4h11",
  back: "M4 4h11v11H4zM19 9v11H8",
  none: "M4 4h16v16H4zM4 20L20 4",
  search: "M10.5 4a6.5 6.5 0 100 13 6.5 6.5 0 000-13zM15.5 15.5L21 21",
  export: "M12 15V4M8 8l4-4 4 4M5 14v6h14v-6",
  both: "M4 4h16v16H4zM4 12h16",
  first: "M7 5v14M18 5l-9 7 9 7z",
  back1: "M16 6l-8 6 8 6z",
  on1: "M8 6l8 6-8 6z",
  last: "M17 5v14M6 5l9 7-9 7z",
  loop: "M4 12a6 6 0 016-6h9M16 3l3 3-3 3M20 12a6 6 0 01-6 6H5M8 21l-3-3 3-3",
  outside: "M13 4h7v7M20 4l-9 9M10 5H5v14h14v-5",
  copy: "M8 8h12v12H8zM4 16V4h12",
  warn: "M12 4l9 16H3zM12 10v5M12 17.5v.2",
  dots: "M5 10.4a1.6 1.6 0 100 3.2 1.6 1.6 0 000-3.2zM12 10.4a1.6 1.6 0 100 3.2 1.6 1.6 0 000-3.2zM19 10.4a1.6 1.6 0 100 3.2 1.6 1.6 0 000-3.2z",
  note: "M4 5h16v11H12l-5 4v-4H4zM8 9h8M8 12.5h5",
  notes: "M4 5h16v11H12l-5 4v-4H4zM8 9h8M8 12.5h5",
  mark: "M3 6h18l-9 13z",
  dot: "M12 8a4 4 0 100 8 4 4 0 000-8z",
};
export type IconName = keyof typeof PATHS;
const SOLID = new Set<IconName>(["dot", "mark", "dots", "play", "stop", "pause", "step", "first", "back1", "on1", "last"]);

const url = (name: IconName) =>
  `data:image/svg+xml,${encodeURIComponent(
    `<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="${SOLID.has(name) ? "#000" : "none"}" stroke="#000" stroke-width="1.6" stroke-linejoin="round" stroke-linecap="round"><path d="${PATHS[name]}"/></svg>`,
  )}`;

/** An icon in one colour, given as a tint class. */
export function Icon(props: { name: IconName; size?: number; class?: string }) {
  return <Image src={url(props.name)} fadeDuration={0} class={props.class ?? "tint-muted-foreground"} style={{ width: props.size ?? 16, height: props.size ?? 16 }} />;
}
