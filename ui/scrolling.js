// What follows the scrolling in the library: the header moves with the finger, a handle tells the place and can be dragged.
// The browser moves the header between the two edges it sticks to; the script only gives its own place in the page.
import { $ } from "./dom.js";
import { closeMenu } from "./menu.js";

const REST = 1500;
const page = document.documentElement, head = $("head"), track = $("place"), handle = track.firstElementChild;
const [text, grip] = handle.children;
let last = 0, room = 0; // room: how far the page can scroll
let own = 0, drag = null, textAt = () => "", timer;

/** textAt(y) gives the text of the row at this height of the screen, "" for none. */
export const follow = given => { textAt = given; };

/** How much of the header can go: none on a wide screen or while it is in use. */
const hideable = () => -parseFloat(getComputedStyle(head).top);
const headTop = () => Math.max(-hideable(), Math.min(0, own - last));

function measure() {
  room = page.scrollHeight - page.clientHeight;
  last = Math.min(Math.max(scrollY, 0), room);
}

/** Gives the header its place in the page, the list keeping its own. */
function place(y) {
  if (y === own) return;
  own = y;
  $("above").style.height = y + "px";
  head.style.marginBottom = -y + "px";
}

/** Scrolls, the header staying where it is on screen. */
function jump(y) {
  const top = headTop();
  scrollTo(0, y);
  measure();
  place(Math.max(0, last + top));
}

/** Scrolls without counting as the user. */
export function moveTo(y) {
  jump(y);
  rest();
}

/** Back to the start of the list, right below the header. */
export const toStart = () => moveTo(-headTop());

const rest = () => track.classList.remove("shown");

function tell() {
  clearTimeout(timer);
  if (room < innerHeight || track.clientHeight < 2 * handle.offsetHeight) return rest(); // short list, low window
  text.textContent = textAt(head.getBoundingClientRect().bottom);
  track.style.setProperty("--at", last / room);
  track.classList.add("shown");
  if (!drag) timer = setTimeout(rest, REST);
}

addEventListener("scroll", () => {
  if ($("library").hidden) return;
  const before = last, top = headTop();
  measure();
  if (last === before) return;
  if (before > room) return place(Math.max(0, last + top)); // moved by a list grown shorter
  const part = hideable();
  place(!part ? before : last > before ? Math.min(own, before) : Math.max(own, before - part));
  closeMenu();
  tell();
}, { passive: true });

// Shown whole for the menu or the keyboard, it stays so until the next scroll.
for (const type of ["toggle", "focusin"]) head.addEventListener(type, () => jump(scrollY), true);

grip.onpointerdown = event => {
  if (event.button) return;
  event.preventDefault();
  grip.setPointerCapture(event.pointerId);
  drag = { from: scrollY, y: event.clientY, scale: room / (track.clientHeight - handle.offsetHeight) };
  tell();
};
grip.onpointermove = event => {
  if (!drag) return;
  jump(drag.from + (event.clientY - drag.y) * drag.scale);
  tell();
};
grip.onlostpointercapture = () => { drag = null; tell(); };
