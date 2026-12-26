//! J105-PT101: calls and class tests that answered silently wrong or in other words than Node 26.13.0: a host row's
//! Python name taken by a name of the program, a host's `bytes` and exceptions asked for their class. Every expected
//! answer is Node's, measured with the TypeScript each row stands for.
use std::process::Command;
use std::sync::Arc;

const ADAPTERS: &str = r#"import hashlib
import shutil
from ._crabpot_runtime import _JsObject

HELD = bytearray(b"abc")


def h_pid(*_): return 7
def h_env(name, *_): return "E" + name
def h_env_all(*_): return {"PX": "abc"}
def h_argv(*_): return ["a", "b"]
def h_url(path, *_): return "file:///" + path
h_sep = "/"
def h_base(path, *_): return path.rsplit("/", 1)[-1]
def h_canon(name, *_): return [name]
def create_hash(*_): raise RuntimeError("the chain never calls it")
def hash_hex(alg, x): return hashlib.new(alg, x.encode()).hexdigest()
def hash_hex_int(alg, x, digits): return int(hash_hex(alg, x)[:digits], 16)


class h_headers(_JsObject):
    _js_name = "Headers"
    _js_own = frozenset({"get"})
    _js_own_methods = _js_own

    def __init__(self, held, *_): self.held = held
    def get(self, name, *_): return self.held[name]


def h_bytes(kind, *_):
    return {"bytes": b"abc", "bytearray": HELD, "memoryview": memoryview(HELD), "text": "abc"}[kind]


def made(kind):
    if kind == "words":
        return TypeError("Cannot read properties of null (reading 'x')")
    return {"missing": FileNotFoundError(2, "gone"), "library": shutil.Error("no"), "key": KeyError("k")}[kind]


def h_fail(kind, *_): raise made(kind)
def h_error(kind, *_): return made(kind)
def h_two(a, b): return f"{a}|{b}"
def h_default(a, b="d"): return f"{a}|{b}"
def h_rest(a, *b): return f"{a}|{len(b)}"
"#;

const ROWS: &[(&str, &str, &str, &str)] = &[
    ("", "process.pid", "h_pid", "function"),
    ("", "process.env", "h_env", "function"),
    ("", "process.env.all", "h_env_all", "function"),
    ("", "process.argv", "h_argv", "function"),
    ("", "import.meta.url", "h_url", "function"),
    ("node:path", "sep", "h_sep", "constant"),
    ("node:path", "basename", "h_base", "function"),
    ("", "Intl.getCanonicalLocales", "h_canon", "function"),
    ("", "Headers", "h_headers", "class"),
    ("node:crypto", "createHash", "create_hash", "function"),
    ("src/io.ts", "bytes", "h_bytes", "function"),
    ("src/io.ts", "fail", "h_fail", "function"),
    ("src/io.ts", "error", "h_error", "function"),
    ("src/io.ts", "two", "h_two", "function"),
    ("src/io.ts", "filled", "h_default", "function"),
    ("src/io.ts", "rest", "h_rest", "function"),
];

