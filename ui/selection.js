// List of files to select from, with a bar above it: all of them, and what to do with the ones selected.
import { button, el } from "./dom.js";
import { option, panel } from "./fields.js";
import { amount, fileName, folderOf, size, total } from "./format.js";
import { longList } from "./long-list.js";
import { working } from "./messages.js";

/** `acts` = [{ label, concerns(file), act(files) }], one button each. `status(file)` tells more about a file.
 *  `old` = the selection it replaces, whose chosen files and length are kept. */
export function selection(files, acts, status, old) {
  const chosen = new Set(files.map(({ path }) => path).filter(path => old?.chosen.has(path))), rows = el("div", { className: "step" }), bar = selectionBar(files, chosen, acts, rows);
  const row = file => {
    const input = el("input", { type: "checkbox", value: file.path, checked: chosen.has(file.path) });
    input.onchange = () => {
      if (input.checked) chosen.add(file.path); else chosen.delete(file.path);
      bar.show();
    };
    const facts = [status(file), size(file.size)].filter(Boolean).join(" · ");
    return el("li", {}, option(input, fileName(file.path), folderOf(file.path),
      el("span", {}, facts, file.only_copy && [facts && " · ", el("strong", { textContent: "Only copy" })].filter(Boolean))));
  };
  const [drawn, more] = longList(files, row, "queue deletions", old?.length());
  rows.append(panel(drawn), more);
  return { node: el("div", { className: "step" }, bar.node, rows), chosen, length: () => drawn.children.length };
}

/** Selects among all the files, also those not drawn yet. */
function selectionBar(files, chosen, acts, rows) {
  const usual = files.filter(file => !file.only_copy);
  const selected = () => files.filter(({ path }) => chosen.has(path));
  const all = el("input", { type: "checkbox", disabled: !usual.length });
  const label = option(all, usual.length < files.length ? "Select all, except only copies" : "Select all", " "), summary = label.querySelector(".hint");
  summary.role = "status";
  const buttons = acts.map(({ label, concerns, act }) => {
    const concerned = () => selected().filter(concerns);
    const node = working(button(), () => act(concerned()));
    return { node, show() {
      const count = concerned().length;
      node.disabled = !count;
      node.textContent = count ? `${label} (${count})` : label;
    } };
  });
  const node = el("div", { className: "selection" }, panel(label), el("div", { className: "buttons" }, buttons.map(({ node }) => node)));

  function show() {
    const now = selected();
    all.checked = usual.length > 0 && usual.every(({ path }) => chosen.has(path));
    all.indeterminate = now.length > 0 && !all.checked;
    for (const button of buttons) button.show();
    summary.textContent = now.length ? amount(now.length, "file selected", "files selected", total(now)) : amount(files.length, "file", "files", total(files));
  }
  all.onchange = () => {
    chosen.clear();
    if (all.checked) for (const { path } of usual) chosen.add(path);
    for (const input of rows.querySelectorAll("input")) input.checked = chosen.has(input.value);
    show();
  };
  show();
  return { node, show };
}
