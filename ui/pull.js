// The list pulled down from its top asks for a check: the bar of the header grows with the distance, whole = it will.
// Touch events: the browser cancels the pointer ones as soon as it takes a vertical move.
import { $ } from "./dom.js";

const FAR = 80, SURE = 10; // px down, px sideways before the direction counts
const bar = $("fetching");
let from = null;

/** `check()` is called when the finger leaves far enough below where it landed. */
export function onPull(check) {
  addEventListener("touchend", event => {
    if (reach(event.changedTouches[0]) >= FAR) check();
    end();
  }, { passive: true });
}

function end() {
  from = null;
  bar.classList.remove("pulled");
}

/** How far down the finger is. The pull is over once it goes sideways or the page scrolls. */
function reach({ clientX, clientY }) {
  if (!from) return 0;
  const x = Math.abs(clientX - from.clientX), y = clientY - from.clientY;
  if (scrollY > 0 || x > SURE && x > Math.abs(y)) end();
  return from ? Math.max(0, y) : 0;
}

addEventListener("touchstart", ({ target, touches }) => {
  end(); // a second finger too
  if (touches.length === 1 && scrollY <= 0 && $("library").contains(target) && !target.closest(".menu")) from = touches[0];
}, { passive: true });
addEventListener("touchmove", ({ touches }) => {
  if (!from) return;
  const far = reach(touches[0]);
  bar.style.setProperty("--pull", Math.min(1, far / FAR));
  bar.classList.toggle("pulled", far > 0);
}, { passive: true });
addEventListener("touchcancel", end);
