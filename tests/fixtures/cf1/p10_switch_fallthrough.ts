// J105-CF1: switch fall-through: control runs from the matched clause into the next ones until a
// break; `default` is taken only when no case matches, wherever it stands, and falls through too.
function run(x: unknown): string {
  let out = "";
  switch (x) {
    case 1:
      out += "a";
    case 2:
      out += "b";
      break;
    case 3:
      out += "c";
    default:
      out += "d";
    case 4:
      out += "e";
  }
  return out;
}

function first(x: number): string {
  let out = "";
  switch (x) {
    default:
      out += "D";
    case 1:
      out += "1";
      break;
    case 2:
      out += "2";
  }
  return out;
}

function middle(x: number): string {
  let out = "";
  switch (x) {
    case 1:
      out += "1";
    default:
      out += "D";
    case 2:
      out += "2";
  }
  return out;
}

function noDefault(x: number): string {
  let out = "";
  switch (x) {
    case 1:
      out += "1";
    case 2:
      out += "2";
  }
  return out + ".";
}

function emptyLast(x: number): string {
  let out = "<";
  switch (x) {
    case 1:
      out += "1";
    case 2:
  }
  return out;
}

export function probe(): string {
  const r: string[] = [];
  for (const x of [1, 2, 3, 4, 5, "1"]) {
    r.push(run(x));
  }
  for (const x of [0, 1, 2]) {
    r.push(first(x), middle(x), noDefault(x), emptyLast(x));
  }
  return JSON.stringify(r);
}
