// Who made a title, who plays in it, and its page on IMDb.
import { backend } from "./backend.js";
import { button, el, fill } from "./dom.js";
import { tellWhy } from "./messages.js";

const MAIN = 8;

export function credits({ directors = [], writers = [], genres = [], studios = [], countries = [] }) {
  const lines = [["Directed by", directors], ["Written by", writers], ["Genres", genres], ["Studio", studios], ["Country", countries]]
    .filter(([, names]) => names.length);
  return lines.length > 0 && el("dl", { className: "credits" },
    lines.map(([label, names]) => el("div", {}, el("dt", { textContent: label }), el("dd", { textContent: names.join(", ") }))));
}

/** The main actors, then all of them on demand, or at once with `whole`. */
export function castSection(cast, whole) {
  if (!cast.length) return null;
  const actor = ({ name, role }) => el("li", {}, el("span", { textContent: name, tabIndex: -1 }), role && el("span", { className: "role", textContent: role }));
  const list = el("ul", { className: "cast" }), box = el("section", {}, el("h2", { textContent: "Cast" }), list);
  const everyone = () => { fill(list, cast.map(actor)); list.classList.add("whole"); };
  if (whole || cast.length <= MAIN) {
    everyone();
    return box;
  }
  fill(list, cast.slice(0, MAIN).map(actor));
  const more = button(`All ${cast.length}`, { "aria-label": `Show all ${cast.length} actors`, onclick: () => {
    everyone();
    more.remove();
    list.children[MAIN].firstChild.focus({ preventScroll: true });
  } });
  box.append(more);
  return box;
}

/** The rating, as a link to IMDb when the title is known there. */
export function rating({ rating, imdb }) {
  const text = rating > 0 ? "★ " + rating.toFixed(1) : "";
  if (!imdb) return text;
  const href = `https://www.imdb.com/title/${imdb}/`;
  return el("a", { className: "outside", href, target: "_blank", rel: "noreferrer", "aria-label": text ? `Rating ${rating.toFixed(1)}, open IMDb` : "Open IMDb",
    onclick: event => { event.preventDefault(); backend.visit(href).catch(tellWhy); },
  }, el("span", { textContent: text || "IMDb" }));
}
