function* g(_js_walk, iter, next) { try { for (const type of iter) yield type + next; } finally { _js_walk.push('f'); } }
export function probe() { const list = []; const isinstance = 3; for (const str of g(list, [1, 2], 1)) { list.push(str); if (isinstance === 3) break; } return JSON.stringify(list); }
