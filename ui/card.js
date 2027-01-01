// One title in the grid, with a badge telling whether it is on this device.
import { backend } from "./backend.js";
import { el, picture } from "./dom.js";
import { mark, words } from "./marks.js";
import { address } from "./router.js";
import { cardFacts } from "./sorts.js";
import { known, live } from "./states.js";

export function createCard(library, row) {
  const poster = el("span", { className: "poster" }, el("span", { className: "poster-name", textContent: row.title }));
  if (row.poster) poster.append(picture(backend.image(row.poster, "thumb"), "poster-image"));
  const label = row.year ? `${row.title}, ${row.year}` : row.title;
  const link = el("a", { href: address(library, row.id), title: row.title, draggable: false },
    poster,
    el("span", { className: "card-title", textContent: row.title }),
    el("span", { className: "card-facts" }));
  const badge = el("div", { className: "card-state", "aria-hidden": "true" });
  live(badge, () => {
    const value = known()?.titles[row.id];
    badge.hidden = !value;
    mark(badge, value);
    if (value?.state === "here" && value.ticked < value.of) badge.textContent = `${value.ticked}/${value.of}`;
    link.ariaLabel = value ? `${label}, ${words(value)}` : label;
  });
  return el("div", { className: "card", role: "listitem", "data-id": row.id },
    link, badge);
}

export function paintCard(card, row, by) {
  const [lead, end] = row ? cardFacts(row, by) : ["0", "0"];
  card.querySelector(".card-facts").replaceChildren(el("span", { textContent: lead || "\u00a0" }), el("span", { textContent: end }));
}
