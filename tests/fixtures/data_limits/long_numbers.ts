// A text of digits, of any length and in any script, wherever a number or an index is read from one.
const OPS: [string, (k: any) => unknown][] = [
  ['parseInt', (k) => parseInt(k, 10)],
  ['parseInt, no radix', (k) => parseInt(k)],
  ['parseInt, negative', (k) => Number.parseInt('-' + k)],
  ['parseInt, zeros first', (k) => parseInt('0'.repeat(5000) + '12' + k.slice(0, 1))],
  ['parseInt, radix 16', (k) => parseInt(k, 16) + 1],
  ['parseFloat', (k) => parseFloat(k)],
  ['Number', (k) => Number(k)],
  ['a loose comparison', (k) => k == 5 || BigInt(12) < k],
  ['an element', (k) => [1, 2][k]],
  ['a code unit', (k) => 'abc'[k]],
  ['in', (k) => k in [1]],
  ['hasOwn of an array', (k) => Object.hasOwn([1], k)],
  ['hasOwn of a string', (k) => Object.hasOwn('abc', k)],
  ['Reflect', (k) => [Reflect.get([1], k), Reflect.has([1], k)].join()],
  ['a descriptor', (k) => Object.getOwnPropertyDescriptor([1], k)],
  ['a match', (k) => /a/.exec('a')![k]],
  ['a pattern', (k) => { const { [k]: v } = [1] as any; return v; }],
  ['a proxy', (k) => new Proxy([1], {})[k]],
  ['arguments', (k) => (function (_a: any) { return arguments[k]; })(1)],
  ['a Uint8Array', (k) => (new Uint8Array(2) as any)[k]],
  ['a Buffer', (k) => (Buffer.from('ab') as any)[k]],
  ['keys in order', (k) => Object.keys({ b: 1, [k]: 2, 7: 3, 4294967295: 4, 4294967294: 5 }).map((n) => n.slice(0, 12)).join()],
  ['keys of JSON', (k) => JSON.stringify(JSON.parse(`{"b":1,"${k}":2,"7":3}`)).length],
  ['keys of a loop', (k) => { let s = ''; for (const n in { b: 1, [k]: 2, 3: 1 }) s += n.length + ','; return s; }],
  ['a write on an array', (k) => {
    const a: any = [1];
    a[k] = 5;
    a[k] += 1;
    let seen = 0;
    for (const n in a) seen += n.length;
    return [a[k], a.length, seen, Object.keys(a).length, k in a, Object.hasOwn(a, k), JSON.stringify(a)].join();
  }],
  ['a write on a frozen array', (k) => { const a: any = Object.freeze([1]); a[k] = 5; return a.length; }],
  ['a port', (k) => new URL('http://h:' + k + '/').href],
  ['a port set', (k) => { const u = new URL('http://h/'); u.port = k; return u.href; }],
  ['a host', (k) => new URL('http://' + k + '/').host],
  ['a host in hex', (k) => new URL('http://0x' + k + '/').host],
  ['a host in octal', (k) => new URL('http://0' + k + '/').host],
];
const KEYS = ['9'.repeat(5000), '1'.repeat(4301), '9'.repeat(20), '90071992547409930', '²', '٣', '1²'];
const BIG = 10n ** 5000n;

export function probe(): string {
  const out: string[] = [];
  const run = (name: string, f: () => unknown) => {
    try {
      const value = f();
      out.push(`${name}: ${typeof value} ${String(value).slice(0, 60)}`);
    } catch (e: any) {
      out.push(`${name}: ${e.name}: ${e.message.slice(0, 60)}`);
    }
  };
  for (const [name, op] of OPS) for (const key of KEYS) run(`${name} ${key.slice(0, 3)} ${key.length}`, () => op(key));
  run('a BigInt key', () => Object.keys({ [BIG as any]: 1 })[0].length);
  run('a BigInt element', () => [([1] as any)[BIG], ([1, 2] as any)[1n], ('abc' as any)[BIG], (BIG as any) in [1]].join());
  run('a BigInt of a typed array', () => [(new Uint8Array(2) as any)[BIG], (new Uint8Array(2) as any)[1n], (new Uint8Array(2) as any)[-1n]].join());
  return out.join('\n');
}
