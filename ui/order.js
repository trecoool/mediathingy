// Order of the libraries, chosen by the user and kept by the page.
const KEY = "libraries";

function saved() {
  try { return JSON.parse(localStorage.getItem(KEY)) ?? []; } catch { return []; }
}

export const saveOrder = libraries => localStorage.setItem(KEY, JSON.stringify(libraries.map(({ id }) => id)));

/** Sorted copy; the ones not known in the saved order come last. */
export function inOrder(libraries) {
  const ids = saved(), rank = ({ id }) => ids.includes(id) ? ids.indexOf(id) : ids.length;
  return [...libraries].sort((a, b) => rank(a) - rank(b));
}
