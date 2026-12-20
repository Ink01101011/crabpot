function tryRun(f: () => void): string {
  try {
    f();
    return "ok";
  } catch (e) {
    return (e as Error).name + ": " + (e as Error).message;
  }
}

export function probe(): string {
  const out: unknown[] = [];
  let a = [1, 2, 3];
  a.length = 0;
  a.push(4);
  out.push(JSON.stringify(a));

  a = [1, 2, 3];
  a.length = 2;
  out.push(JSON.stringify(a));
  a = [1, 2, 3];
  a.length = 3;
  out.push(JSON.stringify(a));
  a = [1, 2, 3];
  a.length -= 1;
  out.push(JSON.stringify(a));
  a = [1, 2, 3];
  a.length--;
  out.push(JSON.stringify(a));
  a = [1, 2, 3];
  out.push(a.length--, JSON.stringify(a));
  a = [1, 2, 3];
  out.push(--a.length, JSON.stringify(a));
  a = [1, 2, 3];
  a.length = a.length - 1;
  out.push(JSON.stringify(a));
  a = [1, 2, 3];
  a.length = 1.0;
  out.push(JSON.stringify(a));
  a = [1, 2, 3];
  (a as any).length = "1";
  out.push(JSON.stringify(a));
  a = [1, 2, 3];
  (a as any).length = true;
  out.push(JSON.stringify(a));
  a = [1, 2, 3];
  (a as any).length = null;
  out.push(JSON.stringify(a));
  a = [1, 2, 3];
  a["length"] = 1;
  out.push(JSON.stringify(a));

  for (const bad of [-1, 1.5, NaN, 2 ** 32, Infinity, -Infinity, undefined, "x"]) {
    const b = [1, 2, 3];
    out.push(tryRun(() => { (b as any).length = bad; }), JSON.stringify(b));
  }

  const zero = [1, 2, 3];
  (zero as any).length = -0;
  out.push(JSON.stringify(zero));

  const frozen = Object.freeze([1, 2, 3]);
  out.push(
    tryRun(() => { (frozen as number[]).length = 0; }),
    tryRun(() => { (frozen as number[]).length = 3; }),
    tryRun(() => { (frozen as number[]).length = 5; }),
    tryRun(() => { (frozen as number[]).length++; }),
    JSON.stringify(frozen),
  );

  // A loop that empties a list in place keeps sharing it.
  const shared = [1, 2, 3];
  const alias = shared;
  shared.length = 0;
  alias.push(9);
  out.push(JSON.stringify(shared));

  // Growing makes holes: refused as unmodelled for a plain array, exact for `new Array(n)`.
  const h = new Array(3);
  h.length = 1;
  out.push(h.length);
  const g = new Array(2);
  g[0] = 7;
  g.length = 4;
  out.push(g.length, JSON.stringify(g), 3 in g, 0 in g, Object.keys(g).length);
  g.length = 1;
  out.push(JSON.stringify(g), g.map((v: number) => v + 1).length);
  return JSON.stringify(out);
}
