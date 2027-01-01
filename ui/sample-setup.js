// Invented Syncthing for the sample library: connection, folders, choices.
import { answer, mode } from "./sample-mode.js";

const fresh = mode("setup") || mode("blocked");
const folders = [
  { id: "media-1", label: "Media", path: fresh ? "" : "/storage/emulated/0/Media", offered: fresh, from: fresh ? "Living room" : "" },
  { id: "notes-1", label: "Notes", path: "/storage/emulated/0/Notes", offered: false, from: "" },
];
const setup = {
  address: "https://127.0.0.1:8384", connected: !fresh, problem: "", keep_free: 5, delete_delay: 24, ready: !fresh, provider: "", artwork: null, libraries: [],
  place: fresh ? "" : folders[0].path, id: fresh ? "" : folders[0].id, folder: fresh ? "" : folders[0].label,
};
const providers = [{ id: "LIVING", name: "Living room" }, ...(mode("several") ? [{ id: "OFFICE", name: "Office" }] : [])];
setup.providers = fresh ? [] : providers;
let artwork = { poster: true, banner: true }, hidden = [], begun = mode("first") ? Date.now() : 0, checks = 0;
let leftovers = mode("leftovers") ? ["// Former rules", "(?d)**/.*", "#include shared.txt", "!/Films/A title with a rather long name (1999)/**", "*"] : [];

/** As the app tells it. */
function current(libraries) {
  if (setup.ready) Object.assign(setup, { artwork, libraries: libraries.map(library => ({ id: library, shown: !isHidden(library) })) });
  return setup;
}

/** When the folder was started for the first time, 0 if it always ran. */
export const startedAt = () => begun;
export const deleteDelay = () => setup.delete_delay;
export const isHidden = library => hidden.includes(library);

function connect(address, key) {
  if (!key && !setup.connected) throw "Enter the API key.";
  if (key === "wrong") throw "Syncthing refused this key.";
  return Object.assign(setup, { address, connected: true });
}

function plan(id, place, libraries) {
  const folder = folders.find(entry => entry.id === id), blocking = [];
  if (!folder.offered && folder.path !== place) blocking.push(`In Syncthing this folder is at ${folder.path}: choose that same location.`);
  if (mode("blocked") && checks++ === 0)
    blocking.push(`${place} is inside the Syncthing folder “Phone”, which would send it everywhere. Add this line to its ignore patterns: /Media`);
  return {
    blocking, artwork, provider: id === setup.id ? setup.provider : "", providers, libraries: setup.ready && id === setup.id ? current(libraries).libraries : [],
    notices: [], leftovers: id === setup.id ? leftovers : [], sends: mode("sends"),
  };
}

function provide(id) {
  if (!providers.some(device => device.id === id)) throw "Choose your main device in the settings";
  return Object.assign(setup, { provider: id });
}

function choose(chosen, unwanted) {
  [artwork, hidden] = [chosen, unwanted];
}

function start(id, place, chosen, unwanted, provider) {
  if (providers.length > 1) provide(provider);
  choose(chosen, unwanted);
  if (!setup.ready) begun = Date.now();
  return Object.assign(setup, { ready: true, place, provider, providers, id, folder: folders.find(entry => entry.id === id).label });
}

export const setupCalls = libraries => ({
  setup: () => answer("setup", () => current(libraries())),
  connect: (address, key) => answer("connect", () => connect(address, key)),
  folders: () => answer("folders", () => folders),
  place: () => answer("place", () => ({ place: "/storage/emulated/0/Media", occupied: mode("used") })),
  accept: () => answer("accept", () => null),
  plan: (id, place) => answer("plan", () => plan(id, place, libraries())),
  start: (...asked) => answer("start", () => start(...asked)),
  choose: (chosen, unwanted) => answer("choose", () => { choose(chosen, unwanted); return current(libraries()); }),
  cleanList: () => answer("cleanList", () => { leftovers = []; return null; }),
  provider: id => answer("provider", () => provide(id)),
  limits: (free, delay) => answer("limits", () => Object.assign(setup, { keep_free: free, delete_delay: delay })),
});
