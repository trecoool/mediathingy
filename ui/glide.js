// Taps on the header and the libraries while the page still glides: the browser only stops the glide with them, and sends no click.
import { $ } from "./dom.js";

const LONG = 500;
let gliding = false, start = 0;

addEventListener("scroll", () => { gliding = true; }, { passive: true });
addEventListener("scrollend", () => { gliding = false; });

for (const part of [$("head"), $("libraries")]) {
  part.addEventListener("touchstart", event => { start = gliding && event.touches.length === 1 ? event.timeStamp : 0; }, { passive: true });
  part.addEventListener("touchmove", () => { start = 0; }, { passive: true });
  part.addEventListener("touchend", event => {
    if (!start || !event.cancelable || event.timeStamp - start > LONG) return;
    event.preventDefault(); // never a second click
    const target = event.target.closest("a, input, button, summary") ?? event.target;
    requestAnimationFrame(() => { // after the last step of the glide, which would close a menu
      if (target.matches("[type=search]")) target.focus();
      else target.click();
    });
  });
}
