//! J105-PT103: the facts that need no rounding, no dispatch and no lambda in a loop over a text: a method's second body
//! behind a test of its values (`lower/guarded_methods.rs`), an array only its function reaches
//! (`lower/text_arrays.rs`), `Number` of a matched text (`lower/decimals.rs`), an `&&` that is only tested.
//! Each `*_NODE` is what Node v26.13.0 answered for the probe above it, recorded once.
mod b3_support;

/// In both layouts: the runtime inside the module, and the shipped split one.
fn both(name: &str, text: &str, node: &str) {
    let node = format!("{node}\n"); // `print` ends the line
    let sources = [("src/probe.ts", text)];
    let inlined = b3_support::try_run_inlined(name, &sources, "probe");
    assert_eq!(inlined.as_deref(), Ok(node.as_str()), "inlined");
    let split = b3_support::try_run_split(name, &sources, "probe");
    assert_eq!(split.as_deref(), Ok(node.as_str()), "split");
}

fn compiled(source: &str) -> String {
    let modules =
        crabpot::compile_modules(&[("src/probe.ts", source)], &b3_support::options()).unwrap();
    modules[0].code.clone()
}

const METHODS: &str = r#"const out: string[] = [];
const say = (...xs: unknown[]): void => { out.push(xs.map((x) => (Object.is(x, -0) ? '-0' : String(x))).join(' ')); };
// guarded methods: every kind of value, a host's call, subclass, getter, proxy, late write
const log: string[] = [];
export class Lexer {
  text: string;
  private end = 0;
  private readonly wide: boolean;
  constructor(text: string, wide = false) {
    this.text = text;
    this.wide = wide;
  }
  private scan(from: number, size: number, single: boolean, tag: string): string {
    const text = this.text;
    const wide = this.wide;
    let out = '';
    let at = from;
    let n = 0;
    while (at < text.length && n < 6) {
      const part = text.slice(at, at + size);
      if (single && n === 2) break;
      if (wide || single) out += tag;
      out += part + '|' + (at + 1) + ';';
      at += size;
      n += 1;
    }
    this.end = at;
    return out + this.end;
  }
  read(at: number, size: number, single: boolean): string {
    return this.scan(at, size, single, '#');
  }
}
const show = (f: () => unknown) => {
  try {
    say(String(f()));
  } catch (e) {
    say((e as Error).constructor.name);
  }
};
const lx: any = new Lexer('abcdefghij', true);
show(() => lx.read(0, 3, false));
show(() => lx.read(0, 3, true));
show(() => lx.read(1.5, 3, true));
show(() => lx.read('1', 3, true));
show(() => lx.read(0, '3', true));
show(() => lx.read(0, 3, 'yes'));
show(() => lx.read(0, 3, 0));
show(() => lx.read(-4, 3, null));
show(() => lx.read(undefined, 3, true));
show(() => lx.read(null, 3, undefined));
show(() => lx.read(NaN, 3, true));
show(() => lx.read(2 ** 31, 3, true));
show(() => lx.read(2 ** 31 + 2, 3, true));
show(() => lx.read(-(2 ** 53), 3, true));
show(() => lx.read(true, 3, true));
show(() => lx.read(0, 2 ** 53, true));
show(() => lx.scan('x', 1, true, 5));
show(() => lx.scan(0, 1, true, null));
show(() => lx['scan'](0, 4, false, '!'));
const bound = lx.scan.bind(new Lexer('qrs'));
show(() => bound(0, 1, false, '-'));
show(() => Lexer.prototype['read'].call(lx, 0, 5, false));
Object.assign(lx, { text: 'ZYX' });
show(() => lx.read(0, 2, false));
lx.text = 12345;
show(() => lx.read(0, 2, false));
lx.text = ['u', 'v', 'w'];
show(() => lx.read(0, 2, false));
lx.text = null;
show(() => lx.read(0, 2, false));
class Sub extends Lexer {
  private hits = 0;
  read(at: number, size: number, single: boolean): string {
    return 'sub' + super.read(at, size, single);
  }
}
const sub: any = new Sub('subclass');
show(() => sub.read(0, 3, false));
show(() => sub.scan(1.25, 3, false, '~'));
class Own extends Lexer {
  scan2(): string {
    return (this as any).scan(0, 2, false, '=');
  }
}
show(() => new Own('ownown').scan2());
say(log.length);
export function probe(): string { return out.join('\n'); }
"#;
const METHODS_NODE: &str = r#"#abc|1;#def|4;#ghi|7;#j|10;12
#abc|1;#def|4;6
#bcd|2.5;#efg|5.5;7.5
#bcdefghij|11;13
#abc|1;#defghij|031;033
#abc|1;#def|4;6
#abc|1;#def|4;#ghi|7;#j|10;12
#ghi|-3;#|0;#cde|3;#fgh|6;#ij|9;11
undefined
#abc|1;#def|4;#ghi|7;#j|10;12
NaN
2147483648
2147483650
#|-9007199254740991;#|-9007199254740988;-9007199254740986
#bcd|2;#efg|5;7
#abcdefghij|1;9007199254740992
x
nulla|1;nullb|2;2
!abcd|1;!efgh|5;!ij|9;12
q|1;r|2;s|3;3
#abcde|1;#fghij|6;10
#ZY|1;#X|3;4
0
#u,v|1;#w|3;4
TypeError
subsub|1;cla|4;ss|7;9
ubc|2.25;las|5.25;s|8.25;10.25
ow|1;no|3;wn|5;6
0"#;

