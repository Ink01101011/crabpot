const log = [];
function* g() { try { yield 1; } finally { throw new Error('fin'); } }
export function probe() { try { for (const x of g()) break; } catch (e) { log.push(e.message); } try { for (const x of g()) { throw new Error('b'); } } catch (e) { log.push(e.message); } try { const [a] = g(); } catch (e) { log.push(e.message); } const it = g(); it.next(); try { it.next(); } catch (e) { log.push(e.message); } log.push(it.next()); return JSON.stringify(log); }
