// Inside a loop body `m.get(k)`, `===`, `!==` and `+` are written inline, with the helper call as the
// slow arm; a counted loop's variable and a length are indices, and a receiver bound to `new Map()`
// is a Map. Each `...In` function is one expansion (tests/inline_expansions.rs also calls them with
// values no JS program can build); each `...Fast` has a `...Guarded` twin whose operands go through
// `opaque` or a `while`, so it keeps every guard. `probe()` and `fuzz(n)` are held to Node's answers.

export function addIn(a: any, b: any): any {
  let out: any;
  for (let i = 0; i < 1; i += 1) out = a + b;
  return out;
}

export function addOneIn(a: any): any {
  let out: any;
  for (let i = 0; i < 1; i += 1) out = a + 1;
  return out;
}

export function eqIn(a: any, b: any): boolean {
  let out = false;
  for (let i = 0; i < 1; i += 1) out = a === b;
  return out;
}

export function neIn(a: any, b: any): boolean {
  let out = false;
  for (let i = 0; i < 1; i += 1) out = a !== b;
  return out;
}

export function getIn(m: Map<any, any>, k: any): any {
  let out: any;
  for (let i = 0; i < 1; i += 1) out = m.get(k);
  return out;
}

export function opaque(x: any): any {
  return x;
}

// Keys and operands nothing is proven about: -0 and 0, ints past 2**53, lone surrogates.
const POOL_JSON =
  '["a","1","","\\ud800","10",1,1.0,0,-0,-1,2,1.5,true,false,null,' +
  '4503599627370496,4503599627370497,9007199254740991,9007199254740993,-9007199254740993,1e21]';

function pool(): any[] {
  const out: any[] = JSON.parse(POOL_JSON);
  out.push(NaN, undefined, -0, 0 / 0, 2 ** 53);
  return out;
}

function show(v: any): string {
  if (typeof v === 'string') return `s:${JSON.stringify(v)}`;
  if (typeof v === 'number') return v === 0 && 1 / v < 0 ? 'n:-0' : `n:${String(v)}`;
  return `o:${String(v)}`;
}

export function mapFast(vals: any[]): string {
  const m = new Map<any, string>();
  let out = '';
  for (let i = 0; i < vals.length; i += 1) {
    const k = vals[i];
    m.set(k, show(k));
    const label = `i${i}`;
    m.set(i, label);
  }
  for (const k of vals) {
    const got = m.get(k);
    out += `${show(k)}=${got === undefined ? '-' : got}${m.has(k) ? 'y' : 'n'};`;
  }
  for (let i = 0; i < vals.length; i += 1) {
    const got = m.get(i);
    out += got === undefined ? '-' : got;
  }
  const nan = 0 / 0;
  for (let i = 0; i < 1; i += 1) out += String(m.get(nan));
  for (const [k, v] of m) out += `${show(k)}>${v},`;
  return out;
}

export function mapGuarded(vals: any[]): string {
  const m = opaque(new Map<any, string>());
  let out = '';
  let i = 0;
  while (i < vals.length) {
    const k = vals[i];
    m.set(k, show(k));
    const label = `i${i}`;
    m.set(opaque(i), label);
    i += 1;
  }
  for (const k of vals) {
    const got = m.get(k);
    out += `${show(k)}=${got === undefined ? '-' : got}${m.has(k) ? 'y' : 'n'};`;
  }
  i = 0;
  while (i < vals.length) {
    const got = m.get(opaque(i));
    out += got === undefined ? '-' : got;
    i += 1;
  }
  out += String(m.get(opaque(0 / 0)));
  for (const [k, v] of m) out += `${show(k)}>${v},`;
  return out;
}

/** Reads at `i`, `i + 1` (past the end), `i - 1` (-1 first), a stride, stores. */
export function countedFast(xs: any[]): string {
  const ys: any[] = [];
  for (const x of xs) ys.push(x);
  let out = '';
  for (let i = 0; i < xs.length; i += 1) {
    const k = i + 1;
    const j = i - 1;
    const here = xs[i];
    const after = ys[k];
    const before = xs[j];
    out += `${show(here)}|${show(after)}|${show(before)},`;
    ys[k] = here;
  }
  for (let i = 1; i < 9; i += 2) out += show(ys[i]);
  for (let i = 0; i < ys.length; i++) {
    const n = ys.length - i;
    out += `${n}:${show(ys[n])};`;
  }
  return `${out}#${ys.length}`;
}

