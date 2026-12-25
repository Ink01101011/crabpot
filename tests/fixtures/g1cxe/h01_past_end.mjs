const show = a => a.length + ":" + Array.from({ length: a.length }, (_, i) => (i in a ? JSON.stringify(a[i]) : "_")).join(",");
function put(o, k, v) { o[k] = v; return o; }
export function probe() { const a = []; put(a, 2, "x"); const b = []; put(b, "1", 9); const c = []; put(c, 0, 1); put(c, 1, 2); const d = []; put(d, "k", 1); return [show(a), show(b), show(c), d.length, d.k, show(put([], 3, 0)), JSON.stringify(a), Object.keys(a).join()].join("|"); }
