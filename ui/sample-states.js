// Invented ticks and downloads for the sample library: a video waits, loads for some seconds, then is here.
import { answer, mode } from "./sample-mode.js";
import { counts, enqueue, unqueue } from "./sample-queue.js";
import { deleteDelay } from "./sample-setup.js";

const WAITING = 2500, LOADING = 6000, BETWEEN = 700, ROOM = 120e9;
const subtitleOf = path => path.replace(/\.\w+$/, ".en.srt");

export function stateCalls({ details, find }) {
  const begun = new Map(); // path of each ticked video -> when its download begins, 0 = already here
  let filled = false, paused = mode("paused");

  const titleOf = path => find(path.split("/").slice(0, 2).join("/"));
  const videosOf = ({ kind, path }) => titleOf(path).groups.flatMap(group => kind === "v" ? (group.path === path ? group.videos : [])
    : group.videos.filter(video => video.path === path));

  /** What was chosen in an earlier visit. */
  function fill() {
    if (filled || mode("setup") || mode("blocked") || mode("first")) return;
    filled = true;
    details("films").forEach(({ groups }, i) => { if (i % 9 === 4) for (const { path } of groups[0].videos) begun.set(path, 0); });
    details("series").forEach(({ groups }, i) => {
      const some = i % 5 === 1 ? groups.slice(0, 1) : i % 5 === 3 ? groups : [];
      for (const { path } of some.filter(group => !group.extra).flatMap(group => group.videos)) begun.set(path, 0);
    });
    begin(details("films")[2].groups[0].videos);
  }

  function begin(videos) {
    videos.filter(({ path }) => !begun.has(path)).forEach(({ path }, i) => begun.set(path, Date.now() + WAITING + i * BETWEEN));
  }

  function percent(path) {
    const start = begun.get(path);
    if (!start) return 100;
    return mode("stopped") || mode("scanning") || paused ? 0 : Math.min(100, Math.max(0, (Date.now() - start) / LOADING * 100));
  }

  const isHere = ({ path }) => begun.has(path) && percent(path) === 100;

  function markOf(videos) {
    const ticked = videos.filter(({ path }) => begun.has(path));
    if (!ticked.length) return null;
    const share = ticked.reduce((sum, { path }) => sum + percent(path), 0) / ticked.length;
    return { state: share === 100 ? "here" : share ? "loading" : "waiting", percent: share, ticked: ticked.length, of: videos.length };
  }

  function states() {
    fill();
    const titles = {}, groups = {}, videos = {};
    for (const detail of new Set([...begun.keys()].map(titleOf))) {
      const main = markOf(detail.groups.filter(group => !group.extra).flatMap(group => group.videos));
      if (main) titles[detail.id] = main;
      for (const group of detail.groups) {
        const own = markOf(group.videos);
        if (own) groups[group.path] = own;
        for (const video of group.videos) if (begun.has(video.path)) videos[video.path] = markOf([video]);
      }
    }
    const moving = Object.values(videos).some(({ state }) => state !== "here");
    const added = [...begun].filter(([, start]) => start).length;
    return { folder: paused ? "paused" : moving || counts().going ? ["stopped", "scanning"].find(mode) ?? "syncing" : "", problem: "", free: ROOM - added * 2e9, ...counts(), titles, groups, videos };
  }

  function tick(units) {
    if (mode("full")) throw "Not enough space: 8.3 GB needed, 3.1 GB available once 5 GB are kept free.";
    const videos = units.flatMap(videosOf), kept = unqueue(videos.flatMap(({ path }) => [path, subtitleOf(path)]));
    for (const { path } of kept) if (!path.endsWith(".srt")) begun.set(path, 0);
    begin(videos);
    return states();
  }

  function untick(units) {
    const videos = units.flatMap(videosOf);
    const files = videos.filter(isHere).flatMap(({ path, size }) => [{ path, size }, { path: subtitleOf(path), size: 92_000 }]);
    for (const { path } of videos) begun.delete(path);
    enqueue(files);
    return { count: files.length, size: files.reduce((sum, { size }) => sum + size, 0), delay: deleteDelay() };
  }

  /** What was waiting begins now. */
  function resume() {
    paused = false;
    const waiting = [...begun].filter(([, start]) => start).map(([path]) => ({ path }));
    for (const { path } of waiting) begun.delete(path);
    begin(waiting);
    return states();
  }

  return {
    resume: () => answer("resume", resume),
    states: () => answer("states", states),
    tick: units => answer("tick", () => tick(units)),
    untick: units => answer("untick", () => untick(units)),
    open: () => answer("open", () => null),
  };
}
