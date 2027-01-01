// Lines above the grid: how far the reading of descriptions is, and which libraries are still arriving.
// Not announced by screen readers: the numbers change every few seconds.
import { el, fill } from "./dom.js";
import { number, plural } from "./format.js";

/** Paints a line above the grid; what is on screen stays in place when it appears. */
export function paintAbove(paint) {
  const height = document.documentElement.scrollHeight;
  paint();
  if (scrollY > 0) scrollBy(0, document.documentElement.scrollHeight - height);
}

/** `reading` as answered by `progress()`; `stuck` when nothing has come for several minutes. */
export function showArriving(node, reading, arriving, stuck) {
  fill(node,
    reading && el("span", { textContent: `Reading ${reading.library}: ${number(reading.done)} of ${number(reading.total)}` }),
    arriving.length > 0 && el("span", { textContent: `${plural(arriving.length, "library", "libraries")} still arriving: ${arriving.join(", ")}` }),
    arriving.length > 0 && stuck && el("small", { textContent: "Nothing new for a while: the main device may share only a part of the library." }));
}
