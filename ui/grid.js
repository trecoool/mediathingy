// Windowed grid scrolled by the page: only rows near the screen exist in the document.
// Swappable: the library screen only uses set, at, anchor and restore.
import { el } from "./dom.js";
import { moveTo } from "./scrolling.js";

/** create(item) builds a card holding one link; paint(card, item) fills what depends on the sort. */
export function createGrid(root, { create, paint }) {
  let items = [], columns = 0, rowHeight = 0, rowGap = 0, width = 0;
  const rows = new Map(), cards = new Map();

  const rowCount = () => Math.ceil(items.length / columns);
  const scrolled = () => -root.getBoundingClientRect().top;

  function layout() {
    if (!root.clientWidth) return;
    const style = getComputedStyle(root);
    const read = name => parseFloat(style.getPropertyValue(name));
    const gap = read("--gap");
    width = root.clientWidth;
    columns = Math.max(2, Math.floor((width + gap) / (read("--card-min") + gap)));
    root.style.setProperty("--columns", columns);
    rowGap = read("--row-gap");
    rowHeight = probe() + rowGap;
    root.style.height = rowCount() * rowHeight + "px";
    clear();
    draw();
  }

  /** Height of a card with a full two-line title, measured so text zoom is respected. */
  function probe() {
    const card = create({ id: "", title: "x ".repeat(200) });
    paint(card, null);
    const row = el("div", { className: "grid-row" }, card);
    row.style.visibility = "hidden";
    root.append(row);
    const height = row.offsetHeight;
    row.remove();
    return height;
  }

  function draw() {
    if (!columns || !root.clientWidth) return;
    const top = scrolled(), view = innerHeight;
    const first = Math.max(0, Math.floor((top - view) / rowHeight));
    const last = Math.min(rowCount() - 1, Math.floor((top + 2 * view) / rowHeight));
    for (const [index, row] of rows)
      if ((index < first || index > last) && !row.contains(document.activeElement)) drop(index, row);
    for (let index = first; index <= last; index++) if (!rows.has(index)) add(index);
  }

  function add(index) {
    const start = index * columns;
    const row = el("div", { className: "grid-row", role: "presentation" }, 
      items.slice(start, start + columns).map((item, offset) => card(item, start + offset)));
    row.style.top = index * rowHeight + "px";
    let next = Infinity;
    for (const other of rows.keys()) if (other > index && other < next) next = other;
    root.insertBefore(row, rows.get(next) ?? null);
    rows.set(index, row);
  }

  function card(item, index) {
    let entry = cards.get(item.id);
    if (entry?.item !== item) {
      entry = { item, node: create(item) };
      cards.set(item.id, entry);
    }
    entry.node.setAttribute("aria-setsize", items.length);
    entry.node.setAttribute("aria-posinset", index + 1);
    paint(entry.node, item);
    return entry.node;
  }

  function drop(index, row) {
    row.remove();
    rows.delete(index);
    for (const node of row.children) {
      const image = node.querySelector("img");
      if (image && !image.complete) image.removeAttribute("src"); // frees the queue during long jumps
      cards.delete(node.dataset.id);
    }
  }

  /** Empties the rows; cards stay for one redraw so their posters don't reload. */
  function clear() {
    for (const row of rows.values()) row.remove();
    rows.clear();
  }

  function set(next) {
    const focused = root.contains(document.activeElement) && document.activeElement.closest("[data-id]").dataset.id;
    items = next;
    if (columns) root.style.height = rowCount() * rowHeight + "px";
    clear();
    if (columns) draw(); else layout();
    if (focused) cards.get(focused)?.node.querySelector("a").focus({ preventScroll: true });
    trim();
  }

  function trim() {
    const shown = new Set([...rows.values()].flatMap(row => [...row.children].map(node => node.dataset.id)));
    for (const id of cards.keys()) if (!shown.has(id)) cards.delete(id);
  }

  /** First item of the row at this height of the screen, or of the next one when between two. */
  const at = y => items[Math.max(0, Math.floor((y + rowGap - root.getBoundingClientRect().top) / rowHeight)) * columns];

  /** What is at the top of the screen, to find it again after a change. */
  function anchor() {
    const top = scrolled(), row = Math.floor(top / rowHeight);
    const item = top > 0 && items[row * columns];
    return { y: scrollY, id: item?.id, shift: top - row * rowHeight };
  }

  function restore({ y, id, shift }) {
    const index = id ? items.findIndex(item => item.id === id) : -1;
    const target = index < 0 ? y : scrollY - scrolled() + Math.floor(index / columns) * rowHeight + shift;
    moveTo(Math.abs(target - scrollY) > 1 ? target : scrollY);
    draw();
  }

  function focus(index) {
    if (index < 0 || index >= items.length) return false;
    const row = Math.floor(index / columns);
    if (!rows.has(row)) add(row);
    rows.get(row).children[index % columns].querySelector("a").focus();
    return true;
  }

  root.addEventListener("keydown", event => {
    const step = { ArrowLeft: -1, ArrowRight: 1, ArrowUp: -columns, ArrowDown: columns }[event.key];
    const id = event.target.closest("[data-id]")?.dataset.id;
    if (!step || !id || event.altKey || event.ctrlKey || event.metaKey) return;
    if (focus(items.findIndex(item => item.id === id) + step)) event.preventDefault();
  });
  // Clear of the header: some browsers leave a title that is partly covered where it is.
  root.addEventListener("keyup", event => {
    if (/^(Tab|Arrow)/.test(event.key)) event.target.scrollIntoView({ block: "nearest" });
  });
  addEventListener("scroll", draw, { passive: true });
  addEventListener("resize", draw);
  new ResizeObserver(() => {
    if (!root.clientWidth || root.clientWidth === width) return;
    const place = columns ? anchor() : null, height = root.offsetHeight, isAbove = scrolled() > height;
    layout();
    if (isAbove) restore({ y: scrollY + root.offsetHeight - height }); // what is under it keeps its place
    else if (place) restore(place);
  }).observe(root);

  return { set, at, anchor, restore };
}
