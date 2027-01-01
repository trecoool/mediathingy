// Which Syncthing folder holds the media and where it goes on this device, checked before it is used.
import { backend } from "./backend.js";
import { confirmPlace } from "./confirm.js";
import { el, fill } from "./dom.js";
import { failed, hint, option, panel, row, section, text } from "./fields.js";
import { action, waiting, working } from "./messages.js";

/** Problems to solve first, then what is good to know. */
export const findings = ({ blocking, notices }, again) => [
  blocking.length > 0 && el("div", { className: "blocking", role: "alert" },
    el("h3", { textContent: "To solve first" }), blocking.map(text), again),
  notices.length > 0 && el("ul", { className: "notices" }, notices.map(line => el("li", { textContent: line })))];

/** `picked({ id, place, plan })` is called when both are chosen and can be used, `picked(null)` when they no longer are.
 *  `onward` = button that goes on with them, focused once a problem is solved. */
export function mediaFolder(setup, onward, picked) {
  const list = el("div", { className: "step" }), location = el("div", { className: "step" }), checks = el("div", { className: "step" });
  let folder = null, place = setup.place, version = 0;

  async function look() {
    fill(list, waiting("Looking for folders…"));
    try {
      const folders = await backend.folders(), before = folder?.id ?? setup.id;
      folder = folders.find(({ id }) => id === before) ?? null;
      const radio = entry => option(
        el("input", { type: "radio", name: "folder", checked: entry === folder, onchange: () => { folder = entry; locate(); check(); } }),
        entry.label || entry.id, entry.offered ? `Shared by ${entry.from}` : "Already on this device");
      fill(list, folders.length > 0 && panel(folders.map(radio)),
        hint("Not listed? In Syncthing on the main device, share the folder with this device, then look again."),
        !setup.ready && hint("The main device has to share the whole folder. If it ignores a part of it, libraries can be missing."),
        action("Look again", look));
      locate();
    } catch (error) {
      folder = null;
      fill(list, failed(error, look));
    }
    check();
  }

  function locate() {
    const button = working(action(place ? "Change" : "Choose", null), async () => {
      const chosen = await backend.place();
      if (!chosen || chosen.occupied && !await confirmPlace(chosen.place)) return;
      await backend.accept();
      place = chosen.place;
      locate();
      location.querySelector("button").focus({ preventScroll: true });
      check();
    });
    button.ariaLabel = place ? "Change the location" : "Choose the location";
    fill(location, panel(row(place || "No location chosen yet", "", button)),
      hint(folder && !folder.offered ? `In Syncthing this folder is at ${folder.path}: choose that same location.`
        : "Choose the folder in which Syncthing will sync the library on this device. The Syncthing share will be set up automatically."));
  }

  async function check() {
    const asked = ++version, chosen = { id: folder?.id, place }, again = checks.contains(document.activeElement);
    picked(null);
    fill(checks);
    if (!folder || !place) return;
    fill(checks, waiting("Checking the folder…"));
    try {
      const plan = await backend.plan(chosen.id, place);
      if (asked !== version) return;
      fill(checks, findings(plan, action("Check again", check)));
      if (!plan.blocking.length) picked({ ...chosen, plan });
      if (again) (checks.querySelector("button") ?? onward).focus({ preventScroll: true });
    } catch (error) {
      if (asked === version) fill(checks, failed(error, check));
    }
  }

  locate();
  look();
  return el("div", { className: "steps" },
    section("Select the media library folder shared by Syncthing", list), section("Save on this device", location), checks);
}