/// A method with a second body, called with every kind of value.
#[test]
fn methods_answer_as_node_does() {
    both("pt103_methods", METHODS, METHODS_NODE);
}

const GETTERS: &str = r#"const out: string[] = [];
const say = (...xs: unknown[]): void => { out.push(xs.map((x) => (Object.is(x, -0) ? '-0' : String(x))).join(' ')); };
// getters and proxies seen as often and in the order as JS
let trace = '';
export class Box {
  text = 'hello world';
  size = 2;
  walk(from: number, big: boolean): string {
    const text = this.text;
    const size = this.size;
    let out = '';
    for (let i = from; i < text.length; i += size) out += text.charAt(i) + (big && i > 2 ? '^' : '');
    return out + this.text.length + this.size;
  }
}
class Counted extends Box {
  n = 0;
}
const c: any = new Counted();
say(c.walk(0, true), c.walk(1, false));
c.size = 1.5;
say(c.walk(0, true));
c.size = '2';
try {
  say(c.walk(0, true).slice(0, 40));
} catch (e) {
  say('E');
}
const o: any = new Box();
Object.defineProperty(o, 'text', { get() { trace += 't'; return trace.length % 2 ? 'odd text' : 'even'; } });
Object.defineProperty(o, 'size', { get() { trace += 's'; return trace.length % 5 === 0 ? 1.5 : 3; } });
for (let k = 0; k < 6; k++) say(o.walk(k % 2, k % 3 === 0), trace);
export function probe(): string { return out.join('\n'); }
"#;
const GETTERS_NODE: &str = r#"hlo^w^r^d^112 el ol112
hel^o^w^o^l^d^111.5
hl112
o ^x^83 tsts
dtt83 tstststs
od txt83 tstststststs
dt^t^83 tstststststststs
o x81.5 tstststststststststs
dtt83 tstststststststststststs"#;

/// A field that is a getter is read as often as in JavaScript.
#[test]
fn getters_answer_as_node_does() {
    both("pt103_getters", GETTERS, GETTERS_NODE);
}

