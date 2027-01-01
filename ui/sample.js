// Invented library for a plain browser, always the same. Trouble to simulate: see sample-mode.js.
import { art } from "./sample-art.js";
import { answer, mode } from "./sample-mode.js";
import { queueCalls } from "./sample-queue.js";
import { isHidden, setupCalls, startedAt } from "./sample-setup.js";
import { stateCalls } from "./sample-states.js";
import { movie, show } from "./sample-titles.js";

const libraries = [
  { id: "films", name: "Films", make: movie, count: 1300 },
  { id: "series", name: "Series", make: show, count: 64 },
  { id: "shorts", name: "Short films", make: movie, count: 0 },
  ...(mode("eight") ? ["Documentaries", "Animation for the youngest and those who watch along", "Concerts", "Theatre", "Donaudampfwollhandkrabbenfischereigenossenschaftsfilme"] : [])
    .map(name => ({ id: name, name, make: movie, count: 40 })),
];
const made = new Map();
let extra = 0, seen = 0, looks = 0, asked = 0;

function details(id) {
  const { make, count } = libraries.find(library => library.id === id);
  if (!made.has(id)) made.set(id, []);
  const list = made.get(id), wanted = count && count + extra;
  while (list.length < wanted) list.push(make(id, list.length));
  return list;
}

const groupFields = ["plot", "genres", "directors", "cast", "writers", "tagline", "studios", "countries", "imdb", "banner", "groups"];
const row = detail => Object.fromEntries(Object.entries(detail).filter(([key]) => !groupFields.includes(key)));

function find(id) {
  const found = details(id.split("/")[0]).find(detail => detail.id === id);
  if (!found) throw "This title is no longer in the library.";
  return found;
}

/** Libraries received so far: one by one after a first start. */
function arrived() {
  if (mode("empty")) return [];
  if (mode("arriving") || mode("partial")) return libraries.slice(0, mode("partial") ? Math.min(looks, 1) : Math.max(0, looks - 1));
  const count = startedAt() ? Math.floor((Date.now() - startedAt() - 3500) / 2500) : mode("setup") || mode("blocked") ? 0 : Infinity;
  return libraries.slice(0, Math.max(0, count)).filter(({ id }) => !isHidden(id));
}

/** Like a library whose files are known before its folders. */
const isArriving = ({ id }) => !mode("empty") && !isHidden(id) && !arrived().some(library => library.id === id);

function refresh() {
  looks++;
  const count = arrived().length, changed = (startedAt() || mode("arriving") || mode("partial")) && count !== seen || mode("change") && !extra;
  if (startedAt() && !count) throw "The file list is not there yet.";
  if (mode("change")) extra = 40;
  seen = count;
  const problems = mode("problems") ? libraries.flatMap(({ name }) => Array(2).fill(`Syncthing: ${name} ${"cannot be listed ".repeat(20)}`)) : [];
  return { changed, arriving: libraries.filter(isArriving).map(({ name }) => name), problems };
}

/** Told in steps, like the app. */
function progress() {
  const done = Math.floor((Date.now() - asked) / 1500) * 256;
  return mode("reading") && done ? { library: "Films", done: Math.min(done, 1536), total: 1744 } : null;
}

export const backend = {
  libraries: () => answer("libraries", () => arrived().map(({ id, name }) => ({ id, name }))),
  library: id => answer("library", () => details(id).map(row)),
  item: id => answer("item", () => find(id)),
  refresh: () => { asked = Date.now(); return answer("refresh", refresh); },
  progress: () => answer("progress", progress),
  image: art,
  visit: async address => { window.open(address, "_blank", "noreferrer"); },
  ...setupCalls(() => libraries.map(({ id }) => id)),
  ...stateCalls({ details, find }),
  ...queueCalls,
};
