const id = x => x;
const LOG = l => ({ get(t, k, r) { l.push('get ' + String(k)); return Reflect.get(t, k, r) }, set(t, k, v, r) { l.push('set ' + String(k)); return Reflect.set(t, k, v, r) }, has(t, k) { l.push('has ' + String(k)); return Reflect.has(t, k) }, deleteProperty(t, k) { l.push('del ' + String(k)); return Reflect.deleteProperty(t, k) }, defineProperty(t, k, d) { l.push('def ' + String(k)); return Reflect.defineProperty(t, k, d) }, getOwnPropertyDescriptor(t, k) { l.push('own ' + String(k)); return Reflect.getOwnPropertyDescriptor(t, k) }, ownKeys(t) { l.push('keys'); return Reflect.ownKeys(t) } });
function yslice() { const t = [3, 1, 2]; const l = []; const p = new Proxy(t, LOG(l)); const v = p.slice(1); return [v === p ? 'self' : v, l, t] }
function yslice2() { const t = [3, 1, 2]; const l = []; const p = new Proxy(t, LOG(l)); const v = p.slice(-2, 3); return [v === p ? 'self' : v, l, t] }
function yslice0() { const t = [3, 1, 2]; const l = []; const p = new Proxy(t, LOG(l)); const v = p.slice(); return [v === p ? 'self' : v, l, t] }
function ymap() { const t = [3, 1, 2]; const l = []; const p = new Proxy(t, LOG(l)); const v = p.map(x => x * 2); return [v === p ? 'self' : v, l, t] }
function ymapidx() { const t = [3, 1, 2]; const l = []; const p = new Proxy(t, LOG(l)); const v = p.map((x, i, a) => [i, a === p]); return [v === p ? 'self' : v, l, t] }
function yfilter() { const t = [3, 1, 2]; const l = []; const p = new Proxy(t, LOG(l)); const v = p.filter(x => x > 1); return [v === p ? 'self' : v, l, t] }
function yjoin() { const t = [3, 1, 2]; const l = []; const p = new Proxy(t, LOG(l)); const v = p.join('-'); return [v === p ? 'self' : v, l, t] }
function yjoin0() { const t = [3, 1, 2]; const l = []; const p = new Proxy(t, LOG(l)); const v = p.join(); return [v === p ? 'self' : v, l, t] }
function ysort() { const t = [3, 1, 2]; const l = []; const p = new Proxy(t, LOG(l)); const v = p.sort(); return [v === p ? 'self' : v, l, t] }
function ysortc() { const t = [3, 1, 2]; const l = []; const p = new Proxy(t, LOG(l)); const v = p.sort((a, b) => a - b); return [v === p ? 'self' : v, l, t] }
function ysortr() { const t = [3, 1, 2]; const l = []; const p = new Proxy(t, LOG(l)); const v = p.sort() === p; return [v === p ? 'self' : v, l, t] }
function yincludes() { const t = [3, 1, 2]; const l = []; const p = new Proxy(t, LOG(l)); const v = p.includes(2); return [v === p ? 'self' : v, l, t] }
function yincludesn() { const t = [3, 1, 2]; const l = []; const p = new Proxy(t, LOG(l)); const v = p.includes(9); return [v === p ? 'self' : v, l, t] }
function yincludesf() { const t = [3, 1, 2]; const l = []; const p = new Proxy(t, LOG(l)); const v = p.includes(3, 1); return [v === p ? 'self' : v, l, t] }
function yindexOf() { const t = [3, 1, 2]; const l = []; const p = new Proxy(t, LOG(l)); const v = p.indexOf(2); return [v === p ? 'self' : v, l, t] }
function yindexOff() { const t = [3, 1, 2]; const l = []; const p = new Proxy(t, LOG(l)); const v = p.indexOf(3, 1); return [v === p ? 'self' : v, l, t] }
function yreduce() { const t = [3, 1, 2]; const l = []; const p = new Proxy(t, LOG(l)); const v = p.reduce((a, b) => a + b); return [v === p ? 'self' : v, l, t] }
function yreducei() { const t = [3, 1, 2]; const l = []; const p = new Proxy(t, LOG(l)); const v = p.reduce((a, b) => a + b, 10); return [v === p ? 'self' : v, l, t] }
function ysome() { const t = [3, 1, 2]; const l = []; const p = new Proxy(t, LOG(l)); const v = p.some(x => x === 1); return [v === p ? 'self' : v, l, t] }
function yevery() { const t = [3, 1, 2]; const l = []; const p = new Proxy(t, LOG(l)); const v = p.every(x => x > 0); return [v === p ? 'self' : v, l, t] }
function yfind() { const t = [3, 1, 2]; const l = []; const p = new Proxy(t, LOG(l)); const v = p.find(x => x === 1); return [v === p ? 'self' : v, l, t] }
function yfindIndex() { const t = [3, 1, 2]; const l = []; const p = new Proxy(t, LOG(l)); const v = p.findIndex(x => x === 1); return [v === p ? 'self' : v, l, t] }
function yat() { const t = [3, 1, 2]; const l = []; const p = new Proxy(t, LOG(l)); const v = p.at(-1); return [v === p ? 'self' : v, l, t] }
function yat0() { const t = [3, 1, 2]; const l = []; const p = new Proxy(t, LOG(l)); const v = p.at(0); return [v === p ? 'self' : v, l, t] }
function yreverse() { const t = [3, 1, 2]; const l = []; const p = new Proxy(t, LOG(l)); const v = p.reverse(); return [v === p ? 'self' : v, l, t] }
function ypush() { const t = [3, 1, 2]; const l = []; const p = new Proxy(t, LOG(l)); const v = p.push(4, 5); return [v === p ? 'self' : v, l, t] }
function ysplicei() { const t = [3, 1, 2]; const l = []; const p = new Proxy(t, LOG(l)); const v = p.splice(0, 1, 'a', 'b'); return [v === p ? 'self' : v, l, t] }
function yfill() { const t = [3, 1, 2]; const l = []; const p = new Proxy(t, LOG(l)); const v = p.fill(0, 1); return [v === p ? 'self' : v, l, t] }
function yflat() { const t = [3, 1, 2]; const l = []; const p = new Proxy(t, LOG(l)); const v = p.flat(); return [v === p ? 'self' : v, l, t] }
function yflatMap() { const t = [3, 1, 2]; const l = []; const p = new Proxy(t, LOG(l)); const v = p.flatMap(x => [x, x]); return [v === p ? 'self' : v, l, t] }
function ykeys() { const t = [3, 1, 2]; const l = []; const p = new Proxy(t, LOG(l)); const v = [...p.keys()]; return [v === p ? 'self' : v, l, t] }
function yvalues() { const t = [3, 1, 2]; const l = []; const p = new Proxy(t, LOG(l)); const v = [...p.values()]; return [v === p ? 'self' : v, l, t] }
function yentries() { const t = [3, 1, 2]; const l = []; const p = new Proxy(t, LOG(l)); const v = [...p.entries()]; return [v === p ? 'self' : v, l, t] }
function ylength() { const t = [3, 1, 2]; const l = []; const p = new Proxy(t, LOG(l)); const v = p.length; return [v === p ? 'self' : v, l, t] }
function yidx() { const t = [3, 1, 2]; const l = []; const p = new Proxy(t, LOG(l)); const v = p[0]; return [v === p ? 'self' : v, l, t] }
function yjson() { const t = [3, 1, 2]; const l = []; const p = new Proxy(t, LOG(l)); const v = JSON.stringify(p); return [v === p ? 'self' : v, l, t] }
function yisArray() { const t = [3, 1, 2]; const l = []; const p = new Proxy(t, LOG(l)); const v = Array.isArray(p); return [v === p ? 'self' : v, l, t] }
function yokeys() { const t = [3, 1, 2]; const l = []; const p = new Proxy(t, LOG(l)); const v = Object.keys(p); return [v === p ? 'self' : v, l, t] }
function yin() { const t = [3, 1, 2]; const l = []; const p = new Proxy(t, LOG(l)); const v = 1 in p; return [v === p ? 'self' : v, l, t] }
function ychain() { const t = [3, 1, 2]; const l = []; const p = new Proxy(t, LOG(l)); const v = p.filter(x => x > 1).map(x => x + 1).join('|'); return [v === p ? 'self' : v, l, t] }
function js(n, f) { try { const v = f(); return n + ' ' + (v === undefined ? 'undefined' : JSON.stringify(v)); } catch (e) { return n + ' THROW ' + e.name + ': ' + e.message; } }
export function probe() { return [js('yslice', yslice), js('yslice2', yslice2), js('yslice0', yslice0), js('ymap', ymap), js('ymapidx', ymapidx), js('yfilter', yfilter), js('yjoin', yjoin), js('yjoin0', yjoin0), js('ysort', ysort), js('ysortc', ysortc), js('ysortr', ysortr), js('yincludes', yincludes), js('yincludesn', yincludesn), js('yincludesf', yincludesf), js('yindexOf', yindexOf), js('yindexOff', yindexOff), js('yreduce', yreduce), js('yreducei', yreducei), js('ysome', ysome), js('yevery', yevery), js('yfind', yfind), js('yfindIndex', yfindIndex), js('yat', yat), js('yat0', yat0), js('yreverse', yreverse), js('ypush', ypush), js('ysplicei', ysplicei), js('yfill', yfill), js('yflat', yflat), js('yflatMap', yflatMap), js('ykeys', ykeys), js('yvalues', yvalues), js('yentries', yentries), js('ylength', ylength), js('yidx', yidx), js('yjson', yjson), js('yisArray', yisArray), js('yokeys', yokeys), js('yin', yin), js('ychain', ychain)].join('\n'); }
