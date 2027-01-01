// Files to delete, those still looked for on the other devices, and files kept by the user.
import { backend } from "./backend.js";
import { confirmDeletion } from "./confirm.js";
import { el, fill } from "./dom.js";
import { failed, hint } from "./fields.js";
import { afterDelay, duration } from "./format.js";
import { action, waiting } from "./messages.js";
import { selection } from "./selection.js";
import { deleteFiles, keep, known, live, trouble } from "./states.js";

const pathsOf = files => files.map(({ path }) => path);

/** Failed ones first, then by time left, then those not compared yet. */
const leaving = ({ deleting, unmatched }) => [
  ...deleting.map(file => ({ ...file, queued: true })).sort((a, b) => !!b.problem - !!a.problem || a.due - b.due),
  ...unmatched.map(file => ({ ...file, unmatched: true }))];

const isGoing = ({ due, problem }) => !problem && due <= Date.now() / 1000;

function status({ due, problem, queued, unmatched }) {
  const left = due - Date.now() / 1000;
  return problem ? `Failed: ${problem.replace(/\.$/, "")}. Will try again`
    : queued ? (left > 0 ? `In ${duration(left)}` : trouble() ? "At the next check" : "Deleting…")
    : unmatched ? "Not deleted. Checking if another device has it" : "";
}

const troubleOf = ({ problem }) => problem && el("p", { className: "trouble", textContent: problem });

/** Fills both panels; `count(leaving, kept)` tells how many files, `focus` is called when a list was changed. */
export function deletions(toDelete, kept, count, focus) {
  let shown = null, asked = 0, looking = false, missed = false, acting = false;
  const bars = new Map(); // panel -> its selection

  /** `quiet` = what is shown stays until the answer, with its selection and focus. */
  async function look(quiet) {
    const turn = ++asked;
    if (!quiet) {
      bars.clear();
      for (const box of [toDelete, kept]) fill(box, waiting("Looking at the files on this device…"));
    }
    [looking, missed] = [true, false];
    try {
      const [queue, { place, delete_delay }] = await Promise.all([backend.queue(), backend.setup()]);
      if (turn !== asked) return;
      if (quiet && acting) { missed = true; return; }
      shown = { queued: queue.deleting.length, going: queue.deleting.filter(isGoing).length, blocked: !!trouble() };
      const files = leaving(queue), later = LATER(`Delete ${afterDelay(delete_delay)}`);
      count(files.length, queue.kept.length);
      steady(toDelete, () => showToDelete(queue, files, later, place));
      steady(kept, () => showKept(queue, later));
    } catch (error) {
      if (turn !== asked || quiet) return; // the next states ask again
      shown = null;
      for (const box of [toDelete, kept]) fill(box, failed(error, () => look()));
    } finally {
      if (turn === asked) looking = false;
    }
    if (turn === asked && missed) follow();
  }

  /** At each answer of the states: the list is read again, which is slow, only when it is not the one shown. */
  function follow() {
    missed = looking || acting;
    if (missed || !shown || !known() || !toDelete.isConnected) return;
    const { queued, going } = known();
    if (queued !== shown.queued || going !== shown.going || !!trouble() !== shown.blocked) look(true);
  }

  /** Draws a panel again around the control that has the focus. */
  function steady(box, draw) {
    const key = node => node.type === "checkbox" ? node.value : node.textContent.replace(/ \(.*/, "");
    const old = document.activeElement, had = box.contains(old) && key(old.querySelector("input") ?? old);
    draw();
    if (had === false) return;
    const same = [...box.querySelectorAll("input, button")].find(node => !node.disabled && key(node) === had);
    if (same) same.focus({ preventScroll: true }); else focus();
  }

  /** The list of a panel, with what was selected and unfolded in the one it replaces. */
  function list(box, files, acts) {
    const made = selection(files, acts, status, bars.get(box));
    bars.set(box, made);
    return made.node;
  }

  function showToDelete(queue, files, later, place) {
    const acts = files.some(({ unmatched }) => unmatched) ? [KEEP, later, NOW] : [KEEP, NOW];
    fill(toDelete, troubleOf(queue), queue.matching && el("p", { role: "status", textContent: queue.matching + "." }),
      files.length > 0 ? list(toDelete, files, acts) : hint("No file is waiting to be deleted."),
      files[0]?.problem && hint(`A file that keeps failing can also be removed by hand with a file manager, in ${place}.`),
      hint("Files you removed, and files that don't exist on the main device."), action("Look again", () => look()));
  }

  function showKept(queue, later) {
    fill(kept, troubleOf(queue), queue.kept.length > 0 ? list(kept, queue.kept, [later, NOW]) : hint("No file is kept."),
      hint("Files you chose to keep. They are never queued again by themselves."), action("Look again", () => look()));
  }

  async function apply(work) {
    await work;
    focus();
    await look();
  }

  /** The list does not move under a question or a change. */
  const still = act => async files => {
    acting = true;
    try { await act(files); } finally {
      acting = false;
      if (missed) follow();
    }
  };

  const KEEP = { label: "Keep", concerns: file => file.queued, act: still(files => apply(keep(pathsOf(files)))) };
  const LATER = label => ({ label, concerns: file => !file.queued, act: still(files => apply(deleteFiles(pathsOf(files), false))) });
  const NOW = { label: "Delete now", concerns: () => true,
    act: still(async files => { if (await confirmDeletion(files)) await apply(deleteFiles(pathsOf(files), true)); }) };

  live(toDelete, follow);
  look();
}
