// A module `const` whose initializer calls a function that reads a `let` declared below: Node's
// ReferenceError, caught in the function; read again after the declaration ran.
function readIt(): string {
  try {
    return String(state);
  } catch (e) {
    return (e as Error).name + ": " + (e as Error).message;
  }
}
function kind(): string {
  try {
    return typeof limit;
  } catch (e) {
    return (e as Error).name + ": " + (e as Error).message + " " + String(e instanceof Error);
  }
}
const first = readIt();
const second = kind();
let state = "ready";
let limit = 3;

export function probe(): string {
  return JSON.stringify([first, second, readIt(), kind()]);
}