const SUBCLASS: &str = r#"const out: string[] = [];
const say = (...xs: unknown[]): void => { out.push(xs.map((x) => (Object.is(x, -0) ? '-0' : String(x))).join(' ')); };
// accessor in a subclass, and one in the class itself
const trace: string[] = [];
export class Base {
  tag = 'x';
  walk(from: number): string {
    const text = (this as any).text;
    const tag = this.tag;
    let out = tag;
    for (let i = from; i < text.length; i += 1) out += text.charAt(i) + tag;
    return out;
  }
  get text(): string { trace.push('b'); return 'base'; }
}
class Got extends Base {
  get text(): any { trace.push('s'); return trace.length % 2 ? 'li' : 'other'; }
}
say(new Base().walk(0), trace.join(''));
const g: any = new Got();
try { say(g.walk(0), trace.join('')); } catch (e) { say((e as Error).constructor.name, trace.join('')); }
g.tag = 5;
say(new Base().walk(1), trace.join(''));
export class Rec {
  depth = 0;
  names: string[] = [];
  go(n: number, label: string): string {
    const depth = this.depth;
    this.depth = 'changed' as any;
    let out = label + depth + this.depth;
    this.depth = depth + 1;
    for (let i = 0; i < n; i++) out += this.go(n - 1, label + i) + this.depth;
    const later = this.depth;
    return out + later;
  }
  many(xs: string[], sep: string): string {
    let out = '';
    for (const x of xs) out += x + sep + xs.length;
    xs.push(sep);
    return out + xs[0];
  }
  opt(n?: number, sep = ','): string {
    let out = '';
    for (let i = 0; i < (n ?? 2); i++) out += i + sep;
    return out;
  }
  closure(n: number): number {
    const fs: Array<() => number> = [];
    for (let i = 0; i < n; i++) fs.push(() => i + n);
    let t = 0;
    for (const f of fs) t += f();
    return t;
  }
  labels(n: number, on: boolean): string {
    let s = '';
    outer: for (let i = 0; i < n; i++) {
      for (let j = 0; j < n; j++) {
        if (on && j === 1) continue outer;
        if (i === 3) break outer;
        try { if (j === 2) throw new Error('e' + i); s += i + '' + j; } catch (e) { s += (e as Error).message; } finally { s += 'f'; }
      }
    }
    return s;
  }
}
const r: any = new Rec();
say(r.go(2, 'L'), r.go('1', 'M'), r.go(0, 5));
say(r.many(['a', 'b'], '-'), r.many([1, 2], 3), r.many(['q'], null));
say(r.opt(), r.opt(3), r.opt(1, 7), r.opt(null));
say(r.closure(3), r.closure(2.5), r.labels(4, false), r.labels(4, true), r.labels('3', 1));
export class Float {
  scale(xs: number[], k: number): number {
    let t = 0;
    for (const x of xs) t += x * k;
    return t;
  }
}
const f: any = new Float();
say(f.scale([1, 2.5], 2), f.scale([1, 2.5], 0.5), f.scale([1e300, 2], 2 ** 31), f.scale([3], -0), 1 / f.scale([], -0), f.scale([2 ** 53], 3), f.scale(['4'], 2));
export function probe(): string { return out.join('\n'); }
"#;
const SUBCLASS_NODE: &str = r#"xbxaxsxex b
xoxtxhxexrx bs
xaxsxex bsb
L0changedL01changedL002changed3333L13changedL104changed55555 M5changedM06changed777 12changed8
a-2b-2a 671 qnull1q
0,1, 0,1,2, 7 0,1,
12 10.5 00f01fe0f03f10f11fe1f13f20f21fe2f23f 00f10f20f 00f10f20f
7 1.75 Infinity 0 Infinity 27021597764222976 8"#;

/// Fields, accessors of a subclass, recursion, jumps out of a guarded body.
#[test]
fn subclass_answer_as_node_does() {
    both("pt103_subclass", SUBCLASS, SUBCLASS_NODE);
}

const TEXTS: &str = r#"const out: string[] = [];
const say = (...xs: unknown[]): void => { out.push(xs.map((x) => (Object.is(x, -0) ? '-0' : String(x))).join(' ')); };
// arrays of texts: aliases, holes, many instances, recursion, sibling blocks, shadowing
const WORDS = /[a-z]+ ?/g;
const NUMS = /[0-9]+/g;
function size(xs: string[], n: number): number {
  return xs.slice(0, n).join('').length;
}
let kept: any = null;
function keep(xs: string[], n: number): number {
  kept = xs;
  return n;
}
export function run(text: any): string {
  let out = '';
  let last: string[] = [];
  for (let k = 0; k < 3; k++) {
    let found: string[] = text.match(WORDS) ?? [];
    if (k === 1) found = [];
    if (k === 2) found = text.split(' ');
    const head = found[0]!;
    out += typeof head + (head === undefined) + '/';
    const n = found.pop();
    out += (n ?? 'none') + found.length;
    for (const w of found) out += w.length + size(found, 1) + w;
    last = found;
    if (found.length > 1) last.pop();
    out += found.length + ',' + size(last, 9) + ',' + found[1.5 as any] + found['length' as any] + found[-1];
  }
  return out + last.shift() + last.length;
}
say(run('ab cd ef gh'));
say(run('zz'));
say(run(''));
export function twins(flag: boolean): string {
  let r = '';
  if (flag) {
    let xs: any[] = ['a', 'b'];
    r += xs[0].length + xs.length;
  }
  {
    let xs: any[] = [1, 2];
    xs.push({ length: 'q' } as any);
    r += xs[0] + 1 + xs[2].length;
    for (const x of xs) r += x + 1;
  }
  return r;
}
say(twins(true), twins(false));
export function escapes(): string {
  let xs: any[] = ['a'];
  const f = () => { xs = [5]; };
  f();
  let r = '';
  for (const x of xs) r += x + 1;
  let ys: any[] = ['b', 'c'];
  keep(ys, 1);
  kept[0] = 7;
  for (const y of ys) r += y + 1;
  let zs: any[] = ['b', 'c'];
  [zs[0], zs[1]] = [zs[1], 3];
  for (const z of zs) r += z + 1;
  let ws: any[] = ['b', 'c'];
  let vs: any[] = [];
  vs = ws;
  vs[1] = 4;
  for (const w of ws) r += w + 1;
  let us: any[] = ['b'];
  us.length = 0;
  for (const u of us) r += String(u) + 1;
  return r;
}
say(escapes());
export function pushes(n: number): string {
  const stack: any[] = [];
  const kinds: boolean[] = [];
  let r = '';
  for (let i = 0; i < n; i++) {
    stack.push(i % 2 ? i : 'v' + i);
    kinds.push(i % 3 === 0);
    if (i % 4 === 3) {
      const top = stack.pop();
      const kind = kinds.pop();
      r += (top + 1) + kind + typeof top;
    }
  }
  while (stack.length > 0) r += stack.pop() + (kinds.pop() ? 'T' : 'F');
  return r + stack.pop() + kinds.pop() + stack.length;
}
say(pushes(0), pushes(5), pushes(9));
export function deep(n: number, seen: string[]): string {
  let mine: string[] = 'a b c'.split(' ');
  if (n > 0) deep(n - 1, mine);
  seen.push('x');
  return mine.join('') + seen.length + mine.length;
}
say(deep(3, []));
export function nums(text: string): number {
  let total = 0;
  let parts: string[] = text.match(NUMS) ?? [];
  for (const p of parts) total += p.length + Number(p);
  return total;
}
say(nums('1 22 333'), nums('x'), nums('é 5 ü77'));
export function probe(): string { return out.join('\n'); }
"#;
const TEXTS_NODE: &str = r#"stringfalse/gh36ab 6cd 6ef 2,6,undefined2undefinedundefinedtrue/none00,0,undefined0undefinedstringfalse/gh34ab4cd4ef2,4,undefined2undefinedab1
stringfalse/zz00,0,undefined0undefinedundefinedtrue/none00,0,undefined0undefinedstringfalse/zz00,0,undefined0undefinedundefined0
undefinedtrue/none00,0,undefined0undefinedundefinedtrue/none00,0,undefined0undefinedstringfalse/00,0,undefined0undefinedundefined0
32q23[object Object]1 2q23[object Object]1
68c1c14b15
undefinedundefined0 5numberv4Fv2F1Fv0Tundefinedundefined0 5number8numberv8Fv6T5Fv4Fv2F1Fv0Tundefinedundefined0
abcx14
362 0 85"#;

