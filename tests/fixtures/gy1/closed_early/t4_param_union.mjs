const log = [];
function* g() { try { yield 'a'; yield 'b'; } finally { log.push('f'); } }
function first(xs) { for (const x of xs) return x; return 'none'; }
export function probe() { log.push(first(g()), first('xy'), first([3]), first(new Set([4])), first(new Map([[5, 6]])), first([]), first(new Map([[7, 8]]).keys())); try { first(5); } catch (e) { log.push(e.message); } try { first(undefined); } catch (e) { log.push(e.message); } try { for (const x of log.zz) { } } catch (e) { log.push(e.message); } return JSON.stringify(log); }
