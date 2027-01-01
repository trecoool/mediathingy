// Works done one at a time, in the order they were asked for.

/** Gives the function that takes them. A failure is for whoever asked, the next one runs all the same. */
export function oneAtATime() {
  let last = Promise.resolve();
  return work => {
    const turn = last.then(work);
    last = turn.catch(() => {});
    return turn;
  };
}
