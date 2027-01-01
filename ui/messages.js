// Full-area messages (loading, empty, error) and the notice at the bottom.
import { reason } from "./backend.js";
import { $, button, el } from "./dom.js";
import { plural } from "./format.js";

export const waiting = text => el("p", { className: "waiting", textContent: text });

export const action = (label, onclick) => button(label, { onclick });

/** Button busy while its work runs; a failure is shown. */
export function working(button, work) {
  button.onclick = async () => {
    if (button.ariaBusy === "true") return;
    button.ariaBusy = "true";
    try { await work(); } catch (error) { tellWhy(error); }
    button.ariaBusy = null;
  };
  return button;
}

export function message(heading, text, ...actions) {
  return el("div", { className: "message" },
    el("h2", { textContent: heading }),
    text && el("p", { textContent: text }),
    actions.length > 0 && el("div", { className: "actions" }, actions));
}

let timer;

/** The first of several problems, short, and how many others there are. */
export function brief(problems) {
  const [first = "", ...others] = new Set(problems);
  const text = first.length > 160 ? first.slice(0, 160).trimEnd() + "…" : first;
  return others.length ? `${text} (and ${plural(others.length, "other problem", "other problems")})` : text;
}

/** Shows a line at the bottom; it leaves by itself after `seconds` if given. */
export function notice(text, seconds) {
  const box = $("notice");
  clearTimeout(timer);
  box.hidden = !text;
  box.querySelector("p").textContent = text;
  box.querySelector("button").onclick = () => notice("");
  if (text && seconds) timer = setTimeout(notice, seconds * 1000, "");
}

export const tellSaved = () => notice("Saved.", 3);

export const tellWhy = error => notice(reason(error));