/// Arrays a function made, and every way to lose the proof.
#[test]
fn texts_answer_as_node_does() {
    both("pt103_texts", TEXTS, TEXTS_NODE);
}

const NUMBERS: &str = r#"const out: string[] = [];
const say = (...xs: unknown[]): void => { out.push(xs.map((x) => (Object.is(x, -0) ? '-0' : String(x))).join(' ')); };
const INT = /^[0-9]+$/;
const DEC = /^[ \t]*[+-]?(?:[0-9]+\.?[0-9]*|\.[0-9]+)(?:[eE][+-]?[0-9]+)?[ \n]*$/;
const LOOSE = /^[0-9]*$/;
const UNDER = /^[0-9_]+$/;
const PAIR = /([0-9]+)[ ,]+([0-9]*)x?(-?[0-9]+)?/;
function show(v: any) { say(v, Object.is(v, -0), typeof v, v + 0.5, v === 12); }
export function one(s: string): any {
  if (INT.test(s)) return Number(s);
  if (DEC.test(s)) return Number(s);
  if (LOOSE.test(s)) return Number(s) + 100;
  if (UNDER.test(s)) return Number(s);
  return 'no';
}
for (const s of ['0', '12', '00012', '123456789012345678901234567890', '9007199254740993', '9'.repeat(400), '-0', '+0', '-0.0', ' 12 ', '1.', '.5', '1e3', '1E-400', '1e400', '-1e400', '12.0', '', '1_0', '12\n', '\t7', '٣', '1.5e', '0x10', '12\u00a0', '3\u001c']) show(one(s));
export function two(s: string): string {
  const m = PAIR.exec(s);
  if (m === null) return 'null';
  return [Number(m[1]), Number(m[2]), Number(m[3]), Number(m[1]) + 1].join('/');
}
for (const s of ['1 2', '12345678901234567890 5x-7', '7,', '7,x', 'a', '0012 3x4', '99999999999999999999999 1']) say(two(s));
export function any1(s: any): any {
  if (INT.test(s)) return Number(s);
  return s;
}
say(any1(12), any1([5]), any1('5'), any1(null), any1({ toString: () => '8', valueOf: () => 9 }));
export function shadow(Number: (x: string) => string, s: string): string {
  if (INT.test(s)) return Number(s);
  return '';
}
say(shadow((x) => x + '!', '12'));
export function reassigned(s: string): number {
  let t = s;
  if (INT.test(t)) {
    t = '0x10';
    return Number(t);
  }
  return -1;
}
say(reassigned('12'));
export function probe(): string { return out.join('\n'); }
"#;
const NUMBERS_NODE: &str = r#"0 false number 0.5 false
12 false number 12.5 true
12 false number 12.5 true
1.2345678901234568e+29 false number 1.2345678901234568e+29 false
9007199254740992 false number 9007199254740992 false
Infinity false number Infinity false
-0 true number 0.5 false
0 false number 0.5 false
-0 true number 0.5 false
12 false number 12.5 true
1 false number 1.5 false
0.5 false number 1 false
1000 false number 1000.5 false
0 false number 0.5 false
Infinity false number Infinity false
-Infinity false number -Infinity false
12 false number 12.5 true
100 false number 100.5 false
NaN false number NaN false
12 false number 12.5 true
7 false number 7.5 false
no false string no0.5 false
no false string no0.5 false
no false string no0.5 false
no false string no0.5 false
no false string no0.5 false
1/2/NaN/2
12345678901234567000/5/-7/12345678901234567000
7/0/NaN/8
7/0/NaN/8
null
12/3/4/13
1e+23/1/NaN/1e+23
12 5 5 null 9
12!
16"#;

