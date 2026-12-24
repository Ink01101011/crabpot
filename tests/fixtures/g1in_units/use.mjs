const T = {
  param: (l) => { const g = (f) => f(1); return g(l.C); },
  direct: (l) => { const K = l.C; return K(1); },
  err: (l) => { const K = l.E; return K('m'); },
  fn: (l) => { const K = l.f; return K(1); },
  made: (l) => { const K = l.C; return new K(3).x; },
  loop: (l) => { const r = []; for (const K of [l.f, l.C]) { try { r.push(K(2)); } catch (e) { r.push(e.message); } } return r.join(); },
  write: (l) => { let K = l.C; return K((K = l.f, 1)); },
  args: (l) => { const seen = []; const K = l.C; try { K(seen.push(1), seen.push(2)); } catch (e) { return e.name + seen.join(); } },
  back: (l) => { const g = (x) => 'g' + x; return l.run(g, 4); },
  el: (l) => { const xs = [l.C]; return xs[0](1); },
  map: (l) => [1].map(l.C),
};
export const answers = (l) => Object.keys(T).map((n) => { try { return n + '=' + String(T[n](l)); } catch (e) { return n + '=!' + e.name + ': ' + e.message; } }).join('\n');
