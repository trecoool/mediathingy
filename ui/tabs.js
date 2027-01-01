// Bar of tabs, one row that scrolls sideways when it is too narrow, and the panel of each tab.
import { el } from "./dom.js";

let count = 0;

/** `tabs` = [{ label, panel }]. The first one is chosen, until `choose` is called. */
export function tabs(name, tabs) {
  const buttons = tabs.map(({ label, panel }, at) => {
    const id = `tab-${++count}`;
    Object.assign(panel, { id: `${id}-panel`, role: "tabpanel" }).setAttribute("aria-labelledby", id);
    return el("button", { type: "button", id, role: "tab", textContent: label, "aria-controls": panel.id, onclick: () => choose(at) });
  });
  const bar = el("div", { className: "tabs", role: "tablist", "aria-label": name, onkeydown });

  function choose(at) {
    buttons.forEach((button, i) => {
      button.ariaSelected = String(i === at);
      button.tabIndex = i === at ? 0 : -1;
      tabs[i].panel.hidden = i !== at;
    });
    show(buttons[at]);
  }
  /** Sideways only: the page stays in place. */
  function show(button) {
    const from = button.offsetLeft - bar.offsetLeft, to = from + button.offsetWidth;
    if (from < bar.scrollLeft) bar.scrollLeft = from;
    else if (to > bar.scrollLeft + bar.clientWidth) bar.scrollLeft = to - bar.clientWidth;
  }
  function onkeydown(event) {
    const at = buttons.indexOf(event.target), last = buttons.length - 1;
    const to = { ArrowRight: at === last ? 0 : at + 1, ArrowLeft: at ? at - 1 : last, Home: 0, End: last }[event.key];
    if (to === undefined) return;
    event.preventDefault();
    choose(to);
    buttons[to].focus({ preventScroll: true });
  }
  /** The chosen tab stays in view when a label grows. */
  function label(at, text) {
    if (buttons[at].textContent === text) return;
    buttons[at].textContent = text;
    show(buttons.find(({ ariaSelected }) => ariaSelected === "true"));
  }

  bar.append(...buttons);
  choose(0);
  return { nodes: [bar, ...tabs.map(({ panel }) => panel)], choose, label, focus: () => buttons.find(({ tabIndex }) => tabIndex === 0).focus({ preventScroll: true }) };
}
