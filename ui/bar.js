// Bar at the top of a page opened from the library, with the way back.
import { $, el } from "./dom.js";
import { address, leave } from "./router.js";

/** Names the library on a title page; `library` is empty for the settings and the queue. */
export function bar(library) {
  const name = library && $("name").textContent || "Library";
  return el("div", { className: "bar" }, el("a", {
    className: "back", href: address(library), "aria-label": "Back to " + name,
    onclick: event => { event.preventDefault(); leave(library); },
  }, el("span", { className: "arrow", "aria-hidden": "true" }), el("span", { textContent: name })));
}
