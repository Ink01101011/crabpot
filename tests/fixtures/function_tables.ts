// Function tables that are not a plain `const` literal: built by a spread, or held in a `let` that
// is assigned again. Each call reads the table when it runs.
function one(x: number): number {
  return x + 1;
}
function two(x: number): number {
  return x * 2;
}
function three(x: number): number {
  return x - 3;
}

const base = { f: one, g: two };
export const spread = { ...base };
export const over = { ...base, f: three };
export let held = { f: one, g: two };

export function probe(): number[] {
  const out: number[] = [spread.f(10), spread.g(10), over.f(10), over.g(10), held.f(10), held.g(10)];
  held = { f: three, g: one };
  out.push(held.f(10), held.g(10));
  held = { ...base, g: three };
  out.push(held.f(10), held.g(10));
  spread.f = two;
  out.push(spread.f(10), base.f(10));
  for (let i = 0; i < 3; i += 1) {
    out.push(held.f(i));
    held = i === 0 ? { f: two, g: one } : { f: three, g: one };
  }
  return out;
}
