// List drawn a part at a time, so that thousands of files stay smooth.
import { button, el } from "./dom.js";
import { number } from "./format.js";

const PART = 200;

export function longList(items, row, className) {
  const list = el("ul", { className }), more = button();
  let shown = 0;
  more.onclick = () => {
    const next = list.children.length;
    draw();
    list.children[next].tabIndex = -1;
    list.children[next].focus({ preventScroll: true });
  };
  function draw() {
    list.append(...items.slice(shown, shown + PART).map(row));
    shown += PART;
    more.hidden = shown >= items.length;
    more.textContent = `Show more (${number(items.length - shown)} left)`;
  }
  draw();
  return [list, more];
}
