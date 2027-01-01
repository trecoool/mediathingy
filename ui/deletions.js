// Files to delete, those still looked for on the other devices, and files kept by the user.
import { backend } from "./backend.js";
import { confirmDeletion } from "./confirm.js";
import { el, fill } from "./dom.js";
import { failed, hint } from "./fields.js";
import { afterDelay, duration } from "./format.js";
import { action, waiting } from "./messages.js";
import { selection } from "./selection.js";
import { deleteFiles, keep } from "./states.js";

const pathsOf = files => files.map(({ path }) => path);

/** Failed ones first, then by time left, then those not compared yet. */
const leaving = ({ deleting, unmatched }) => [
  ...deleting.map(file => ({ ...file, queued: true })).sort((a, b) => !!b.problem - !!a.problem || a.due - b.due),
  ...unmatched.map(file => ({ ...file, unmatched: true }))];

function status({ due, problem, queued, unmatched }) {
  const left = due - Date.now() / 1000;
  return problem ? `Failed: ${problem.replace(/\.$/, "")}. Will try again`
    : queued ? (left > 0 ? `In ${duration(left)}` : "At the next check")
    : unmatched ? "Not deleted. Checking if another device has it" : "";
}

const troubleOf = ({ problem }) => problem && el("p", { className: "trouble", textContent: problem });

/** Fills both panels; `count(leaving, kept)` tells how many files, `focus` is called when a list was changed. */
export function deletions(toDelete, kept, count, focus) {
  async function look() {
    for (const box of [toDelete, kept]) fill(box, waiting("Looking at the files on this device…"));
    try {
      const [queue, { place, delete_delay }] = await Promise.all([backend.queue(), backend.setup()]);
      const files = leaving(queue), later = LATER(`Delete ${afterDelay(delete_delay)}`);
      count(files.length, queue.kept.length);
      showToDelete(queue, files, later, place);
      showKept(queue, later);
    } catch (error) {
      for (const box of [toDelete, kept]) fill(box, failed(error, look));
    }
  }

  function showToDelete(queue, files, later, place) {
    const acts = files.some(({ unmatched }) => unmatched) ? [KEEP, later, NOW] : [KEEP, NOW];
    fill(toDelete, troubleOf(queue), queue.matching && el("p", { role: "status", textContent: queue.matching + "." }),
      files.length > 0 ? selection(files, acts, status) : hint("No file is waiting to be deleted."),
      files[0]?.problem && hint(`A file that keeps failing can also be removed by hand with a file manager, in ${place}.`),
      hint("Files you removed, and files that don't exist on the main device."), action("Look again", look));
  }

  function showKept(queue, later) {
    fill(kept, troubleOf(queue), queue.kept.length > 0 ? selection(queue.kept, [later, NOW], status) : hint("No file is kept."),
      hint("Files you chose to keep. They are never queued again by themselves."), action("Look again", look));
  }

  async function apply(work) {
    await work;
    focus();
    await look();
  }

  const KEEP = { label: "Keep", concerns: file => file.queued, act: files => apply(keep(pathsOf(files))) };
  const LATER = label => ({ label, concerns: file => !file.queued, act: files => apply(deleteFiles(pathsOf(files), false)) });
  const NOW = { label: "Delete now", concerns: () => true,
    act: async files => { if (await confirmDeletion(files)) await apply(deleteFiles(pathsOf(files), true)); } };

  look();
}
