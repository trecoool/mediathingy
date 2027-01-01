// Title page: artwork, facts, plot, then the videos.
import { backend, reason } from "./backend.js";
import { bar } from "./bar.js";
import { castSection, credits, rating } from "./credits.js";
import { $, el, picture } from "./dom.js";
import { amount, runtime } from "./format.js";
import { videoSections } from "./groups.js";
import { action, message, waiting } from "./messages.js";
import { isActive } from "./states.js";
import { titleTicks } from "./title-ticks.js";

const page = $("title");
const WAIT = 120; // ms before showing what the grid already knows
let current = null;

export function close() {
  current = null;
  page.hidden = true;
  page.replaceChildren();
}

export async function open(library, id, row) {
  const asked = current = { library, id, shown: "" };
  page.hidden = false;
  page.replaceChildren(bar(library));
  scrollTo(0, 0);
  const early = setTimeout(() => { if (asked === current) render(asked, row, [waiting("Loading…")]); }, WAIT);
  try {
    const detail = await backend.item(id);
    if (asked !== current) return;
    asked.shown = JSON.stringify(detail);
    render(asked, detail, sections(detail, null));
  } catch (error) {
    if (asked !== current) return;
    page.replaceChildren(bar(library), message("This title can't be read", reason(error),
      action("Try again", () => open(library, id, row))));
  } finally { clearTimeout(early); }
}

const sections = (detail, opened, whole) => [...videoSections(detail, opened), castSection(detail.cast, whole)];

/** Takes in a changed title without closing seasons or moving the page. */
export async function reload() {
  const asked = current;
  if (!asked?.shown) return;
  const detail = await backend.item(asked.id), text = JSON.stringify(detail);
  if (asked !== current || text === asked.shown) return;
  const opened = new Set([...page.querySelectorAll(".group[open]")].map(node => node.dataset.path)), y = scrollY;
  asked.shown = text;
  render(asked, detail, sections(detail, opened, !!page.querySelector(".cast.whole")));
  scrollTo(0, y);
}

function render({ library }, detail, sections) {
  if (!detail) return page.replaceChildren(bar(library), ...sections);
  const about = [
    isActive() && detail.groups && titleTicks(detail),
    detail.plot && el("p", { className: "plot", textContent: detail.plot }),
    credits(detail),
  ].filter(Boolean);
  page.replaceChildren(bar(library), el("article", {},
    artwork(detail),
    el("div", { className: detail.poster ? "sheet" : "sheet no-poster" },
      detail.poster && poster(detail),
      heading(detail),
      about.length > 0 && el("div", { className: "about" }, about),
      el("div", { className: "videos" }, sections))));
  document.title = detail.title + " – Mediathingy";
  if (document.activeElement === document.body) page.querySelector("h1").focus({ preventScroll: true });
}

function artwork({ banner }) {
  if (!banner) return null;
  const box = el("div", { className: "art" });
  box.append(picture(backend.image(banner, "full"), "art-image", () => box.remove()));
  return box;
}

function poster(detail) {
  const box = el("div", { className: "poster" });
  box.append(picture(backend.image(detail.poster, "full"), "poster-image", () => {
    box.parentNode?.classList.add("no-poster");
    box.remove();
  }));
  return box;
}

function heading(detail) {
  const facts = [
    detail.year, runtime(detail.runtime),
    rating(detail),
    detail.critic > 0 && detail.critic + "% critics",
  ].filter(Boolean).map(fact => el("li", {}, fact));
  if (detail.parental) facts.push(el("li", { className: "parental", textContent: detail.parental }));
  return el("header", { className: "heading" },
    el("h1", { textContent: detail.title, tabIndex: -1 }),
    detail.original && detail.original !== detail.title && el("p", { className: "original", textContent: detail.original }),
    detail.tagline && el("p", { className: "tagline", textContent: detail.tagline }),
    facts.length > 0 && el("ul", { className: "facts" }, facts),
    detail.count > 0 && el("p", { className: "amount", textContent: amount(detail.count, "video", "videos", detail.size) }));
}
