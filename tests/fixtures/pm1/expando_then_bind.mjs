function f(a, b) { return a + b; }
f.tag = 'T';
export function probe() { const g = f.bind(null, 1); return [f.tag, g.tag, g(2), JSON.stringify(Object.keys(f)), JSON.stringify(Object.keys(g))].join('|'); }
