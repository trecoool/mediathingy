// Videos picked that are not on this device yet.
import { el, fill } from "./dom.js";
import { hint, option, panel, text } from "./fields.js";
import { fileName, plural } from "./format.js";
import { words } from "./marks.js";
import { known, live } from "./states.js";

const SHOWN = 100;

/** `[path, mark]` of each one, those being received first. */
export const coming = states => Object.entries(states?.videos ?? {}).filter(([, { state }]) => state !== "here")
  .sort(([, a], [, b]) => (b.state === "loading") - (a.state === "loading"));

export function downloads(count) {
  const box = el("div", { className: "step" });
  return live(box, () => {
    if (!known()) return fill(box, hint("Looking at what is on its way…"));
    const videos = coming(known());
    count(videos.length);
    fill(box,
      videos.length > 0 && known().folder === "scanning" &&
        text("Syncthing is checking its files first. This takes up to a few minutes in a large library."),
      videos.length > 0 ? panel(el("ul", { className: "queue" }, videos.slice(0, SHOWN).map(([path, mark]) =>
        el("li", {}, option(null, fileName(path), words(mark)))))) : hint("No video is waiting."),
      videos.length > SHOWN && text(`And ${plural(videos.length - SHOWN, "other video", "other videos")}.`));
  });
}
