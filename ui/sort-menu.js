// The sort icon and its menu: one item per sort, the current one with its direction.
import { $, el } from "./dom.js";
import { SORTS } from "./sorts.js";

const [icon, items] = $("sort").children;

/** What a sort is now, and what choosing it again does. */
const stateOf = ({ by, direction }) => by === "random" ? { mark: "↻", now: "", next: "shuffle again" }
  : direction > 0 ? { mark: "↑", now: ", ascending", next: "change to descending" } : { mark: "↓", now: ", descending", next: "change to ascending" };

/** `choose(by, direction)` is called with the sort touched: the current one is reversed, another begins its usual way. */
export function showSort(sort, choose) {
  const { mark, now, next } = stateOf(sort), named = SORTS[sort.by].label + now;
  icon.setAttribute("aria-label", "Sort: " + named);
  items.replaceChildren(...Object.entries(SORTS).map(([by, { label, first }]) => {
    const current = by === sort.by, direction = current && by !== "random" ? -sort.direction : first;
    return el("button", { type: "button", value: by, "aria-current": current ? "true" : null, "aria-label": current ? `${named}, ${next}` : null,
      onclick: () => { icon.focus(); choose(by, direction); } }, label, current && el("span", { textContent: mark }));
  }));
}
