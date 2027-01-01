// Element builder. Text always goes in as text nodes, never as markup.
export const $ = id => document.getElementById(id);

const present = children => children.flat().filter(child => child != null && child !== false);

export const fill = (node, ...children) => node.replaceChildren(...present(children));

export function el(tag, props = {}, ...children) {
  const node = document.createElement(tag);
  for (const [key, value] of Object.entries(props)) {
    if (value == null) continue;
    if (key in node && !key.includes("-")) node[key] = value;
    else node.setAttribute(key, value);
  }
  node.append(...present(children));
  return node;
}

export const button = (label, props) => el("button", { type: "button", className: "button", textContent: label, ...props });

/** Image that removes itself when it can't be loaded. */
export function picture(src, className, onGone) {
  const image = el("img", { className, alt: "", decoding: "async", draggable: false });
  image.onerror = () => { image.remove(); onGone?.(); };
  image.src = src;
  return image;
}
