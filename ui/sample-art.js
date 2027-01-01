// Drawn posters and banners for the sample library, as SVG data addresses.
const palettes = [
  ["#1d3b3a", "#e7d9b8", "#d9663c"], ["#2b2140", "#e8c7c8", "#7fa6c9"], ["#7a2630", "#f0dfc4", "#1c1b22"], ["#dfe3d6", "#243b5a", "#c2452d"],
  ["#0f2a47", "#f2b8a0", "#f4efe3"], ["#3f4a2c", "#e9e2c0", "#b8892b"], ["#c9b8d8", "#31244a", "#5b7f5f"], ["#e8a87c", "#28323c", "#f5ecd9"],
];

function hash(text) {
  let h = 2166136261;
  for (let i = 0; i < text.length; i++) h = Math.imul(h ^ text.charCodeAt(i), 16777619);
  return (h ^ h >>> 15) >>> 0;
}

const safe = text => text.replace(/[&<>"]/g, c => `&#${c.charCodeAt(0)};`);

const shapes = [
  (w, h, a, b, n) => `<circle cx="${w * .5}" cy="${h * .42}" r="${h * (.12 + n % 9 / 60)}" fill="${b}"/><rect y="${h * .58}" width="${w}" height="${h}" fill="${a}"/>`,
  (w, h, a, b, n) => Array.from({ length: 7 }, (_, i) => `<rect x="${i * w / 7}" y="${h * ((n >>> i) % 6) / 12}" width="${w / 14}" height="${h * .6}" fill="${i % 3 ? a : b}"/>`).join(""),
  (w, h, a, b, n) => [5, 4, 3, 2, 1].map(i => `<circle cx="${w * (n % 7) / 6}" cy="${h * .6}" r="${i * h / 9}" fill="${i % 2 ? a : b}"/>`).join(""),
  (w, h, a, b, n) => `<path d="M0 ${h * .7}L${w * (.2 + n % 5 / 10)} ${h * .25}L${w * .72} ${h * .7}Z" fill="${a}"/><path d="M${w * .35} ${h * .7}L${w * .75} ${h * .38}L${w} ${h * .7}Z" fill="${b}"/>`,
  (w, h, a, b, n) => `<rect x="${w * .2}" y="${h * .14}" width="${w * .6}" height="${h * .5}" fill="${a}"/><circle cx="${w * (.3 + n % 5 / 10)}" cy="${h * .39}" r="${w * .16}" fill="${b}"/>`,
];

function lines(title, room) {
  const out = [""];
  for (const word of title.split(" ")) {
    if ((out.at(-1) + word).length > room && out.at(-1)) out.push("");
    out[out.length - 1] += word + " ";
  }
  return out.slice(0, 4);
}

export function art(reference) {
  const parts = reference.split("/").slice(1), file = parts.pop(), title = parts[1].replace(/ \(\d+\)$/, "");
  if (file.startsWith("broken")) return "data:image/svg+xml,broken";
  const wide = file.startsWith("banner"), [w, h] = wide ? [1000, 185] : [300, 450];
  const n = hash(parts[1] + (file.startsWith("season") ? file : "")), [ground, a, b] = palettes[n % palettes.length];
  const text = lines(title, wide ? 34 : 13), step = wide ? 44 : 34;
  const label = text.map((line, i) => `<text x="${wide ? 40 : 20}" y="${h - 20 - (text.length - 1 - i) * step}">${safe(line)}</text>`).join("");
  const drawing = `<rect width="${w}" height="${h}" fill="${ground}"/>${shapes[(n >>> 5) % shapes.length](w, h, a, b, n >>> 8)}`;
  const shade = `<rect y="${h - text.length * step - 24}" width="${w}" height="${h}" fill="${ground}"/>`;
  return "data:image/svg+xml," + encodeURIComponent(
    `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 ${w} ${h}" width="${w}" height="${h}">${drawing}${shade}<g fill="${a}" font-family="sans-serif" font-weight="700" font-size="${step * .85}">${label}</g></svg>`);
}
