// Library screen: name, search, sort, and the titles in two grids: the ones on this device, then the others.
import { backend, reason } from "./backend.js";
import { createCard, paintCard } from "./card.js";
import { $, el } from "./dom.js";
import { folderOf, number, plural } from "./format.js";
import { createGrid } from "./grid.js";
import { afterClosing } from "./menu.js";
import { action, message, waiting } from "./messages.js";
import { replace } from "./router.js";
import { follow, moveTo, toStart } from "./scrolling.js";
import { showSort } from "./sort-menu.js";
import { matching, placeText, recallSort, rememberSort, sorted } from "./sorts.js";
import * as states from "./states.js";

const PLACES = "places", QUERY = "query";
const cache = new Map();
const places = new Map(Object.entries(JSON.parse(sessionStorage.getItem(PLACES) ?? "{}")));
let current = "", ordered = [], sort = recallSort(), visible = false, outdated = false, opened = "", loading = "";
let found = [], ticked = new Set(), split = false; // split: made with the states known

const cards = {
  create: row => createCard(current, row),
  paint: (card, row) => paintCard(card, row, sort.by),
};
const here = createGrid($("here"), cards), grid = createGrid($("grid"), cards);

follow(y => {
  const row = here.at(y) ?? grid.at(y);
  return row ? placeText(row, sort.by) : "";
});

export const known = (library, id) => cache.get(library)?.find(row => row.id === id);

/** Button with the library shown, and one per library to change it: the first is the last one, next to the button. */
export function showLibraries(libraries, selected) {
  const [button, items] = $("libraries").children, shown = libraries.find(({ id }) => id === selected)?.name ?? "";
  $("libraries").hidden = libraries.length < 2;
  $("name").textContent = shown;
  button.setAttribute("aria-label", `${shown}, change library`);
  items.replaceChildren(...libraries.map(({ id, name }) => el("button", { type: "button", value: id, textContent: name,
    "aria-current": id === selected ? "true" : null, onclick: () => { button.focus(); afterClosing(() => replace(id)); } })).reverse());
}

/** Replaces the titles by a message, or brings them back with null. */
function say(content) {
  $("message").replaceChildren(...(content ? [content] : []));
  $("titles").hidden = !!content;
}

/** Message in place of a library: no button, no search. */
export function announce(content) {
  showLibraries([], "");
  controls(false);
  say(content);
}

export async function open(library) {
  $("library").hidden = false;
  visible = true;
  if (library === current && cache.has(library) && !outdated) {
    returnTo(places.get(library));
    refocus();
    if (isSplitOld()) arrangeAgain();
    return;
  }
  outdated = false;
  current = library;
  if (cache.has(library)) arrange(places.get(library)); else await load();
  refocus();
}

/** Puts the keyboard back on the title that was opened. */
function refocus() {
  if (opened) $("titles").querySelector(`[data-id="${CSS.escape(opened)}"] a`)?.focus({ preventScroll: true });
  opened = "";
}

const focused = () => document.activeElement?.closest(".card")?.dataset.id ?? "";

/** Remembers the place before the page is hidden or left. */
export function hide() {
  leaving();
  if (visible) opened = focused();
  visible = false;
  $("library").hidden = true;
}

export function leaving() {
  if (!visible || !cache.has(current)) return;
  places.set(current, grid.anchor());
  sessionStorage.setItem(PLACES, JSON.stringify(Object.fromEntries(places)));
  sessionStorage.setItem(QUERY, $("search").value);
}

async function load() {
  const library = current;
  if (loading === library) return;
  loading = library;
  ordered = found = [];
  here.set([]);
  grid.set([]);
  controls(false);
  say(waiting("Loading titles…"));
  try {
    cache.set(library, await backend.library(library));
    if (library === current && visible) arrange(places.get(library));
  } catch (error) {
    if (library !== current) return;
    say(message("This library can't be read", reason(error), action("Try again", load)));
  } finally { if (loading === library) loading = ""; }
}

