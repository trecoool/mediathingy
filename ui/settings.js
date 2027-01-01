// Settings page, in three tabs. Before the first start: the first setup.
import { backend, reason } from "./backend.js";
import { artworkRows, choices } from "./choices.js";
import { el, fill } from "./dom.js";
import { text } from "./fields.js";
import { firstSetup } from "./first-setup.js";
import { libraryList } from "./library-list.js";
import { limits } from "./limits.js";
import { looks } from "./looks.js";
import { action, message, waiting } from "./messages.js";
import { saved } from "./saving.js";
import { sharing } from "./sharing.js";
import { isOpen, openSheet } from "./sheet.js";
import { live } from "./states.js";
import { tabs } from "./tabs.js";
import { showTrouble, troubleLine } from "./trouble.js";

const SYNCTHING = 2;

/** `started` is called at the end of the first setup, `changed` once something changed in what is downloaded. */
export async function open(name, started, changed, tab = 0) {
  const { heading, body } = openSheet(name, "Settings"), again = at => isOpen(name) && open(name, started, changed, at);
  body.append(waiting("Loading…"));
  try {
    await saved(); // what was changed just before leaving
    const [setup, libraries] = await Promise.all([backend.setup(), backend.libraries().catch(() => [])]);
    if (!setup.ready) return firstSetup(heading, body, setup, started);
    const problem = troubleLine(), panels = settings(setup, libraries, changed, again);
    const bar = tabs("Settings", ["Library", "Downloads", "Syncthing"].map((label, at) =>
      ({ label, panel: el("div", { className: "steps" }, panels[at]) })));
    fill(body, live(problem, () => showTrouble(problem)), bar.nodes);
    bar.choose(tab);
  } catch (error) {
    body.replaceChildren(message("The settings can't be read", reason(error), action("Try again", () => again(tab))));
  }
}

function settings(setup, libraries, changed, again) {
  const unknown = at => [text("What is downloaded can't be read as long as Syncthing does not answer."), action("Try again", () => again(at))];
  const chosen = setup.artwork && choices(setup, changed);
  const artwork = chosen && artworkRows("Downloaded for every title", chosen.has, chosen.take);
  if (artwork) chosen.onChange(artwork.show);
  return [
    [chosen ? libraryList(setup, libraries, chosen) : unknown(0), looks()],
    [artwork ? artwork.node : unknown(1), limits(setup)],
    sharing(setup, () => again(SYNCTHING), changed),
  ];
}
