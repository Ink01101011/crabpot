const T: any = {
  param: (l: any) => { const g = (f: any) => f(1); return g(l.C); },
  anylocal: (l: any) => { const K: any = l.C; return K(1); },
  typed: (l: any) => { const g = (f: (x: number) => any) => f(1); return g(l.C); },
  fn: (l: any) => { const K = l.f; return K(1); },
};
export const answers = (l: any): string => Object.keys(T).map((n) => { try { return n + '=' + String(T[n](l)); } catch (e: any) { return n + '=!' + e.name + ': ' + e.message; } }).join('\n');
