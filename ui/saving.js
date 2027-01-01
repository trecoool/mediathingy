// Changes of the settings: they go on when the page is left.
import { oneAtATime } from "./one-at-a-time.js";

export const inTurn = oneAtATime();

/** Once everything changed so far is saved. */
export const saved = () => inTurn(() => {});