/// `Number` of a matched text.
#[test]
fn numbers_answer_as_node_does() {
    both("pt103_numbers", NUMBERS, NUMBERS_NODE);
}

const SHADOWS: &str = r#"const out: string[] = [];
const say = (...xs: unknown[]): void => { out.push(xs.map((x) => (Object.is(x, -0) ? '-0' : String(x))).join(' ')); };
const D = /^[0-9]+$/; const P = /([0-9]+)-([0-9]+)/;
class Text { text: string; #n = 0; constructor(text: string) { this.text = text; }
  scan(from: number, all: boolean): string { const text = this.text; let at = from; let out = ''; while (at < text.length) { const c = text.charCodeAt(at); at += 1; if (all && c > 97 || c === 45) out += c + ','; this.#n += 1; } return out + this.#n; } }
function local(s: string): any { const Number = (x: any) => 'L' + x; return D.test(s) ? Number(s) : 0; }
function param(s: string, Number: any): any { const m = P.exec(s); return m ? Number(m[1]) : D.test(s) ? Number(s) : 0; }
function klass(s: string): any { class Number { v: any; constructor(x: any) { this.v = 'K' + x; } } return D.test(s) ? new Number(s).v : 0; }
function reDef(s: string): any { const D = /x/; return D.test(s) ? Number(s) : -1; }
function twice(s: any): any { if (D.test(s)) { s = s + 'z'; return Number(s); } return 0; }
function closed(s: any): any { const f = () => { s = 'q'; }; if (D.test(s)) { f(); return Number(s); } return 0; }
function coerced(s: any): any { return D.test(s) ? Number(s) : 'no'; }
function reader(xs: string[]): number { return xs.length; }
function shadowReader(reader: any, s: string): any { const xs = [s, 'b']; reader(xs); let r = ''; for (const x of xs) r += String(x) + typeof x; return r; }
function readerLocal(s: string): any { const reader = (a: any[]) => { a[0] = 7; }; const xs = [s, 'b']; reader(xs); return typeof xs[0] + reader.length; }
const t = new Text('ab-cd');
for (const [a, b] of [[0, true], [1, false], [0.5, true], ['1', 1], [NaN, 0], [-0, 'x'], [undefined, null], [-3, true], [2 ** 40, true]] as any[]) { let r; try { r = t.scan(a, b); } catch (e: any) { r = e.name; } say(String(a), String(b), r); }
(t as any).text = 'zz-'; say(t.scan(0, true), t.scan(0, true));
say(local('12'), param('1-2', (x: any) => 'P' + x), param('12', (x: any) => 'P' + x), klass('12'), reDef('x'), reDef('1'), twice('12'), closed('12'), coerced(12), coerced(1.5), coerced(['7']), coerced(null), coerced('00012'), coerced('123456789012345678901234567890'), coerced('9'.repeat(400)));
say(shadowReader((a: any[]) => { a[0] = 5; }, 'q'), readerLocal('q'), reader(['a']));
function put(xs: string[]): void { xs[0] = 5 as never; }
function handed(s: string): string { const xs = [s, 'b']; put(xs); let r = ''; for (const x of xs) r += x + '!'; return r; }
function written(s: string): string { const xs = [s, 'b']; xs[1] = 6 as never; let r = ''; for (const x of xs) r += x + '!'; return r; }
say(handed('q'), written('q'));
export function probe(): string { return out.join('\n'); }
"#;
const SHADOWS_NODE: &str = r#"0 true 98,45,99,100,5
1 false 45,9
0.5 true 98,45,99,100,14
1 1 98,15
NaN 0 15
0 x 98,45,99,100,20
undefined null 20
-3 true 98,45,99,100,28
1099511627776 true 28
122,122,45,31 122,122,45,34
L12 P1 P12 K12 NaN -1 NaN NaN 12 no 7 no 12 1.2345678901234568e+29 Infinity
5numberbstring number1 1
5!b! q!6!"#;

/// `Number`, the pattern and the reader of an array behind another binding of the same name.
#[test]
fn shadows_answer_as_node_does() {
    both("pt103_shadows", SHADOWS, SHADOWS_NODE);
}

const TESTS: &str = r#"const out: string[] = [];
const say = (...xs: unknown[]): void => { out.push(xs.map((x) => (Object.is(x, -0) ? '-0' : String(x))).join(' ')); };
// tested && and ||
let calls = '';
const f = (x: any, tag: string) => { calls += tag; return x; };
const vals: any[] = [0, -0, NaN, '', 'a', null, undefined, [], {}, 1, 0n, 2n, false, true];
let r = '';
for (const a of vals) for (const b of vals) {
  if (f(a, 'a') && f(b, 'b')) r += '1'; else r += '0';
  if (f(a, 'c') || f(b, 'd')) r += '1'; else r += '0';
  if (!(f(a, 'e') && (f(b, 'f') || a === b))) r += '1';
  r += (a && b) ? 'x' : 'y';
  const kept = a && b;
  r += typeof kept;
  while (a && b && r.length % 2) { r += '.'; }
  if ((a ?? b) && a) r += '?';
}
say(r.length, r.slice(0, 300), calls.length, calls.slice(0, 200));
let x: any = 0;
if (x || (x = 5)) say(x);
if (x && (x = 0)) say('no'); else say(x);
export function g(o: any): string {
  let s = '';
  for (let i = 0; i < 3 && (o.a || o.b); i++) s += i;
  do { s += '-'; } while (s.length < 5 && o.a);
  return s;
}
say(g({ a: 1 }), g({ b: 'z' }), g({}));
export function probe(): string { return out.join('\n'); }
"#;
const TESTS_NODE: &str = r#"2113 001ynumber001ynumber001ynumber001ynumber011ynumber001ynumber001ynumber011ynumber011ynumber011ynumber001ynumber011ynumber001ynumber011ynumber001ynumber001ynumber001ynumber001ynumber011ynumber001ynumber001ynumber011ynumber011ynumber011ynumber001ynumber011ynumber001ynumber011ynumber001ynumber001ynumber 868 acdeacdeacdeacdeacdeacdeacdeacdeacdeacdeacdeacdeacdeacdeacdeacdeacdeacdeacdeacdeacdeacdeacdeacdeacdeacdeacdeacdeacdeacdeacdeacdeacdeacdeacdeacdeacdeacdeacdeacdeacdeacdeacdeacdeacdeacdeacdeacdeacdeacde
5
0
012-- 012- -"#;

/// `&&` and `||` that are only tested.
#[test]
fn tests_answer_as_node_does() {
    both("pt103_tests", TESTS, TESTS_NODE);
}

const ARRAYS: &str = r#"const out: string[] = [];
const kinds = (xs: any[]): string => { let r = ''; for (const x of xs) r += (x ? 'T' : 'F') + typeof x + ' '; return r + xs.length; };
// J105-PT111: a write that parentheses, casts or a pattern hide
function group(s: string, v: any): string { const xs = s.split(','); (xs[0]) = v; let r = ''; for (const x of xs) r += (x ? 'T' : 'F') + (x === 'a'); return r; }
function cast(s: string, v: any): string { const xs = s.split(','); ((xs[0])!) = v; let r = ''; for (const x of xs) r += (x ? 'T' : 'F') + (x === 'a'); return r; }
function whole(s: string, v: any): string { const xs = s.split(','); (xs as any)[0] = v; let r = ''; for (const x of xs) r += (x ? 'T' : 'F') + (x === 'a'); return r; }
function counted(s: string): string { const xs = s.split(','); ++(xs[0]); (xs[1])++; let r = ''; for (const x of xs) r += (x ? 'T' : 'F') + typeof x; return r; }
function item(s: string, v: any): string { const xs = s.split(','); let y: any; [(xs[0]), y = ')'] = [v]; let r = y; for (const x of xs) r += (x ? 'T' : 'F') + typeof x; return r; }
function text(s: string, v: any): string { const xs = s.split(','); let y: any; [xs[0], y = ');'] = [v]; let r = y; for (const x of xs) r += (x ? 'T' : 'F') + typeof x; return r; }
function field(s: string, v: any): string { const xs = s.split(','); ({ a: (xs[0]) } = { a: v }); let r = ''; for (const x of xs) r += (x ? 'T' : 'F') + typeof x; return r; }
function inner(s: string, v: any): string { const xs = s.split(','); const put = (): void => { if (s) (xs[0]) = v; }; put(); let r = ''; for (const x of xs) r += (x ? 'T' : 'F') + typeof x; return r; }
function length(s: string): string { const xs = s.split(','); (xs.length) = 1; let r = ''; for (const x of xs) r += (x ? 'T' : 'F') + typeof x; return r + xs.length; }
for (const v of [null, 0, 'z', NaN, undefined]) for (const f of [group, cast, whole, item, text, field, inner]) { try { out.push(f('a,b', v)); } catch (e: any) { out.push(e.name); } }
out.push(counted('a,2'), length('a,b'));
// a reader that keeps or changes the array where it does not look like it
function later(xs: any, ys: any = xs): number { ys.push(0); return xs.length; }
function closure(xs: any, f: any = () => { xs[0] = 0; }): number { f(); return xs.length; }
function parts(xs: any, { a = xs }: any = {}): number { a[0] = 0; return xs.length; }
function within(xs: any): number { const f = (ys: any = xs) => { ys[0] = 0; }; f(); return xs.length; }
function given(xs: any): number { arguments[0][0] = 0; return xs.length; }
function count(xs: any, n: number = xs.length, first: any = xs[0]): string { return n + first + xs.length; }
function run(f: any, s: string): string { return kinds([f(s)]); }
function a1(s: string): string { const xs = s.split(','); later(xs); let r = ''; for (const x of xs) r += x ? 'T' : 'F'; return r; }
function a2(s: string): string { const xs = s.split(','); closure(xs); let r = ''; for (const x of xs) r += x ? 'T' : 'F'; return r; }
function a3(s: string): string { const xs = s.split(','); parts(xs); let r = ''; for (const x of xs) r += x ? 'T' : 'F'; return r; }
function a4(s: string): string { const xs = s.split(','); within(xs); let r = ''; for (const x of xs) r += x ? 'T' : 'F'; return r; }
function a5(s: string): string { const xs = s.split(','); given(xs); let r = ''; for (const x of xs) r += x ? 'T' : 'F'; return r; }
function a6(s: string): string { const xs = s.split(','); let r = count(xs); for (const x of xs) r += x ? 'T' : 'F'; return r; }
function a7(s: string): string { const xs = s.split(','); const count = (ys: any): void => { ys[0] = 0; }; count(xs); let r = ''; for (const x of xs) r += x ? 'T' : 'F'; return r; }
function a8(s: string): string { const xs = s.split(','); let r = ''; { const count = (ys: any): void => { ys[0] = 0; }; count(xs); } for (const x of xs) r += x ? 'T' : 'F'; return r; }
for (const f of [a1, a2, a3, a4, a5, a6, a7, a8]) for (const s of ['a,b', ',b', '']) { try { out.push(f(s)); } catch (e: any) { out.push(e.name); } }
export function probe(): string { return out.join('\n'); }
"#;
const ARRAYS_NODE: &str = r#"FfalseTfalse
FfalseTfalse
FfalseTfalse
)FobjectTstring
);FobjectTstring
FobjectTstring
FobjectTstring
FfalseTfalse
FfalseTfalse
FfalseTfalse
)FnumberTstring
);FnumberTstring
FnumberTstring
FnumberTstring
TfalseTfalse
TfalseTfalse
TfalseTfalse
)TstringTstring
);TstringTstring
TstringTstring
TstringTstring
FfalseTfalse
FfalseTfalse
FfalseTfalse
)FnumberTstring
);FnumberTstring
FnumberTstring
FnumberTstring
FfalseTfalse
FfalseTfalse
FfalseTfalse
)FundefinedTstring
);FundefinedTstring
FundefinedTstring
FundefinedTstring
FnumberTnumber
Tstring1
TTF
FTF
FF
FT
FT
F
FT
FT
F
FT
FT
F
FT
FT
F
2a2TT
22FT
11F
FT
FT
F
FT
FT
F"#;

