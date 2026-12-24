// many instances: a loop's binding, a recursion, a shadowing parameter, a dead zone, a second reader
const out: any[] = [];
function rec(d: number): any { let t = 0; [1, 2].forEach((x) => (t += x * d)); if (d > 0) { const r = rec(d - 1); [1].forEach((x) => (t += x)); return [t, r]; } return [t]; }
export function g(t: any, xs: any[]) { xs.forEach((x) => (t = [t, x])); return t; }
export function dead(): any { try { [1].forEach((x) => (late = x)); let late: any = 0; return late; } catch (e: any) { return e.name + ':' + e.message; } }
export function probe(): string {
  const gs: any[] = []; let i = 0;
  while (i < 3) { let acc = i; const add = (x: any) => { [x].forEach((y) => (acc += y)); return acc; }; gs.push(add); i++; }
  const sf = (i: any) => { [5].forEach((x) => (i = x)); return i; }; const shadow = sf(9);
  const get = () => tot; let tot = 0; [1, 2, 3].forEach((x) => (tot += x)); const see = get();
  const str = [1, 2].map((String) => (tot = String)); let und: any = 1; [undefined].forEach((undefined_) => (und = undefined_));
  out.push(gs.map((f) => f(1)), gs.map((f) => f(1)), shadow, see, str, und === undefined, i);
  const m = new Map([['a', 1], ['b', 2]]); let ks = ''; m.forEach((v, k) => (ks += k + v)); const st = new Set([1, 2]); let ss = 0; st.forEach((v) => (ss += v));
  const back = [1, 2, 3].map((x) => (tot = x) === 2 ? 'two' : x); let str2 = 'x'; const q = [1].map(() => (str2 += 'y') + str2)[0];
  return JSON.stringify([out, rec(2), g(0, [1, 2]), dead(), ks, ss, back, tot, q, [1, 2, 3].findIndex((x) => (tot = x) > 1), tot]);
}
