// J105-CF1: labelled loops. `continue OUTER` from a nested loop runs a C-style for's update and a
// do-while's test; `break OUTER` leaves both loops; labels on for-of, for-in and while.
export function probe(): string {
  const out: string[] = [];
  outer: for (let i = 0; i < 4; i++) {
    for (let j = 0; j < 4; j++) {
      if (j === 2) continue outer;
      if (i === 3) break outer;
      out.push(`${i}${j}`);
    }
    out.push("never");
  }
  let k = 0;
  spin: while (k < 5) {
    k++;
    for (const x of [1, 2, 3]) {
      if (x === 2 && k % 2 === 0) continue spin;
      if (k === 5) break spin;
      out.push(`w${k}${x}`);
    }
    out.push(`end${k}`);
  }
  let d = 0;
  again: do {
    d++;
    for (const y of "ab") {
      if (d < 3) continue again;
      out.push(`d${d}${y}`);
    }
  } while (d < 4);
  const o = { p: 1, q: 2, r: 3 };
  keys: for (const key in o) {
    for (const z of [0, 1]) {
      if (key === "q") continue keys;
      if (key === "r" && z === 1) break keys;
      out.push(key + z);
    }
  }
  a: b: for (const v of [1, 2, 3]) {
    if (v === 1) continue a;
    if (v === 3) break b;
    out.push("ab" + v);
  }
  return JSON.stringify([out, k, d]);
}
