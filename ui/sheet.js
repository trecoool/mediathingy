// Settings and queue: one place on screen, a bar with the way back, a heading and a body.
import { bar } from "./bar.js";
import { $, el } from "./dom.js";

const page = $("page");
let current = "";

export const isOpen = name => current === name;

export function closeSheet() {
  if (page.contains(document.activeElement)) document.activeElement.blur(); // a value just typed is then saved
  current = "";
  page.hidden = true;
  page.replaceChildren();
}

export function openSheet(name, title) {
  const heading = el("h1", { textContent: title, tabIndex: -1 }), body = el("div", { className: "steps" });
  current = name;
  page.hidden = false;
  page.replaceChildren(bar(""), heading, body);
  document.title = title + " – Mediathingy";
  scrollTo(0, 0);
  heading.focus({ preventScroll: true });
  return { heading, body };
}
