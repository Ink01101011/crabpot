// J105-EX1 row 1: `--n` / `++n` as the right side of `&&` inside a loop test or an `if` (the
// picomatch, dequal and lodash shapes): the walrus stands inline, never in a thunk.
export function probe(): string {
  const out: string[] = [];
  const s = "(a(b))c)";
  let parens = 0;
  let i = 0;
  while (i < s.length) {
    const code = s.charCodeAt(i++);
    if (code === 40) {
      parens++;
      continue;
    }
    if (code === 41 && --parens === 0) {
      out.push("closed@" + i);
      break;
    }
  }
  const foo: any = { a: 1, b: 2, c: 3 };
  const bar: any = { a: 1, b: 2 };
  let len = 0;
  let key: any;
  let missing = "";
  for (key in foo) {
    if (key in foo && ++len && !(key in bar)) {
      missing = key;
      break;
    }
  }
  out.push(missing + len);
  const path = ["x", "y", "z"];
  let index = -1;
  const length = path.length;
  const seen: string[] = [];
  while (path != null && ++index < length) {
    seen.push(path[index]);
  }
  out.push(seen.join("") + index);
  let k = 3;
  const xs = [1, 2, 3];
  const ys = [1, 9, 3];
  while (k-- && xs[k] === ys[k]);
  out.push("k" + k);
  return out.join(" ");
}