/// J105-PT111: an element written behind parentheses, a `!` or a pattern's default, and an array a function that only
/// seems to read it keeps in a default, a closure or `arguments`.
#[test]
fn hidden_writes_answer_as_node_does() {
    both("pt111_arrays", ARRAYS, ARRAYS_NODE);
}

const MARKS: &str = r#"const out: string[] = [];
const LINE = /^[0-9]+$/m;
const LONG = /([0-9]+)x/;
const ANY = /^[0-9]+$/i;
function line(s: string): any { return LINE.test(s) ? Number(s) : 'no'; }
function any(s: string): any { return ANY.test(s) ? Number(s) : 'no'; }
function long(s: string): any { const m = LONG.exec(s); if (!m) return 'no'; return Number(m[1]) + 1; }
for (const s of ['5', '5\nq', 'q\n7', '1_0', '08']) out.push(String(line(s)), String(any(s)));
for (const s of ['999999999999999x', '9999999999999999x', '9007199254740993x', '99999999999999999999x', '000000000000000000012x']) out.push(String(long(s)));
class Walk { text: string; constructor(text: string) { this.text = text; }
  each(n: number): number[] { const text = this.text; const fs: any[] = []; let at = 0; while (at < text.length && at < n) { const k = at; fs.push(() => k + n); at += 1; } n = 10; return fs.map((f) => f()); } }
