// J105-PT4: counted loops over bytes and code units (tests/proven_loops.rs). `probe()` and `fuzz(n)` are run by
// Node v26.13.0 (int_loops.node.txt) and by the compiled module.

const LIMIT = 3;

export function sumBytes(b: Uint8Array): number {
  let n = 0;
  for (let i = 0; i < b.length; i++) n += b[i]!;
  return n;
}

export function hashBytes(b: Uint8Array, seed: number): number {
  let h = seed;
  for (let i = 0; i < b.length; i++) {
    h = (h * 31 + (b[i] as number)) % 65521;
  }
  return h;
}

export function fnv(b: Buffer): number {
  let h = 5381;
  for (let i = 0; i < b.length; i += 1) {
    const c = b[i]!;
    h = ((h << 1) ^ c) & 0x3fffffff;
  }
  return h;
}

export function crc(b: Uint8Array): number {
  let h = -1;
  for (let i = 0; i < b.length; i++) h = (h ^ b[i]!) | 0;
  return ~h;
}

export function wrap32(b: Uint8Array): number {
  let h = 0;
  for (let i = 0; i < b.length; i++) h = (h * 31 + b[i]!) >>> 0;
  return h;
}

export function signed(b: Uint8Array): number {
  let n = 0;
  for (let i = 0; i < b.length; i++) {
    const v = b[i]! > 127 ? b[i]! - 256 : b[i]!;
    n -= v;
    if (!v || v === -1) continue;
    n++;
  }
  return n;
}

// The product may be -0 and the remainder has the dividend's sign: the general loop.
export function minus(b: Uint8Array): unknown[] {
  let z = 0;
  let r = 0;
  for (let i = 0; i < b.length; i++) {
    z = b[i]! * (b[i]! - 300);
    r = (b[i]! - 200) % 7;
  }
  return [Object.is(z, -0), Object.is(r, -0), z, r];
}

export function startsWith(head: Uint8Array, magic: Uint8Array): boolean {
  if (head.length < magic.length) return false;
  for (let i = 0; i < magic.length; i += 1) if (head[i] !== magic[i]) return false;
  return true;
}

// No length test before the loop: a read past the end is `undefined`.
export function same(a: Uint8Array, b: Uint8Array): number {
  for (let i = 0; i < b.length; i++) if (a[i] !== b[i]) return i;
  return -1;
}

export function upTo(b: Uint8Array, from: number, n: number, step: number): unknown {
  let last = step;
  for (let i = from; i < n; i += 2) {
    if (b[i] === 7) break;
    last = i;
  }
  return last;
}

export function shadow(b: Uint8Array, len: number, ord: number, bytes: number, type: number): number {
  let range = len + ord + bytes + type;
  for (let i = 0; i < b.length; i++) {
    const isinstance = b[i]! & 1;
    if (isinstance === 1) {
      const range = b[i]! >> 1;
      len += range;
    }
    range += isinstance;
  }
  return range * 1000 + len;
}

export function twice(b: Uint8Array): number[] {
  const c = b;
  const out: number[] = [];
  for (let k = 0; k < 3; k++) {
    let n = k;
    for (let i = k; i < c.length; i++) n += c[i]!;
    out.push(n);
    b[k] = 200 + k;
  }
  for (let i = 0; i < b.length; i++) if (b[i]! > 199) out[0]! += 1;
  return out;
}

export function deep(b: Uint8Array, d: number): number {
  let n = d;
  for (let i = d; i < b.length; i++) n += b[i]!;
  return d > 0 ? n + deep(b, d - 1) : n;
}

export function closure(b: Uint8Array): number[] {
  let n = 0;
  const get = () => n;
  for (let i = 0; i < b.length; i++) n += b[i]!;
  const first = get();
  const add = () => {
    for (let i = 0; i < b.length; i++) n += b[i]!;
  };
  add();
  return [first, get()];
}

export function hashText(s: string): number {
  let h = 0;
  for (let i = 0; i < s.length; i++) h = (h * 31 + s.charCodeAt(i)) % 65521;
  return h;
}

export function mixed(b: Uint8Array): number {
  let h = 0;
  for (let i = 0; i < b.length; i++) h ^= b[i]!;
  return h;
}

function pick(v: any): any {
  return v.at0 ?? v;
}

export function loose(v: unknown): number {
  const t = pick(v);
  let h = 7;
  for (let i = 0; i < t.length; i++) h = ((h * 33) ^ t.charCodeAt(i)) & 65535;
  return h;
}

export function tooDeep(text: string, limit: number): boolean {
  let level = 0;
  for (let i = 0; i < text.length; i += 1) {
    const c = text.charCodeAt(i);
    if (c === 0x5b || c === 0x7b) {
      level += 1;
      if (level > limit) return true;
    } else if (c === 0x5d) level -= 1;
  }
  return level > LIMIT;
}

export function surrogates(s: string, n: number): number[] {
  let lead = 0;
  let at = -1;
  for (let i = 1; i < n; i++) {
    const c = s.charCodeAt(i);
    if (c >= 0xd800 && c <= 0xdbff) {
      lead++;
      at = i;
    } else if (!(c < 0xdc00 || c > 0xdfff)) at = -i;
  }
  return [lead, at];
}

