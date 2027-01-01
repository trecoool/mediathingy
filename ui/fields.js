// Pieces of a form shared by the settings, the setup and the queue.
import { reason } from "./backend.js";
import { el } from "./dom.js";
import { action } from "./messages.js";

export const section = (heading, ...content) =>
  el("section", { className: "step" }, el("h2", { textContent: heading }), ...content);

export const text = content => el("p", { textContent: content });

export const hint = content => el("p", { className: "hint", textContent: content });

/** In place of what could not be read. */
export const failed = (error, again) => [text(reason(error)), action("Try again", again)];

export const field = (label, input) => el("label", { className: "field" }, el("span", { textContent: label }), input);

/** Rows grouped on a soft ground. */
export const panel = (...rows) => el("div", { className: "panel" }, ...rows);

const words = (label, ...details) => el("span", {}, el("span", { textContent: label }),
  details.filter(Boolean).map(line => el("span", { className: "hint" }, line)));

/** Row with a checkbox, a radio button or neither, and lines of details: texts or nodes. */
export const option = (input, label, ...details) => el(input ? "label" : "div", { className: "option" }, input, words(label, ...details));

/** Row with something at its end: a value to type, a button. */
export const row = (label, details, end, tag = "div") => el(tag, { className: "option ended" }, words(label, details), end);
