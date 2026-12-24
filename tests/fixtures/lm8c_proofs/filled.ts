// J105-LMR6 M1: a Set filled and then passed on is still a Set; an object of the program's own that is
// "filled" the same way is not one.
const own = (): any => ({
  add(x: any) { return 1; },
  set(k: any, v: any) { return 1; },
  has(x: any) { return 'yes'; },
});
const read = (s: any): any => [s.has(1) === true, s.has(1) ? 'T' : 'F'];

function filled(n: any): any { const s = new Set<any>(); s.add(n); const had = s.has(1); return [had === true, had, read(s)]; }
function chosen(c: any): any { const s: any = c ? new Set([1]) : own(); s.add(1); return [s.has(1) === true, s.has(1) + '', read(s)]; }
function param(s: any): any { s.add(1); return [s.has(1) === true, s.has(1) + '']; }
function builtin(Set: any): any { const s: any = new Set(); s.add(1); return [s.has(1) === true, s.has(1) + '']; }
function again(n: number): any { const s: any = n ? new Set([n]) : own(); s.add(1); return n ? [s.has(1) + '', again(n - 1)] : s.has(1) + ''; }

export function probe(): string {
  const out: any[] = [filled(1), filled('1'), chosen(1), chosen(0), param(own()), param(new Set()), again(2)];
  out.push(builtin(function () { return own(); }));
  for (const s of [new Set([1]), own()] as any[]) { s.add(1); out.push([s.has(1) === true, s.has(1) + '']); }
  for (const m of [new Map([[1, 2]]), own()] as any[]) { m.set(1, 3); out.push([m.has(1) === true, m.has(1) + '']); }
  { const s: any = new Set(); s.add(1); out.push(s.has(1) + ''); }
  { const s: any = own(); s.add(1); out.push(s.has(1) + ''); }
  const weak = new WeakSet<any>(); const key = {}; weak.add(key); out.push([weak.has(key), weak.has({}), read(weak)]);
  // LMR6 group 1: what `BigInt` answers has no method of the program's own.
  for (const x of ['12', 7, true, { valueOf: () => 9 }, '0x10'] as any[]) out.push(BigInt(x).toString() + '!', typeof BigInt(x));
  for (const x of [null, 1.5, 'q'] as any[]) { try { out.push(BigInt(x).toString()); } catch (e) { out.push((e as Error).name); } }
  const shadowed = (BigInt: any): any => BigInt('1').toString() + 1;
  out.push(shadowed((x: any) => ({ toString: () => 'mine' })));
  return JSON.stringify(out);
}
