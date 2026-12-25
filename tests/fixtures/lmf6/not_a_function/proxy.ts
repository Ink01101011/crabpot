// A Proxy of a function is a function: it runs with every argument of the call.
export function probe(): string {
  const f: any = (...a: any[]) => a.join('|') + '!';
  const o: any = { toString: new Proxy(f, {}), hasOwnProperty: new Proxy(f, {}), set: new Proxy(f, {}), a: 1 };
  const p = o;
  const r = p.toString(16);
  return JSON.stringify([r, r == '16!', o.hasOwnProperty('a') + 1, p.set('k'), (255).toString(16)]);
}
