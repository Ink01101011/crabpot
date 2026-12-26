//! J105-PT1: a constructor parameter property (`public` / `private` / `protected` / `readonly` / `override`) is a
//! field of the class. Node's type stripping rejects the syntax, so each answer is what Node 26.13.0 prints for
//! the ES2022 output of tsc 5.9.3: the properties are declared before the class's own fields, in parameter order,
//! and assigned after these ran (after `super(...)` in a derived class).
mod b3_support;

const MODIFIERS: &[&str] = &[
    "public",
    "private",
    "protected",
    "readonly",
    "public readonly",
    "private readonly",
    "protected readonly",
];

/// (name, source, Node's answer)
const CASES: &[(&str, &str, &str)] = &[
    // own keys: the parameter properties first, then the fields; one assigned `undefined` is there
    (
        "order",
        r##"export class P { a = 1; b: unknown; c = 'z'; constructor(public x: number, k: number, readonly y: number = x + k, private z?: string) { this.a += this.x; } zz(): unknown { return this.z; } }
export function probe(): string {
  const r: unknown[] = [];
const p = new P(1, 2); r.push(Object.keys(p), p.y, p.a, 'z' in p, p.zz() === undefined, Object.entries(new P(1, 2, 3, 'q'))); const c = { ...p }; r.push(Object.keys(c)); for (const k in p) r.push(k); r.push(p.hasOwnProperty('x'));
  return JSON.stringify(r);
}
"##,
        r##"[["x","y","z","a","b","c"],3,2,true,true,[["x",1],["y",3],["z","q"],["a",2],["b",null],["c","z"]],["x","y","z","a","b","c"],"x","y","z","a","b","c",true]"##,
    ),
    // a field initializer finds them declared and `undefined`; a function it makes reads the value
    (
        "init_reads",
        r##"let seen: unknown[] = [];
function look(o: { x?: unknown }): number { seen.push(o.x === undefined, Object.keys(o).join()); return 2; }
export class P { // @ts-ignore
  a = this.x; f = () => this.x; b = look(this); c = this.get(); constructor(public x: number) { seen.push(this.x); } get(): unknown { return this.x; } }
export function probe(): string {
  const r: unknown[] = [];
const p = new P(5); r.push(p.a === undefined, p.f(), p.b, p.c === undefined, Object.keys(p)); r.push(seen);
  return JSON.stringify(r);
}
"##,
        r##"[true,5,2,true,["x","a","f","b","c"],[true,"x,a,f",5]]"##,
    ),
    // after `super(...)`, behind the base class's own keys, statements before `super`
    (
        "sub",
        r##"class B { b = 1; constructor(readonly q: number) {} }
export class P extends B { c = 3; constructor(public x: number, q: number) { const t = q * 2; super(t); this.c += this.x; } sum(): number { return this.x + this.c; } }
export class Q extends P { constructor(public w = 'w') { super(1, 2); } }
export function probe(): string {
  const r: unknown[] = [];
const p = new P(1, 2); r.push(Object.keys(p), p.sum(), JSON.stringify(p), p.q); const q = new Q(); r.push(Object.entries(q), q.sum(), q instanceof B);
  return JSON.stringify(r);
}
"##,
        r##"[["q","b","x","c"],5,"{\"q\":4,\"b\":1,\"x\":1,\"c\":4}",4,[["q",4],["b",1],["x",1],["c",4],["w","w"]],5,true]"##,
    ),
    // defaults that read a parameter before them, and close over it
    (
        "closure_default",
        r##"export class P { constructor(public x: number, readonly f: () => number = () => x, public d = f()) { x = 10; } }
export function probe(): string {
  const r: unknown[] = [];
const p = new P(1); r.push(p.f(), p.d, p.x, Object.keys(p));
  return JSON.stringify(r);
}
"##,
        r##"[10,1,1,["x","f","d"]]"##,
    ),
    // the value the parameter had when the body began; one object, two names
    (
        "mutated",
        r##"export class P { get2: () => number; constructor(public x: number, public o: number[]) { x = x + 1; o.push(x); this.get2 = () => x; x++; } }
export function probe(): string {
  const r: unknown[] = [];
const a = [1]; const p = new P(1, a); a.push(9); r.push(p.x, p.get2(), p.o, p.o === a); p.o.push(3); r.push(a);
  return JSON.stringify(r);
}
"##,
        r##"[1,3,[1,2,9,3],true,[1,2,9,3]]"##,
    ),
    // many instances, one inside another
    (
        "loop",
        r##"export class P { constructor(readonly i: number, readonly next: P | null = null) {} depth(): number { return this.next === null ? 1 : 1 + this.next.depth(); } }
export function probe(): string {
  const r: unknown[] = [];
let p: P | null = null; const all: P[] = []; for (let i = 0; i < 4; i++) { p = new P(i, p); all.push(p); } r.push(p!.depth(), all.map((q) => q.i), JSON.stringify(p));
  return JSON.stringify(r);
}
"##,
        r##"[4,[0,1,2,3],"{\"i\":3,\"next\":{\"i\":2,\"next\":{\"i\":1,\"next\":{\"i\":0,\"next\":null}}}}"]"##,
    ),
    // classes made in blocks and functions, class expressions
    (
        "local",
        r##"
export function probe(): string {
  const r: unknown[] = [];
const k = 3; { class L { m = 1; constructor(public v: number) {} } r.push(JSON.stringify(new L(k)), Object.keys(new L(2))); } { class L { constructor(private v: string = 'b') {} get(): string { return this.v; } } r.push(new L().get()); }
  const E = class { constructor(public z: number) {} }; r.push(new E(3).z, Object.keys(new E(1)));
  const mk = (n: number) => { class M { constructor(public n2: number) {} s(): number { return this.n2 + n; } } return new M(n); }; r.push(mk(1).s(), mk(5).s());
  return JSON.stringify(r);
}
"##,
        r##"["{\"v\":3,\"m\":1}",["v","m"],"b",3,["z"],2,10]"##,
    ),
    // builtin names as parameter properties
    (
        "shadow",
        r##"const x = 'mod'; const Map = 1;
export class P { y = String(this.k); constructor(public Array: number, readonly JSON: string, public Object: string, public k: string) { } t(): string { return this.JSON + this.Object + this.Array + x + Map; } }
export function probe(): string {
  const r: unknown[] = [];
const p = new P(1, 'j', 'o', 'k'); r.push(p.t(), Object.keys(p), p.y);
  return JSON.stringify(r);
}
"##,
        r##"["jo1mod1",["Array","JSON","Object","k","y"],"undefined"]"##,
    ),
    // names Python keeps for itself
    (
        "names",
        r##"export class P { constructor(public from: number, public lambda: number, public self: number, public None: number, public _: number, public len: number, public print: number) {} all(): number { return this.from + this.lambda + this.self + this.None + this._ + this.len + this.print; } }
export function probe(): string {
  const r: unknown[] = [];
const p = new P(1, 2, 3, 4, 5, 6, 7); r.push(p.all(), Object.keys(p), p.from, p.self, p.len);
  return JSON.stringify(r);
}
"##,
        r##"[28,["from","lambda","self","None","_","len","print"],1,3,6]"##,
    ),
    // functions an instance holds, `toString` and `valueOf` among them
    (
        "ownmeth",
        r##"export class P { constructor(public toString: () => string, public valueOf: () => number, readonly send: { size: number; get(k: string): string }) {} }
export function probe(): string {
  const r: unknown[] = [];
const p = new P(() => 'str', () => 41, { size: 3, get: (k) => k + '!' }); r.push(`${p}`, (p as unknown as number) * 1, p.send.size, p.send.get('a'));
  return JSON.stringify(r);
}
"##,
        r##"["str",41,3,"a!"]"##,
    ),
    // a private one called and pushed to
    (
        "call",
        r##"export class P { n = 0; constructor(private readonly send: (a: string) => string, readonly log: string[] = []) {} go(): string { this.log.push('x'); return this.send('hi') + this.log.length; } }
export function probe(): string {
  const r: unknown[] = [];
const p = new P((a) => a + a); r.push(p.go(), p.go(), p.log); r.push(new P(String).go());
  return JSON.stringify(r);
}
"##,
        r##"["hihi1","hihi2",["x","x"],"hi1"]"##,
    ),
    // one typed as an async function, awaited through `this`
    (
        "async",
        r##"export class S { constructor(readonly send: ((a: string) => Promise<string>) | null, private n: number = 2) {} async go(): Promise<string> { if (this.send === null) return 'none'; let o = ''; for (let i = 0; i < this.n; i++) o += await this.send('a' + i); return o; } }
async function ask(a: string): Promise<string> { return a + '.'; }
export async function probe(): Promise<string> { const s = new S(ask); return JSON.stringify([await s.go(), await new S(null).go(), await new S(async (a) => a + '?', 3).go(), await s.send!('z'), Object.keys(s)]); }
"##,
        r##"["a0.a1.","none","a0?a1?a2?","z.",["send","n"]]"##,
    ),
    // on Error subclasses, `message`, `name` and `cause` among them
    (
        "errkeys",
        r##"export class E extends Error { constructor(readonly code: string, readonly message: string, options?: ErrorOptions) { super('base ' + message, options); } }
export class F extends Error { name = 'F'; constructor(message: string, public cause: unknown = 5) { super(message, { cause: 1 }); } }
export class G extends Error { constructor(public name: string) { super('m'); } }
export function probe(): string {
  const r: unknown[] = [];
const e = new E('C', 'msg'); r.push(Object.keys(e), e.message, String(e), JSON.stringify(e)); const f = new F('q'); r.push(Object.keys(f), f.cause, String(f)); const g = new G('nm'); r.push(String(g), Object.keys(g)); try { throw e; } catch (x) { r.push(x instanceof E && x.code); }
  return JSON.stringify(r);
}
"##,
        r##"[["message","code"],"msg","Error: msg","{\"message\":\"msg\",\"code\":\"C\"}",["cause","name"],5,"F: q","nm: m",["name"],"C"]"##,
    ),
    // numbers a default computes
    (
        "floats",
        r##"export class P { constructor(public a: number, public h: number = a / 2, readonly z: number = -0) {} }
export function probe(): string {
  const r: unknown[] = [];
const p = new P(4); r.push(p.h, String(p.h), Object.is(p.z, -0), `${p.h}`, [1, 2, 3][p.h]); p.h += 0.5; r.push(p.h);
  return JSON.stringify(r);
}
"##,
        r##"[2,"2",true,"2",3,2.5]"##,
    ),
    // overload signatures, `length`
    (
        "overload",
        r##"export class P { constructor(x: number); constructor(x: string, y: number); constructor(public x: number | string, public y?: number) {} }
export function probe(): string {
  const r: unknown[] = [];
r.push(Object.keys(new P(1)), new P('a', 2).y, P.length);
  return JSON.stringify(r);
}
"##,
        r##"[["x","y"],2,2]"##,
    ),
    // beside patterns
    (
        "destr",
        r##"export class P { constructor({ a }: { a: number }, public x: number = a, [q]: number[] = [3], readonly z = q) {} }
export function probe(): string {
  const r: unknown[] = [];
r.push(Object.entries(new P({ a: 5 })));
  return JSON.stringify(r);
}
"##,
        r##"[[["x",5],["z",3]]]"##,
    ),
    // beside private and static members
    (
        "priv",
        r##"export class P { #s = 1; static n = 0; constructor(private x: number, readonly y: string) { P.n++; this.#s += x; } get s(): number { return this.#s; } }
export function probe(): string {
  const r: unknown[] = [];
const p = new P(2, 'y'); r.push(p.s, P.n, Object.keys(p), P.length, P.name);
  return JSON.stringify(r);
}
"##,
        r##"[3,1,["x","y"],2,"P"]"##,
    ),
];

