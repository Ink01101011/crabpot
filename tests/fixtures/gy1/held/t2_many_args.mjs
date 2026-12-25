function* g(a, b = a + 1, ...rest) { yield a; yield b; yield rest; a = 9; yield a; }
export function probe() { const it = g(1); const j = g(1, 2, 3, 4); const k = g(); return JSON.stringify([[...it], [...j], [...k].length]); }