const w = new Walk('abc');
for (const n of [0, 2, 9, 1.5, '2', null] as any[]) { out.push(w.each(n).join(',')); }
export function probe(): string { return out.join('\n'); }
"#;
const MARKS_NODE: &str = r#"5
5
NaN
no
NaN
no
no
no
8
8
1000000000000000
10000000000000000
9007199254740992
100000000000000000000
13

10,11
10,11,12
10,11
10,11
"#;

/// J105-PT111: a digit pattern with a flag, a group of more digits than a double holds, a method whose loop makes
/// functions.
#[test]
fn flags_long_groups_and_closures_answer_as_node_does() {
    both("pt111_marks", MARKS, MARKS_NODE);
}

const FORMS: &str = r#"const DIGITS = /^[0-9]+$/;
const LOOSE = /^[0-9]*$/;
const PAIR = /([0-9]+) ([0-9]*)/;
const WORDS = /[a-z]+/g;
export class Reader {
  text: string;
  constructor(text: string) { this.text = text; }
  scan(from: number, single: boolean): number {
    const text = this.text;
    let at = from;
    let n = 0;
    while (at < text.length) { at += 1; n += 1; if (single && n === 3) break; }
    return n + this.text.length;
  }
  straight(from: number): number { return from + this.text.length; }
  many(k: number): number[] { const fs = [1, 2]; for (const f of fs) { const g = () => { let t = 0; t += k; return t; }; fs[0] = g(); } return fs; }
}
function size(xs: string[]): number { return xs.join('').length; }
function first(xs: string[]): void { xs[0] = 1 as never; }
export function words(text: string): number {
  let found: string[] = text.match(WORDS) ?? [];
  let n = size(found);
  for (const w of found) if (w.startsWith('a')) n += 1;
  return n;
}
export function lost(text: string): number {
  let found: string[] = text.match(WORDS) ?? [];
  let n = 0;
  first(found);
  for (const v of found) if (v.startsWith('b')) n += 1;
  return n;
}
export function digits(s: string): number { return DIGITS.test(s) ? Number(s) : 0; }
export function loose(s: string): number { return LOOSE.test(s) ? Number(s) : 0; }
export function pair(s: string): number { const m = PAIR.exec(s); if (m === null) return 0; return Number(m[1]) + Number(m[2]); }
export function both(a: any, b: any): number { if (a && b) return 1; const c = a && b; return c ? 2 : 3; }
"#;

