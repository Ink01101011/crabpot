const t = (f) => { try { return String(f()); } catch (e) { return e.constructor.name + ': ' + e.message; } };
const j = (v) => JSON.stringify(v);
export function probe() {
  function createTransparentProxy(getter) {
    let target;
    return new Proxy({}, {
      get(_, prop, receiver) { target ??= getter(); return Reflect.get(target, prop, receiver); },
      set(_, prop, value, receiver) { target ??= getter(); return Reflect.set(target, prop, value, receiver); },
      has(_, prop) { target ??= getter(); return Reflect.has(target, prop); },
    });
  }
  let made = 0;
  const p = createTransparentProxy(() => { made++; return { a: 1 }; });
  const r = [made, p.a, made, 'a' in p, 'z' in p];
  p.b = 2;
  r.push(p.b, j(p), j(Object.keys(p)));
  return r.join('|');
}
