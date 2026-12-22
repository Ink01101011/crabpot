function two(a: any, b: any): string { return String(a) + String(b); }
function self(this: any, a: any): string { return String(this.tag) + String(a); }
const o: any = { two, self, tag: 't', n: null };
export function probe(): string {
  const out: string[] = [];
  const xs = [1, 2, 3];
  out.push(o.two(...xs));
  out.push(o['two'](...[7]));
  out.push(o.self(...xs));
  out.push(o.self());
  let ran = 0;
  try { o.n.m((ran = 1)); } catch (e) { out.push('E' + ran + ':' + (e as Error).message); }
  const k = 'two';
  out.push(o[k](5));
  out.push(o[k](5, 6, 7));
  return out.join('|');
}