export function countedGuarded(xs: any[]): string {
  const ys: any[] = opaque([]);
  for (const x of xs) ys.push(x);
  let out = '';
  let i = 0;
  while (i < xs.length) {
    const k = opaque(i + 1);
    const j = opaque(i - 1);
    const here = xs[opaque(i)];
    const after = ys[k];
    const before = xs[j];
    out += `${show(here)}|${show(after)}|${show(before)},`;
    ys[k] = here;
    i += 1;
  }
  i = 1;
  while (i < 9) {
    out += show(ys[opaque(i)]);
    i += 2;
  }
  i = 0;
  while (i < ys.length) {
    const n = opaque(ys.length - i);
    out += `${n}:${show(ys[n])};`;
    i += 1;
  }
  return `${out}#${ys.length}`;
}

/** `+` / `-` of two indices, of a safe int that is not one, and `===` with one side a number. */
export function sumsFast(xs: any[], vals: any[]): string {
  let out = '';
  const big = 9007199254740991;
  const half = 4503599627370496;
  for (let i = 0; i < xs.length; i += 1) {
    const a = xs.length;
    out += `${a + i},${i - a},${big + 2},${big + i},${half + half},${half + i};`;
    for (const v of vals) {
      const top = half * 2;
      out += `${show(v + i)}${show(v + big)}${a === v ? 'E' : 'e'}${top === v ? 'T' : 't'}${v !== i ? 'N' : 'n'}`;
    }
  }
  return out;
}

export function sumsGuarded(xs: any[], vals: any[]): string {
  let out = '';
  const big = opaque(9007199254740991);
  const half = opaque(4503599627370496);
  let i = 0;
  while (i < xs.length) {
    const a = opaque(xs.length);
    const ii = opaque(i);
    out += `${a + ii},${ii - a},${big + 2},${big + ii},${half + half},${half + ii};`;
    for (const v of vals) {
      const top = half * 2;
      out += `${show(v + ii)}${show(v + big)}${a === v ? 'E' : 'e'}${top === v ? 'T' : 't'}${v !== ii ? 'N' : 'n'}`;
    }
    i += 1;
  }
  return out;
}

function addable(vals: any[]): any[] {
  return vals.filter((v) => typeof v === 'string' || typeof v === 'number');
}

export function probe(): string[] {
  const vals = pool();
  const out: string[] = [];
  for (const a of vals) {
    let line = '';
    const m = new Map<any, any>();
    m.set(a, 'hit');
    for (const b of vals) {
      line += `${eqIn(a, b) ? 'E' : 'e'}${neIn(a, b) ? 'N' : 'n'}${getIn(m, b) === 'hit' ? 'g' : '-'}`;
      if (typeof a === 'string' || typeof a === 'number') {
        if (typeof b === 'string' || typeof b === 'number') line += show(addIn(a, b));
      }
    }
    if (typeof a === 'string' || typeof a === 'number') line += show(addOneIn(a));
    out.push(line);
  }
  out.push(mapFast(vals), mapGuarded(vals), countedFast(vals), countedGuarded(vals));
  out.push(sumsFast(vals.slice(0, 3), addable(vals)), sumsGuarded(vals.slice(0, 3), addable(vals)));
  return out;
}

/** n seeded cases through both twins: the count of cases where they differ, and a digest. */
export function fuzz(n: number): string {
  let seed = 91;
  const next = (): number => {
    seed = (seed * 1103515245 + 12345) % 2147483648;
    return Math.floor(seed / 65536);
  };
  const base = pool();
  let differ = 0;
  let digest = 0;
  for (let c = 0; c < n; c += 1) {
    const len = next() % 9;
    const xs: any[] = [];
    for (let i = 0; i < len; i += 1) xs.push(base[next() % base.length]);
    const twins: Array<[string, string]> = [
      [mapFast(xs), mapGuarded(xs)],
      [countedFast(xs), countedGuarded(xs)],
      [sumsFast(xs.slice(0, 2), addable(xs)), sumsGuarded(xs.slice(0, 2), addable(xs))],
    ];
    for (const [fast, guarded] of twins) {
      if (fast !== guarded) differ += 1;
      for (let i = 0; i < fast.length; i += 1) digest = (digest * 31 + fast.charCodeAt(i)) % 1000000007;
    }
  }
  return `${differ}:${digest}`;
}
