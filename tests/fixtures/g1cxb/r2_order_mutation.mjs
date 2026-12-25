export function probe() {
  const a = [1]; a.z = 1; a.b = 2; a.push(5); a.z = 3; a.n = 0; a.n += 4; a.n++; const r = [Object.keys(a), a.z, a.n];
  a.reverse(); a.sort(); r.push(Object.keys(a), a.pop(), a.b); a.length = 0; r.push(Object.keys(a), a.length, a.b, Object.getOwnPropertyNames(a), Reflect.ownKeys(a), String(a), a.join());
  const c = a.splice(0, 0); r.push(c.b === undefined); return JSON.stringify(r);
}
