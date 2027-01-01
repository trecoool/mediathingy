// What is ticked and what is on this device: asked regularly, repainted wherever it is shown.
import { backend, reason } from "./backend.js";
import { oneAtATime } from "./one-at-a-time.js";

const MOVING = 3_000, CALM = 20_000;
const FOLDER = {
  stopped: "Syncthing is stopped: your changes will be applied when it runs again.",
  paused: "The media folder is paused in Syncthing: your changes wait until it resumes.",
  error: "Syncthing reports an error on the media folder: your changes wait until it is solved.",
};
const painters = new WeakMap(), inTurn = oneAtATime();
let states = null, failure = "", active = false, asking = false, changes = 0, version = 0, timer;

/** Last answer, null when nothing is known yet. */
export const known = () => states;

export const isActive = () => active;

export function begin() {
  active = true;
  look();
}

/** Nothing is on its way, here or out. */
const settled = () => !states?.going && Object.values(states?.videos ?? {}).every(({ state }) => state === "here");

/** Text about what prevents the changes from being applied, "" if nothing does. */
export function trouble() {
  if (failure) return failure;
  return [states?.problem, FOLDER[states?.folder]].filter(Boolean).join(" ");
}

export const isPaused = () => !failure && states?.folder === "paused";

/** Repaints `node` at each answer for as long as it is in the page. */
export function live(node, paint) {
  node.classList.add("live");
  painters.set(node, paint);
  paint();
  return node;
}

function show(answer, problem = "") {
  states = answer;
  failure = problem;
  for (const node of document.querySelectorAll(".live")) painters.get(node)();
}

async function look() {
  clearTimeout(timer);
  if (!active || document.hidden || asking || changes) return;
  asking = true;
  const asked = version;
  try {
    const answer = await backend.states();
    if (asked === version) show(answer);
  } catch (error) {
    if (asked === version) show(states, "Can't tell what is on this device. " + reason(error));
  } finally {
    asking = false;
    lookLater();
  }
}

function lookLater() {
  clearTimeout(timer);
  if (!changes) timer = setTimeout(look, failure || settled() ? CALM : MOVING);
}

/** Changes run one after the other; an older `states` answer is then ignored. */
async function change(call) {
  version++;
  changes++;
  try { show(await inTurn(call)); } finally {
    changes--;
    lookLater();
  }
}

export const tick = units => change(() => backend.tick(units));
export const resume = () => change(() => backend.resume());

/** For the calls that don't answer the new states. */
async function changeThenAsk(call) {
  let result;
  await change(async () => {
    result = await call();
    return backend.states();
  });
  return result;
}

export const untick = units => changeThenAsk(() => backend.untick(units));
export const keep = paths => changeThenAsk(() => backend.keep(paths));
export const deleteFiles = (paths, now) => changeThenAsk(() => backend.deleteFiles(paths, now));

document.addEventListener("visibilitychange", look);
