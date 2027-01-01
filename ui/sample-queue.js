// Invented deletion queue for the sample library.
import { answer, mode } from "./sample-mode.js";
import { deleteDelay, startedAt } from "./sample-setup.js";

const SWEEP = 3, MATCHING = 8; // seconds
const now = () => Date.now() / 1000, bare = mode("none") || mode("setup") || mode("blocked");
const long = "films/The Extraordinary and Mostly Accurate Account of the Clockmaker's Apprentice (1979)/The Extraordinary and Mostly Accurate Account of the Clockmaker's Apprentice (1979)";
const file = (path, size, more) => ({ path, size, ...more });
let queued = bare ? [] : [
  file("films/Velvet Comets (1988)/Velvet Comets (1988).mkv", 4.1e9, { since: now() - 19 * 3600, problem: "", only_copy: true }),
  file("films/Salted Tides (1990)/Salted Tides (1990).mkv", 2.6e9, { since: now() - 23.5 * 3600, problem: "", only_copy: null }),
  file(`${long}.mkv`, 9.4e9, { since: now() - 26 * 3600, problem: "permission denied", only_copy: false }),
];
const used = mode("used");
let kept = bare && !used ? [] : mode("many")
  ? Array.from({ length: 6000 }, (_, i) => file(`films/Old title ${i >> 2}/${["poster.jpg", "movie.nfo", "movie.mkv", "movie.en.srt"][i % 4]}`, [180_000, 4_000, 3e9, 90_000][i % 4], { only_copy: i % 100 === 2 }))
  : [
    file("series/Donaudampfwollhandkrabbenfischereigenossenschaftsversammlung/Donaudampfwollhandkrabbenfischereigenossenschaftsversammlung.S01E01.mkv", 1.2e9, { only_copy: false }),
    file("films/Paper Tides (2001)/Paper Tides (2001).mkv", 2.3e9, { only_copy: true }),
    file("films/Paper Tides (2001)/Paper Tides (2001).en.srt", 88_000, { only_copy: false }),
    file("films/Paper Tides (2001)/fanart.jpg", 640_000, { only_copy: false }),
  ];

/** Not compared yet. The first one is on another device too: it leaves the list. */
let unmatched = used ? kept.splice(0) : [];

function match() {
  if (!startedAt() || now() - startedAt() / 1000 < MATCHING) return;
  enqueue(unmatched.splice(0).slice(1));
}

const dueOf = ({ since, sooner }) => since + (sooner ? 0 : deleteDelay() * 3600);
const isGoing = file => !file.problem && dueOf(file) <= now();

/** Without the files deleted meanwhile. */
function current() {
  const over = file => !mode("stopped") && isGoing(file) && dueOf(file) + SWEEP < now();
  if (mode("stuck")) for (const file of queued.filter(over)) file.problem = "permission denied";
  return queued = queued.filter(file => !over(file));
}

export const counts = () => ({ queued: current().length, going: current().filter(isGoing).length });

export function enqueue(files, sooner) {
  queued.push(...files.map(({ path, size, only_copy = false }) => file(path, size, { only_copy, since: now(), problem: "", sooner })));
}

/** Takes files out of the queue, and tells which ones were there. */
export function unqueue(paths) {
  const wanted = new Set(paths), found = current().filter(({ path }) => wanted.has(path));
  queued = queued.filter(({ path }) => !wanted.has(path));
  return found;
}

function deleteFiles(paths, sooner) {
  const wanted = new Set(paths), chosen = [...unqueue(paths), ...[...unmatched, ...kept].filter(({ path }) => wanted.has(path))];
  [unmatched, kept] = [unmatched, kept].map(files => files.filter(({ path }) => !wanted.has(path)));
  enqueue(chosen, sooner);
}

function list() {
  match();
  const deleting = current().map(file => {
    const { path, size, problem, only_copy } = file;
    return { path, size, problem, only_copy, due: Math.floor(dueOf(file)) };
  });
  return { problem: "", matching: unmatched.length ? "Checking that the file list of “Living room” is complete. Takes about 5 minutes while it is connected" : null, deleting, kept, unmatched };
}

export const queueCalls = {
  queue: () => answer("queue", list),
  deleteFiles: (paths, sooner) => answer("deleteFiles", () => deleteFiles(paths, sooner) ?? null),
  keep: paths => answer("keep", () => { kept = [...unqueue(paths).map(({ path, size, only_copy }) => file(path, size, { only_copy: !!only_copy })), ...kept]; return null; }),
};
