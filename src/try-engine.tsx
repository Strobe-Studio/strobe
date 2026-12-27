// Strobe's window with one more message in it, for Engine.test.tsx only: its button runs the next script in an
// engine beside the window's, and the message shows the answer. A test cannot call strobe-native itself.
import { effect, signal } from "nsh";
import { Studio } from "strobe-native";
import "../App";
import { message, project } from "./studio";

const COUNT = "let n = 0; const end = Date.now() + 2000; while (Date.now() < end) n++; n > 0 ? 'counted' : 'nothing'";
const SPAN = "const start = Date.now(); while (Date.now() < start + 1000); JSON.stringify([start, Date.now()])";
const steps: [string, () => Promise<string>][] = [
  ["Add", () => Studio.tryEngine("1 + 1")],
  ["Add again", () => Studio.tryEngine("1 + 1")],
  ["Fail", () => Studio.tryEngine("1;\nnothing.here")],
  ["Never end", () => Studio.tryEngine("while (true) {}")],
  [
    "Count",
    async () => {
      // The longest time the window's own code had to wait meanwhile.
      let last = Date.now();
      let longest = 0;
      const look = () => {
        longest = Math.max(longest, Date.now() - last);
        last = Date.now();
      };
      const timer = setInterval(look, 10);
      const answer = await Studio.tryEngine(COUNT, 10000);
      look();
      clearInterval(timer);
      return `${answer}, the window waited ${longest} ms`;
    },
  ],
  [
    "Two at once",
    async () => {
      // Each says when it ran, by the same clock.
      const spans = await Promise.all([Studio.tryEngine(SPAN, 10000), Studio.tryEngine(SPAN, 10000)]);
      const [a, b] = spans.map((span) => JSON.parse(span) as [number, number]);
      return a[0] < b[1] && b[0] < a[1] ? "side by side" : "one after the other";
    },
  ],
  ["200 rounds", () => Studio.tryEngines(200)],
];
const said = signal("Ready");
const next = signal(0);
const busy = signal(false);

async function step() {
  if (busy()) return;
  busy.set(true);
  const answer = await steps[next()][1]().catch((e: unknown) => String(e));
  next.update((n) => (n + 1) % steps.length);
  said.set(`${next()}. ${answer}`);
  busy.set(false);
}

const offer = () => {
  const text = busy() ? "Running" : said();
  if (project() && message()?.text !== text) message.set({ text, label: steps[next()][0], run: () => void step() });
};
effect(() => {
  // Shown again when the window puts it away.
  project(), message(), busy(), said();
  setTimeout(offer);
});
