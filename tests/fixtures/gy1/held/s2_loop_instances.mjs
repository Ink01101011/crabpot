function* g(n) { for (let i = 0; i < n; i++) yield i; }
export function probe() { const its = []; for (let k = 1; k < 4; k++) { const it = g(k); its.push(it); } const first = its.map((it) => it.next().value); return JSON.stringify([first, its.map((it) => [...it])]); }
