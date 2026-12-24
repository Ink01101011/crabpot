export function probe() { const m = /a/.exec("a"); m.tag = 1; return Object.keys(m).join(); }
