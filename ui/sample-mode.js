// Trouble simulated by the sample data, from the address: "?sample=" takes words separated by commas.
//   slow, fail (every call), fail-<call>, empty (no library), change (the update brings new titles),
//   first (libraries come in one by one), setup (nothing configured), blocked (same, with something to solve first),
//   arriving (libraries listed before they can be read, one more at each update), partial (only the first ever comes),
//   reading (the update reads many descriptions), problems (one per library, long),
//   used (the place chosen is not empty: with setup),
//   several (two devices share the folder, one has to be chosen), sends (the folder here is not "Receive Only"),
//   leftovers (lines of others in the ignore list),
//   eight (libraries, some with a long name), scanning (Syncthing checks the folder, nothing starts),
//   none (empty deletion queue), many (thousands of them),
//   stuck (no file can be deleted),
//   stopped (Syncthing does not answer), paused (the folder is, in Syncthing), full (no space left for a tick)
const modes = new Set((new URLSearchParams(location.search).get("sample") ?? "").split(","));

export const mode = name => modes.has(name);

export const wait = ms => new Promise(resolve => setTimeout(resolve, ms));

const usual = { refresh: 400, connect: 600, folders: 300, place: 500, plan: 500, start: 1500, choose: 400, cleanList: 400, tick: 150, untick: 400, queue: 900 };

/** Answers like the app: after a while, with a copy, or with a text when it fails. */
export async function answer(name, make) {
  await wait(mode("slow") ? (name === "refresh" ? 5000 : 2000) : name === "refresh" && (mode("first") || mode("reading")) ? 12_000 : usual[name] ?? 0);
  if (mode("fail") || mode("fail-" + name)) throw "Syncthing did not answer on this device.";
  return structuredClone(make());
}
