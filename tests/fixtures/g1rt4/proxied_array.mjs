const id = x => x;
const LOG = l => ({ get(t, k, r) { l.push('get ' + String(k)); return Reflect.get(t, k, r) }, set(t, k, v, r) { l.push('set ' + String(k)); return Reflect.set(t, k, v, r) }, has(t, k) { l.push('has ' + String(k)); return Reflect.has(t, k) }, deleteProperty(t, k) { l.push('del ' + String(k)); return Reflect.deleteProperty(t, k) }, defineProperty(t, k, d) { l.push('def ' + String(k)); return Reflect.defineProperty(t, k, d) }, getOwnPropertyDescriptor(t, k) { l.push('own ' + String(k)); return Reflect.getOwnPropertyDescriptor(t, k) }, ownKeys(t) { l.push('keys'); return Reflect.ownKeys(t) } });
function xslice() { const t = [3, 1, 2]; const p = new Proxy(t, {}); const v = p.slice(1); return [v === p ? 'self' : v, t] }
function xslice2() { const t = [3, 1, 2]; const p = new Proxy(t, {}); const v = p.slice(-2, 3); return [v === p ? 'self' : v, t] }
function xslice0() { const t = [3, 1, 2]; const p = new Proxy(t, {}); const v = p.slice(); return [v === p ? 'self' : v, t] }
function xmap() { const t = [3, 1, 2]; const p = new Proxy(t, {}); const v = p.map(x => x * 2); return [v === p ? 'self' : v, t] }
function xmapidx() { const t = [3, 1, 2]; const p = new Proxy(t, {}); const v = p.map((x, i, a) => [i, a === p]); return [v === p ? 'self' : v, t] }
function xfilter() { const t = [3, 1, 2]; const p = new Proxy(t, {}); const v = p.filter(x => x > 1); return [v === p ? 'self' : v, t] }
function xjoin() { const t = [3, 1, 2]; const p = new Proxy(t, {}); const v = p.join('-'); return [v === p ? 'self' : v, t] }
function xjoin0() { const t = [3, 1, 2]; const p = new Proxy(t, {}); const v = p.join(); return [v === p ? 'self' : v, t] }
function xsort() { const t = [3, 1, 2]; const p = new Proxy(t, {}); const v = p.sort(); return [v === p ? 'self' : v, t] }
function xsortc() { const t = [3, 1, 2]; const p = new Proxy(t, {}); const v = p.sort((a, b) => a - b); return [v === p ? 'self' : v, t] }
function xsortr() { const t = [3, 1, 2]; const p = new Proxy(t, {}); const v = p.sort() === p; return [v === p ? 'self' : v, t] }
function xincludes() { const t = [3, 1, 2]; const p = new Proxy(t, {}); const v = p.includes(2); return [v === p ? 'self' : v, t] }
function xincludesn() { const t = [3, 1, 2]; const p = new Proxy(t, {}); const v = p.includes(9); return [v === p ? 'self' : v, t] }
function xincludesf() { const t = [3, 1, 2]; const p = new Proxy(t, {}); const v = p.includes(3, 1); return [v === p ? 'self' : v, t] }
function xindexOf() { const t = [3, 1, 2]; const p = new Proxy(t, {}); const v = p.indexOf(2); return [v === p ? 'self' : v, t] }
function xindexOff() { const t = [3, 1, 2]; const p = new Proxy(t, {}); const v = p.indexOf(3, 1); return [v === p ? 'self' : v, t] }
function xreduce() { const t = [3, 1, 2]; const p = new Proxy(t, {}); const v = p.reduce((a, b) => a + b); return [v === p ? 'self' : v, t] }
function xreducei() { const t = [3, 1, 2]; const p = new Proxy(t, {}); const v = p.reduce((a, b) => a + b, 10); return [v === p ? 'self' : v, t] }
function xsome() { const t = [3, 1, 2]; const p = new Proxy(t, {}); const v = p.some(x => x === 1); return [v === p ? 'self' : v, t] }
function xevery() { const t = [3, 1, 2]; const p = new Proxy(t, {}); const v = p.every(x => x > 0); return [v === p ? 'self' : v, t] }
function xfind() { const t = [3, 1, 2]; const p = new Proxy(t, {}); const v = p.find(x => x === 1); return [v === p ? 'self' : v, t] }
function xfindIndex() { const t = [3, 1, 2]; const p = new Proxy(t, {}); const v = p.findIndex(x => x === 1); return [v === p ? 'self' : v, t] }
function xat() { const t = [3, 1, 2]; const p = new Proxy(t, {}); const v = p.at(-1); return [v === p ? 'self' : v, t] }
function xat0() { const t = [3, 1, 2]; const p = new Proxy(t, {}); const v = p.at(0); return [v === p ? 'self' : v, t] }
function xconcat() { const t = [3, 1, 2]; const p = new Proxy(t, {}); const v = p.concat([7], 8); return [v === p ? 'self' : v, t] }
function xconcatr() { const t = [3, 1, 2]; const p = new Proxy(t, {}); const v = [0].concat(p); return [v === p ? 'self' : v, t] }
function xreverse() { const t = [3, 1, 2]; const p = new Proxy(t, {}); const v = p.reverse(); return [v === p ? 'self' : v, t] }
function xshift() { const t = [3, 1, 2]; const p = new Proxy(t, {}); const v = p.shift(); return [v === p ? 'self' : v, t] }
function xpush() { const t = [3, 1, 2]; const p = new Proxy(t, {}); const v = p.push(4, 5); return [v === p ? 'self' : v, t] }
function xpop() { const t = [3, 1, 2]; const p = new Proxy(t, {}); const v = p.pop(); return [v === p ? 'self' : v, t] }
function xsplice() { const t = [3, 1, 2]; const p = new Proxy(t, {}); const v = p.splice(1, 1); return [v === p ? 'self' : v, t] }
function xsplicei() { const t = [3, 1, 2]; const p = new Proxy(t, {}); const v = p.splice(0, 1, 'a', 'b'); return [v === p ? 'self' : v, t] }
function xsplice1() { const t = [3, 1, 2]; const p = new Proxy(t, {}); const v = p.splice(1); return [v === p ? 'self' : v, t] }
function xfill() { const t = [3, 1, 2]; const p = new Proxy(t, {}); const v = p.fill(0, 1); return [v === p ? 'self' : v, t] }
function xflat() { const t = [3, 1, 2]; const p = new Proxy(t, {}); const v = p.flat(); return [v === p ? 'self' : v, t] }
function xflatMap() { const t = [3, 1, 2]; const p = new Proxy(t, {}); const v = p.flatMap(x => [x, x]); return [v === p ? 'self' : v, t] }
function xkeys() { const t = [3, 1, 2]; const p = new Proxy(t, {}); const v = [...p.keys()]; return [v === p ? 'self' : v, t] }
function xvalues() { const t = [3, 1, 2]; const p = new Proxy(t, {}); const v = [...p.values()]; return [v === p ? 'self' : v, t] }
function xentries() { const t = [3, 1, 2]; const p = new Proxy(t, {}); const v = [...p.entries()]; return [v === p ? 'self' : v, t] }
function xstr() { const t = [3, 1, 2]; const p = new Proxy(t, {}); const v = String(p); return [v === p ? 'self' : v, t] }
function xtmpl() { const t = [3, 1, 2]; const p = new Proxy(t, {}); const v = `${p}`; return [v === p ? 'self' : v, t] }
function xspread() { const t = [3, 1, 2]; const p = new Proxy(t, {}); const v = [...p]; return [v === p ? 'self' : v, t] }
function xlength() { const t = [3, 1, 2]; const p = new Proxy(t, {}); const v = p.length; return [v === p ? 'self' : v, t] }
function xidx() { const t = [3, 1, 2]; const p = new Proxy(t, {}); const v = p[0]; return [v === p ? 'self' : v, t] }
function xjson() { const t = [3, 1, 2]; const p = new Proxy(t, {}); const v = JSON.stringify(p); return [v === p ? 'self' : v, t] }
function xisArray() { const t = [3, 1, 2]; const p = new Proxy(t, {}); const v = Array.isArray(p); return [v === p ? 'self' : v, t] }
function xfrom() { const t = [3, 1, 2]; const p = new Proxy(t, {}); const v = Array.from(p); return [v === p ? 'self' : v, t] }
function xokeys() { const t = [3, 1, 2]; const p = new Proxy(t, {}); const v = Object.keys(p); return [v === p ? 'self' : v, t] }
function xin() { const t = [3, 1, 2]; const p = new Proxy(t, {}); const v = 1 in p; return [v === p ? 'self' : v, t] }
function xchain() { const t = [3, 1, 2]; const p = new Proxy(t, {}); const v = p.filter(x => x > 1).map(x => x + 1).join('|'); return [v === p ? 'self' : v, t] }
function zg_slice() { const t = [3, 1, 2]; const p = new Proxy(t, { get(o, k, r) { return k === '0' ? 42 : Reflect.get(o, k, r) } }); const v = p.slice(1); return [v === p ? 'self' : v, t] }
function zf_slice() { const t = [3, 1, 2]; const p = new Proxy(t, { set() { return false }, deleteProperty() { return false }, defineProperty() { return false } }); try { const v = p.slice(1); return [v === p ? 'self' : v, t] } catch (e) { return [e.name, e.message, t] } }
function zn_slice() { const t = [3, 1, 2]; const p = new Proxy(new Proxy(t, {}), {}); const v = p.slice(1); return [v === p ? 'self' : v, t] }
function ze_slice() { const t = []; const p = new Proxy(t, {}); try { const v = p.slice(1); return [v === p ? 'self' : v, t] } catch (e) { return [e.name, e.message] } }
function zd_slice() { const t = id([3, 1, 2]); const p = id(new Proxy(t, {})); const f = q => { const p = q; const v = p.slice(1); return v === p ? 'self' : v }; return [f(p), f([5, 6]), t] }
function zg_map() { const t = [3, 1, 2]; const p = new Proxy(t, { get(o, k, r) { return k === '0' ? 42 : Reflect.get(o, k, r) } }); const v = p.map(x => x * 2); return [v === p ? 'self' : v, t] }
function zf_map() { const t = [3, 1, 2]; const p = new Proxy(t, { set() { return false }, deleteProperty() { return false }, defineProperty() { return false } }); try { const v = p.map(x => x * 2); return [v === p ? 'self' : v, t] } catch (e) { return [e.name, e.message, t] } }
function zn_map() { const t = [3, 1, 2]; const p = new Proxy(new Proxy(t, {}), {}); const v = p.map(x => x * 2); return [v === p ? 'self' : v, t] }
function ze_map() { const t = []; const p = new Proxy(t, {}); try { const v = p.map(x => x * 2); return [v === p ? 'self' : v, t] } catch (e) { return [e.name, e.message] } }
function zd_map() { const t = id([3, 1, 2]); const p = id(new Proxy(t, {})); const f = q => { const p = q; const v = p.map(x => x * 2); return v === p ? 'self' : v }; return [f(p), f([5, 6]), t] }
function zg_join() { const t = [3, 1, 2]; const p = new Proxy(t, { get(o, k, r) { return k === '0' ? 42 : Reflect.get(o, k, r) } }); const v = p.join('-'); return [v === p ? 'self' : v, t] }
function zh_join() { const t = [3, , 2]; const l = []; const p = new Proxy(t, LOG(l)); const v = p.join('-'); return [v === p ? 'self' : v, l, t.length] }
function zf_join() { const t = [3, 1, 2]; const p = new Proxy(t, { set() { return false }, deleteProperty() { return false }, defineProperty() { return false } }); try { const v = p.join('-'); return [v === p ? 'self' : v, t] } catch (e) { return [e.name, e.message, t] } }
function zn_join() { const t = [3, 1, 2]; const p = new Proxy(new Proxy(t, {}), {}); const v = p.join('-'); return [v === p ? 'self' : v, t] }
function ze_join() { const t = []; const p = new Proxy(t, {}); try { const v = p.join('-'); return [v === p ? 'self' : v, t] } catch (e) { return [e.name, e.message] } }
function zd_join() { const t = id([3, 1, 2]); const p = id(new Proxy(t, {})); const f = q => { const p = q; const v = p.join('-'); return v === p ? 'self' : v }; return [f(p), f([5, 6]), t] }
function zg_sort() { const t = [3, 1, 2]; const p = new Proxy(t, { get(o, k, r) { return k === '0' ? 42 : Reflect.get(o, k, r) } }); const v = p.sort(); return [v === p ? 'self' : v, t] }
function zf_sort() { const t = [3, 1, 2]; const p = new Proxy(t, { set() { return false }, deleteProperty() { return false }, defineProperty() { return false } }); try { const v = p.sort(); return [v === p ? 'self' : v, t] } catch (e) { return [e.name, e.message, t] } }
function zn_sort() { const t = [3, 1, 2]; const p = new Proxy(new Proxy(t, {}), {}); const v = p.sort(); return [v === p ? 'self' : v, t] }
function ze_sort() { const t = []; const p = new Proxy(t, {}); try { const v = p.sort(); return [v === p ? 'self' : v, t] } catch (e) { return [e.name, e.message] } }
function zd_sort() { const t = id([3, 1, 2]); const p = id(new Proxy(t, {})); const f = q => { const p = q; const v = p.sort(); return v === p ? 'self' : v }; return [f(p), f([5, 6]), t] }
function zg_includes() { const t = [3, 1, 2]; const p = new Proxy(t, { get(o, k, r) { return k === '0' ? 42 : Reflect.get(o, k, r) } }); const v = p.includes(2); return [v === p ? 'self' : v, t] }
function zh_includes() { const t = [3, , 2]; const l = []; const p = new Proxy(t, LOG(l)); const v = p.includes(2); return [v === p ? 'self' : v, l, t.length] }
function zf_includes() { const t = [3, 1, 2]; const p = new Proxy(t, { set() { return false }, deleteProperty() { return false }, defineProperty() { return false } }); try { const v = p.includes(2); return [v === p ? 'self' : v, t] } catch (e) { return [e.name, e.message, t] } }
function zn_includes() { const t = [3, 1, 2]; const p = new Proxy(new Proxy(t, {}), {}); const v = p.includes(2); return [v === p ? 'self' : v, t] }
function ze_includes() { const t = []; const p = new Proxy(t, {}); try { const v = p.includes(2); return [v === p ? 'self' : v, t] } catch (e) { return [e.name, e.message] } }
function zd_includes() { const t = id([3, 1, 2]); const p = id(new Proxy(t, {})); const f = q => { const p = q; const v = p.includes(2); return v === p ? 'self' : v }; return [f(p), f([5, 6]), t] }
function zg_reverse() { const t = [3, 1, 2]; const p = new Proxy(t, { get(o, k, r) { return k === '0' ? 42 : Reflect.get(o, k, r) } }); const v = p.reverse(); return [v === p ? 'self' : v, t] }
function zh_reverse() { const t = [3, , 2]; const l = []; const p = new Proxy(t, LOG(l)); const v = p.reverse(); return [v === p ? 'self' : v, l, t.length] }
function zf_reverse() { const t = [3, 1, 2]; const p = new Proxy(t, { set() { return false }, deleteProperty() { return false }, defineProperty() { return false } }); try { const v = p.reverse(); return [v === p ? 'self' : v, t] } catch (e) { return [e.name, e.message, t] } }
function zn_reverse() { const t = [3, 1, 2]; const p = new Proxy(new Proxy(t, {}), {}); const v = p.reverse(); return [v === p ? 'self' : v, t] }
function ze_reverse() { const t = []; const p = new Proxy(t, {}); try { const v = p.reverse(); return [v === p ? 'self' : v, t] } catch (e) { return [e.name, e.message] } }
function zd_reverse() { const t = id([3, 1, 2]); const p = id(new Proxy(t, {})); const f = q => { const p = q; const v = p.reverse(); return v === p ? 'self' : v }; return [f(p), f([5, 6]), t] }
function zg_shift() { const t = [3, 1, 2]; const p = new Proxy(t, { get(o, k, r) { return k === '0' ? 42 : Reflect.get(o, k, r) } }); const v = p.shift(); return [v === p ? 'self' : v, t] }
function zf_shift() { const t = [3, 1, 2]; const p = new Proxy(t, { set() { return false }, deleteProperty() { return false }, defineProperty() { return false } }); try { const v = p.shift(); return [v === p ? 'self' : v, t] } catch (e) { return [e.name, e.message, t] } }
function zn_shift() { const t = [3, 1, 2]; const p = new Proxy(new Proxy(t, {}), {}); const v = p.shift(); return [v === p ? 'self' : v, t] }
function ze_shift() { const t = []; const p = new Proxy(t, {}); try { const v = p.shift(); return [v === p ? 'self' : v, t] } catch (e) { return [e.name, e.message] } }
function zd_shift() { const t = id([3, 1, 2]); const p = id(new Proxy(t, {})); const f = q => { const p = q; const v = p.shift(); return v === p ? 'self' : v }; return [f(p), f([5, 6]), t] }
function zf_unshift() { const t = [3, 1, 2]; const p = new Proxy(t, { set() { return false }, deleteProperty() { return false }, defineProperty() { return false } }); try { const v = p.unshift(8, 9); return [v === p ? 'self' : v, t] } catch (e) { return [e.name, e.message, t] } }
function ze_unshift() { const t = []; const p = new Proxy(t, {}); try { const v = p.unshift(8, 9); return [v === p ? 'self' : v, t] } catch (e) { return [e.name, e.message] } }
function zg_splicei() { const t = [3, 1, 2]; const p = new Proxy(t, { get(o, k, r) { return k === '0' ? 42 : Reflect.get(o, k, r) } }); const v = p.splice(0, 1, 'a', 'b'); return [v === p ? 'self' : v, t] }
function zf_splicei() { const t = [3, 1, 2]; const p = new Proxy(t, { set() { return false }, deleteProperty() { return false }, defineProperty() { return false } }); try { const v = p.splice(0, 1, 'a', 'b'); return [v === p ? 'self' : v, t] } catch (e) { return [e.name, e.message, t] } }
function zn_splicei() { const t = [3, 1, 2]; const p = new Proxy(new Proxy(t, {}), {}); const v = p.splice(0, 1, 'a', 'b'); return [v === p ? 'self' : v, t] }
function ze_splicei() { const t = []; const p = new Proxy(t, {}); try { const v = p.splice(0, 1, 'a', 'b'); return [v === p ? 'self' : v, t] } catch (e) { return [e.name, e.message] } }
function zd_splicei() { const t = id([3, 1, 2]); const p = id(new Proxy(t, {})); const f = q => { const p = q; const v = p.splice(0, 1, 'a', 'b'); return v === p ? 'self' : v }; return [f(p), f([5, 6]), t] }
function zg_filter() { const t = [3, 1, 2]; const p = new Proxy(t, { get(o, k, r) { return k === '0' ? 42 : Reflect.get(o, k, r) } }); const v = p.filter(x => x > 1); return [v === p ? 'self' : v, t] }
function zf_filter() { const t = [3, 1, 2]; const p = new Proxy(t, { set() { return false }, deleteProperty() { return false }, defineProperty() { return false } }); try { const v = p.filter(x => x > 1); return [v === p ? 'self' : v, t] } catch (e) { return [e.name, e.message, t] } }
function zn_filter() { const t = [3, 1, 2]; const p = new Proxy(new Proxy(t, {}), {}); const v = p.filter(x => x > 1); return [v === p ? 'self' : v, t] }
function ze_filter() { const t = []; const p = new Proxy(t, {}); try { const v = p.filter(x => x > 1); return [v === p ? 'self' : v, t] } catch (e) { return [e.name, e.message] } }
function zd_filter() { const t = id([3, 1, 2]); const p = id(new Proxy(t, {})); const f = q => { const p = q; const v = p.filter(x => x > 1); return v === p ? 'self' : v }; return [f(p), f([5, 6]), t] }
function zg_indexOf() { const t = [3, 1, 2]; const p = new Proxy(t, { get(o, k, r) { return k === '0' ? 42 : Reflect.get(o, k, r) } }); const v = p.indexOf(2); return [v === p ? 'self' : v, t] }
function zf_indexOf() { const t = [3, 1, 2]; const p = new Proxy(t, { set() { return false }, deleteProperty() { return false }, defineProperty() { return false } }); try { const v = p.indexOf(2); return [v === p ? 'self' : v, t] } catch (e) { return [e.name, e.message, t] } }
function zn_indexOf() { const t = [3, 1, 2]; const p = new Proxy(new Proxy(t, {}), {}); const v = p.indexOf(2); return [v === p ? 'self' : v, t] }
function ze_indexOf() { const t = []; const p = new Proxy(t, {}); try { const v = p.indexOf(2); return [v === p ? 'self' : v, t] } catch (e) { return [e.name, e.message] } }
function zd_indexOf() { const t = id([3, 1, 2]); const p = id(new Proxy(t, {})); const f = q => { const p = q; const v = p.indexOf(2); return v === p ? 'self' : v }; return [f(p), f([5, 6]), t] }
function zg_concat() { const t = [3, 1, 2]; const p = new Proxy(t, { get(o, k, r) { return k === '0' ? 42 : Reflect.get(o, k, r) } }); const v = p.concat([7], 8); return [v === p ? 'self' : v, t] }
function zf_concat() { const t = [3, 1, 2]; const p = new Proxy(t, { set() { return false }, deleteProperty() { return false }, defineProperty() { return false } }); try { const v = p.concat([7], 8); return [v === p ? 'self' : v, t] } catch (e) { return [e.name, e.message, t] } }
function zn_concat() { const t = [3, 1, 2]; const p = new Proxy(new Proxy(t, {}), {}); const v = p.concat([7], 8); return [v === p ? 'self' : v, t] }
function ze_concat() { const t = []; const p = new Proxy(t, {}); try { const v = p.concat([7], 8); return [v === p ? 'self' : v, t] } catch (e) { return [e.name, e.message] } }
function zd_concat() { const t = id([3, 1, 2]); const p = id(new Proxy(t, {})); const f = q => { const p = q; const v = p.concat([7], 8); return v === p ? 'self' : v }; return [f(p), f([5, 6]), t] }
function zg_push() { const t = [3, 1, 2]; const p = new Proxy(t, { get(o, k, r) { return k === '0' ? 42 : Reflect.get(o, k, r) } }); const v = p.push(4, 5); return [v === p ? 'self' : v, t] }
function zh_push() { const t = [3, , 2]; const l = []; const p = new Proxy(t, LOG(l)); const v = p.push(4, 5); return [v === p ? 'self' : v, l, t.length] }
function zf_push() { const t = [3, 1, 2]; const p = new Proxy(t, { set() { return false }, deleteProperty() { return false }, defineProperty() { return false } }); try { const v = p.push(4, 5); return [v === p ? 'self' : v, t] } catch (e) { return [e.name, e.message, t] } }
function zn_push() { const t = [3, 1, 2]; const p = new Proxy(new Proxy(t, {}), {}); const v = p.push(4, 5); return [v === p ? 'self' : v, t] }
function ze_push() { const t = []; const p = new Proxy(t, {}); try { const v = p.push(4, 5); return [v === p ? 'self' : v, t] } catch (e) { return [e.name, e.message] } }
function zd_push() { const t = id([3, 1, 2]); const p = id(new Proxy(t, {})); const f = q => { const p = q; const v = p.push(4, 5); return v === p ? 'self' : v }; return [f(p), f([5, 6]), t] }
function zg_pop() { const t = [3, 1, 2]; const p = new Proxy(t, { get(o, k, r) { return k === '0' ? 42 : Reflect.get(o, k, r) } }); const v = p.pop(); return [v === p ? 'self' : v, t] }
function zf_pop() { const t = [3, 1, 2]; const p = new Proxy(t, { set() { return false }, deleteProperty() { return false }, defineProperty() { return false } }); try { const v = p.pop(); return [v === p ? 'self' : v, t] } catch (e) { return [e.name, e.message, t] } }
function zn_pop() { const t = [3, 1, 2]; const p = new Proxy(new Proxy(t, {}), {}); const v = p.pop(); return [v === p ? 'self' : v, t] }
function ze_pop() { const t = []; const p = new Proxy(t, {}); try { const v = p.pop(); return [v === p ? 'self' : v, t] } catch (e) { return [e.name, e.message] } }
function zd_pop() { const t = id([3, 1, 2]); const p = id(new Proxy(t, {})); const f = q => { const p = q; const v = p.pop(); return v === p ? 'self' : v }; return [f(p), f([5, 6]), t] }
function zg_reduce() { const t = [3, 1, 2]; const p = new Proxy(t, { get(o, k, r) { return k === '0' ? 42 : Reflect.get(o, k, r) } }); const v = p.reduce((a, b) => a + b); return [v === p ? 'self' : v, t] }
function zf_reduce() { const t = [3, 1, 2]; const p = new Proxy(t, { set() { return false }, deleteProperty() { return false }, defineProperty() { return false } }); try { const v = p.reduce((a, b) => a + b); return [v === p ? 'self' : v, t] } catch (e) { return [e.name, e.message, t] } }
function zn_reduce() { const t = [3, 1, 2]; const p = new Proxy(new Proxy(t, {}), {}); const v = p.reduce((a, b) => a + b); return [v === p ? 'self' : v, t] }
function ze_reduce() { const t = []; const p = new Proxy(t, {}); try { const v = p.reduce((a, b) => a + b); return [v === p ? 'self' : v, t] } catch (e) { return [e.name, e.message] } }
function zd_reduce() { const t = id([3, 1, 2]); const p = id(new Proxy(t, {})); const f = q => { const p = q; const v = p.reduce((a, b) => a + b); return v === p ? 'self' : v }; return [f(p), f([5, 6]), t] }
function zg_fill() { const t = [3, 1, 2]; const p = new Proxy(t, { get(o, k, r) { return k === '0' ? 42 : Reflect.get(o, k, r) } }); const v = p.fill(0, 1); return [v === p ? 'self' : v, t] }
function zh_fill() { const t = [3, , 2]; const l = []; const p = new Proxy(t, LOG(l)); const v = p.fill(0, 1); return [v === p ? 'self' : v, l, t.length] }
function zf_fill() { const t = [3, 1, 2]; const p = new Proxy(t, { set() { return false }, deleteProperty() { return false }, defineProperty() { return false } }); try { const v = p.fill(0, 1); return [v === p ? 'self' : v, t] } catch (e) { return [e.name, e.message, t] } }
function zn_fill() { const t = [3, 1, 2]; const p = new Proxy(new Proxy(t, {}), {}); const v = p.fill(0, 1); return [v === p ? 'self' : v, t] }
function ze_fill() { const t = []; const p = new Proxy(t, {}); try { const v = p.fill(0, 1); return [v === p ? 'self' : v, t] } catch (e) { return [e.name, e.message] } }
function zd_fill() { const t = id([3, 1, 2]); const p = id(new Proxy(t, {})); const f = q => { const p = q; const v = p.fill(0, 1); return v === p ? 'self' : v }; return [f(p), f([5, 6]), t] }
function zr_revoked() { const { proxy: p, revoke } = Proxy.revocable([1], {}); revoke(); try { return p.slice() } catch (e) { return [e.name, e.message] } }
function zo_mutate() { const t = [1, 2, 3]; const p = new Proxy(t, {}); return [p.map((x, i) => { if (i === 0) t.push(9); return x }), t] }
function zo_nested() { const p = new Proxy([[1, 2], [3]], {}); return [p.flat(), p.map(x => x.length), p.concat([4]).length] }
function zo_str() { const p = new Proxy('a,b'.split(','), {}); return p.map(x => x.toUpperCase()).join('') }
function zo_loop() { const out = []; for (let i = 0; i < 3; i++) { const p = new Proxy([i, i + 1], {}); out.push(p.map(x => x * i).join('+')) } return out }
function zo_neg() { const p = new Proxy([1, 2, 3], { get(t, k, r) { const n = Number(k); return typeof k === 'string' && n < 0 ? t[t.length + n] : Reflect.get(t, k, r) } }); return [p[-1], p.slice(1), p.join('')] }
function zo_val() { const p = new Proxy([], { set(t, k, v) { if (k !== 'length' && typeof v !== 'number') throw new TypeError('num'); t[k] = v; return true } }); p.push(1); try { p.push('a') } catch (e) { return [e.message, p.length, p.slice()] } }
function zo_sortundef() { const p = new Proxy([3, undefined, 1], {}); p.sort(); return [p[0], p[1], p[2] === undefined] }
function js(n, f) { try { const v = f(); return n + ' ' + (v === undefined ? 'undefined' : JSON.stringify(v)); } catch (e) { return n + ' THROW ' + e.name + ': ' + e.message; } }
export function probe() { return [js('xslice', xslice), js('xslice2', xslice2), js('xslice0', xslice0), js('xmap', xmap), js('xmapidx', xmapidx), js('xfilter', xfilter), js('xjoin', xjoin), js('xjoin0', xjoin0), js('xsort', xsort), js('xsortc', xsortc), js('xsortr', xsortr), js('xincludes', xincludes), js('xincludesn', xincludesn), js('xincludesf', xincludesf), js('xindexOf', xindexOf), js('xindexOff', xindexOff), js('xreduce', xreduce), js('xreducei', xreducei), js('xsome', xsome), js('xevery', xevery), js('xfind', xfind), js('xfindIndex', xfindIndex), js('xat', xat), js('xat0', xat0), js('xconcat', xconcat), js('xconcatr', xconcatr), js('xreverse', xreverse), js('xshift', xshift), js('xpush', xpush), js('xpop', xpop), js('xsplice', xsplice), js('xsplicei', xsplicei), js('xsplice1', xsplice1), js('xfill', xfill), js('xflat', xflat), js('xflatMap', xflatMap), js('xkeys', xkeys), js('xvalues', xvalues), js('xentries', xentries), js('xstr', xstr), js('xtmpl', xtmpl), js('xspread', xspread), js('xlength', xlength), js('xidx', xidx), js('xjson', xjson), js('xisArray', xisArray), js('xfrom', xfrom), js('xokeys', xokeys), js('xin', xin), js('xchain', xchain), js('zg_slice', zg_slice), js('zf_slice', zf_slice), js('zn_slice', zn_slice), js('ze_slice', ze_slice), js('zd_slice', zd_slice), js('zg_map', zg_map), js('zf_map', zf_map), js('zn_map', zn_map), js('ze_map', ze_map), js('zd_map', zd_map), js('zg_join', zg_join), js('zh_join', zh_join), js('zf_join', zf_join), js('zn_join', zn_join), js('ze_join', ze_join), js('zd_join', zd_join), js('zg_sort', zg_sort), js('zf_sort', zf_sort), js('zn_sort', zn_sort), js('ze_sort', ze_sort), js('zd_sort', zd_sort), js('zg_includes', zg_includes), js('zh_includes', zh_includes), js('zf_includes', zf_includes), js('zn_includes', zn_includes), js('ze_includes', ze_includes), js('zd_includes', zd_includes), js('zg_reverse', zg_reverse), js('zh_reverse', zh_reverse), js('zf_reverse', zf_reverse), js('zn_reverse', zn_reverse), js('ze_reverse', ze_reverse), js('zd_reverse', zd_reverse), js('zg_shift', zg_shift), js('zf_shift', zf_shift), js('zn_shift', zn_shift), js('ze_shift', ze_shift), js('zd_shift', zd_shift), js('zf_unshift', zf_unshift), js('ze_unshift', ze_unshift), js('zg_splicei', zg_splicei), js('zf_splicei', zf_splicei), js('zn_splicei', zn_splicei), js('ze_splicei', ze_splicei), js('zd_splicei', zd_splicei), js('zg_filter', zg_filter), js('zf_filter', zf_filter), js('zn_filter', zn_filter), js('ze_filter', ze_filter), js('zd_filter', zd_filter), js('zg_indexOf', zg_indexOf), js('zf_indexOf', zf_indexOf), js('zn_indexOf', zn_indexOf), js('ze_indexOf', ze_indexOf), js('zd_indexOf', zd_indexOf), js('zg_concat', zg_concat), js('zf_concat', zf_concat), js('zn_concat', zn_concat), js('ze_concat', ze_concat), js('zd_concat', zd_concat), js('zg_push', zg_push), js('zh_push', zh_push), js('zf_push', zf_push), js('zn_push', zn_push), js('ze_push', ze_push), js('zd_push', zd_push), js('zg_pop', zg_pop), js('zf_pop', zf_pop), js('zn_pop', zn_pop), js('ze_pop', ze_pop), js('zd_pop', zd_pop), js('zg_reduce', zg_reduce), js('zf_reduce', zf_reduce), js('zn_reduce', zn_reduce), js('ze_reduce', ze_reduce), js('zd_reduce', zd_reduce), js('zg_fill', zg_fill), js('zh_fill', zh_fill), js('zf_fill', zf_fill), js('zn_fill', zn_fill), js('ze_fill', ze_fill), js('zd_fill', zd_fill), js('zr_revoked', zr_revoked), js('zo_mutate', zo_mutate), js('zo_nested', zo_nested), js('zo_str', zo_str), js('zo_loop', zo_loop), js('zo_neg', zo_neg), js('zo_val', zo_val), js('zo_sortundef', zo_sortundef)].join('\n'); }
