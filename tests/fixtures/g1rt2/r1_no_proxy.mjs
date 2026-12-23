function bad(e) { return (String(e.message).includes('crabpot') ? 'crabpot: ' : '') + 'T:' + e.name + ':' + e.message }
class A { }
class B extends A { }
function e0() { try { return [{}, [], new Map(), 'a', 1, null, undefined, new Date(1), new B(), new TypeError('x'), () => 1, Object.create(null)].map((x) => [x instanceof Date, x instanceof Map, x instanceof Array, x instanceof A, x instanceof Error, x instanceof Function, x instanceof Object]); } catch (e) { return bad(e); } }
function js(x) { return JSON.stringify([x === undefined ? 'UNDEF' : x]); }
export function probe() { return [js(e0())].join('\n'); }
