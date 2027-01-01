// Questions asked before what can lose files.
import { button, el } from "./dom.js";
import { fileName, plural, size, total } from "./format.js";
import { longList } from "./long-list.js";

export const confirmPlace = place => ask("This folder is not empty", "Use this folder",
  el("p", {}, el("strong", { textContent: place })),
  el("p", { className: "warning", textContent: "The app takes over the whole folder: what it holds may be overwritten." }),
  el("p", { textContent: "Videos that another device also has are kept. Anything else goes to the Queue, where you can still keep it before it is deleted." }));

/** `count` = its videos picked here, null if unknown. */
export const confirmHiding = (name, count, when) => ask(`Hide ${name}?`, "Hide",
  el("p", { textContent: `Its ${count ? plural(count, "video", "videos") : "videos"} and its artwork will be deleted ${when}.` }));

export const confirmCleaning = lines => ask("Clean up the ignore list?", "Remove",
  el("p", { textContent: `${plural(lines.length, "line", "lines")} will be removed. What syncs does not change.` }),
  el("div", { className: "files" }, longList(lines, line => el("li", {}, el("span", { textContent: line })))));

export function confirmDeletion(files) {
  const only = files.filter(file => file.only_copy).length, unsure = files.filter(file => file.only_copy === null).length;
  return ask(`Delete ${plural(files.length, "file", "files")} from this device now?`, "Delete now",
    el("p", { textContent: "They are deleted without waiting, and can't be kept any more." }),
    only > 0 && el("p", { className: "warning", textContent: plural(only, "file is the only copy: your other devices don't have it. It will be lost.",
      "files are the only copy: your other devices don't have them. They will be lost.") }),
    unsure > 0 && el("p", { className: "warning", textContent: plural(unsure, "file could not be checked: it may be the only copy.",
      "files could not be checked: they may be the only copy.") }),
    el("div", { className: "files" }, longList(files, file => el("li", {},
      el("span", {}, fileName(file.path), file.only_copy && el("strong", { textContent: " (only copy)" })), el("span", { textContent: size(file.size) })))),
    el("p", { className: "freed", textContent: `${size(total(files)) || "0 KB"} will be freed.` }));
}

/** True only when the button named `yes` is pressed. */
function ask(heading, yes, ...content) {
  const cancel = button("Cancel", { autofocus: true }), accept = button(yes);
  const dialog = el("dialog", { "aria-labelledby": "confirm-heading" },
    el("h2", { id: "confirm-heading", textContent: heading }), ...content, el("div", { className: "actions" }, accept, cancel));
  return new Promise(resolve => {
    const dismiss = () => dialog.close();
    history.pushState({ dialog: true }, ""); // the back button then closes the dialog only
    accept.onclick = () => dialog.close("yes");
    cancel.onclick = dismiss;
    addEventListener("popstate", dismiss);
    dialog.onclose = () => {
      removeEventListener("popstate", dismiss);
      dialog.remove();
      if (history.state?.dialog) history.back();
      resolve(dialog.returnValue === "yes");
    };
    document.body.append(dialog);
    dialog.showModal();
  });
}
