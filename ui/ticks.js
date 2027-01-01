// Controls to get a video or a group, remove it, and play it.
import { backend } from "./backend.js";
import { el } from "./dom.js";
import { amount, duration } from "./format.js";
import { isWhole, mark, words } from "./marks.js";
import { notice, working } from "./messages.js";
import { known, live, tick, untick } from "./states.js";

export const videoUnit = ({ path }) => ({ kind: "f", path });

/** A loose video is its own group. */
export const groupUnit = ({ path, videos }) => ({ kind: videos[0].path === path ? "f" : "v", path });

/** Works at once: the files wait in the queue, where they can still be kept. */
export async function remove(units) {
  const { count, size, delay } = await untick(units);
  if (!count) return;
  notice(`${amount(count, "file", "files", size)} will be deleted ${delay ? "in " + duration(delay * 3600) : "the next time the app checks"}.`, 8);
}

export const playButton = (path, props, ...content) =>
  working(el("button", { type: "button", ...props }, ...content), () => backend.open(path));

/** Checkbox of one group or video. `find(states)` gives its mark. */
export function tickBox(unit, name, find) {
  const look = el("span", { className: "mark" });
  const box = el("button", { type: "button", className: "tick", role: "checkbox", "aria-label": `Keep ${name} on this device` }, look);
  const current = () => known() && find(known());
  working(box, () => isWhole(current()) ? remove([unit]) : tick([unit]));
  return live(box, () => {
    const value = current();
    box.hidden = !known();
    box.setAttribute("aria-checked", isWhole(value) ? "true" : value ? "mixed" : "false");
    box.title = words(value);
    mark(look, value);
  });
}
