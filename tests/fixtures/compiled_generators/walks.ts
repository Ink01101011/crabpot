function* top(n: number): Generator<number> { for (let i = 0; i < n; i++) yield i; }
class Bag { items = [4, 5]; *each(): Generator<number> { for (const x of this.items) yield x; } }

function nested(n: number): number[] {
  function* placed(): Generator<number> { for (let i = 0; i < n; i++) yield i; }
  const out: number[] = [];
  for (const v of placed()) out.push(v);
  return out;
}
function closes(stop: number): string[] {
  const log: string[] = [];
  function* g(): Generator<number> { try { for (let i = 0; i < 3; i++) yield i; } finally { log.push("fin"); } }
  for (const v of g()) { log.push(String(v)); if (v === stop) break; }
  return log;
}
function throwsInside(): string {
  function* g(): Generator<number> { yield 1; throw new Error("boom"); }
  try { for (const v of g()) { if (v > 5) return "no"; } } catch (e) { return (e as Error).message; }
  return "none";
}
function throwsAtClose(): string {
  function* g(): Generator<number> { try { yield 1; yield 2; } finally { throw new Error("at close"); } }
  try { for (const v of g()) { if (v === 1) break; } } catch (e) { return (e as Error).message; }
  return "none";
}
function delegates(): number[] {
  function* a(): Generator<number> { yield 7; yield* top(2); yield 9; }
  return [...a()];
}
function stepped(): unknown[] { const g = top(1); return [g.next(), g.next(), g.next()]; }
function walkedTwice(): number[][] {
  const g = top(2);
  const first: number[] = [];
  for (const v of g) first.push(v);
  const again: number[] = [];
  for (const v of g) again.push(v);
  return [first, again, [...g], Array.from(g)];
}
function resumed(): unknown[] {
  const g = top(4);
  const one = g.next();
  const rest = [...g];
  return [one, rest, [...g], g.next()];
}
function closedThenWalked(): number[][] {
  const g = top(4);
  const seen: number[] = [];
  for (const v of g) { seen.push(v); if (v === 1) break; }
  return [seen, [...g]];
}
function destructured(): unknown[] { const g = top(4); const [a, b] = g; return [a, b, [...g]]; }
function ofClass(): number[] { const out: number[] = []; for (const x of new Bag().each()) out.push(x); return out; }

export function probe(): string {
  return JSON.stringify([
    nested(3), closes(1), closes(9), throwsInside(), throwsAtClose(), delegates(), stepped(), walkedTwice(),
    resumed(), closedThenWalked(), destructured(), ofClass(),
  ]);
}
