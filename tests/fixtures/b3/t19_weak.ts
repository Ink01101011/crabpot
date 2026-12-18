const memo = new WeakMap<object, { n: number }>();
const seen = new WeakSet<object>();

function count(o: object): number {
  const hit = memo.get(o);
  if (hit) {
    hit.n += 1;
    return hit.n;
  }
  memo.set(o, { n: 1 });
  return 1;
}

export function probe(): string {
  const a = { k: 1 };
  const b = [1];
  const out: unknown[] = [count(a), count(a), count(b), memo.has(a), memo.has({}), memo.get({}) === undefined];
  out.push(seen.has(a), seen.add(a) === seen, seen.has(a), seen.delete(a), seen.has(a), seen.delete(a));
  out.push(memo.delete(b), memo.has(b));
  try {
    memo.set(1 as unknown as object, { n: 0 });
  } catch (e) {
    out.push(e instanceof TypeError ? `TypeError:${(e as Error).message}` : "?");
  }
  try {
    seen.add("s" as unknown as object);
  } catch (e) {
    out.push(e instanceof TypeError ? `TypeError:${(e as Error).message}` : "?");
  }
  out.push(memo.has(1 as unknown as object), seen.has("s" as unknown as object));
  return JSON.stringify(out);
}