export function big(b: Uint8Array, start: number): number {
  let n = start;
  for (let i = 0; i < b.length; i++) n += b[i]!;
  return n;
}

const show = (v: unknown): string => {
  try {
    return JSON.stringify(v) ?? 'undefined';
  } catch (e) {
    return String(e);
  }
};

const attempt = (f: () => unknown): string => {
  try {
    const v = f();
    return Object.is(v, -0) ? '-0' : typeof v === 'number' && !Number.isFinite(v) ? String(v) : show(v);
  } catch (e) {
    return `${(e as Error).name}: ${(e as Error).message}`;
  }
};

// The types are claims: each of these puts another value behind one.
export function probe(): unknown {
  const any = (v: unknown): any => v;
  const b = Uint8Array.from([0, 1, 7, 127, 128, 255, 0]);
  const held = Buffer.from([9, 8, 7, 6]);
  const out: unknown[] = [];
  for (const v of [b, b.subarray(2, 5), held, held.subarray(1), new Uint8Array(0), [1, 2, 3], [1.5, -0], ['a', 'b'], [], 'xyz', 5]) {
    out.push(attempt(() => sumBytes(any(v))));
    out.push(attempt(() => hashBytes(any(v), 3)));
    out.push(attempt(() => crc(any(v))));
    out.push(attempt(() => signed(any(v))));
    out.push(attempt(() => same(any(v), b)));
    out.push(attempt(() => startsWith(b, any(v))));
  }
  out.push(attempt(() => sumBytes(any(null))), attempt(() => sumBytes(any(undefined))));
  out.push(attempt(() => sumBytes(any(new Uint32Array([70000, 4294967295])))));
  out.push(attempt(() => mixed(any(new Uint32Array([4294967295])))));
  out.push(attempt(() => sumBytes(any({ length: 2, 0: 4, 1: 5 }))));
  for (const seed of [0, -5, 1.5, -0, NaN, Infinity, 2 ** 53, 2 ** 40, any('7'), any(undefined), any(null), any(true)]) {
    out.push(attempt(() => hashBytes(b, seed)), attempt(() => big(b, seed)), attempt(() => hashBytes(new Uint8Array(0), seed)));
    out.push(attempt(() => tooDeep('[[{]', seed)));
    // (a key that is no number is refused loudly)
    if (typeof seed === 'number') out.push(attempt(() => upTo(b, seed, 6, seed)));
    if (!(seed > 99)) out.push(attempt(() => upTo(b, 0, seed, 1)), attempt(() => surrogates('a\u{1f600}b', seed)));
  }
  for (const n of [2 ** 51, 2 ** 51 + 1, 2 ** 52, 2 ** 53 - 100, -(2 ** 51) - 1]) out.push(big(b, n));
  out.push(fnv(held), wrap32(b), minus(b), minus(Uint8Array.from([200, 0])), twice(Uint8Array.from([1, 2, 3, 4])), deep(b, 3));
  out.push(shadow(b, 1, 2, 3, 4), closure(b));
  out.push(hashText('caf\u00e9 \u{1f600} \ud800x'), hashText(''), hashText('q'));
  for (const v of ['ab\u{1f600}\ud800', '', 5, [], { at0: 'zz' }, { length: 2, charCodeAt: (n: number) => n + 0.5 }, null]) out.push(attempt(() => loose(v)));
  out.push(upTo(b, 0, 7, 5), upTo(b, 1, 100, 5), upTo(b, -3, 2, 5), upTo(b, 5, 2, 9));
  return out;
}

export function fuzz(rounds: number): string {
  let x = 12345;
  const next = (n: number): number => {
    x = (x * 1103515 + 12345) % 2147483648;
    return Math.floor(x / 65536) % n;
  };
  const out: string[] = [];
  for (let r = 0; r < rounds; r++) {
    const bytes: number[] = [];
    const size = next(9);
    for (let k = 0; k < size; k++) bytes.push(next(4) === 0 ? 7 : next(256));
    const b = Uint8Array.from(bytes);
    const c = next(2) === 0 ? b : Uint8Array.from(bytes.slice(0, next(9)));
    let s = '';
    for (let k = 0; k < size; k++) s += ['a', '[', ']', '{', '\u00e9', '\u{1f600}', '\ud83d', '\udc00'][next(8)]!;
    const seed = next(3) === 0 ? next(100) / 8 : next(70000) - 9000;
    out.push(
      [sumBytes(b), hashBytes(b, seed), crc(b), wrap32(b), signed(b), show(minus(b)), startsWith(b, c), same(c, b)].join(),
      [upTo(b, next(4), next(12), seed), deep(b, 2), big(c, seed), show(closure(c)), show(twice(Uint8Array.from([...bytes, 1, 2, 3])))].join(),
      [hashText(s), tooDeep(s, next(3)), show(surrogates(s, next(9))), shadow(b, seed, 1, 2, 3), fnv(Buffer.from(bytes))].join(),
    );
  }
  let h = 7;
  for (const line of out) for (let i = 0; i < line.length; i++) h = (h * 33 + line.charCodeAt(i)) % 4294967291;
  return `${out.length} ${h} ${out.slice(0, 9).join(' | ')}`;
}
