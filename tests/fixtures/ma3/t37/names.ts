// J105-MA3: source names whose Python spellings fold into one get spellings of their own.
import Shape from "./shape.ts";

// Two private module functions: `v4` and `_v4` both spell `_v4`.
function v4(n: number): string {
  return _v4(n) + "!";
}

function _v4(n: number): string {
  return "v" + n;
}

// A module function `_boolean` and a local `_Boolean`; a local `_String` beside `_string`.
export function _boolean(x: number): boolean {
  return x !== 0;
}

const _string = (x: boolean): string => (x ? "yes" : "no");

function build(): string {
  const _Boolean = _boolean;
  const _String = _string;
  return _String(_Boolean(1)) + "/" + _string(_boolean(0));
}

// Two locals `coll` and `Coll`, and a parameter spelled as an import (`Shape` / `shape`).
function collect(items: number[]): number {
  const coll = items.slice();
  const Coll = coll.length;
  return coll[0] + Coll;
}

function area(shape: number): number {
  return Shape.side * shape;
}

function tail(...Rest: number[]): number {
  const rest = Rest.length;
  return rest + Rest[0];
}

export function probe(): string {
  return JSON.stringify([v4(4), build(), collect([5, 6]), area(3), tail(9, 8)]);
}