fn answers(name: &str, source: &str, node: &str) {
    let sources = [("src/main.ts", source)];
    let want = format!("{node}\n");
    let split = b3_support::try_run_split(name, &sources, "main");
    assert_eq!(split.as_ref(), Ok(&want), "{name}, split");
    let inlined = b3_support::try_run_inlined(name, &sources, "main");
    assert_eq!(inlined.as_ref(), Ok(&want), "{name}, inlined");
}

/// `class <head> { constructor(<parameter>) { <body> } }`, built with 7, and with no argument where
/// the parameter has a default.
fn each_modifier(name: &str, head: &str, body: &str) {
    for modifier in MODIFIERS {
        for default in ["", " = 4"] {
            let again = if default.is_empty() {
                ""
            } else {
                ", new P().get()"
            };
            let source = format!(
                "class {head} {{\n  constructor({modifier} x: number{default}) {{ {body} }}\n  get(): number {{ return this.x; }}\n}}\n\
                 export function probe(): string {{ const p = new P(7); return JSON.stringify([p, Object.keys(p), p.get() + 1, String(p){again}]); }}\n"
            );
            let text = if body.is_empty() {
                "[object Object]"
            } else {
                "Error: e7"
            };
            let last = if default.is_empty() { "" } else { ",4" };
            let node = format!("[{{\"x\":7}},[\"x\"],8,\"{text}\"{last}]");
            answers(name, &source, &node);
        }
    }
}

