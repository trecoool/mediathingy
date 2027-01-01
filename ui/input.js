// Notes on <html> whether a pointer was used last: outlines are then left out, see base.css.
const root = document.documentElement;
const MOVES = /^(Tab|Arrow.+|Home|End|Page.+|Enter|Escape| )$/, FIELD = "input:not([type=checkbox], [type=radio])";

addEventListener("pointerdown", () => root.classList.add("pointer"), true);
addEventListener("keydown", ({ key, target }) => {
  // In a field, only Tab proves a real keyboard: an on-screen one sends the others too.
  if (key === "Tab" || MOVES.test(key) && !target.matches?.(FIELD)) root.classList.remove("pointer");
}, true);
