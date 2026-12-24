export function probe() {
  const a = [1, 2]; const b = a; a.warned = true; const box = { a }; box.a.tag = "t";
  const ks = []; for (const k in b) ks.push(k);
  return JSON.stringify([b.warned, a.tag, a["tag"], a.nope === undefined, a.length, Object.keys(b), ks, Object.values(a), Object.entries(a), "tag" in b, "zz" in b, Object.hasOwn(a, "tag"), a.hasOwnProperty("warned"), { ...a }, [...a], a, a.slice().tag === undefined, a.concat([3]).tag === undefined, a.map((x) => x).tag === undefined, a === b]);
}