fn options(runtime: Option<&str>) -> crabpot::Options {
    static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let next = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let folder =
        std::env::temp_dir().join(format!("crabpot-pt101-rows-{}-{next}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join("adapters.py"), ADAPTERS).unwrap();
    let mut rows = "adapter_source = \"adapters.py\"\n".to_string();
    for (module, name, py_name, kind) in ROWS {
        rows += "[[adapter]]\n";
        if !module.is_empty() {
            rows += &format!("module = \"{module}\"\n");
        }
        if *kind == "class" {
            rows += "methods = [\"get\"]\n";
        }
        rows += &format!(
            "name = \"{name}\"\npy_name = \"{py_name}\"\nkind = \"{kind}\"\nwhy = \"a test row\"\n"
        );
    }
    let host = crabpot::host::Host::parse(&rows, &folder);
    std::fs::remove_dir_all(&folder).unwrap();
    crabpot::Options {
        runtime_module: runtime.map(str::to_string),
        host: Arc::new(host.unwrap()),
        ..crabpot::Options::default()
    }
}

/// What `probe()` of `source` answers, or `! <class> <message>` of what it raises, split and inlined (they must agree).
fn answer(source: &str) -> String {
    answered(source, options)
}

/// `answer` without a host file, where a promise is a value: what the promise `probe()` answers settles to.
fn settled(source: &str) -> String {
    answered(source, |runtime| crabpot::Options {
        runtime_module: runtime.map(str::to_string),
        ..crabpot::Options::default()
    })
}

fn answered(source: &str, options: fn(Option<&str>) -> crabpot::Options) -> String {
    static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let answers = [false, true].map(|inlined| {
        let options = options((!inlined).then_some("._crabpot_runtime"));
        let modules = crabpot::compile_modules(&[("src/main.ts", source)], &options)
            .unwrap_or_else(|lines| panic!("refused:\n{}\n{source}", lines.join("\n")));
        let next = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!("crabpot-pt101-{}-{next}", std::process::id()));
        let package = dir.join("pkg");
        std::fs::create_dir_all(&package).unwrap();
        let write = |name: &str, text: &str| std::fs::write(package.join(name), text).unwrap();
        write("__init__.py", "");
        write("main.py", &modules[0].code);
        if inlined {
            let adapters = ADAPTERS.replace("._crabpot_runtime", ".main");
            write("_crabpot_adapters.py", &adapters);
        } else {
            write("_crabpot_adapters.py", ADAPTERS);
            let runtime = Some("._crabpot_runtime");
            for (file, text) in crabpot::runtime_files("_crabpot_runtime", runtime, &options.host) {
                std::fs::write(package.join(file), text).unwrap();
            }
        }
        let python = std::env::var("CRABPOT_PYTHON").unwrap_or_else(|_| "python3".into());
        let run = "import pkg.main as m\ntry:\n v = m.probe()\n print(v.result() if hasattr(v, 'result') else v)\nexcept Exception as e: print('!', type(e).__name__, e)";
        let out = Command::new(python)
            .current_dir(&dir)
            .args(["-c", run])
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

/// Each row kind the program does not import by the row's Python name: a use of it, its answer, that Python name.
const USES: &[(&str, &str, &str, &str)] = &[
    ("", "String(process.pid)", "7", "h_pid"),
    ("", "String(process.env.PX)", "EPX", "h_env"),
    (
        "",
        "((e: any) => String(e.PX))(process.env)",
        "abc",
        "h_env_all",
    ),
    ("", "String(process.argv.length)", "2", "h_argv"),
    ("", "import.meta.url", "file:///src/main.ts", "h_url"),
    (
        "import * as path from 'node:path';",
        "path.sep + 'q'",
        "/q",
        "h_sep",
    ),
    (
        "import * as path from 'node:path';",
        "path.basename('a/b')",
        "b",
        "h_base",
    ),
    ("", "Intl.getCanonicalLocales('en')[0]", "en", "h_canon"),
    (
        "",
        "String(new Headers({ a: 'b' }).get('a'))",
        "b",
        "h_headers",
    ),
    (
        "import { createHash } from 'node:crypto';",
        "createHash('sha256').update('a', 'utf8').digest('hex').slice(0, 4)",
        "ca97",
        "hash_hex",
    ),
    (
        "import { createHash } from 'node:crypto';",
        "String(parseInt(createHash('sha256').update('a', 'utf8').digest('hex').slice(0, 4), 16))",
        "51863",
        "hash_hex_int",
    ),
];

#[test]
fn a_name_of_the_program_never_takes_a_host_rows_place() {
    for (import, used, says, name) in USES {
        // One program per row: a parameter, a local that changes, a loop's, a closure's; then the module's own.
        let inner = format!(
            "{import}
function param({name}: any): string {{ return `${{{name}}}` + {used}; }}
function local(): string {{ let {name} = 's'; {name} += 't'; return {used} + {name}; }}
function loop(): string {{ let r = ''; for (const {name} of ['a', 'b']) {{ r += {name} + {used}; }} return r; }}
function made({name}: any): () => string {{ return () => `${{{name}}}` + {used}; }}
export function probe(): string {{ return [param('p'), local(), loop(), made('c')(), {used}].join(' '); }}
"
        );
        let expected = format!("p{says} {says}st a{says}b{says} c{says} {says}");
        assert_eq!(answer(&inner), expected, "{used}");
        for own in [
            format!(
                "let {name} = 's';\nconst own = (): string => {{ {name} += 't'; return {name}; }};"
            ),
            format!(
                "export function {name}(): string {{ return 'st'; }}\nconst own = (): string => {name}();"
            ),
            format!(
                "export class {name} {{ s = 'st'; }}\nconst own = (): string => new {name}().s;"
            ),
            format!(
                "import {{ bytes as {name} }} from './io.js';\nconst own = (): string => typeof {name} === 'function' ? 'st' : '';"
            ),
        ] {
            let source = format!(
                "{import}\n{own}\nexport function probe(): string {{ return own() + {used}; }}\n"
            );
            assert_eq!(answer(&source), format!("st{says}"), "{source}");
        }
    }
}

/// `expression` of `v`, a value `from` (a call of the host) answers.
fn of(from: &str, expression: &str) -> String {
    answer(&format!(
        "import {{ bytes, error, fail }} from './io.js';\nclass Mine extends Error {{}}\nconst thrown = (k: string): any => {{ try {{ fail(k); }} catch (e) {{ return e; }} }};\nexport function probe(): string {{ const v: any = {from}; const mine = new Mine('m') instanceof Mine; return mine ? {expression} : ''; }}\n"
    ))
}

#[test]
fn a_hosts_bytes_are_a_buffer() {
    let classes = "[v instanceof Uint8Array, v instanceof Object, v instanceof Buffer, Buffer.isBuffer(v), ArrayBuffer.isView(v), v instanceof ArrayBuffer, v instanceof DataView, v instanceof Uint32Array, Array.isArray(v), v instanceof Array].join(' ')";
    let guard = "((x: string | Uint8Array): string => x instanceof Uint8Array ? `u${x[1]}` : `s${x.length}`)(v)";
    for kind in ["bytes", "bytearray", "memoryview"] {
        let from = format!("bytes('{kind}')");
        let yes = "true true true true true false false false false false";
        assert_eq!(of(&from, classes), yes, "{kind}");
        assert_eq!(of(&from, guard), "u98", "{kind}");
        for asked in ["v.constructor.name", "Object.prototype.toString.call(v)"] {
            assert!(of(&from, asked).contains("crabpot: "), "{kind} {asked}");
        }
    }
    let no = "false false false false false false false false false false";
    assert_eq!(of("bytes('text')", classes), no);
    assert_eq!(of("bytes('text')", guard), "s3");
    let own = "true true false false true false false false false false";
    assert_eq!(of("new Uint8Array(2)", classes), own);
}

#[test]
fn a_hosts_exception_is_an_error() {
    let classes = "[v instanceof Error, v instanceof TypeError, v instanceof RangeError, v instanceof Mine, v instanceof Object, v instanceof Map, (Error as any).isError(v), ((C: any): boolean => v instanceof C)(Error)].join(' ')";
    for from in [
        "thrown('missing')",
        "thrown('library')",
        "error('missing')",
        "error('library')",
        "error('key')",
    ] {
        let is = "true false false false true false true true";
        assert_eq!(of(from, classes), is, "{from}");
        // Python's words are not Node's.
        for asked in [
            "v.message",
            "v.name",
            "String(v)",
            "String(Object.getPrototypeOf(v) === null)",
        ] {
            assert!(of(from, asked).contains("crabpot: "), "{from} {asked}");
        }
    }
    let is = "true true false false true false true true";
    assert_eq!(of("thrown('words')", classes), is);
    assert_eq!(of("thrown('missing')", "`${v.code}`"), "ENOENT");
    // What is no exception, a proxy and an object over an Error's prototype.
    let no = "false false false false true false false false";
    assert_eq!(of("({ message: 'x' })", classes), no);
    assert_eq!(
        of(
            "new Proxy(new Error('x'), {})",
            "`${v instanceof Error} ${v instanceof TypeError}`"
        ),
        "true false"
    );
    assert_eq!(
        of(
            "Object.create(Mine.prototype)",
            "`${v instanceof Mine} ${v instanceof Error}`"
        ),
        "true true"
    );
}

const SPREAD: &str = "import { two as hostTwo, filled, rest as hostRest } from './io.js';
function two(a: any, b: any): string { return `${a}|${b}`; }
function none(): string { return 'n'; }
function given(a: any, b: any = 'd'): string { return `${a}|${b}`; }
function rest(a: any, b: any, ...c: any[]): string { return `${a}|${b}|${c.length}`; }
function count(a: any, b: any): string { return `${a}|${b}|${arguments.length}`; }
function* walked(a: any, b: any): any { yield `${a}|${b}`; }
const arrow = (a: any, b: any): string => `${a}|${b}`;
class K { static s(a: any, b: any): string { return `${a}|${b}`; } m(a: any, b: any): string { return `${a}|${b}`; }
  n(xs: any): string { return this.m('m', ...(xs as [any])); } }
";

/// `f(...xs)` passes as many as `xs` holds: JS drops those past the last parameter and reads `undefined` for those
/// missing. A host's function drops them too; too few of its own are its default's, or Python's arity error.
#[test]
fn a_spread_passes_more_or_fewer_than_the_function_takes() {
    let cases = [
        ("two('a', ...xs)", ["a|undefined", "a|1", "a|1"]),
        ("two(...xs, ...xs)", ["undefined|undefined", "1|1", "1|2"]),
        ("(none as any)(...xs)", ["n", "n", "n"]),
        ("given('a', ...xs)", ["a|d", "a|1", "a|1"]),
        (
            "rest(...xs)",
            ["undefined|undefined|0", "1|undefined|0", "1|2|1"],
        ),
        ("count('a', ...xs)", ["a|undefined|1", "a|1|2", "a|1|4"]),
        ("[...walked('a', ...xs)][0]", ["a|undefined", "a|1", "a|1"]),
        ("arrow('a', ...xs)", ["a|undefined", "a|1", "a|1"]),
        ("K.s('a', ...xs)", ["a|undefined", "a|1", "a|1"]),
        ("new K().n(xs)", ["m|undefined", "m|1", "m|1"]),
        ("filled('a', ...xs)", ["a|d", "a|1", "a|1"]),
        ("hostRest('a', ...xs)", ["a|0", "a|1", "a|3"]),
        (
            "hostTwo('a', ...xs)",
            [
                "! TypeError h_two() missing 1 required positional argument: 'b'",
                "a|1",
                "a|1",
            ],
        ),
    ];
    for (call, says) in cases {
        for (xs, says) in ["[]", "[1]", "[1, 2, 3]"].iter().zip(says) {
            let source = format!(
                "{SPREAD}function go(xs: any): string {{ return {call}; }}\nexport function probe(): string {{ return go({xs}); }}\n"
            );
            assert_eq!(answer(&source), says, "{call} of {xs}");
        }
    }
    // The extra arguments are evaluated, in order.
    let source = format!(
        "{SPREAD}export function probe(): string {{ let n = 0; const g = (): any => {{ n++; return n; }}; return (two as any)(g(), ...[7, 8], g(), g()) + n; }}\n"
    );
    assert_eq!(answer(&source), "1|73");
    // A host's function whose text shows it takes any number is called as it is written.
    let source =
        format!("{SPREAD}export function f(xs: any): string {{ return hostRest('a', ...xs); }}\n");
    let modules =
        crabpot::compile_modules(&[("src/main.ts", &source)], &options(Some("._r"))).unwrap();
    assert!(
        !modules[0].code.contains("_js_takes"),
        "{}",
        modules[0].code
    );
}

/// V8 says of a call whose answer is iterated where it is made, and whose callee is no function, that it `is not a
/// function or its return value is not iterable`; of any other call, also one in an argument, only the first half.
#[test]
fn an_iterated_call_of_no_function_is_worded_as_v8_words_it() {
    let head = "class K { v: any = 1; }
const o: any = { f: 1, a: [1], h: () => o, five: () => 5 };
const k: any = new K();
const key: any = 'f';
function caught(f: () => unknown): string { try { return String(f()); } catch (e: any) { return e.message; } }
function* walk(): any { yield* o.f(); }
";
    let plain = "is not a function";
    let both = "is not a function or its return value is not iterable";
    for (use_, callee, says) in [
        ("[...o.f()]", "o.f", both),
        ("[0, ...o.a.zz(1), 2]", "o.a.zz", both),
        ("{ const [q] = o.f(); return q; }", "o.f", both),
        ("{ const [q = 2, ...r] = o.f(); return q; }", "o.f", both),
        ("{ let q: any; [q] = o.f(); return q; }", "o.f", both),
        ("{ let q: any; [q = 1] = o.f(); return q; }", "o.f", both),
        ("{ for (const q of o.f()) return q; }", "o.f", both),
        ("[...o['f']()]", "o.f", both),
        ("[...o[key]()]", "o[key]", both),
        ("[...k.v()]", "k.v", both),
        ("[...o.h().f()]", "o.h.f", both),
        ("[...(new K() as any).nope()]", "K.nope", both),
        ("[...o.five()]", "o.five", both),
        ("o.f()", "o.f", plain),
        ("o.h().f()", "o.h(...).f", plain),
        ("[o.f()]", "o.f", plain),
        ("Math.max(...o.f())", "o.f", plain),
        ("[...o.h(o.f())]", "o.f", plain),
        ("{ const { q } = o.f(); return q; }", "o.f", plain),
    ] {
        let source =
            format!("{head}export function probe(): string {{ return caught(() => {use_}); }}\n");
        assert_eq!(answer(&source), format!("{callee} {says}"), "{use_}");
    }
}

/// A builtin's method on a binding annotated `string`, where a class has an async method of the name: the value is a
/// string and the call is the builtin's, or it stops (an async method would run erased); never a wrong answer.
#[test]
fn a_declared_strings_method_is_the_builtins_or_stops() {
    let head = "interface Splitter { split(s: string): Promise<string[]> }
class Real { async split(s: string): Promise<string[]> { return [s, 'real']; } }
function words(x: string): string { const y: string = x; return x.split(' ').length + y.split('').join('|'); }
function caught(x: string): string { try { return words(x); } catch (e: any) { return e.message; } }
const text: string = 'k l';
";
    let read = "Cannot read properties of null (reading 'split')";
    for (value, says) in [
        ("'a b'", "2a| |b"),
        ("''", "1"),
        ("null as any", read),
        (
            "new Real() as any",
            "! TypeError crabpot: .split() on _Real is outside the subset",
        ),
        (
            "{ split: () => 'q' } as any",
            "! TypeError crabpot: .split() on dict is outside the subset",
        ),
    ] {
        let source =
            format!("{head}export function probe(): string {{ return caught({value}); }}\n");
        assert_eq!(answer(&source), says, "{value}");
    }
    let source = format!(
        "{head}export function probe(): string {{ return text.split(' ').length + 'a,b'.split(',').join('') + `a${{text}}b`.split(' ').join('|'); }}\n"
    );
    assert_eq!(answer(&source), "2abak|lb");
    // A receiver nothing declares a string keeps its refusal.
    for body in [
        "(x: string | Splitter) { return x.split('a'); }",
        "(x: string) { return (x as any).split('a'); }",
        "(x: string) { { let x: any; return x.split('a'); } }",
        "(x: string) { return (x: Splitter) => x.split('a'); }",
        "(x: any) { return x.split('a'); }",
    ] {
        let source = format!("{head}export function f{body}\n");
        let lines = crabpot::compile_modules(&[("src/main.ts", &source)], &options(None))
            .err()
            .expect(body);
        let words = "async call anywhere but as the operand of await";
        assert!(lines[0].contains(words), "{lines:?}");
    }
}

const CAUGHT: &str = "const o: any = { f: 1, a: () => ({ b: 1 }), x: [1] };
const caught = (f: () => unknown): string => { try { return String(f()); } catch (e: any) { return `${e.name}: ${e.message}${e instanceof TypeError ? '' : '!'}`; } };
";

/// J105-PT104: a call of a name that holds no function throws V8's TypeError after its arguments ran.
#[test]
fn a_call_of_a_name_that_holds_no_function_throws_v8s_error() {
    let not = |name: &str| format!("TypeError: {name} is not a function");
    let not_iterable = "TypeError: f is not a function or its return value is not iterable";
    let f = "const f: any = 3;";
    let cases = [
        (f, "caught(() => f())", not("f")),
        (f, "caught(() => f(1, 2) + 1)", not("f")),
        (f, "caught(() => (f as any)(1))", not("f")),
        (f, "caught(() => { f(); })", not("f")),
        (f, "caught(() => f(...[1, 2]))", not("f")),
        (f, "caught(() => f?.(1))", not("f")),
        (f, "caught(() => f().x())", not("f")),
        (f, "caught(() => o.a(f(1)))", not("f")),
        (f, "caught(() => [...f()])", not_iterable.into()),
        (f, "caught(() => [...f(...[1])])", not_iterable.into()),
        (
            f,
            "caught(() => { for (const x of f()) return x; })",
            not_iterable.into(),
        ),
        (
            f,
            "caught(() => { const [x] = f(1); return x; })",
            not_iterable.into(),
        ),
        (
            f,
            "caught(() => { let x: any, y: any; [x, y] = f(); return [x, y]; })",
            not_iterable.into(),
        ),
        (
            f,
            "caught(() => [...(function* (): any { yield* f(1); })()])",
            "TypeError: yield* (intermediate value) is not iterable".into(),
        ),
        // Something is iterated there, but not this call's answer.
        (
            "const f: any = 3, g: any = (...a: any[]) => a;",
            "caught(() => [...g(f(), 'f', true)]) + caught(() => { for (const x of [f(), 'f', true]) return x; }) + caught(() => { for (const x of f().f) return x; }) + caught(() => [...f()()])",
            not("f").repeat(4),
        ),
        // The Python name is not the program's.
        (
            "const onEvent: any = 'x';",
            "caught(() => onEvent(1))",
            not("onEvent"),
        ),
        ("const $d: any = {};", "caught(() => $d())", not("$d")),
        (
            "const type: any = null;",
            "caught(() => type())",
            not("type"),
        ),
        (
            "const fooBar: any = 1; const foo_bar: any = 2;",
            "caught(() => fooBar()) + caught(() => foo_bar())",
            not("fooBar") + &not("foo_bar"),
        ),
        // The arguments run first, and may change what the name holds: the call is of what it held before.
        (
            "let n = 0; const f: any = {}; const up = (): number => { n += 1; return n; };",
            "caught(() => f(up(), up())) + n",
            not("f") + "2",
        ),
        (
            "let f: any = 3;",
            "caught(() => f(f = () => 1)) + caught(() => f())",
            not("f") + "1",
        ),
        (
            "let f: any = () => 1;",
            "caught(() => f(f = 3)) + caught(() => f(1))",
            "1".to_string() + &not("f"),
        ),
        // Which call failed, of several on a line.
        (
            "const f: any = 3, g: any = 4;",
            "caught(() => f(g()))",
            not("g"),
        ),
        (
            "const f: any = 3, g: any = 4;",
            "caught(() => f(1) + g(1))",
            not("f"),
        ),
        (
            "const f: any = () => 3, g: any = 4;",
            "caught(() => g(f(1)))",
            not("g"),
        ),
        (
            "const f: any = () => 3;",
            "caught(() => f()())",
            not("f(...)"),
        ),
        (
            "const at = (cb: any): string => { let s = ''; for (let i = 0; i < 2; i++) s += cb(i); return s; };",
            "caught(() => at(3)) + caught(() => at(undefined)) + caught(() => at((i: number) => i + 1))",
            not("cb") + &not("cb") + "12",
        ),
        (
            "const down = (n: number, cb: any): any => (n ? down(n - 1, cb) : cb(n));",
            "caught(() => down(3, 'x')) + caught(() => down(3, () => 'k'))",
            not("cb") + "k",
        ),
        (
            "const all: any[] = []; for (const h of [1, () => 2, null] as any[]) all.push(() => h());",
            "all.map((g) => caught(g)).join()",
            format!("{},2,{}", not("h"), not("h")),
        ),
        (
            "const got: any = { get g(): any { return 3; } }; const g = got.g;",
            "caught(() => g())",
            not("g"),
        ),
        // A class called without `new` keeps its own words.
        (
            "class Q {} const f: any = Q;",
            "caught(() => f()) + caught(() => [...f(...[1])])",
            "TypeError: Class constructor Q cannot be invoked without 'new'".repeat(2),
        ),
        // `finally` alone does not take it; thrown again, it is the same error.
        (
            "const f: any = 3; let s = ''; const twice = (): void => { try { try { f(); } finally { s += 'F'; } } catch (e) { s += 'C'; throw e; } };",
            "caught(twice) + s",
            not("f") + "FC",
        ),
    ];
    for (head, asked, says) in cases {
        let source =
            format!("{CAUGHT}export function probe(): string {{ {head} return {asked}; }}\n");
        assert_eq!(answer(&source), says, "{head} {asked}");
        let source =
            format!("{CAUGHT}{head}\nexport function probe(): string {{ return {asked}; }}\n");
        assert_eq!(answer(&source), says, "of the module: {head} {asked}");
    }
    // An error of Python's own out of the host is not this one.
    let source = format!(
        "import {{ rest }} from './io.js';\n{CAUGHT}export function probe(): string {{ const f: any = rest; return f('a', 1) + caught(() => f()); }}\n"
    );
    assert_eq!(
        answer(&source),
        "! TypeError h_rest() missing 1 required positional argument: 'a'"
    );
}

/// J105-PT104: the same error where a promise takes it, and V8's words where a `for await` iterates the answer.
#[test]
fn a_promise_takes_the_error_of_a_call_of_no_function() {
    let head = "class K { #f: any = 3; static #s: any = 4; g: any = 5;
  async a(): Promise<any> { for await (const x of this.#f()) return x; } async b(): Promise<any> { for await (const x of K.#s()) return x; }
  async c(): Promise<any> { for await (const x of this.g()) return x; } }
const f: any = 3;
const told = async (f: () => Promise<unknown>): Promise<string> => { try { return String(await f()); } catch (e: any) { return `${e.name}: ${e.message}`; } };";
    let not = "TypeError: f is not a function";
    let awaited = |name: &str| {
        format!(
            "TypeError: {name}(...) is not a function or its return value is not async iterable"
        )
    };
    for (asked, says) in [
        ("async () => f()", not.to_string()),
        ("async () => { await f(1); }", not.into()),
        ("() => new Promise((done) => done(f()))", not.into()),
        ("() => Promise.resolve(1).then(() => f())", not.into()),
        ("() => Promise.reject(1).catch(() => f())", not.into()),
        ("() => Promise.resolve(1).finally(() => f())", not.into()),
        (
            "() => Promise.resolve(1).then(() => f()).catch((e) => 'c' + e.message)",
            "cf is not a function".into(),
        ),
        (
            "async () => { for await (const x of f()) return x; }",
            awaited("f"),
        ),
        (
            "async () => { for await (const x of f(...[1])) return x; }",
            awaited("f"),
        ),
        (
            "async () => { for await (const x of o.f()) return x; }",
            awaited("o.f"),
        ),
        (
            "async () => { for await (const x of o.x[0]()) return x; }",
            awaited("o.x[0]"),
        ),
        (
            "async () => { for await (const x of o.a()) return x; }",
            awaited("o.a"),
        ),
        ("() => new K().a()", awaited("this[#f]")),
        ("() => new K().b()", awaited("K[#s]")),
        ("() => new K().c()", awaited("this.g")),
        (
            "async () => { const g: any = async function* () { yield 1; yield 2; }; let s = ''; for await (const x of g()) s += x; return s; }",
            "12".into(),
        ),
    ] {
        let source = format!(
            "{CAUGHT}{head}\nexport async function probe(): Promise<string> {{ return await told({asked}); }}\n"
        );
        assert_eq!(settled(&source), says, "{asked}");
    }
}

/// J105-PT104: a private method called with a spread argument, as `a_spread_passes_more_or_fewer_...`; one whose
/// answer is iterated where the field holds no function.
#[test]
fn a_private_call_passes_what_js_passes() {
    let head = "class H { #m(a: any, b: any): string { return `${a}|${b}`; } static #s(a: any, b: any = 'd'): string { return `${a}|${b}`; }
  *#g(a: any, b: any): any { yield a; yield b; } async #a(a: any, b: any): Promise<string> { return `${a}|${b}`; } #r(a: any, ...b: any[]): string { return `${a}|${b.length}`; }
  #f: any = 3; static #n: any = 4;
  m(xs: any): string { return this.#m(...(xs as [any, any])); } o(x: H, xs: any): string { return x.#m('o', ...(xs as [any])); } s(xs: any): string { return H.#s(...(xs as [any])); }
  g(xs: any): string { return [...this.#g(...(xs as [any, any]))].join('|'); } r(xs: any): string { return this.#r(...(xs as [any])); }
  t(a: any, ...b: any[]): string { return `${a}|${b.length}`; } u(xs: any): string { return this.t(...(xs as [any])); } v(xs: any): string { return this.#r('o', ...xs); } w(xs: any): string { return this.#m(...(xs as [any]), 'z'); } x(xs: any): string { return this.#r(...(xs as [any]), 'z'); } y(xs: any): string { return this.#m('p', 'q', ...(xs as [])); }
  z(xs: any): string { return this.#m('p', 'q', 'r', ...(xs as [])); }
  async a(xs: any): Promise<string> { return await this.#a(...(xs as [any, any])); }
  i(): any { return [...this.#f()]; } j(): any { for (const x of this.#f()) return x; } k(): any { const [x] = this.#f(); return x; } l(): any { return [...H.#n()]; } p(): any { return this.#f(); }
  *y1(): any { yield* this.#f(); } *y2(): any { yield* this.#v(); } #v(): any { return 5; } *y3(): any { yield* H.#n(); } }
";
    for (asked, says) in [
        ("h.m(xs)", ["undefined|undefined", "1|undefined", "1|2"]),
        ("h.o(new H(), xs)", ["o|undefined", "o|1", "o|1"]),
        ("h.s(xs)", ["undefined|d", "1|d", "1|2"]),
        ("h.g(xs)", ["|", "1|", "1|2"]),
        ("h.r(xs)", ["undefined|0", "1|0", "1|2"]),
        ("h.u(xs)", ["undefined|0", "1|0", "1|2"]),
        ("h.v(xs)", ["o|0", "o|1", "o|3"]),
        ("h.w(xs)", ["z|undefined", "1|z", "1|2"]),
        ("h.x(xs)", ["z|0", "1|1", "1|3"]),
        ("h.y(xs)", ["p|q", "p|q", "p|q"]),
        ("h.z(xs)", ["p|q", "p|q", "p|q"]),
        (
            "h.m(new Set(xs))",
            ["undefined|undefined", "1|undefined", "1|2"],
        ),
        (
            "await h.a(xs)",
            ["undefined|undefined", "1|undefined", "1|2"],
        ),
    ] {
        for (xs, says) in ["[]", "[1]", "[1, 2, 3]"].iter().zip(says) {
            let source = format!(
                "{head}export async function probe(): Promise<string> {{ const h = new H(); const xs: any = {xs}; return {asked}; }}\n"
            );
            assert_eq!(settled(&source), says, "{asked} of {xs}");
        }
    }
    let both = "is not a function or its return value is not iterable";
    for (asked, says) in [
        ("i", format!("TypeError: this[#f] {both}")),
        ("j", format!("TypeError: this[#f] {both}")),
        ("k", format!("TypeError: this[#f] {both}")),
        ("l", format!("TypeError: H[#n] {both}")),
        ("p", "TypeError: this[#f] is not a function".to_string()),
        (
            "y1",
            "TypeError: yield* (intermediate value) is not iterable".to_string(),
        ),
        (
            "y2",
            "TypeError: yield* (intermediate value) is not iterable".to_string(),
        ),
        (
            "y3",
            "TypeError: yield* (intermediate value) is not iterable".to_string(),
        ),
    ] {
        let source = format!(
            "{CAUGHT}{head}export function probe(): string {{ return caught(() => {{ const r = new H().{asked}(); return '{asked}'[0] === 'y' ? [...r] : r; }}); }}\n"
        );
        assert_eq!(answer(&source), says, "{asked}");
    }
}

/// `Promise.resolve(x)` returned inside a `try`, `x` a thenable: JS calls its `then` after the `finally`, compiled
/// code would before it. The compiler refuses it.
#[test]
fn a_resolved_thenable_returned_inside_a_try_is_refused() {
    let source = "const th: any = { then(r: any) { r(7); } };\nexport async function probe(): Promise<any> { try { return Promise.resolve(th); } finally { th.x = 1; } }\n";
    let lines = crabpot::compile_modules(&[("src/main.ts", source)], &options(None))
        .err()
        .expect("refused");
    assert!(
        lines[0].contains("return of an async call inside a try"),
        "{lines:?}"
    );
}
