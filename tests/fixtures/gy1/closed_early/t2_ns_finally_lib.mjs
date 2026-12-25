export const log = [];
export function* g(n) { try { yield n; yield n + 1; } finally { log.push('fin'); } }
export function* plain(n) { yield n; yield n; }
