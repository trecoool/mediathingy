// The only door to the data: Tauri commands in the app, invented sample data in a plain browser.
const tauri = window.__TAURI__?.core;

const app = tauri && {
  libraries: () => tauri.invoke("libraries"),
  library: id => tauri.invoke("library", { id }),
  item: id => tauri.invoke("item", { id }),
  refresh: () => tauri.invoke("refresh"),
  progress: () => tauri.invoke("progress"),
  image: (ref, size) => tauri.convertFileSrc(`${size}/${ref}`, "art"),

  states: () => tauri.invoke("states"),
  tick: units => tauri.invoke("tick", { units }),
  untick: units => tauri.invoke("untick", { units }),
  queue: () => tauri.invoke("queue"),
  deleteFiles: (paths, now) => tauri.invoke("delete_files", { paths, now }),
  resume: () => tauri.invoke("resume"),
  keep: paths => tauri.invoke("keep", { paths }),
  open: path => tauri.invoke("open_video", { path }),

  visit: async address => {
    if (!window.browser) return tauri.invoke("visit", { address });
    try { window.browser.visit(address); } catch { throw "No app on this device can open this address."; }
  },

  setup: () => tauri.invoke("setup"),
  connect: (address, key) => tauri.invoke("connect", { address, key }),
  folders: () => tauri.invoke("folders"),
  place: () => tauri.invoke("place"),
  accept: () => tauri.invoke("accept"),
  plan: (id, place) => tauri.invoke("plan", { id, place }),
  start: (id, place, artwork, hidden, provider) => tauri.invoke("start", { id, place, artwork, hidden, provider }),
  choose: (artwork, hidden) => tauri.invoke("choose", { artwork, hidden }),
  cleanList: lines => tauri.invoke("clean_list", { lines }),
  provider: id => tauri.invoke("provider", { id }),
  limits: (keepFree, deleteDelay) => tauri.invoke("limits", { keepFree, deleteDelay }),
};

export const backend = app ?? (await import("./sample.js")).backend;

export const reason = error => String(error?.message ?? error ?? "") || "Unknown error.";
