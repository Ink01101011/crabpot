// J105-OP2: `++` / `--` used as a value on locals, members and elements (prefix answers the new
// value, postfix the old one after ToNumeric), wherever the name is read again in the statement:
// `a[i++] = i`, `i = i++ + ++i`, `while (++i < n)`, `while (len-- && ...)`; and a module-level `let`
// updated as a value inside a function.
const log: string[] = [];
let counter = 0;

function next(): number {
  return counter++;
}

function obj<T>(o: T): T {
  log.push("obj");
  return o;
}

function key(k: string): string {
  log.push("key " + k);
  return k;
}

function show(v: unknown): string {
  return typeof v + ":" + String(v);
}

function locals(): string[] {
  const out: string[] = [];
  let i = 0;
  const a: number[] = [0, 0, 0, 0];
  a[i++] = i;
  a[i++] = i * 10;
  out.push(JSON.stringify(a) + " " + i);
  let j = 1;
  j = j++ + ++j;
  out.push(String(j));
  let k = 5;
  const pair = [k--, --k, k];
  out.push(JSON.stringify(pair));
  let index = -1;
  const xs = [3, 4, 5];
  let sum = 0;
  while (++index < xs.length) {
    sum += xs[index];
  }
  out.push(sum + " " + index);
  let len = 3;
  let seen = 0;
  while (len-- && xs[len] > 0) {
    seen++;
  }
  out.push(seen + " " + len);
  let s: unknown = "7";
  const old = s++;
  out.push(show(old) + " " + show(s));
  let t: unknown = null;
  const pre = ++t;
  out.push(show(pre) + " " + show(t));
  let u: unknown = "x";
  const ou = u--;
  out.push(show(ou) + " " + show(u));
  let v: unknown = true;
  out.push(show(v++) + " " + show(v));
  let w = 0;
  const b = [w++, w++, w];
  out.push(JSON.stringify(b));
  return out;
}

function members(): string[] {
  log.length = 0;
  const o: Record<string, unknown> = { n: 1, s: "4", z: null };
  const got = [o.n++, ++o.n, o.s--, --o.z, obj(o)[key("n")]++, ++obj(o)[key("n")]];
  const xs: number[] = [10, 20];
  let i = 0;
  const e = [xs[i]++, ++xs[i + 1], xs[i]--];
  const grid: number[][] = [[1], [2]];
  const g = grid[1][0]++;
  const holder = { inner: { c: 0 } };
  const c = [holder.inner.c++, ++holder.inner.c];
  return [JSON.stringify(got.map(show)), JSON.stringify(o), JSON.stringify(e), JSON.stringify(xs), String(g), JSON.stringify(grid), JSON.stringify(c), log.join(",")];
}

function moduleLet(): string[] {
  const got = [next(), next(), counter];
  const bump = (): number => ++counter;
  const more = [bump(), counter];
  return [JSON.stringify(got), JSON.stringify(more)];
}

export function probe(): string {
  return JSON.stringify({ locals: locals(), members: members(), moduleLet: moduleLet() });
}
