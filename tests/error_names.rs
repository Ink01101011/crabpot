//! J105-PT105: what an error is called and what is one, and when a class sets its fields. Every expected answer is
//! Node 26.13.0's, measured on tsc 5.9.3's ES2022 output; a host's exception stands for the raw error Node throws.
mod b3_support;

use std::process::Command;
use std::sync::Arc;

const ADAPTERS: &str = r#"import shutil


def made(kind):
    if kind == "words":
        return TypeError("Cannot read properties of null (reading 'x')")
    return {"missing": FileNotFoundError(2, "gone"), "library": shutil.Error("no"), "key": KeyError("k"),
            "value": ValueError("v"), "range": OverflowError("o")}[kind]


def h_error(kind, *_): return made(kind)
def h_fail(kind, *_): raise made(kind)
"#;

/// What `probe()` of `source` prints, split and inlined (they must agree), beside the host rows `error` and `fail`.
fn hosted(source: &str) -> String {
    static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let answers = [false, true].map(|inlined| {
        let next = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!("crabpot-pt105-{}-{next}", std::process::id()));
        let package = dir.join("pkg");
        std::fs::create_dir_all(&package).unwrap();
        std::fs::write(dir.join("adapters.py"), ADAPTERS).unwrap();
        let mut rows = "adapter_source = \"adapters.py\"\n".to_string();
        for name in ["error", "fail"] {
            rows += &format!(
                "[[adapter]]\nmodule = \"src/io.ts\"\nname = \"{name}\"\npy_name = \"h_{name}\"\nkind = \"function\"\nwhy = \"a test row\"\n"
            );
        }
        let options = crabpot::Options {
            runtime_module: (!inlined).then(|| "._crabpot_runtime".to_string()),
            host: Arc::new(crabpot::host::Host::parse(&rows, &dir).unwrap()),
            ..crabpot::Options::default()
        };
        let modules = crabpot::compile_modules(&[("src/main.ts", source)], &options)
            .unwrap_or_else(|lines| panic!("refused:\n{}\n{source}", lines.join("\n")));
        let write = |name: &str, text: &str| std::fs::write(package.join(name), text).unwrap();
        write("__init__.py", "");
        write("main.py", &modules[0].code);
        write("_crabpot_adapters.py", ADAPTERS);
        if !inlined {
            let runtime = Some("._crabpot_runtime");
            for (file, text) in crabpot::runtime_files("_crabpot_runtime", runtime, &options.host) {
                write(&file, &text);
            }
        }
        let python = std::env::var("CRABPOT_PYTHON").unwrap_or_else(|_| "python3".into());
        let out = Command::new(python)
            .current_dir(&dir)
            .args(["-c", "import pkg.main as m\nprint(m.probe())"])
            .output()
            .unwrap();
        std::fs::remove_dir_all(&dir).unwrap();
        let err = String::from_utf8_lossy(&out.stderr);
        assert!(out.status.success(), "{err}\n{source}");
        String::from_utf8(out.stdout).unwrap().trim_end().to_string()
    });
    assert_eq!(answers[0], answers[1], "split and inlined: {source}");
    answers[0].clone()
}

/// Every way to read the class of an error, and its name.
const READS: &[&str] = &[
    "e.constructor.name",
    "((c: any): string => c.name)(e.constructor)",
    "e?.constructor?.name",
    "e['constructor'].name",
    "e[key].name",
    "((o: any): string => { const { constructor: c } = o; return c.name; })(e)",
    "((o: any): string => { const { constructor: { name } } = o; return name; })(e)",
    "(e.constructor === Error ? 'Error' : e.constructor === TypeError ? 'TypeError' : 'neither')",
    "(e['constructor'] === e.constructor && e instanceof e.constructor ? e.constructor.name : 'two answers')",
];

