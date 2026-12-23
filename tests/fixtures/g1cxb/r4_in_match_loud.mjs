export function probe() { const m = /a(b)/.exec("xab"); return ["index" in m, "zz" in m, "1" in m].join(); }
