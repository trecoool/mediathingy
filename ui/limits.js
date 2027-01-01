// Space that downloads must leave free, and delay before files are deleted.
import { backend } from "./backend.js";
import { confirmDeletion } from "./confirm.js";
import { el } from "./dom.js";
import { hint, panel, row, section } from "./fields.js";
import { tellSaved, tellWhy } from "./messages.js";
import { inTurn } from "./saving.js";

const HOUR = 3600;

/** Files in the queue that a shorter delay would delete at once. */
async function dueAtOnce(from, to) {
  const now = Date.now() / 1000, { deleting } = await backend.queue();
  return deleting.filter(({ due }) => due > now && due - (from - to) * HOUR <= now);
}

/** `setup` is kept up to date. */
export function limits(setup) {
  const input = () => el("input", { type: "number", inputMode: "decimal", min: 0, step: "any", required: true });
  const free = input(), hours = input();
  let version = 0;

  function show() {
    free.value = setup.keep_free;
    hours.value = setup.delete_delay;
  }

  async function save(space, delay, asked) {
    const back = () => { if (asked === version) show(); };
    try {
      if (setup.ready && delay < setup.delete_delay) {
        const files = await dueAtOnce(setup.delete_delay, delay);
        if (files.length && !await confirmDeletion(files)) return back();
      }
      Object.assign(setup, await backend.limits(space, delay));
      tellSaved();
    } catch (error) {
      tellWhy(error);
      back();
    }
  }

  function change() {
    if (!free.reportValidity() || !hours.reportValidity()) return;
    const [space, delay] = [free.valueAsNumber, hours.valueAsNumber], asked = ++version;
    inTurn(() => save(space, delay, asked));
  }

  show();
  free.onchange = hours.onchange = change;
  const value = (input, unit) => el("span", { className: "value" }, input, unit);
  return section("Storage", panel(
    row("Always keep free", "Don't download media that would cause available space to go below that threshold", value(free, "GB"), "label"),
    row("Wait before deleting", "Until then, you can still keep a file from the Queue", value(hours, "h"), "label")),
    hint("Files are deleted only while this app is open."));
}
