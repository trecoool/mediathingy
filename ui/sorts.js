// Sort orders, the text each one shows on a card, and accent-insensitive search.
import { date, fileName, monthOf, roughRuntime, roughSize, runtime, size } from "./format.js";

const collator = new Intl.Collator(undefined, { numeric: true, sensitivity: "base" });
/** Without the punctuation in front, unless there is nothing else. */
const bare = text => text.replace(/^[\p{P}\s`´]+/u, "") || text;
const name = row => bare(row.sort || bare(row.title).replace(/^(the|an?) /i, ""));
const plain = text => text.normalize("NFD").replace(/\p{M}/gu, "").replace(/[’‘]/g, "'").toLowerCase();
const positive = value => value > 0 ? +value : null;

function shuffled(row, seed) {
  let hash = seed | 0;
  for (let i = 0; i < row.id.length; i++) hash = Math.imul(hash ^ row.id.charCodeAt(i), 0x5bd1e995) ^ hash >>> 13;
  return hash >>> 0;
}

const ALPHABET = [..."ABCDEFGHIJKLMNOPQRSTUVWXYZ"];

/** Letter a name is sorted under, "#" for what comes before them. */
function letter(row) {
  const [first] = plain(name(row)).toUpperCase();
  if (collator.compare(first, "A") < 0) return "#";
  return /\p{Script=Latin}/u.test(first) ? ALPHABET.findLast(each => collator.compare(each, first) <= 0) : first;
}

// first: starting direction, 1 = ascending. text: what the card shows, when not the year and size.
// place: what tells where one is in the list while scrolling.
export const SORTS = {
  name: { label: "Name", value: name, first: 1,
    place: letter },
  random: { label: "Random", value: shuffled, first: 1 },
  added: { label: "Date added", value: row => row.added, first: -1, text: row => date(row.added),
    place: row => monthOf(row.added) },
  latest: { label: "Latest file", value: row => row.latest, first: -1, text: row => date(row.latest),
    place: row => monthOf(row.latest) },
  released: { label: "Release date", value: row => row.released, first: -1, text: row => date(row.released),
    place: row => row.released.slice(0, 4) },
  rating: { label: "Community rating", value: row => positive(row.rating), first: -1, text: row => "★ " + row.rating.toFixed(1),
    place: row => "★ " + Math.floor(row.rating) },
  critic: { label: "Critics rating", value: row => positive(row.critic), first: -1, text: row => row.critic + "%",
    place: row => Math.floor(row.critic / 10) * 10 + "%" },
  parental: { label: "Parental rating", value: row => row.parental, first: 1, text: row => row.parental,
    place: row => row.parental },
  runtime: { label: "Runtime", value: row => positive(row.runtime), first: 1, text: row => runtime(row.runtime),
    place: row => roughRuntime(row.runtime) },
  size: { label: "Size", value: row => positive(row.size), first: -1,
    place: row => roughSize(row.size) },
};

const unknown = value => value == null || value === "";

/** Sorted copy; titles without a value stay last in both directions. */
export function sorted(rows, { by, direction, seed }) {
  const keyed = rows.map(row => ({ row, key: SORTS[by].value(row, seed), name: name(row) }));
  keyed.sort((a, b) => {
    if (unknown(a.key) !== unknown(b.key)) return unknown(a.key) ? 1 : -1;
    const order = unknown(a.key) ? 0 : typeof a.key === "number" ? a.key - b.key : collator.compare(a.key, b.key);
    return order * direction || collator.compare(a.name, b.name);
  });
  return keyed.map(entry => entry.row);
}

/** Text shown at both ends of a card's last line. */
export function cardFacts(row, by) {
  const { value, text } = SORTS[by];
  if (text && !unknown(value(row))) return [text(row), ""];
  return [row.year ? String(row.year) : "", size(row.size)];
}

/** Text of the pill shown while scrolling, "" for a sort that has none. */
export function placeText(row, by) {
  const { value, place } = SORTS[by];
  return !place ? "" : unknown(value(row)) ? "Unknown" : place(row);
}

const SORT = "sort";

/** One for every library. */
export function recallSort() {
  for (const key of Object.keys(localStorage)) if (key.startsWith("sort:")) localStorage.removeItem(key); // once one per library
  try {
    const sort = JSON.parse(localStorage.getItem(SORT));
    if (Object.hasOwn(SORTS, sort.by) && Math.abs(sort.direction) === 1) return sort;
  } catch { /* nothing saved, or unreadable */ }
  return { by: "name", direction: 1 };
}

export const rememberSort = sort => localStorage.setItem(SORT, JSON.stringify(sort));

const searchable = new WeakMap();

function searchText(row) {
  let text = searchable.get(row);
  if (text === undefined)
    searchable.set(row, text = plain([row.title, row.original, fileName(row.id)].join(" ")));
  return text;
}

/** Rows holding every word of the query. */
export function matching(rows, query) {
  const words = plain(query).split(/\s+/).filter(Boolean);
  return words.length ? rows.filter(row => words.every(word => searchText(row).includes(word))) : rows;
}
