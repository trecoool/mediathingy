// Line telling what prevents the choices from being applied, with a button when the folder is only paused.
import { el, fill } from "./dom.js";
import { action, working } from "./messages.js";
import { isPaused, resume, trouble } from "./states.js";

export const troubleLine = () => el("p", { className: "trouble", role: "status" });

/** Untouched when nothing changed, so that the button keeps the focus. */
export function showTrouble(line) {
  const text = trouble();
  if ((line.firstChild?.textContent ?? "") === text) return;
  fill(line, text !== "" && el("span", { textContent: text }), isPaused() && working(action("Resume"), resume));
}
