// Address and key of the Syncthing on this device.
import { backend } from "./backend.js";
import { button, el } from "./dom.js";
import { field, hint } from "./fields.js";
import { working } from "./messages.js";

/** `done(setup)` is called once Syncthing accepted them; a key left empty is the saved one. `others` = more buttons. */
export function connection(setup, label, done, ...others) {
  const plain = { autocomplete: "off", autocapitalize: "off", spellcheck: false };
  const address = el("input", { type: "text", inputMode: "url", ...plain, value: setup.address });
  const key = el("input", { type: "password", ...plain, placeholder: setup.connected ? "Saved, leave empty to keep it" : "" });
  const go = working(button(label, { type: "submit", className: "button main" }), async () => {
    const answer = await backend.connect(address.value.trim(), key.value.trim());
    key.value = "";
    key.placeholder = "Saved, leave empty to keep it";
    done(answer);
  });
  return el("form", { className: "step", onsubmit: event => event.preventDefault() },
    field("Address", address), field("API key", key), hint("In Syncthing on this device: Settings, “API Key”."),
    setup.problem && el("p", { className: "trouble", textContent: setup.problem }),
    el("div", { className: "buttons" }, go, others));
}
