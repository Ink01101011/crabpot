// J105-G1K: `l` has no type, so nothing read out of it has one: a local that holds it may hold a class.
const T: any = {
  local: (l: any) => { const K = l.C; return K(1); },
  err: (l: any) => { const K = l.E; return K('m'); },
  fn: (l: any) => { const K = l.f; return K(1); },
  made: (l: any) => { const K = l.C; return new K(3).x; },
  twice: (l: any) => { let K = l.C; K = l.f; const r = K(1); K = l.C; return r + K(2); },
  parts: (l: any) => { const { C: K, f } = l; return f(1) + K(1); },
  assigned: (l: any) => { let K: (x: number) => any; ({ C: K } = l); return K(1); },
  list: (l: any) => { const [f, K] = [l.f, l.C]; return f(1) + K(1); },
  parameter: (l: any) => { const g = ({ C: K }: any) => K(1); return g(l); },
  either: (l: any) => { const K = l.zz ? l.f : l.C; return K(1); },
  captured: (l: any) => { const K = l.C; const go = () => K(1); return go(); },
  loop: (l: any) => { const r: string[] = []; for (const K of [l.f, l.C]) { try { r.push(K(2)); } catch (e: any) { r.push(e.message); } } return r.join(); },
  blocks: (l: any) => { const r: string[] = []; { const K = l.f; r.push(K(1)); } { const K = l.C; try { r.push(K(1)); } catch (e: any) { r.push(e.name); } } { const K = (x: number) => 'own' + x; r.push(K(1)); } return r.join(); },
  computed: (l: any) => { const n: string = ['C'][0]; const K = l[n]; return K(1); },
  put: (l: any) => { const o = { K: l.C, g: l.f }; const g = o.g; const K = o.K; return g(1) + K(1); },
  answer: (l: any) => { const o: any = { pick: () => l.C }; const K = o.pick(); return K(1); },
  map: (l: any) => { const m = new Map<string, any>(); m.set('K', l.C); const K = m.get('K'); return K(1); },
  args: (l: any) => { const seen: number[] = []; const K = l.C; try { K(seen.push(1), seen.push(2)); } catch (e: any) { return e.name + seen.join(); } return 'none'; },
  back: (l: any) => { const run = l.run; return run((x: number) => 'g' + x, 4); },
};
export const answers = (l: any): string => Object.keys(T).map((n) => { try { return n + '=' + String(T[n](l)); } catch (e: any) { return n + '=!' + e.name + ': ' + e.message; } }).join('\n');
