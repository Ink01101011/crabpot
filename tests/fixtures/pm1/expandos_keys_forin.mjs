function f() {}
f.b = 1;
f.a = 2;
export function probe() { const ks = []; for (const k in f) ks.push(k); delete f.b; return [JSON.stringify(Object.keys(f)), ks.join(','), f.a, f.b, 'a' in f, 'b' in f, typeof f].join('|'); }
