// First setup: three screens, one at a time.
import { backend } from "./backend.js";
import { artworkRows, hiddenIn } from "./choices.js";
import { connection } from "./connection.js";
import { button, el, fill } from "./dom.js";
import { hint, panel, text } from "./fields.js";
import { mainDevice } from "./main-device.js";
import { mediaFolder } from "./media-folder.js";
import { action, working } from "./messages.js";
import { receiveOnly } from "./sharing.js";

const TITLES = ["Connect to Syncthing", "Choose your media folder", "What comes with every title"];

/** `started` is called once the folder runs. A step keeps what was chosen in it when the user goes back. */
export function firstSetup(heading, body, setup, started) {
  const count = el("p", { className: "hint" }), bar = el("div", { className: "progress", "aria-hidden": "true" }, TITLES.map(() => el("i")));
  const screens = TITLES.map(() => el("div", { className: "steps" }));
  const main = label => button(label, { className: "button main" });
  let picked = null, artwork = null;

  function go(at, focus = true) {
    heading.textContent = TITLES[at];
    count.textContent = `Step ${at + 1} of 3`;
    [...bar.children].forEach((mark, i) => mark.classList.toggle("on", i <= at));
    screens.forEach((screen, i) => { screen.hidden = i !== at; });
    scrollTo(0, 0);
    if (focus) heading.focus({ preventScroll: true });
  }

  function connected(answer) {
    Object.assign(setup, answer, picked && { id: picked.id, place: picked.place });
    showFolders();
    go(1);
  }
  function showFolders() {
    const next = main("Next");
    next.onclick = () => go(2);
    next.disabled = true;
    fill(screens[1], mediaFolder(setup, next, answer => {
      picked = answer;
      next.disabled = !picked;
      if (picked) showChoices();
    }), el("div", { className: "buttons" }, action("Back", () => go(0)), next));
  }
  function showChoices() {
    const { id, place, plan } = picked;
    artwork ??= { ...plan.artwork };
    const device = mainDevice(plan.providers, plan.provider);
    const start = working(main("Start"), async () => {
      if (!device.isValid()) return;
      await backend.start(id, place, artwork, hiddenIn(plan.libraries), device.id());
      started();
    });
    fill(screens[2],
      artworkRows("Downloaded for every title", kind => artwork[kind], (kind, wanted) => { artwork[kind] = wanted; }).node,
      device.node, plan.sends && panel(receiveOnly(true)),
      text("For this first start, stay on the same network as the main device: its whole file list has to arrive."),
      el("div", { className: "buttons" }, action("Back", () => go(1)), start));
  }

  const usable = setup.connected && !setup.problem;
  fill(screens[0], text("This app downloads through the Syncthing that runs on this device."), connection(setup, "Connect", connected));
  if (usable) showFolders();
  fill(body, el("div", { className: "progress-box" }, count, bar), screens);
  go(usable ? 1 : 0, false);
}
