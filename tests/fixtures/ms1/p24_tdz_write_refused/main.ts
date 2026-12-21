// A function that assigns a module `let`, run before the `let`'s declaration: Node throws a
// ReferenceError at the write; Python would bind the name silently (refused).
function setIt(): string {
  try {
    state = "early";
    return "assigned";
  } catch (e) {
    return (e as Error).name + ": " + (e as Error).message;
  }
}
const first = setIt();
let state = "ready";

export function probe(): string {
  return JSON.stringify([first, state, setIt(), state]);
}