#[test]
fn a_hosts_exception_has_the_name_its_instanceof_says() {
    let reads = READS.join(", ");
    let source = format!(
        "import {{ error, fail }} from './io.js';
const key = ['constr', 'uctor'].join('');
const reads = (e: any): string => [...new Set<string>([{reads}])].join('/');
export function probe(): string {{
  const out: string[] = [];
  for (const k of ['missing', 'library', 'key', 'value', 'range', 'words']) out.push(reads(error(k)));
  for (const k of ['missing', 'library', 'words']) {{ try {{ fail(k); }} catch (e) {{ out.push(reads(e)); }} }}
  return out.join(' ');
}}
"
    );
    assert_eq!(
        hosted(&source),
        "Error Error Error Error Error TypeError Error Error TypeError"
    );
}

#[test]
fn a_hosts_exception_is_tagged_an_error() {
    let source = "import { error } from './io.js';
export function probe(): string { const e: any = error('missing'); return `${(Error as any).isError(e)} ${Object.prototype.toString.call(e)}`; }
";
    assert_eq!(hosted(source), "true [object Error]");
}

/// `probe` of a program without a host, in both layouts.
fn plain(name: &str, source: &str) -> String {
    let split = b3_support::try_run_split(name, &[("src/main.ts", source)], "main")
        .unwrap_or_else(|e| panic!("{e}\n{source}"));
    let inlined = b3_support::try_run_inlined(name, &[("src/main.ts", source)], "main")
        .unwrap_or_else(|e| panic!("{e}\n{source}"));
    assert_eq!(split, inlined, "split and inlined: {source}");
    split.trim_end().to_string()
}

