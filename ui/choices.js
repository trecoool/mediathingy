// What the folder in use downloads: artwork and libraries. A change is shown, then saved at once.
import { backend } from "./backend.js";
import { el } from "./dom.js";
import { hint, option, panel, section } from "./fields.js";
import { tellSaved, tellWhy } from "./messages.js";
import { inTurn } from "./saving.js";

const ARTWORK = { poster: "Posters", banner: "Banners" };

export const hiddenIn = libraries => libraries.filter(({ shown }) => !shown).map(({ id }) => id);

/** `changed` is called after a save. */
export function choices(setup, changed) {
  let artwork, hidden, version = 0, paint = [];

  /** What is really saved. */
  function read() {
    artwork = { ...setup.artwork };
    hidden = new Set(hiddenIn(setup.libraries));
    for (const show of paint) show();
  }
  function change(edit) {
    edit();
    for (const show of paint) show();
    const asked = ++version;
    inTurn(async () => {
      if (asked !== version) return; // the next one says it all
      Object.assign(setup, await backend.choose({ ...artwork }, [...hidden]));
      if (asked !== version) return;
      tellSaved();
      changed();
    }).catch(tellWhy).then(() => { if (asked === version) read(); });
  }

  read();
  return {
    isHidden: id => hidden.has(id),
    hide: (id, away) => change(() => away ? hidden.add(id) : hidden.delete(id)),
    has: kind => artwork[kind],
    take: (kind, wanted) => change(() => { artwork[kind] = wanted; }),
    onChange: show => { paint.push(show); show(); },
  };
}

/** `take(kind, wanted)` is called at each change. */
export function artworkRows(title, has, take) {
  const inputs = Object.keys(ARTWORK).map(kind =>
    el("input", { type: "checkbox", value: kind, onchange: ({ target }) => take(kind, target.checked) }));
  const node = section(title, panel(
    option(el("input", { type: "checkbox", checked: true, disabled: true }), "Descriptions", "Always: the library is made from them"),
    inputs.map(input => option(input, ARTWORK[input.value]))), hint("Videos only come when you pick them."));
  const show = () => { for (const input of inputs) input.checked = has(input.value); };
  show();
  return { node, show };
}
