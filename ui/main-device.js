// The device used as the reference. Only asked when several share the folder.
import { el } from "./dom.js";
import { hint, panel, section } from "./fields.js";

/** `chosen` = its id, "" if none. `onchange(id)` is called when another one is chosen. */
export function mainDevice(providers, chosen, onchange) {
  if (providers.length < 2) return { node: null, id: () => chosen, isValid: () => true };
  const known = providers.some(({ id }) => id === chosen);
  const missing = el("p", { className: "trouble", hidden: known, textContent: "Choose your main device: several devices share this folder." });
  const select = el("select", { name: "provider", required: true, "aria-label": "Main device" },
    el("option", { value: "", textContent: "Choose a device", disabled: true }),
    providers.map(({ id, name }) => el("option", { value: id, textContent: name })));
  const show = id => { select.value = id; missing.hidden = !!select.value; };
  select.onchange = () => { missing.hidden = true; onchange?.(select.value); };
  show(known ? chosen : "");
  return {
    node: section("Main device", missing, panel(select),
      hint("Used as the reference for what exists in the library. Files on this device that don't exist on it will be queued for deletion.")),
    id: () => select.value, isValid: () => select.reportValidity(), show,
  };
}
