// Updates in the background: asks for changes, tells how far they are, and asks again by itself while files are arriving.
import { paintAbove, showArriving } from "./arriving.js";
import { backend, reason } from "./backend.js";
import { $ } from "./dom.js";
import { brief, notice } from "./messages.js";
import { isActive, live, trouble } from "./states.js";

const STALE = 60_000, FIRST_LOOK = 3_000, SOON = 5_000, GROWING = 20_000, CALM = 60_000, RARE = 300_000, STUCK = 5;
let hasLibraries = () => false, reload = async () => {};
let updating = false, running = Promise.resolve(), updated = 0, growing = false, checksWithNothingNew = 0;
let arriving = [], reading = null, said = "", nextCheck, nextLook;

/** Told by the page: if it has libraries to show, and how to read again what is on screen. */
export const serve = page => { ({ hasLibraries, reload } = page); };

/** Asks for changes, then reloads what is on screen if there are any. `asked` = by the user, who is then answered. */
export function update(asked = false) {
  if (updating) return running;
  updating = true;
  paintFetching();
  return running = checkForChanges(asked);
}

/** After a change of the folder or of what is downloaded. */
export async function updateAfterChange() {
  growing = true;
  checksWithNothingNew = 0;
  await running; // it may have begun before the change
  await update();
}

export const pauseUpdates = () => clearTimeout(nextCheck);

/** Once the page is seen again. */
export function resumeUpdates() {
  if (growing || !hasLibraries() || Date.now() - updated > STALE) update(); else checkLater();
}

async function checkForChanges(asked) {
  clearTimeout(nextCheck);
  clearTimeout(nextLook);
  nextLook = setTimeout(followProgress, FIRST_LOOK, !hasLibraries());
  if (asked) said = "";
  try {
    const answer = await backend.refresh(), { changed, problems } = answer;
    updated = Date.now();
    growing = changed || answer.arriving.join("/") !== arriving.join("/");
    checksWithNothingNew = growing ? 0 : checksWithNothingNew + 1;
    arriving = answer.arriving;
    if (changed) await reload();
    const problem = hasLibraries() || asked ? brief(problems) : "";
    if (asked && !problem) notice(changed ? "Library updated." : "No changes.", 3);
    else tellOnce(problem);
  } catch (error) {
    if (hasLibraries()) {
      checksWithNothingNew++;
      tellOnce("Couldn't check for changes, showing what is already saved. " + brief([reason(error)]));
    } else if (asked) notice(brief([reason(error)])); // expected until the file list has arrived
  } finally {
    clearTimeout(nextLook);
    updating = false;
    reading = null;
    paintArriving();
    paintFetching();
    checkLater();
  }
}

/** During an update, tells how far it is and shows each library as soon as it is ready. */
async function followProgress(first) {
  const before = reading?.library, answer = await backend.progress().catch(() => null);
  if (!updating) return;
  reading = answer;
  paintArriving();
  if (first || reading?.library !== before) await reload().catch(() => {}); // the end of the update tells
  if (updating) nextLook = setTimeout(followProgress, FIRST_LOOK, first);
}

function tellOnce(text) {
  if (text !== said) notice(text);
  said = text;
}

function checkLater() {
  clearTimeout(nextCheck);
  if (!isActive() || document.hidden) return;
  const pause = pauseBeforeNextCheck();
  if (pause) nextCheck = setTimeout(update, pause);
}

/** 0 when there is nothing to wait for. Less often when nothing comes: reading the index is not free. */
function pauseBeforeNextCheck() {
  if (growing) return GROWING;
  if (arriving.length) return isStuck() ? RARE : CALM;
  return hasLibraries() ? 0 : SOON;
}

const isStuck = () => checksWithNothingNew >= STUCK;

/** A check runs, or more is to come. */
const isFetching = () => updating || isActive() && !trouble() && !isStuck() && (growing || !hasLibraries() || arriving.length > 0);

const paintFetching = () => $("fetching").classList.toggle("on", isFetching());
live($("fetching"), paintFetching);

const paintArriving = () => paintAbove(() => showArriving($("arriving"), reading, arriving, isStuck()));
