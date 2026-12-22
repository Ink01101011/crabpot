// J105-CF1: for-of into an existing binding over a value that does not iterate throws V8's
// TypeError (a plain object's keys are not its items).
function walk(o: unknown): string {
  let x: unknown = "start";
  try {
    for (x of o as Iterable<unknown>) {
      return "item " + String(x);
    }
  } catch (e) {
    return (e as Error).constructor.name + ": " + (e as Error).message + " / " + String(x);
  }
  return "empty " + String(x);
}

function make(): unknown {
  return { a: 1 };
}

function call(): string {
  let x: unknown = 0;
  try {
    for (x of make() as Iterable<unknown>) {
      return "item";
    }
  } catch (e) {
    return (e as Error).message;
  }
  return "none";
}

export function probe(): string {
  return JSON.stringify([walk({ a: 1 }), walk(5), walk(null), walk(undefined), walk(true), walk([]), walk("q"), call()]);
}