#[test]
fn every_modifier_makes_a_field() {
    each_modifier("b3pp_plain", "P", "");
}

#[test]
fn every_modifier_makes_a_field_of_an_error_subclass() {
    each_modifier("b3pp_error", "P extends Error", "super('e' + x);");
}

#[test]
fn parameter_properties_answer_as_node() {
    for (name, source, node) in CASES {
        answers(name, source, node);
    }
}

/// (name, source, Node's answer): what the rest of the program knows of the property (`types::class_infos`,
/// `reflect_flow`).
const KNOWN: &[(&str, &str, &str)] = &[
    // a subclass reads and writes it
    (
        "inherit",
        r##"export class B { constructor(protected readonly q: number, public name2: string = 'n') {} }
export class P extends B { twice(): number { return this.q * 2; } set(): void { this.name2 += '!'; } }
export class R2 extends P { constructor(q: number) { super(q); } three(): number { return this.q * 3; } }
export function probe(): string {
  const r: unknown[] = [];
const p = new P(4); p.set(); r.push(p.twice(), p.name2, new R2(5).three(), Object.keys(new R2(1)));
  return JSON.stringify(r);
}
"##,
        r##"[8,"n!",15,["q","name2"]]"##,
    ),
    // an own property hides a base class's accessor
    (
        "acc_base",
        r##"let log: unknown[] = [];
export class B { get x(): number { log.push('get'); return 1; } set x(v: number) { log.push('set'); } peek(): number { return this.x; } }
export class P extends B { // @ts-ignore
  constructor(public x: number) { super(); } }
export function probe(): string {
  const r: unknown[] = [];
const p = new P(4); r.push(p.x, p.peek(), Object.keys(p)); p.x = 9; r.push(p.x, new B().x, log);
  return JSON.stringify(r);
}
"##,
        r##"[4,4,["x"],9,1,["get"]]"##,
    ),
    // and a getter alone
    (
        "acc_get_only",
        r##"export class B { get x(): number { return 1; } peek(): number { return this.x; } }
export class P extends B { g = 1; h = String(this.g); // @ts-ignore
  constructor(readonly x: number) { super(); } }
export function probe(): string {
  const r: unknown[] = [];
const p = new P(4); r.push(p.x, p.peek(), Object.keys(p));
  return JSON.stringify(r);
}
"##,
        r##"[4,4,["x","g","h"]]"##,
    ),
    // a subclass's getter is hidden too
    (
        "acc_sub",
        r##"export class B { constructor(public x: number) {} raw(): number { return this.x; } }
export class P extends B { // @ts-ignore
  get x(): number { return 100; } }
export function probe(): string {
  const r: unknown[] = [];
const p = new P(4); r.push(p.x, p.raw(), Object.keys(p));
  return JSON.stringify(r);
}
"##,
        r##"[4,4,["x"]]"##,
    ),
    // an object a default made changes its prototype
    (
        "refl2",
        r##"export class P { constructor(public o: Record<string, unknown> = {}) { } fr(): boolean { Object.freeze(this.o); return Object.isFrozen(this.o); } proto(): void { Object.setPrototypeOf(this.o, { inh: 1 }); } }
export function probe(): string {
  const r: unknown[] = [];
const p = new P(); p.proto(); r.push(p.o.inh, p.fr(), JSON.stringify(p));
  return JSON.stringify(r);
}
"##,
        r##"[1,true,"{\"o\":{}}"]"##,
    ),
    // a static method of the name
    (
        "static_same",
        r##"class B { static x(): string { return 's'; } } export class P extends B { constructor(public x: number) { super(); } }
export function probe(): string {
  const r: unknown[] = [];
r.push(P.x(), new P(1).x);
  return JSON.stringify(r);
}
"##,
        r##"["s",1]"##,
    ),
];

