function tryRun(f: () => void): string {
  try {
    f();
    return "ok";
  } catch (e) {
    return (e as Error).message;
  }
}

export function probe(): string {
  const out: unknown[] = [];

  const m = new Map<string, number>([["a", 0], ["b", 1]]);
  m.forEach((d, id) => {
    out.push(id + d);
  });
  m.forEach((d) => {
    out.push(d);
  });
  m.forEach(() => {
    out.push("x");
  });
  const seen: string[] = [];
  m.forEach((v, k, c) => {
    seen.push(k + v + (c === m));
  });
  out.push(seen);

  const s = new Set<number>([1, 2]);
  const sk: boolean[] = [];
  s.forEach((v, k, c) => {
    sk.push(v === k && c === s);
  });
  out.push(sk);

  // Additions are visited.
  const grow = new Map<number, string>([[1, "a"]]);
  const addSeen: number[] = [];
  grow.forEach((_v, k) => {
    addSeen.push(k);
    if (k < 4) grow.set(k + 1, "n");
  });
  out.push(addSeen);

  const growSet = new Set<number>([1]);
  const addSeenSet: number[] = [];
  growSet.forEach((v) => {
    addSeenSet.push(v);
    if (v < 4) growSet.add(v + 1);
  });
  out.push(addSeenSet);

  // A deleted-before-visit entry is skipped.
  const del = new Map<string, number>([["a", 1], ["b", 2], ["c", 3]]);
  const delSeen: string[] = [];
  del.forEach((_v, k) => {
    delSeen.push(k);
    if (k === "a") del.delete("b");
  });
  out.push(delSeen);

  // Deleted and re-added: visited again, at the end.
  const re = new Map<string, number>([["a", 1], ["b", 2], ["c", 3]]);
  const reSeen: string[] = [];
  let reCount = 0;
  re.forEach((v, k) => {
    reSeen.push(k + v);
    if (k === "a" && reCount === 0) {
      reCount++;
      re.delete("a");
      re.set("a", 9);
    }
  });
  out.push(reSeen);

  // Delete an unvisited entry and re-add it: it moves to the end.
  const mv = new Set<string>(["a", "b", "c"]);
  const mvSeen: string[] = [];
  mv.forEach((v) => {
    mvSeen.push(v);
    if (v === "a") {
      mv.delete("b");
      mv.add("b");
    }
  });
  out.push(mvSeen);

  // Delete a visited entry (not re-added) while later entries remain.
  const dv = new Set<string>(["a", "b", "c", "d"]);
  const dvSeen: string[] = [];
  dv.forEach((v) => {
    dvSeen.push(v);
    if (v === "c") dv.delete("a");
  });
  out.push(dvSeen);

  // Setting an existing key keeps its place and the new value is seen.
  const upd = new Map<string, number>([["a", 1], ["b", 2]]);
  const updSeen: number[] = [];
  upd.forEach((v, k) => {
    updSeen.push(v);
    if (k === "a") upd.set("b", 20);
  });
  out.push(updSeen);

  // clear() stops the loop; entries added after a clear are visited.
  const cl = new Map<string, number>([["a", 1], ["b", 2], ["c", 3]]);
  const clSeen: string[] = [];
  cl.forEach((_v, k) => {
    clSeen.push(k);
    if (k === "a") cl.clear();
  });
  out.push(clSeen, cl.size);

  const cl2 = new Set<string>(["a", "b", "c"]);
  const cl2Seen: string[] = [];
  cl2.forEach((v) => {
    cl2Seen.push(v);
    if (v === "a") {
      cl2.clear();
      cl2.add("z");
    }
  });
  out.push(cl2Seen);

  // Nested forEach on the same map.
  const nest = new Set<number>([1, 2]);
  const nestSeen: string[] = [];
  nest.forEach((a) => {
    nest.forEach((b) => {
      nestSeen.push(a + ":" + b);
    });
  });
  out.push(nestSeen);

  // Non-string keys, NaN and -0.
  const odd = new Map<unknown, number>([[NaN, 1], [0, 2], [true, 3], [[1], 4]]);
  const oddKeys: string[] = [];
  odd.forEach((v, k) => {
    oddKeys.push(JSON.stringify(k) + v);
  });
  out.push(oddKeys);

  // An exception propagates, and stops the loop.
  const boom = new Set<number>([1, 2, 3]);
  const boomSeen: number[] = [];
  out.push(
    tryRun(() => {
      boom.forEach((v) => {
        boomSeen.push(v);
        if (v === 2) throw new Error("boom");
      });
    }),
    boomSeen,
  );

  // The return value is undefined.
  out.push(String(new Map<string, number>().forEach(() => {})));
  // An array still works.
  const arr: number[] = [];
  [5, 6].forEach((v, i) => {
    arr.push(v + i);
  });
  out.push(arr);

  return JSON.stringify(out);
}
