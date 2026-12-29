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
function endedByHand(): Generator<number> { const g = top(1); g.next(); g.next(); return g; }
function walkedAfterItsEnd(): unknown[] {
  const looped: number[] = [];
  for (const v of endedByHand()) looped.push(v);
  function* passes(): Generator<number> { yield* endedByHand(); yield 3; }
  const [none] = endedByHand();
  return [looped, [...endedByHand()], [...passes()], none === undefined, Array.from(endedByHand()), new Set(endedByHand()).size];
}
function endedInsideAnother(): unknown[] {
  const log: unknown[] = [];
  function wrap(g: Generator<number>): Generator<number> {
    function* h(): Generator<number> { for (const x of g) log.push(x); log.push("after"); yield 5; }
    return h();
  }
  const i = wrap(endedByHand());
  log.push(i.next()); log.push(i.next());
  return log;
}
function drainedDuringItsWalk(): number[] {
  const g = top(4);
  const out: number[] = [];
  for (const v of g) { out.push(v); for (const w of g) out.push(10 + w); }
  function* h(): Generator<number> { const k = top(3); for (const v of k) { yield v; for (const w of k) out.push(20 + w); } yield 99; }
  for (const v of h()) out.push(v);
  return out;
}
function closedBeforeAnItem(): unknown[] {
  const log: unknown[] = [];
  function* g(): Generator<number> { try { yield 1; yield 2; } finally { log.push("finally"); } }
  const held = g();
  function* h(): Generator<number> { yield* held; }
  const i = h();
  log.push(i.next());
  const [] = held;
  log.push(held.next(), i.next());
  return log;
}
function runsItself(): string[] {
  const log: string[] = [];
  let it: Generator<number>;
  function make(): Generator<number> { return g(); }
  function* g(): Generator<number> { yield 1; for (const x of it) yield x; }
  it = make();
  try { log.push([...it].join()); } catch (e) { log.push((e as Error).message); }
  log.push([...it].join());
  return log;
}
function ofClass(): number[] { const out: number[] = []; for (const x of new Bag().each()) out.push(x); return out; }

export function probe(): string {
  return JSON.stringify([
    nested(3), closes(1), closes(9), throwsInside(), throwsAtClose(), delegates(), stepped(), walkedTwice(),
    resumed(), closedThenWalked(), destructured(), ofClass(),
    walkedAfterItsEnd(), endedInsideAnother(), drainedDuringItsWalk(), closedBeforeAnItem(), runsItself(),
  ]);
}
