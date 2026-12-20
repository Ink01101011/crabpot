// A C-style `for` whose init is an assignment to an existing binding (a `let` declared before).
function trailing(value: string): [number, number] {
  let end: number;
  for (end = value.length; end > 0; --end) {
    const ch = value[end - 1];
    if (ch !== "\n" && ch !== " ") break;
  }
  let start = -1;
  for (start = 0; start < value.length && value[start] === " "; start++) {}
  return [end, start];
}

export function probe(): string {
  return JSON.stringify([trailing("ab  \n"), trailing("   "), trailing("")]);
}
