// How a mark (state of a video, group or title) reads and looks.
import { known } from "./states.js";

const partly = ({ ticked, of }) => ticked < of;

export const isWhole = mark => !!mark && !partly(mark);

export function words(mark) {
  if (!mark) return "";
  const state = { waiting: known()?.folder === "scanning" ? "Preparing" : "Waiting", loading: `${Math.floor(mark.percent)}% received`, here: "On this device" }[mark.state];
  return partly(mark) ? `${state}, ${mark.ticked} of ${mark.of} videos` : state;
}

export function mark(node, value) {
  node.dataset.state = value?.state ?? "none";
  node.classList.toggle("partly", !!value && partly(value));
  node.style.setProperty("--percent", value?.percent ?? 0);
  node.textContent = value?.state === "loading" ? Math.floor(value.percent) + "%" : "";
}
