function* g() { yield 1; yield 2; yield 3; }
export function probe() { const it = g(); const r = []; for (const x of it) { switch (x) { case 1: r.push('one'); break; case 2: r.push('two'); continue; default: r.push('d'); } r.push('t'); } return JSON.stringify([r, it.next()]); }