/** Takes in new rows without moving what is on screen. */
export async function reload() {
  const library = current, before = cache.get(library);
  if (!before) return visible && library ? load() : undefined;
  const fresh = await backend.library(library);
  for (const other of cache.keys()) if (other !== library) cache.delete(other);
  const old = new Map(before.map(row => [row.id, row]));
  const same = row => {
    const known = old.get(row.id);
    return known && JSON.stringify(known) === JSON.stringify(row) ? known : row;
  };
  const rows = fresh.map(same);
  cache.set(library, rows);
  if (library !== current || before.length === rows.length && rows.every(row => old.get(row.id) === row)) return;
  if (visible) arrangeAgain(); else outdated = true;
}

/** Moves neither what is on screen nor the keyboard. */
function arrangeAgain() {
  opened = focused();
  arrange(grid.anchor());
  refocus();
}

function controls(shown) {
  $("sort").hidden = $("find").hidden = $("count").hidden = !shown;
}

/** Sorts again, then shows the list at a remembered place, or at the top. */
function arrange(place) {
  const rows = cache.get(current);
  controls(rows.length > 0);
  ordered = sorted(rows, sort);
  if (!rows.length)
    return say(message("Nothing here yet", "Titles appear once their descriptions and posters have been received from the main device."));
  filter();
  returnTo(place);
}

/** The top when no place was saved. A title which left for the other grid is replaced by the next one. */
function returnTo(place) {
  if (!place) return moveTo(0);
  const at = found.findIndex(({ id }) => id === place.id);
  grid.restore({ ...place, id: at < 0 ? "" : found.slice(at).find(({ id }) => !ticked.has(id))?.id });
}

/** Paths of the ticked videos and of the folders above them: a title with anything ticked is among them. */
function tickedPaths() {
  const paths = new Set();
  for (let path of Object.keys(states.known()?.videos ?? {}))
    for (; path && !paths.has(path); path = folderOf(path)) paths.add(path);
  return paths;
}

/** Tells whether something ticked or unticked since would change the grid of a title. */
function isSplitOld() {
  const now = tickedPaths();
  return found.some(({ id }) => now.has(id) !== ticked.has(id));
}

/** Searches, and splits what is found: a title ticked or unticked later stays where it is until the next time. */
function filter() {
  const query = $("search").value.trim(), total = ordered.length;
  $("clear").hidden = !query;
  found = matching(ordered, query);
  ticked = tickedPaths();
  split = !!states.known();
  const own = found.filter(({ id }) => ticked.has(id)), others = found.filter(({ id }) => !ticked.has(id));
  $("count").textContent = found.length === total ? plural(total, "title", "titles") : `${number(found.length)} of ${number(total)}`;
  say(found.length ? null : message("No match", `No title here matches “${query}”.`, action("Clear search", () => search(""))));
  $("own").hidden = !own.length;
  $("grid").hidden = !others.length;
  $("others").hidden = !own.length || !others.length;
  here.set(own);
  grid.set(others);
}

/** Reads everything again at the next opening. */
export const forget = () => cache.clear();

function search(text) {
  $("search").value = text;
  filter();
  toStart();
  $("search").focus();
}

function setSort(by, direction) {
  sort = { by, direction, seed: Math.floor(Math.random() * 2 ** 31) };
  rememberSort(sort);
  places.clear(); // of the former order
  showSort(sort, setSort);
  ordered = sorted(cache.get(current), sort);
  filter();
  toStart();
}

showSort(sort, setSort);
states.live($("titles"), () => { if (!split && visible && ordered.length && states.known()) arrangeAgain(); });
$("libraries").addEventListener("toggle", ({ target }) => { target.lastElementChild.scrollTop = target.lastElementChild.scrollHeight; });
$("search").value = sessionStorage.getItem(QUERY) ?? "";
$("search").oninput = () => { filter(); toStart(); };
$("clear").onclick = () => search("");
$("search").onkeydown = event => {
  if (event.key === "Escape" && event.target.value) { event.preventDefault(); search(""); }
  if (event.key === "Enter") event.target.blur();
};
addEventListener("pagehide", leaving);
