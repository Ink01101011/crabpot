function pair([x, y]: number[]): string {
  return x + "," + y;
}

function skip([, y, , w]: number[]): string {
  return y + "," + w;
}

export function probe(): string {
  const out: unknown[] = [];
  const m = new Map<number, number>([[1, 10], [2, 20], [3, 30], [4, 40]]);
  const s = new Set<number>([5, 6, 7]);

  // Declarations: keys, values, entries of a Map, values of a Set, with holes.
  const [k1, k2] = m.keys();
  const [v1, , v3] = m.values();
  const [e1, e2] = m.entries();
  const [s1, s2] = s.values();
  const [t1, , t3] = s.keys();
  out.push(k1, k2, v1, v3, e1, e2, s1, s2, t1, t3);

  // A short iterator reads undefined past its end.
  const [a1, a2, a3] = new Set<number>([1, 2]).values();
  out.push(String(a1), String(a2), String(a3));

  // Assignment.
  let p = 0;
  let q = 0;
  [p, q] = m.keys();
  out.push(p, q);
  [q, p] = m.values();
  out.push(p, q);

  // Parameters.
  out.push(pair(m.keys() as unknown as number[]));
  out.push(pair(m.values() as unknown as number[]));
  out.push(skip(m.values() as unknown as number[]));

  // for-of heads over items that are iterators.
  for (const [x, y] of [m.keys(), m.values()]) {
    out.push(x + y);
  }
  for (const [x, , z] of [s.values()]) {
    out.push(x + z);
  }

  // Taken lazily: one item per name, the next destructuring resumes.
  const it = m.keys();
  const [f1] = it;
  const [f2, f3] = it;
  const [f4, f5, f6] = it;
  out.push(f1, f2, f3, f4, String(f5), String(f6));

  // A hole advances; the iterator stays live between destructurings.
  const live = m.keys();
  const [, h2] = live;
  m.set(5, 50);
  m.delete(3);
  const [h3, h4, h5] = live;
  out.push(h2, h3, String(h4), String(h5));

  const grow = new Set<number>([1, 2]);
  const gi = grow.values();
  const [g1] = gi;
  grow.add(3);
  grow.delete(2);
  const [g2, g3] = gi;
  out.push(g1, g2, String(g3));

  return JSON.stringify(out);
}
