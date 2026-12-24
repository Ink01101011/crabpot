const show = a => a.length + ":" + Array.from({ length: a.length }, (_, i) => (i in a ? JSON.stringify(a[i]) : "_")).join(",");
const isIndex = k => /^\d+$/.test(k);
function set(o, path, v) { const ks = path.split("."); let at = o; for (let i = 0; i < ks.length; i++) { const k = ks[i]; if (i === ks.length - 1) { at[k] = v; } else { if (at[k] === undefined) at[k] = isIndex(ks[i + 1]) ? [] : {}; at = at[k]; } } return o; }
export function probe() { const o = set({}, "a.2", "x"), p = set({}, "l.0.m", 1), q = set(set({}, "z.1", 1), "z.0", 0); return [show(o.a), JSON.stringify(p), show(q.z), JSON.stringify(q), JSON.stringify(set({}, "a.b.c", 1))].join("|"); }
