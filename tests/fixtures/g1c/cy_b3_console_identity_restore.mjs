function T(f) { try { return JSON.stringify(f()); } catch (e) { return e.name + ': ' + e.message; } }
export function probe() {
  const o = { l: console.log, w: console.warn };
  const r = [o.l === console.log, o.w === console.warn, typeof o.l];
  let n = 0;
  console.log = function () { n++; };
  r.push(o.l === console.log, n);
  console.log("x"); o.l("direct-original");
  r.push(n);
  console.log = o.l;
  r.push(console.log === o.l);
  console.log("after-restore");
  r.push(n);
  return JSON.stringify(r);
}
