function sum(xs: number[]): number {
  let t = 0;
  for (const x of xs) t += x;
  return t;
}

function breaksOut(m: Map<number, string>): number {
  for (const [k] of m) {
    if (k === 2) return k;
  }
  return -1;
}

function throwsOut(s: Set<number>): string {
  try {
    for (const v of s) {
      if (v === 2) throw new Error("stop");
    }
  } catch (e) {
    return (e as Error).message;
  }
  return "none";
}

export function probe(): string {
  const out: unknown[] = [];

  // Additions are visited, by every iteration form.
  const m = new Map<number, string>([[1, "a"]]);
  const seen1: number[] = [];
  for (const [k] of m) {
    seen1.push(k);
    if (k < 3) m.set(k + 1, "n");
  }
  out.push(seen1);

  const s = new Set<number>([1]);
  const seen2: number[] = [];
  for (const v of s) {
    seen2.push(v);
    if (v < 3) s.add(v + 1);
  }
  out.push(seen2);

  const mk = new Map<number, string>([[1, "a"]]);
  const seen3: number[] = [];
  for (const k of mk.keys()) {
    seen3.push(k);
    if (k < 3) mk.set(k + 1, "n");
  }
  out.push(seen3);

  const mv = new Map<number, string>([[1, "a"]]);
  const seen4: string[] = [];
  for (const v of mv.values()) {
    seen4.push(v);
    if (mv.size < 3) mv.set(mv.size + 1, v + "!");
  }
  out.push(seen4);

  const me = new Map<number, string>([[1, "a"]]);
  const seen5: string[] = [];
  for (const [k, v] of me.entries()) {
    seen5.push(k + v);
    if (k < 3) me.set(k + 1, "n");
  }
  out.push(seen5);

  const me2 = new Map<number, string>([[1, "a"]]);
  const seen5b: unknown[] = [];
  for (const e of me2.entries()) {
    seen5b.push(e);
    if (e[0] < 2) me2.set(e[0] + 1, "n");
  }
  out.push(seen5b);

  const sv = new Set<number>([1]);
  const seen6: number[] = [];
  for (const v of sv.values()) {
    seen6.push(v);
    if (v < 3) sv.add(v + 1);
  }
  out.push(seen6);

  const sk = new Set<number>([1]);
  const seen7: number[] = [];
  for (const v of sk.keys()) {
    seen7.push(v);
    if (v < 3) sk.add(v + 1);
  }
  out.push(seen7);

  const se = new Set<number>([1]);
  const seen8: number[][] = [];
  for (const [a, b] of se.entries()) {
    seen8.push([a, b]);
    if (a < 3) se.add(a + 1);
  }
  out.push(seen8);

  // Delete before the walk reaches the entry.
  const del = new Map<number, string>([[1, "a"], [2, "b"], [3, "c"]]);
  const seen9: number[] = [];
  for (const [k] of del) {
    seen9.push(k);
    if (k === 1) del.delete(2);
  }
  out.push(seen9);

  const delSet = new Set<number>([1, 2, 3]);
  const seen10: number[] = [];
  for (const v of delSet) {
    seen10.push(v);
    if (v === 1) delSet.delete(2);
  }
  out.push(seen10);

  // Delete the current entry, then add another.
  const cur = new Map<number, string>([[1, "a"], [2, "b"]]);
  const seen11: number[] = [];
  for (const [k] of cur) {
    seen11.push(k);
    if (k === 1) {
      cur.delete(1);
      cur.set(9, "z");
    }
  }
  out.push(seen11);

  // Delete then re-add: visited again at the end.
  const re = new Map<string, number>([["a", 1], ["b", 2], ["c", 3]]);
  const seen12: string[] = [];
  let again = true;
  for (const [k] of re) {
    seen12.push(k);
    if (k === "a" && again) {
      again = false;
      re.delete("a");
      re.set("a", 10);
    }
  }
  out.push(seen12);

  const reSet = new Set<string>(["a", "b"]);
  const seen13: string[] = [];
  let again2 = true;
  for (const v of reSet) {
    seen13.push(v);
    if (v === "a" && again2) {
      again2 = false;
      reSet.delete("a");
      reSet.add("a");
    }
  }
  out.push(seen13);

  // clear() ends the walk; what is added after it is visited.
  const cl = new Map<number, string>([[1, "a"], [2, "b"], [3, "c"]]);
  const seen14: number[] = [];
  for (const [k] of cl) {
    seen14.push(k);
    if (k === 1) {
      cl.clear();
      cl.set(7, "x");
    }
  }
  out.push(seen14);

  const clSet = new Set<number>([1, 2, 3]);
  const seen15: number[] = [];
  for (const v of clSet) {
    seen15.push(v);
    if (v === 1) clSet.clear();
  }
  out.push(seen15);

  const clKeys = new Map<number, string>([[1, "a"], [2, "b"]]);
  const seen16: number[] = [];
  for (const k of clKeys.keys()) {
    seen16.push(k);
    if (k === 1) {
      clKeys.clear();
      clKeys.set(5, "q");
    }
  }
  out.push(seen16);

  // break, then a later loop and later writes.
  const br = new Map<number, string>([[1, "a"], [2, "b"], [3, "c"]]);
  const seen17: number[] = [];
  for (const [k] of br) {
    seen17.push(k);
    if (k === 2) break;
  }
  br.delete(3);
  br.set(4, "d");
  br.set(5, "e");
  br.delete(4);
  const seen18: number[] = [];
  for (const [k] of br) seen18.push(k);
  out.push(seen17, seen18);

  const brSet = new Set<number>([1, 2, 3]);
  for (const v of brSet) {
    if (v === 2) break;
  }
  brSet.delete(1);
  brSet.add(1);
  const seen19: number[] = [];
  for (const v of brSet) seen19.push(v);
  out.push(seen19);

  // return and throw out of the loop, then a later loop.
  const rt = new Map<number, string>([[1, "a"], [2, "b"], [3, "c"]]);
  out.push(breaksOut(rt));
  rt.delete(1);
  rt.set(1, "again");
  const seen20: number[] = [];
  for (const [k] of rt) seen20.push(k);
  out.push(seen20);

  const th = new Set<number>([1, 2, 3]);
  out.push(throwsOut(th));
  th.delete(3);
  th.add(3);
  const seen21: number[] = [];
  for (const v of th) seen21.push(v);
  out.push(seen21);

  // Two loops over one map at once, each live.
  const two = new Map<number, number>([[1, 1]]);
  const seen22: string[] = [];
  for (const [a] of two) {
    for (const [b] of two) {
      seen22.push(a + ":" + b);
      if (a === 1 && b < 3) two.set(b + 1, 0);
    }
  }
  out.push(seen22);

  // A spread and Array.from are a snapshot when taken.
  const snap = new Map<number, string>([[1, "a"], [2, "b"]]);
  const spread = [...snap];
  const keysCopy = [...snap.keys()];
  const fromVals = Array.from(snap.values());
  const fromSet = Array.from(new Set([3, 4]).keys());
  snap.set(3, "c");
  out.push(spread.length, keysCopy, fromVals, fromSet, sum([...new Set([1, 2, 3]).values()]));

  return JSON.stringify(out);
}
