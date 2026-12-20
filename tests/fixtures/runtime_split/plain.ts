// J105-HP3: a module that needs no regex: importing it must not load the `_regex` submodule.
export function probe(): string[] {
  return ["a-b".replace("-", "+"), [3, 1, 2].sort().join(","), "x y".split(" ").join("|")];
}
