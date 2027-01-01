// Main controls of a title page: get the entire title, follow it, play it, remove it.
import { button, el } from "./dom.js";
import { size } from "./format.js";
import { isWhole, words } from "./marks.js";
import { working } from "./messages.js";
import { known, live, tick } from "./states.js";
import { groupUnit, playButton, remove } from "./ticks.js";
import { showTrouble, troubleLine } from "./trouble.js";

export function titleTicks({ id, groups }) {
  const main = groups.filter(group => !group.extra && group.videos.length);
  if (!main.length) return null;
  const units = main.map(groupUnit), videos = main.flatMap(group => group.videos);
  const play = videos.length === 1 && playButton(videos[0].path, { className: "button main", textContent: "Play" });
  const about = { "aria-describedby": "title-state" };
  const more = working(button("", { ...about, className: "button main" }), () => tick(units));
  const less = working(button("", about), () => remove(units));
  const state = el("p", { id: "title-state", className: "title-state" });
  const progress = el("progress", { max: 100, "aria-labelledby": "title-state" });
  const free = el("p", { className: "free" }), problem = troubleLine();
  const box = el("div", { className: "title-ticks" }, state, progress, el("div", { className: "actions" }, play, more, less), free, problem);

  return live(box, () => {
    const states = known(), mark = states?.titles[id], whole = isWhole(mark), focused = document.activeElement;
    const here = videos.some(({ path }) => states?.videos[path]?.state === "here");
    const missing = videos.reduce((sum, { path, size }) => sum + (states?.videos[path] ? 0 : size ?? 0), 0);
    state.textContent = words(mark);
    state.classList.toggle("here", whole && mark.state === "here");
    progress.hidden = mark?.state !== "loading";
    progress.value = mark?.percent ?? 0;
    if (play) play.hidden = mark?.state !== "here";
    more.hidden = !states || whole;
    more.textContent = [mark ? "Get the rest" : videos.length > 1 ? "Get all" : "Get", size(missing)].filter(Boolean).join(" · ");
    less.hidden = !mark;
    less.textContent = here ? "Remove" : "Cancel";
    free.hidden = !states || whole || states.free == null;
    if (!free.hidden) free.textContent = `${size(states.free) || "0 MB"} free on this device`;
    showTrouble(problem);
    if (box.contains(focused) && focused.hidden) box.querySelector("button:not([hidden])")?.focus({ preventScroll: true });
  });
}
