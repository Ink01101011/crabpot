const show = a => a.length + ":" + Array.from({ length: a.length }, (_, i) => (i in a ? JSON.stringify(a[i]) : "_")).join(",");
function put(o, k, v) { o[k] = v; return o; }
export function probe() { const a = []; for (let i = 0; i < 3; i++) a.push(i * 2); a[1] = 5; const r = a.map(x => x).filter(x => x).sort((x, y) => y - x); const o = put({}, "k", a.length); const args = []; args.push(3, 1); return [show(a), r.join(), o.k, Math.max.apply(null, args), [...a].length].join("|"); }