#[test]
fn what_is_known_of_a_field_is_known_of_the_property() {
    for (name, source, node) in KNOWN {
        answers(name, source, node);
    }
}

#[test]
fn another_module_reads_an_inherited_one() {
    let sources = [
        (
            "src/base.ts",
            r##"export class B { constructor(protected readonly q: number, public t: string[] = []) {} }
"##,
        ),
        (
            "src/main.ts",
            r##"import { B } from './base.js';
export class P extends B { constructor(public own: string) { super(3); } go(): string { this.t.push(this.own); return this.q + this.t.join(); } }
export function probe(): string { const p = new P('o'); return JSON.stringify([p.go(), p.go(), Object.keys(p), p.t]); }
"##,
        ),
    ];
    let node = r##"["3o","3o,o",["q","t","own"],["o","o"]]"##;
    assert_eq!(
        b3_support::try_run_split("b3pp_mods", &sources, "main"),
        Ok(format!("{node}\n"))
    );
}

/// A base constructor that returns another object: the property would be set on that. Refused at run time.
#[test]
fn a_returned_base_object_is_loud() {
    let source = "const other = { o: 1 };\nclass B { constructor() { return other as unknown as B; } }\n\
                  class P extends B { constructor(public x: number) { super(); } }\n\
                  export function probe(): string { return JSON.stringify(new P(3)); }\n";
    let stderr =
        b3_support::try_run("b3pp_rebound", &[("src/main.ts", source)], "main").unwrap_err();
    assert!(stderr.contains("crabpot: "), "{stderr}");
}

