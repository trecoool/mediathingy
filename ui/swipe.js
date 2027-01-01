// A quick swipe on the list, left or right, changes the library. Touch only; the browser keeps the vertical moves, see library.css.
import { $ } from "./dom.js";

const FAR = 60, EDGE = 24, LONG = 500; // px, px, ms. The edges of the screen belong to the back gesture of Android.
const list = $("results");
let start = null, side = "";

/** `change(1)` asks for the next library, `change(-1)` for the one before. */
export function onSwipe(change) {
  addEventListener("pointerup", event => {
    const from = start;
    start = null;
    if (from?.pointerId !== event.pointerId || event.timeStamp - from.timeStamp > LONG) return;
    const x = event.clientX - from.clientX, y = event.clientY - from.clientY;
    if (Math.abs(x) < FAR || Math.abs(x) < 2 * Math.abs(y)) return;
    side = x < 0 ? "right" : "left";
    change(x < 0 ? 1 : -1);
  });
}

// A second finger, wherever it lands, ends the swipe.
addEventListener("pointerdown", event => {
  const { clientX: x, isPrimary, pointerType, target } = event;
  start = isPrimary && pointerType === "touch" && list.contains(target) && x >= EDGE && x <= innerWidth - EDGE ? event : null;
  side = "";
});
addEventListener("pointercancel", () => { start = null; });

// The side the new list slides in from, until it has.
addEventListener("hashchange", () => { list.dataset.from = side; side = ""; });
list.addEventListener("animationend", ({ target }) => { if (target === $("titles")) list.dataset.from = ""; });
