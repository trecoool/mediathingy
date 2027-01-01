// Choice of the accent colour.
import { accent, setAccent } from "./accent.js";
import { el } from "./dom.js";
import { panel, section } from "./fields.js";

// Violet is the default.
const PRESETS = { Amber: "#f0b246", Coral: "#ef7d62", Rose: "#e06a92", Blue: "#4d9fe0", Teal: "#35b39b", Lime: "#c5d48a" };

export function looks() {
  const swatch = (name, hex) => el("button", { type: "button", className: hex ? "swatch" : "button", value: hex,
    "aria-label": name, title: name, textContent: hex ? "" : name, onclick: () => choose(hex) });
  const buttons = [swatch("Default", ""), ...Object.entries(PRESETS).map(([name, hex]) => swatch(name, hex))];
  const other = el("input", { type: "color", oninput: () => choose(other.value) });
  for (const button of buttons) if (button.value) button.style.background = button.value;

  function choose(hex) { setAccent(hex); show(); }
  function show() {
    const isPreset = buttons.some(({ value }) => value === accent());
    for (const button of buttons) button.ariaPressed = String(button.value === accent());
    other.value = accent() || PRESETS.Amber;
    other.classList.toggle("chosen", !isPreset);
  }

  show();
  return section("Accent colour",
    panel(el("div", { className: "swatches" }, buttons, el("label", { className: "other" }, other, el("span", { textContent: "Other…" })))));
}