/// tsc's TS2300: another member of the name, or a function of the body tsc's assignment would read.
#[test]
fn a_second_declaration_of_the_name_is_refused() {
    for class in [
        "class P { x = 1; constructor(public x: number) {} }",
        "class P { constructor(public x: number) {} x = 1; }",
        "class P { x(): number { return 1; } constructor(public x: number) {} }",
        "class P { constructor(public x: number) {} get x(): number { return 1; } }",
        "class P { constructor(public x: number) {} set x(v: number) {} }",
        "class P { declare x: number; constructor(public x: number) {} }",
        "class P { constructor(public x: unknown) { function x(): void {} } }",
    ] {
        let source = format!("export {class}\n");
        b3_support::refused(&[("src/main.ts", &source)], "duplicate class member");
    }
}

/// A name Python would read otherwise is refused, as for a field.
#[test]
fn a_name_no_field_may_have_is_refused() {
    for name in ["$a", "é"] {
        let source = format!("export class P {{ constructor(public {name}: number) {{}} }}\n");
        b3_support::refused(&[("src/main.ts", &source)], "class member key");
    }
}

/// A `[[python_args]]` class: the property is written as the constructor's own `this.x = x` is.
#[test]
fn a_python_args_class_takes_one() {
    const ROWS: &str = "[[python_args]]\nmodule = \"t.ts\"\nname = \"AppError\"\nwhy = \"Python is the reference.\"\n";
    let host = crabpot::host::Host::parse(ROWS, std::path::Path::new(".")).unwrap();
    let options = crabpot::Options {
        host: std::sync::Arc::new(host),
        ..crabpot::Options::default()
    };
    let init = |ctor: &str| {
        let source = format!("export class AppError extends Error {{ constructor({ctor} }} }}\n");
        let code = crabpot::compile(&source, "t.ts", &options).unwrap_or_else(|l| panic!("{l:?}"));
        let body = code.split("class AppError(").nth(1).unwrap();
        let from = body.find("def __init__").unwrap();
        body[from..].split("\n\n").next().unwrap().to_string()
    };
    assert_eq!(
        init("message: string, readonly code: string) { super(message, code);"),
        init("message: string, code: string) { super(message, code); this.code = code;"),
    );
}
