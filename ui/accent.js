// Accent colour chosen by the user, adjusted so that it stays readable on the current background.
const KEY = "accent", READABLE = 4.5, BLACK = [0, 0, 0], WHITE = [255, 255, 255];
const root = document.documentElement, light = matchMedia("(prefers-color-scheme: light)");

const channels = hex => [1, 3, 5].map(at => parseInt(hex.slice(at, at + 2), 16));
const linear = value => (value /= 255) <= .04045 ? value / 12.92 : ((value + .055) / 1.055) ** 2.4;
const luminance = ([r, g, b]) => .2126 * linear(r) + .7152 * linear(g) + .0722 * linear(b);

function contrast(one, other) {
  const [low, high] = [luminance(one), luminance(other)].sort((a, b) => a - b);
  return (high + .05) / (low + .05);
}

/** Moves a colour toward black or white, just enough. */
function readable(color, ground) {
  const end = contrast(BLACK, ground) > contrast(WHITE, ground) ? BLACK : WHITE;
  let result = color;
  for (let share = .05; contrast(result, ground) < READABLE; share += .05)
    result = color.map((value, i) => Math.round(value + (end[i] - value) * share));
  return result;
}

/** "#rrggbb", or "" for the default. */
export const accent = () => localStorage.getItem(KEY) ?? "";

export function setAccent(hex) {
  if (hex) localStorage.setItem(KEY, hex); else localStorage.removeItem(KEY);
  apply();
}

function apply() {
  root.style.removeProperty("--accent");
  root.style.removeProperty("--on-accent");
  if (!/^#[0-9a-f]{6}$/i.test(accent())) return;
  const color = readable(channels(accent()), channels(getComputedStyle(root).getPropertyValue("--panel").trim()));
  root.style.setProperty("--accent", `rgb(${color})`);
  root.style.setProperty("--on-accent", contrast(color, WHITE) > contrast(color, BLACK) ? "#fff" : "#000");
}

light.addEventListener("change", apply);
apply();
