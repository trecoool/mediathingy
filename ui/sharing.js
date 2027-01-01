// Tab "Syncthing": connection, media folder, main device, and how the folder has to be shared.
import { backend } from "./backend.js";
import { hiddenIn } from "./choices.js";
import { confirmCleaning } from "./confirm.js";
import { connection } from "./connection.js";
import { button, el, fill } from "./dom.js";
import { failed, option, panel, row, section, text } from "./fields.js";
import { mainDevice } from "./main-device.js";
import { findings, mediaFolder } from "./media-folder.js";
import { action, tellSaved, tellWhy, waiting, working } from "./messages.js";
import { inTurn } from "./saving.js";

/** "Receive Only": set by the app for a folder it creates. `sends` is unknown until the folder is checked. */
export const receiveOnly = sends => option(null, "On this device, set it to “Receive Only”.",
  sends ? el("strong", { textContent: "⚠️ Currently not set up this way: deletions on this device could cause deletions on other devices." })
    : sends === false && "Set up this way automatically by Mediathingy.");

/** `reopen` draws the settings again, `changed` is called once another folder or location is used. */
export function sharing(setup, reopen, changed) {
  const connect = el("div", { className: "step" }), folder = el("div", { className: "step" });
  const checks = el("div", { className: "step" }), here = el("div");
  const main = mainDevice(setup.providers, setup.provider, id => inTurn(async () => {
    Object.assign(setup, await backend.provider(id));
    tellSaved();
  }).catch(tellWhy).then(() => main.show(setup.provider)));

  const change = (name, act) => Object.assign(action("Change", act), { ariaLabel: `Change the ${name}` });

  function showConnection() {
    fill(connect, panel(row(setup.problem ? "Not connected" : "Connected", setup.address, change("connection", () =>
      fill(connect, connection(setup, "Connect", reopen, action("Cancel", showConnection)))))),
    setup.problem && el("p", { className: "trouble", textContent: setup.problem }), setup.problem && action("Try again", reopen));
  }

  function showFolder() {
    fill(folder, panel(row(setup.folder || setup.id, setup.place, change("media folder", changeFolder))));
  }
  function changeFolder() {
    let picked = null, device = null;
    const box = el("div"), save = working(button("Save", { className: "button main", disabled: true }), async () => {
      if (!device.isValid()) return;
      const { id, place, plan } = picked;
      await inTurn(() => { // the plan is older than what was changed since in the other tabs
        const { artwork, libraries } = id === setup.id && setup.artwork ? setup : plan;
        return backend.start(id, place, artwork, hiddenIn(libraries), device === main ? setup.provider : device.id());
      });
      tellSaved();
      reopen();
      changed();
    });
    const choice = mediaFolder(setup, save, answer => {
      picked = answer;
      save.disabled = !picked;
      const listed = picked?.id === setup.id && main.node; // the list of the folder in use is already on the page
      device = listed ? main : picked && mainDevice(picked.plan.providers, picked.plan.provider);
      fill(box, !listed && device?.node, picked?.plan.sends && panel(receiveOnly(true)));
    });
    fill(folder, choice, box, el("div", { className: "buttons" }, save, action("Cancel", showFolder)));
  }

  async function check() {
    fill(checks, waiting("Checking the folder…"));
    try {
      const plan = await backend.plan(setup.id, setup.place);
      fill(checks, findings(plan, action("Check again", check)), plan.leftovers.length > 0 && leftovers(plan.leftovers));
      fill(here, receiveOnly(plan.sends));
    } catch (error) {
      fill(checks, failed(error, check));
    }
  }

  const leftovers = lines => [
    text("The ignore list of this folder also has lines that are not from Mediathingy. They have no effect."),
    working(action("Clean up…", null), async () => {
      if (!await confirmCleaning(lines)) return;
      await backend.cleanList(lines);
      tellSaved();
      check();
    })];

  showConnection();
  showFolder();
  fill(here, receiveOnly());
  if (!setup.problem) check();
  return [section("Connection", connect), section("Media folder", folder, checks), main.node,
    section("Setting up the Syncthing share", panel(
      option(null, "On the main device, set this folder to “Send Only” in Syncthing.", "Nothing done here can then change the originals."), here))];
}
