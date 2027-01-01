// Start, screen changes, and the keys that work everywhere.
import "./accent.js";
import "./input.js";
import "./glide.js";
import { paintAbove } from "./arriving.js";
import { backend, reason } from "./backend.js";
import { $, el } from "./dom.js";
import * as library from "./library.js";
import { closeMenu } from "./menu.js";
import { action, message, tellWhy, waiting } from "./messages.js";
import { oneAtATime } from "./one-at-a-time.js";
import { inOrder } from "./order.js";
import { onPull } from "./pull.js";
import * as queue from "./queue.js";
import { SETTINGS, leave, onRoute, read, replace } from "./router.js";
import * as settings from "./settings.js";
import { closeSheet, isOpen } from "./sheet.js";
import * as states from "./states.js";
import { onSwipe } from "./swipe.js";
import * as title from "./title.js";
import { showTrouble } from "./trouble.js";
import { pauseUpdates, resumeUpdates, serve, update, updateAfterChange } from "./updates.js";

const pages = { settings: name => settings.open(name, folderStarted, downloadsChanged), queue: queue.open };
const LAST = "library", inTurn = oneAtATime();
let libraries = [], started = false;

function show(route) {
  if (pages[route.page]) {
    if (isOpen(route.page)) return;
    library.hide();
    title.close();
    return pages[route.page](route.page);
  }
  closeSheet();
  if (!libraries.length) {
    $("library").hidden = false;
    return nothing();
  }
  libraries = inOrder(libraries); // may have changed in the settings
  const { library: id, item } = route;
  if (!libraries.some(entry => entry.id === id)) {
    const last = sessionStorage.getItem(LAST);
    return replace(libraries.some(entry => entry.id === last) ? last : libraries[0].id);
  }
  sessionStorage.setItem(LAST, id);
  library.leaving();
  library.showLibraries(libraries, id);
  if (item) {
    library.hide();
    return title.open(id, item, library.known(id, item));
  }
  title.close();
  document.title = "Mediathingy";
  return library.open(id);
}

const link = label => el("a", { className: "button", href: SETTINGS, textContent: label });

function nothing() {
  if (!started) return;
  document.title = "Mediathingy";
  if (!states.isActive())
    return library.announce(message("No libraries yet", "Connect to Syncthing and choose the media folder first.", link("Set up")));
  library.announce(message("No libraries yet",
    "Receiving the file list from the main device. It can take a few minutes. Each subfolder of the media folder becomes a library.",
    action("Check again", check), link("Settings")));
}

async function start() {
  library.announce(waiting("Loading…"));
  let setup;
  try {
    [libraries, setup] = await Promise.all([backend.libraries(), backend.setup().catch(() => null)]);
    started = true;
  } catch (error) {
    if (read().page) show(read());
    return library.announce(message("The library can't be opened", reason(error), action("Try again", start)));
  }
  if (setup?.ready) states.begin();
  if (setup && !setup.ready && !libraries.length && !read().page) history.replaceState(null, "", SETTINGS);
  await show(read());
  if (libraries.length || setup?.ready) await update();
}

/** Asked by the user. */
const check = () => started ? update(true) : start();

function lookAgain() {
  if (!states.isActive()) states.begin();
  return started ? updateAfterChange() : start();
}

/** End of the first setup, which the user may have left meanwhile. */
function folderStarted() {
  if (isOpen("settings")) leave("");
  return lookAgain();
}

/** Another folder, location or choice of what comes. */
async function downloadsChanged() {
  await lookAgain();
  reload().catch(tellWhy); // libraries may have been hidden or shown
}

const reload = () => inTurn(readAgain);

async function readAgain() {
  const before = JSON.stringify(libraries), route = read();
  libraries = inOrder(await backend.libraries());
  if (route.page) return library.forget();
  if (JSON.stringify(libraries) !== before) {
    if (!libraries.some(({ id }) => id === route.library)) return show(route);
    library.showLibraries(libraries, route.library);
  }
  if (libraries.length) await Promise.all([library.reload(), title.reload()]);
}

states.live($("problem"), () => paintAbove(() => showTrouble($("problem"))));

states.live($("queue"), () => {
  const queued = states.known()?.queued;
  $("queue").hidden = !states.known();
  $("queue").setAttribute("aria-label", queued ? `Queue (${queued})` : "Queue");
  $("queue").lastElementChild.textContent = queued > 99 ? "99+" : queued || "";
});

addEventListener("keydown", event => {
  if (event.key !== "Escape" || event.defaultPrevented || document.querySelector("dialog[open]")) return;
  const menu = closeMenu();
  if (menu) menu.querySelector("summary").focus(); else document.querySelector(".back")?.click();
});
document.addEventListener("visibilitychange", () => {
  pauseUpdates();
  if (document.hidden) library.leaving();
  else if (started) resumeUpdates();
});
if (window.__TAURI__ && /Android/.test(navigator.userAgent)) document.documentElement.classList.add("android");
serve({ hasLibraries: () => libraries.length > 0, reload });
onRoute(show);
onSwipe(step => {
  const next = libraries[libraries.findIndex(({ id }) => id === read().library) + step];
  if (next) replace(next.id);
});
onPull(check);
$("check").onclick = check;
start();
