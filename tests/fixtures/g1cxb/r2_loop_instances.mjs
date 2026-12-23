export function probe() {
  const all = []; for (let i = 0; i < 4; i++) { const a = [i]; if (i % 2) a.tag = i; all.push(a); }
  const mk = (n) => { const a = []; a.depth = n; return n ? [a, ...mk(n - 1)] : [a]; };
  { const a = [9]; a.tag = "in"; all.push(a); } { const a = [9]; all.push(a); }
  return JSON.stringify([all.map((a) => [a.tag === undefined ? "u" : a.tag, Object.keys(a).length, "tag" in a]), mk(3).map((a) => a.depth)]);
}
