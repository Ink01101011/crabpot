// numbers and strings of a program whose objects use the same names as data or as functions
const theme = { fill: (c: string) => 'f' + c, at: 3, search: 'q', normalize: true };
export function pad(s: any) { return s.padStart(3, '0'); } export function idx(s: any, x: any) { return s.indexOf(x) + 1; } export function lo(s: any) { return s.toLowerCase() + '!'; }
const codec = { indexOf: (x: any) => 41, toLowerCase: () => 'low', padStart(n: number, c: string) { return c + n; }, join: () => 'J', reverse() { return this; }, pop: () => undefined, some: (f: any) => f(1), reduce: (f: any, z: any) => f(z, 1), forEach(f: any) { f('only'); } };
export function all(o: any) { const out: any[] = []; o.forEach((x: any) => { out.push(x); }); return [o.join('-'), o.some((x: any) => x === 1), o.reduce((a: any, b: any) => a + b, 10), o.reverse() === o, o.pop() === undefined ? 'u' : 'p', out]; }
export function probe(): string { return JSON.stringify([theme.fill('x'), theme.at, pad(7 + ''), pad(codec), idx('abc', 'b'), idx([1, 2], 2), idx(codec, 0), lo('AB'), lo(codec), all(codec), all([1, 2, 3]), [3, 4].indexOf(4), 'zz'.indexOf('z')]); }
