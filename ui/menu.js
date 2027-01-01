// Menus of the library: the sorts, and the list of libraries. A touch outside lands on the layer under their items, see library.css.
const opened = () => document.querySelector(".menu[open]");

/** Gives the menu it closed, if one was open. */
export function closeMenu() {
  const menu = opened();
  if (menu) menu.open = false;
  return menu;
}

/** Runs once the menu being closed has left the history. */
export function afterClosing(action) {
  if (history.state?.menu) addEventListener("popstate", action, { once: true }); else action();
}

addEventListener("popstate", closeMenu);
for (const menu of document.querySelectorAll(".menu")) {
  // An entry in the history while open, so that the back button closes it.
  menu.ontoggle = () => {
    if (!opened()) { if (history.state?.menu) history.back(); }
    else if (!history.state?.menu) history.pushState({ menu: true }, "");
  };
  menu.querySelector(".menu-items").onclick = closeMenu;
}