/// The forms the facts take, and the text that stays where nothing is proven.
#[test]
fn a_fact_changes_the_text_only_where_it_is_proven() {
    let code = compiled(FORMS);
    for has in [
        // the test reads locals: the field once, the parameters
        "        text = self.text\n        if type(from_) is int and -2147483648 <= from_ <= 2147483648 and type(single) is bool and type(text) is str:\n",
        "if single and n == 3:",
        // the body as it was, for any other value; the field is read again, not taken as proven
        "if _js_truthy(single) and n == 3:",
        "_js_len(self.text))",
        "    for w in found:\n        if w.startswith(\"a\"):",
        "_js_m_startsWith(v, \"b\")",
        "_js_double_out(float(s))",
        "(int(_js_h",
        "    if _js_truthy(a) and _js_truthy(b):",
        "c = _js_and_value(a, b)",
    ] {
        assert!(code.contains(has), "{has}\n{code}");
    }
    assert_eq!(
        code.matches("float(").count(),
        code.matches("_js_double_out(float(s))").count()
    );
    assert_eq!(
        code.matches("(int(_js_h").count(),
        code.matches("PAIR.program.quick.search").count()
    );
    // no loop, or a function inside: one body
    assert_eq!(
        code.matches("def straight(self, from_):\n        return")
            .count(),
        1
    );
    let many = &code[code.find("def many(").unwrap()..];
    assert!(
        !many[..many.find("\n\n").unwrap()].contains("type(k) is int and -2147483648"),
        "{code}"
    );
}
