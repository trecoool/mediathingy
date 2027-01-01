// Libraries of the settings: which ones are shown, and their order.
import { confirmHiding } from "./confirm.js";
import { el } from "./dom.js";
import { hint, option, panel, section } from "./fields.js";
import { afterDelay } from "./format.js";
import { inOrder, saveOrder } from "./order.js";
import { known } from "./states.js";

/** Videos picked in a library, null when the app does not know yet. */
function picked(id) {
  const videos = known()?.videos;
  return videos ? Object.keys(videos).filter(path => path.startsWith(id + "/")).length : null;
}

/** `libraries` = those with a name to show, the hidden ones only have an id. */
export function libraryList(setup, libraries, choices) {
  const names = new Map(libraries.map(({ id, name }) => [id, name]));
  if (!setup.libraries.length) return section("Libraries", hint("No libraries yet."));
  const rows = inOrder(setup.libraries).map(({ id }) => row(id, names.get(id) ?? id)), box = panel();

  function row(id, name) {
    const input = el("input", { type: "checkbox", value: id, onchange: () => choose(id, name, input) });
    const state = el("span", { className: "hint", textContent: "Hidden" }), label = option(input, name);
    label.lastChild.append(state);
    const arrow = (icon, step) => el("button", { type: "button", textContent: icon, onclick: () => move(id, step) });
    const [up, down] = [arrow("↑", -1), arrow("↓", 1)];
    choices.onChange(() => {
      input.checked = !choices.isHidden(id);
      state.hidden = input.checked;
    });
    return { id, name, up, down, node: el("div", { className: "ranked" }, label, up, down) };
  }

  async function choose(id, name, input) {
    const count = input.checked ? 0 : picked(id);
    if (count !== 0 && !await confirmHiding(name, count, afterDelay(setup.delete_delay))) return void (input.checked = true);
    choices.hide(id, !input.checked);
  }

  function move(id, step) {
    const from = rows.findIndex(row => row.id === id), [moved] = rows.splice(from, 1);
    rows.splice(from + step, 0, moved);
    saveOrder(rows);
    show();
    const { up, down } = moved, same = step < 0 ? up : down;
    (same.disabled ? (step < 0 ? down : up) : same).focus();
  }
  function show() {
    rows.forEach(({ name, up, down }, at) => {
      for (const [button, way, end] of [[up, "up", 0], [down, "down", rows.length - 1]]) {
        button.disabled = at === end;
        button.title = `Move ${way}`;
        button.ariaLabel = `Move ${name} ${way}, ${at + 1} of ${rows.length}`;
      }
    });
    box.replaceChildren(...rows.map(({ node }) => node));
  }

  show();
  return section("Libraries", box, hint("Unchecked libraries are hidden: all their content is removed and queued for deletion."));
}
