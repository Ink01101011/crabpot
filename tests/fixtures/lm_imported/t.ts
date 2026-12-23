import dflt, { o, k, t, c, never, reset, swap, swapKey, now, log } from './st.ts';
import * as st from './st.ts';

const keyed: any = {
  get k() { swapKey(1); return 0; },
  set k(v: any) { log.push('k' + v); },
  set j(v: any) { log.push('j' + v); },
};

const programs: { [name: string]: (first: any) => any } = {
  add: () => { o[swap()] += 2; },
  value: () => (o[swap()] -= 2),
  loop: () => { for (let i = 0; i < 3; i++) o[swap()] += i; },
  or: () => { o[swap()] ||= 2; },
  and: () => (o[swap()] &&= 2),
  getter: () => { swap(); o.g &&= 6; },
  namespace: () => { st.o[st.swap()] += 1; },
  namespaceGetter: () => { swap(); return (st.o.g &&= 4); },
  defaulted: () => { const was = dflt; dflt[swap()] += 1; return was; },
  element: () => { const was = t; t[(swap(), 0)] += 1; return was; },
  key: () => { keyed[k] ||= 9; },
  keyValue: () => (keyed[st.k] ||= 9),
  closure: () => { const f = () => { o[swap()] += 1; }; f(); f(); },
  parameter: () => { const f = (o: any) => { o[swap()] += 1; return o; }; return f({ k: 4 }); },
  block: () => {
    const seen: any[] = [];
    { let o: any = { k: 9 }; const s = () => { o = { k: 20 }; return 'k'; }; const was = o; o[s()] += 1; seen.push(was, o); }
    { o[swap()] += 1; }
    return seen;
  },
  constant: () => { c[swap()] += 1; c.k &&= 7; return c; },
  neverAssigned: () => { never[swap()] += 1; never.k &&= 7; return never; },
};

export function probe(): string {
  const lines: string[] = [];
  for (const name of Object.keys(programs)) {
    const first = reset();
    const answer = programs[name](first);
    lines.push(name + ' ' + JSON.stringify([answer === undefined ? null : answer, first, now()]));
  }
  return lines.join('\n');
}
