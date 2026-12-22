const t = (f) => { try { return String(f()); } catch (e) { return e.constructor.name + ': ' + e.message; } };
const j = (v) => JSON.stringify(v);
class Coded extends Error { constructor(m) { super(m); this.code = 5; } }
class Msg extends Error { message = 'field'; }
export function probe() {
  const c = new Coded('c'); Object.defineProperty(c, 'z', { value: 1 });
  const m = new Msg('x'); Object.defineProperty(m, 'z', { value: 1 });
  return [j(c), j(Object.keys(c)), j(Object.getOwnPropertyNames(c)), j(m), j(Object.keys(m)), j({ ...c }), j(Object.assign({}, c))].join('|');
}
