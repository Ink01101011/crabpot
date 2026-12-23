// J105-LM8b: the answers of `maker.ts`'s objects and BigInts, used in a loop and out of one.
import { bigints, objects } from './maker.js';

export function used(o: any): string {
  let r = ''; const c = new Set(['q']);
  for (let i = 0; i < 2; i++) {
    r += o.has('q') ? 'T' : 'F'; if (!o.has('q')) r += 'n'; r += o.includes('q') ? 'T' : 'F'; while (o.includes('q')) { r += 'w'; break; }
    r += o.split(',').length + 1; r += '|'; for (const p of o.split(',')) { r += p + '.'; } r += o.toFixed(2) + 1; r += o.toString(16) + 1;
    for (const k of o.keys()) r += k + '-'; for (const k of o.values()) r += k + '-'; for (const k of o.entries()) r += k + '-';
    r += o.delete('q') ? 'T' : 'F'; r += (o.has('q') || 'z') + '' + (o.has('q') && 'z') + (o.has('q') == 0); r += c.has('q') ? 'T' : 'F';
  }
  r += o.has('q') + 1; r += o.split(',').length; r += (o.delete('q') || 'y'); r += o.includes('q') ? 1 : 2;
  return r;
}

export function mixed(o: any): string {
  let r = ''; const b: any = o; const a: any = o; let s: any = a;
  for (let i = 0; i < 2; i++) { r += (a & b) + '|' + (a | b) + '^' + (a ^ b) + '<' + (a << b) + '>' + (a >> b) + '~' + ~a + '-' + (-a) + '_' + (a - b); r += typeof (a & b); r += (a - b) ? 'T' : 'F'; r += (a & b) == 7; s = s + (a & b); }
  return r + s + typeof s;
}

// The sum reads its left side before the call on the right writes it.
export function order(o: any): string {
  let c: any = 1;
  const s = { split: (_x: string): any => { c = 100; return [1, 2]; } };
  const big = (): any => { c = 1000; return o; };
  let r = '';
  for (let i = 0; i < 2; i++) {
    c = c + (s as any).split(',').length;
    r += c + ',';
    c = 1;
    c += (big() as any) - 1;
    r += c + ';';
    r += (o.a - o.b > 0) + '' + (o.a - o.b < 5) + (o.a - o.b >= 4) + (o.a - o.b <= 3);
  }
  return r;
}

const SEEN = new Set(['a', 'b']);
export function sets(): string {
  const mine = new Set([1, 2]);
  const again = mine;
  let r = '';
  for (let i = 0; i < 3; i++) {
    r += SEEN.has('a') ? 'T' : 'F';
    r += again.has(i) ? 'T' : 'F';
    mine.add(0);
    r += mine.has(i) + 1;
  }
  return r;
}

export function probe(): string {
  const lines: string[] = [];
  for (const o of objects()) lines.push(used(o));
  for (const b of bigints()) lines.push(mixed(b));
  lines.push(order({ valueOf: () => 7, a: 9, b: 5 }), order({ valueOf: () => '8', a: 0.5, b: 'x' }), sets());
  return lines.join('\n');
}
