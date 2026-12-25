const log = [];
function* g() { try { yield 1; yield 2; } finally { log.push('gen'); } }
function f() { for (const x of g()) { try { return log.push('val'); } finally { log.push('body'); } } }
function h() { for (const x of g()) { for (const y of g()) { return [x, y]; } } }
function k() { try { for (const x of g()) { throw new Error('x'); } } catch (e) { log.push('c'); } finally { log.push('f'); } }
export function probe() { log.push(f()); log.push(h()); k(); return JSON.stringify(log); }
