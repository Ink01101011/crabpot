class R { find(id: any) { return id; } }
export class S extends R { }
export class T extends R { find(id: any) { return 'T' + super.find(id); } }
class Own { find: any; constructor() { this.find = (x: any) => ['own', x]; } }
class Get { get find() { return (x: any) => ['get', x]; } }
export function g(r: any, id: any) { return r.find(id); }
export function two(r: any, id: any) { let n = 0; for (const x of [r, r]) { id = id + 1; if (x.find(id) === id) n++; } return n; }
export function re(r: any) { let id: any = 1; const f = () => { id = 2; return r; }; return f().find(id); }
export function sh(find: any, r: any) { const R = r; return R.find(find); }
export function probe(): string { const a: any = new S(); const late: any = new R(); late.find = (x: any) => 'late' + x;
  return JSON.stringify([g(a, 1), g(new T(), 2), g(new Own(), 3), g(new Get(), 4), g(late, 5), two(a, 1), re(a), sh('q', a), a.find(a.find(a.find(7))), a?.find(8), a['find'](9)]); }
