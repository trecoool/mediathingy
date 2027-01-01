// Page "Queue": what is coming to this device, what is leaving it, and what the user keeps.
import { deletions } from "./deletions.js";
import { coming, downloads } from "./downloads.js";
import { el, fill } from "./dom.js";
import { openSheet } from "./sheet.js";
import { known, live } from "./states.js";
import { tabs } from "./tabs.js";
import { showTrouble, troubleLine } from "./trouble.js";

const NAMES = ["Downloading", "To delete", "Kept"];

export function open(name) {
  const { body } = openSheet(name, "Queue"), problem = troubleLine();
  const panels = NAMES.map(() => el("div", { className: "step" }));
  const bar = tabs("Queue", NAMES.map((label, at) => ({ label, panel: panels[at] })));
  const count = (at, number) => bar.label(at, `${NAMES[at]} (${number})`);

  fill(body, live(problem, () => showTrouble(problem)), bar.nodes);
  fill(panels[0], downloads(number => count(0, number)));
  deletions(panels[1], panels[2], (leaving, kept) => { count(1, leaving); count(2, kept); }, bar.focus);
  bar.choose(coming(known()).length ? 0 : 1);
}
