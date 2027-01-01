// Videos of a title: seasons, files, then extras, each with its controls.
import { backend } from "./backend.js";
import { el, picture } from "./dom.js";
import { amount, size, total } from "./format.js";
import { isActive, known, live } from "./states.js";
import { groupUnit, playButton, tickBox, videoUnit } from "./ticks.js";

function groupName(group) {
  if (group.name) return group.name[0].toUpperCase() + group.name.slice(1);
  if (group.season === 0) return "Specials";
  return group.season ? `Season ${group.season}` : "Files";
}

function episodeNumber(group, video) {
  if (video.episode == null) return "";
  return group.season == null && video.season != null ? `${video.season}×${String(video.episode).padStart(2, "0")}` : String(video.episode);
}

function videoControls(video) {
  const name = video.title || video.file;
  const play = playButton(video.path, { className: "play", "aria-label": "Play " + name, title: "Play" });
  live(play, () => { play.hidden = known()?.videos[video.path]?.state !== "here"; });
  return el("div", { className: "row-state" }, play, tickBox(videoUnit(video), name, states => states.videos[video.path]));
}

/** Added to a group's facts when only some of its videos are ticked. */
function groupShare({ path }) {
  const share = el("span");
  return live(share, () => {
    const mark = known()?.groups[path];
    share.textContent = mark && mark.ticked < mark.of ? `, ${mark.ticked} chosen` : "";
  });
}

function videoRow(group, video, numbered, controls) {
  const named = video.title && video.title !== video.file;
  const line = [
    numbered && el("span", { className: "row-number", textContent: episodeNumber(group, video) }),
    el("span", { className: "row-name" }, el("span", { className: named ? "" : "file", textContent: video.title || video.file })),
    el("span", { className: "row-size", textContent: size(video.size) }),
  ];
  const body = video.plot
    ? el("details", { className: "row-body" }, el("summary", {}, line), el("p", { className: "row-plot", textContent: video.plot }))
    : el("div", { className: "row-body" }, el("div", { className: "row-line" }, line));
  return el("li", { className: numbered ? "row numbered" : "row", "data-path": video.path }, body, controls && videoControls(video));
}

function videoList(group, controls) {
  const numbered = group.videos.some(video => video.episode != null);
  return el("ul", { className: "rows" }, group.videos.map(video => videoRow(group, video, numbered, controls)));
}

/** Collapsible group; its rows are built the first time it opens. */
function fold(group, opened, { box: ticked, rows }) {
  const poster = group.poster && picture(backend.image(group.poster, "thumb"), "group-poster");
  const box = el("details", { className: "group", "data-path": group.path },
    el("summary", {},
      group.season != null && el("span", { className: "group-art" }, poster),
      el("span", { className: "group-text" },
        el("span", { className: "group-name", textContent: groupName(group) }),
        el("span", { className: "group-facts", textContent: amount(group.videos.length, "video", "videos", total(group.videos)) }, groupShare(group)))));
  const fill = () => { if (box.open && !box.querySelector(".rows")) box.append(videoList(group, rows)); };
  box.addEventListener("toggle", fill);
  box.open = opened;
  fill();
  return el("div", { className: "group-slot" }, box, ticked &&
    el("div", { className: "row-state" }, tickBox(groupUnit(group), groupName(group), states => states.groups[group.path])));
}

const section = (heading, content) => el("section", {}, el("h2", { textContent: heading }), content);

/** A single video often has the plot of its title: shown once. */
const withoutPlot = (group, plot) => ({ ...group, videos: group.videos.map(video => video.plot === plot ? { ...video, plot: "" } : video) });

/** Sections of the page. `opened` = paths to show open, or null for the default. */
export function videoSections({ groups, plot }, opened) {
  const filled = groups.filter(group => group.videos.length);
  const main = filled.filter(group => !group.extra), extras = filled.filter(group => group.extra);
  return [main.length > 0 && mainSection(main, plot, opened), extras.length > 0 && extrasSection(extras, opened)];
}

const isSpecials = group => group.season === 0;
const isPlainFolder = group => !group.name && group.season == null;

function mainSection(groups, plot, opened) {
  const count = groups.flatMap(group => group.videos).length, isSingleVideo = count === 1;
  const shown = isSingleVideo ? [withoutPlot(groups[0], plot)] : [...groups].sort((a, b) => isSpecials(a) - isSpecials(b));
  const regular = shown.filter(group => !isSpecials(group));
  const opensByDefault = group => regular.length === 1 && group === regular[0];
  // The title's own button already covers a single group, or a single video.
  const controls = { box: isActive() && groups.length > 1, rows: isActive() && !isSingleVideo };
  const heading = groups.some(group => group.season != null) ? "Seasons" : isSingleVideo ? "File" : "Files";
  const needsNoFold = groups.length === 1 && isPlainFolder(groups[0]);
  return section(heading, needsNoFold ? videoList(shown[0], controls.rows)
    : shown.map(group => fold(group, opened ? opened.has(group.path) : opensByDefault(group), controls)));
}

function extrasSection(groups, opened) {
  const controls = { box: isActive(), rows: isActive() };
  return section("Extras", groups.map(group => fold(group, opened?.has(group.path) ?? false, controls)));
}
