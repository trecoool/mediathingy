// List drawn a part at a time, so that thousands of files stay smooth.
import { button, el } from "./dom.js";
import { number } from "./format.js";

const PART = 200;

/** `length` = how many to draw at first, at least a part. */
export function longList(items, row, className, length = PART) {
  const list = el("ul", { className }), more = button();
  let shown = 0;
  more.onclick = () => {
    const next = list.children.length;
    draw();
    list.children[next].tabIndex = -1;
    list.children[next].focus({ preventScroll: true });
  };
  function draw(part = PART) {
    list.append(...items.slice(shown, shown + part).map(row));
    shown += part;
    more.hidden = shown >= items.length;
    more.textContent = `Show more (${number(items.length - shown)} left)`;
  }
  draw(Math.max(length, PART));
  return [list, more];
}
