// Addresses: "#/<library>" for a grid, "#/<library>/<title id>" for a title page, "#/:<page>" for the settings and the queue.
// A library name can't collide with these: its ":" would be encoded.
export const SETTINGS = "#/:settings";
const inside = { inside: true };
let previous = read();

export function read() {
  if (location.hash.startsWith("#/:")) return { library: "", item: "", page: location.hash.slice(3) };
  try {
    const [library = "", item = ""] = location.hash.replace(/^#\/?/, "").split("/").map(decodeURIComponent);
    return { library, item };
  } catch { return { library: "", item: "" }; }
}

export const address = (library, item) =>
  "#/" + encodeURIComponent(library) + (item ? "/" + encodeURIComponent(item) : "");

/** Changes address without adding a step to the back button. */
export const replace = (library, item) => location.replace(address(library, item));

/** Leaves a page opened from the grid: a real step back when the grid is behind it. */
export function leave(library) {
  if (history.state?.inside) history.back();
  else replace(library);
}

const isPage = route => !!(route.item || route.page);

export function onRoute(listener) {
  history.scrollRestoration = "manual";
  addEventListener("hashchange", () => {
    const route = read();
    if (isPage(route) && !isPage(previous) && !history.state) history.replaceState(inside, "");
    previous = route;
    listener(route);
  });
}
