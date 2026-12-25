const t = (f) => { try { const r = f(); return r instanceof Error ? r.name + '/' + r.message + '/' + (r.constructor === Error) : String(r); } catch (e) { return '!' + e.name + ': ' + e.message; } };
const E = Error, RA = Reflect.apply;
const pick = (R) => R.apply(Error, null, ['p']);
class MyError extends Error { constructor(m) { super(m); this.name = 'My'; } }
export function probe() { const out = []; for (const X of [Error, TypeError, SyntaxError, URIError, EvalError, ReferenceError]) out.push(t(() => Reflect.apply(X, {}, ['l'])));
 return out.concat([
 t(() => Reflect.apply(E, undefined, ['m'])),
 t(() => RA(Error, null, ['a'])),
 t(() => pick(Reflect)),
 t(() => Reflect.apply(Error, undefined, { length: 1, 0: 'al' })),
 t(() => Reflect.apply(Error, undefined, [undefined])),
 t(() => Reflect.apply(Error, undefined, [5])),
 t(() => Reflect.apply(Error, undefined, 5)),
 t(() => Reflect.apply(MyError, undefined, ['m'])),
 t(() => { const e = Reflect.apply(Error, null, ['q']), f = Reflect.apply(Error, null, ['q']); f.message = 'z'; return e.message + f.message + (e === f); }),
 ]).join('|'); }
