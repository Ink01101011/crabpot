export const log = [];
export function* gen(n) { try { yield n; yield n + 1; } finally { log.push('fin'); } }