/// `Object.create(Error.prototype)` ran no constructor: it inherits from Error and is none.
#[test]
fn an_object_made_from_an_error_prototype_is_no_error() {
    let source = "class My extends Error { x = 1; }
class Sub extends My { #q = 2; get q(): number { return this.#q; } constructor(m: string) { super(m); this.name = 'S'; } }
const is = (e: any): string => `${(Error as any).isError(e) ? 'error' : 'no'}${Object.prototype.toString.call(e)}`;
export function probe(): string {
  const out: string[] = [];
  for (const C of [Error, TypeError, My, Sub] as any[]) { const a = Object.create(C.prototype); out.push(is(a), String(a instanceof C && a instanceof Error), JSON.stringify(a), Object.keys(a).join()); }
  for (let i = 0; i < 3; i++) out.push(is(i % 2 ? new My('m') : Object.create(My.prototype)));
  out.push(is(new Error()), is(new Sub('s')), is(new RangeError('')), is(Object.freeze(Object.create(Error.prototype))));
  const a = Object.create(Error.prototype, { z: { value: 1, enumerable: true } });
  const f = (Error as any).isError;
  out.push(JSON.stringify({ ...a }), [a, new Error('q')].map((e) => f(e)).join(), is(new Proxy(new Error('x'), {})), is(Error.prototype));
  try { throw a; } catch (e) { out.push(is(e), String(e === a)); }
  return out.join(' ');
}
";
    let no = "no[object Object]";
    let made = format!("{no} true {{}} ");
    let yes = "error[object Error]";
    let expected = format!(
        "{made} {made} {made} {made} {no} {yes} {no} {yes} {yes} {yes} {no} {{\"z\":1}} false,true {no} {no} {no} true"
    );
    assert_eq!(plain("pt105_made", source), expected);
}

const LOG: &str = "const said: string[] = [];
const log = (s: any): any => { said.push(String(s)); return s; };
const run = (make: () => unknown): string => { said.length = 0; try { make(); } catch (e) { said.push(`! ${(e as Error).message}`); } return said.join(); };
";

/// (class or classes, what makes one, what ran in Node)
const ORDERS: &[(&str, &str, &str)] = &[
    (
        "class A { f = log('f'); #g = log('g'); constructor(b = log('b'), { x = log('x') }: any = {}, [y]: any = [log('y')]) { log(`body${this.#g}`); } }",
        "new A()",
        "f,g,b,x,y,bodyg",
    ),
    // a default that throws: the fields have run
    (
        "class A { f = log('f'); constructor(b: any = (() => { throw new Error('default'); })()) { log(b); } }",
        "new A()",
        "f,! default",
    ),
    (
        "class A { f = log('f'); constructor({ x }: any) { log(x); } }",
        "new A({ get x() { return log('getter'); } })",
        "f,getter,getter",
    ),
    // a default that reads what `this` has by then, its values made without a call
    (
        "class A { f = 1; #p = 7; g = (): number => this.#p; #m(): number { return this.#p + 1; } constructor(a = this.f, b = this.g(), c = this.#m()) { log([a, b, c]); } }",
        "new A()",
        "1,7,8",
    ),
    (
        "class A { #m(x: number): number { return x * 2; } constructor(b = this.#m(4)) { log(b); } }",
        "new A()",
        "8",
    ),
    // tsc: the parameter properties are declared, the fields set, the defaults run, the properties assigned
    (
        "class A { a = log('a'); b = log(typeof (this as any).x); constructor(public x = log('x'), y = Object.keys(this).join('+'), private z = () => x + y) { x = 'X'; log(this.z()); log(this.x); } }",
        "new A()",
        "a,undefined,x,Xx+z+a+b,x",
    ),
    (
        "class A { constructor(public a: any = log('a'), public b: any = (this as any).a === undefined ? 'none' : 'set') { log(this.b); } }",
        "new A()",
        "a,none",
    ),
    // a derived class: the defaults, then `super()`, then the fields; its base is a base class
    (
        "class B { f = log('bf'); constructor(b = log('bb')) { log('bbody'); } }
class D extends B { g = log('dg'); constructor(b = log('db')) { log('pre'); super(); log('dbody'); } }
class E extends D { h = log('eh'); constructor(public z = log('ez')) { super(); log(this.z); } }",
        "new E()",
        "ez,db,pre,bf,bb,bbody,dg,dbody,eh,ez",
    ),
    (
        "class A extends Error { f = log('f'); constructor(b = log('b')) { super(b); log(this.f); } }",
        "new A()",
        "b,f,f",
    ),
    // static blocks and fields ran with the class; many instances, one inside another
    (
        "class A { static { said.push('block'); } static s = log('s'); f = log(said.length); constructor(b = log('b')) {} }",
        "for (let i = 0; i < 2; i++) new A()",
        "0,b,2,b",
    ),
    (
        "const st = { n: 0 }; class A { next: any; id = ++st.n; constructor(d = 2, next: any = d > 0 ? new A(d - 1) : null) { this.next = next; log(this.id); } }",
        "new A()",
        "3,2,1",
    ),
    // two reads of a binding: the one that is read too early says which was first
    (
        "class A { f = late1; constructor(b = late2) {} }
const early = run(() => new A()); const late1 = 1; const late2 = 2;",
        "log(early)",
        "! Cannot access 'late1' before initialization",
    ),
    // a value that only looks made: a `Map` of the program's, a template that calls `toString`
    (
        "class Map { constructor() { log('map'); } } class A { m = new Map(); constructor(b = log('b')) {} }",
        "new A()",
        "map,b",
    ),
    (
        "class A { f = `${{ toString() { return log('text'); } }}`; constructor(b = log('b')) {} }",
        "new A()",
        "text,b",
    ),
];

#[test]
fn a_base_class_sets_its_fields_before_its_defaults_run() {
    for (at, (classes, make, says)) in ORDERS.iter().enumerate() {
        let source = format!(
            "{LOG}{classes}\nexport function probe(): string {{ return run(() => {{ {make}; }}); }}\n"
        );
        assert_eq!(
            plain(&format!("pt105_order{at}"), &source),
            *says,
            "{source}"
        );
    }
}

/// Where no order can be told apart the parameters stay before the fields: the text of a plain class does not move.
#[test]
fn a_class_whose_order_cannot_be_told_keeps_its_text() {
    let first = |class: &str| {
        let source = format!("const at = (): number => 1;\nexport {class}\n");
        let modules = crabpot::compile_modules(&[("src/main.ts", &source)], &b3_support::options())
            .unwrap_or_else(|l| panic!("{l:?}"));
        let code = modules[0].code.clone();
        let init = code.split("def __init__").nth(1).unwrap().to_string();
        let field = init.find("self.f = ").unwrap();
        field < init.find("b is _JS_UNDEFINED").unwrap()
    };
    for class in [
        "class A { f = 0; g: number[] = []; constructor(b = at()) {} }",
        "class A { f = new Map<string, number>(); constructor(b = at()) {} }",
        "class A { f = at(); constructor(a: number, b = 0, c = {}, d = a) {} }",
        "class A { f = at(); constructor(public b = 'x') {} }",
    ] {
        assert!(!first(class), "{class}");
    }
    for class in [
        "class A { f = at(); constructor(b = at()) {} }",
        "class A { f = 0; constructor(b = this.f) {} }",
    ] {
        assert!(first(class), "{class}");
    }
}

/// `run` answers what `make` answers, or the error it throws.
const TOLD: &str = "const run = (make: () => unknown): string => { try { return String(make()); } catch (e) { return `${(e as Error).name}: ${(e as Error).message}`; } };
";

/// Each (name, classes, expressions, what Node says of them, joined with ` | `).
fn told(cases: &[(&str, &str, &str, &str)]) {
    for (name, classes, asks, says) in cases {
        let source = format!(
            "{TOLD}{classes}\nexport function probe(): string {{ return ([{asks}] as (() => unknown)[]).map(run).join(' | '); }}\n"
        );
        assert_eq!(plain(&format!("pt105_{name}"), &source), *says, "{source}");
    }
}

const NO_SUPER: &str = "ReferenceError: Must call super constructor in derived class before accessing 'this' or returning from derived constructor";

/// `def __init__(self, _=..., *_)` is no Python: a parameter `_` with a default takes the name the extra arguments have.
#[test]
fn a_parameter_called_underscore_keeps_its_name() {
    told(&[(
        "underscore",
        "class A { v: any; constructor(a = 1, _ = 2) { this.v = a + _; } }
class B extends A { constructor(_ = 5) { super(_, _); } m(_ = 3) { return _; } }
class C { constructor(readonly _ = 7, readonly a = _) {} }
class E extends Error { constructor(_ = 'm') { super(_); } }",
        "() => new A().v, () => new (A as any)(5, 6, 7).v, () => new B().v, () => (new B() as any).m(1, 2), () => new (C as any)(1).a, () => new E().message",
        "3 | 11 | 10 | 1 | 1 | m",
    )]);
}

/// A derived class has no `this` until `super()` returned: a default that reads it through a function throws, and a
/// function it only makes reads the object later.
#[test]
fn a_default_of_a_derived_class_has_no_this_before_super() {
    let base =
        "class B { cb: any; y = 2; constructor(b?: any) { this.cb = b; } m() { return 'bm'; } }";
    let classes = format!(
        "{base}
class Now extends B {{ constructor(b: any = (() => this)()) {{ super(b); }} }}
class Text extends B {{ constructor(b: any = (() => `self ${{this.y}}`)()) {{ super(b); }} }}
class Type extends B {{ constructor(b: any = (() => typeof this)()) {{ super(b); }} }}
class Super extends B {{ constructor(b: any = () => super.m(), c = b()) {{ super(c); }} }}
class Fail extends Error {{ constructor(b: any = (() => this.message)()) {{ super(b); }} }}
class Later extends B {{ x = 5; constructor(b: any = () => `self ${{this.x}} {{self}}`) {{ super(b); }} }}
class Calls extends B {{ constructor(b: any = () => super.m()) {{ super(b); }} }}
class Pattern extends B {{ x = 5; constructor({{ a = () => this.x }}: any = {{}}) {{ super(a); }} }}
class Deep extends Later {{ constructor(b: any = () => this.x + 1) {{ super(b); }} }}"
    );
    let throws = [NO_SUPER; 5].join(" | ");
    told(&[(
        "no_this",
        &classes,
        "() => new Now().cb, () => new Text().cb, () => new Type().cb, () => new Super().cb, () => new Fail().message, () => new Now(3).cb, () => new Fail('q').message, () => new Later().cb(), () => new Calls().cb(), () => new Pattern().cb(), () => { const [a, b] = [new Deep(), new Deep()]; a.x = 8; return [a.cb(), b.cb()]; }",
        &format!("{throws} | 3 | q | self 5 {{self}} | bm | 5 | 9,6"),
    )]);
}

#[test]
fn the_constructor_of_an_instance_reads_the_same_by_any_key() {
    told(&[(
        "ctor_key",
        "class C { x = 1; } class D extends C { who() { return this['constructor'].name; } } class E extends Error {}
const key = ['constr', 'uctor'].join('');
const read = (e: any): string => [e['constructor'].name, e[key].name, e?.['constructor'].name, (({ constructor: c }: any) => c.name)(e), e[key] === e.constructor].join();",
        "() => read(new C()), () => read(new D()), () => read(new E()), () => read(new TypeError()), () => new D().who(), () => { const c: any = new C(); return new c[key]().x; }, () => Object.keys(new C()).join()",
        "C,C,C,C,true | D,D,D,D,true | E,E,E,E,true | TypeError,TypeError,TypeError,TypeError,true | D | 1 | x",
    )]);
}

/// V8 names the last callee the parameters before it hold, whether that default ran or not; any other place after it
/// makes it say the kind.
#[test]
fn an_array_parameter_that_does_not_iterate_is_worded_as_node_words_it() {
    let it = "is not iterable (cannot read property Symbol(Symbol.iterator))";
    let row = |whom: &[&str]| {
        let all: Vec<String> = whom
            .iter()
            .map(|w| format!("TypeError: {w} {it}"))
            .collect();
        all.join(" | ")
    };
    let helpers = "const log = (x: any): any => x; const o: any = { f: log, x: 1 }; class K {}";
    told(&[
        (
            "named",
            helpers,
            "() => (([a]: any = [log(1)]) => a)(3 as any), () => (([a]: any = log([1])) => a)(null), () => (([a, b = 2]: any = [log(1), o.f(2)]) => a)({}), () => (([a]: any = [new K(), 5, () => 1]) => a)(true), () => ((p: any = log(1), [a]: any) => a)(undefined, 4n), () => (([a]: any = [{ q: [log(1)] }]) => a)(K)",
            &row(&["log", "log", "o.f", "K", "log", "log"]),
        ),
        (
            "earlier_patterns",
            helpers,
            "() => (({ z, x = log(1) }: any, q: any = 5, [a]: any = [2]) => a)({}, 1, 3), () => (({ x: [y = o.f(1)] }: any, [a]: any) => a)({ x: [] }, 3), () => (([a]: any = [`a${log(1)}b`, `c`]) => a)(3 as any), () => (({ x: y = log(1), z }: any, [a]: any) => a)({}, 3), () => ((p: any = log(1), { x = 5 }: any, [a]: any) => a)(1, {}, 3), () => ((p: any = log(1), { ...r }: any, [a]: any) => a)(1, {}, 3)",
            &row(&["log", "o.f", "log", "number 3", "number 3", "number 3"]),
        ),
        (
            "kinds",
            helpers,
            "() => (([a]: any = [log(1), o.x]) => a)(3 as any), () => (([a]: any = [log(1) + 1]) => a)(null), () => (([a]: any = [() => log(1)]) => a)({}), () => ((p: any = log(1), q: any = o.x, [a]: any) => a)(1, 2, true), () => (([b]: any = [log(1)], [a]: any) => a)([1], 4n), () => (([a = log(1)]: any) => a)(K)",
            &row(&[
                "number 3",
                "object null",
                "object",
                "boolean true",
                "bigint",
                "function",
            ]),
        ),
    ]);
}

#[test]
fn a_yield_star_of_a_call_of_no_function_is_worded_as_node_words_it() {
    let whole = "TypeError: yield* (intermediate value) is not iterable";
    told(&[(
        "yield_all",
        "class G { q: any = 5; *a(): any { yield* this.q(); } }
const all = (make: () => any) => () => [...make()].join();",
        "() => { const o: any = { s: 5 }; return all(function* () { yield* o.s(); })(); }, () => { const o: any = {}; return all(function* () { yield* o.zz(); })(); }, all(() => new G().a()), () => { const o: any = { f: (x: any) => [x, 2] }; return all(function* () { yield* o.f(1); })(); }",
        &format!("{whole} | {whole} | {whole} | 1,2"),
    )]);
}
