//! J105-PT6: a callee that is a choice (`(options.install ?? currentInstall)()`), an optional call of a member,
//! a spread after a fixed argument, and `import.meta.url` through the host's row. The answers are Node 26.13.0's.
mod b3_support;

/// `probe()` of `lines`, each in a `try`, in the single, split and inlined layouts, against Node's answers.
fn answers(name: &str, prelude: &str, lines: &[(&str, &str)]) {
    let mut source = format!(
        "{prelude}\nconst t = (f: () => unknown): string => {{ try {{ return String(f()); }} catch (e) {{ return (e as Error).name + ': ' + (e as Error).message; }} }};\nexport function probe(): string {{\n  const out: string[] = [];\n"
    );
    for (line, _) in lines {
        source += &format!("  out.push(t(() => {line}));\n");
    }
    source += "  return out.join('\\n');\n}\n";
    let want: String = lines.iter().map(|(_, node)| format!("{node}\n")).collect();
    let sources = [("src/main.ts", source.as_str())];
    let single = b3_support::try_run_single(name, &sources, "main").unwrap();
    assert_eq!(single, want, "single");
    let split = b3_support::try_run_split(name, &sources, "main").unwrap();
    assert_eq!(split, want, "split");
    let inlined = b3_support::try_run_inlined(name, &sources, "main").unwrap();
    assert_eq!(inlined, want, "inlined");
}

const CHOICE: &str = "interface O { install?: (() => { shape: string }) | null }
function cur(): { shape: string } { return { shape: 'cur' }; }
function run(o: O = {}): string { const i = (o.install ?? cur)(); return i.shape; }
let reads = 0;
const counted: any = { get install() { reads += 1; return reads % 2 ? undefined : () => ({ shape: 'own' }); } };
let log = '';
const say = (x: any): any => { log += x; return x; };
const o: any = { v: 1, f: function (this: any) { return this === undefined ? 'no this' : 'this'; } };
const five: any = 5;
const none: any = undefined;
function dbl(n: number): number { return n + n; }
class C { x: any; m(): unknown { return (this.x ?? dbl)(3); } }
const c = new C();";

#[test]
fn a_choice_is_called_with_no_receiver() {
    answers(
        "pt6-choice",
        CHOICE,
        &[
            ("run()", "cur"),
            ("run({ install: () => ({ shape: 'x' }) }) + '!'", "x!"),
            ("run({ install: null })", "cur"),
            ("(counted.install ?? cur)().shape", "cur"),
            ("(counted.install ?? cur)().shape", "own"),
            ("reads", "2"),
            ("(o.f ?? cur)()", "no this"),
            ("(true ? o.f : cur)()", "no this"),
            ("o.f()", "this"),
            ("(o.a ?? dbl)('x')", "xx"),
            ("(o.a || dbl)(1.5) + 1", "4"),
            ("c.m()", "6"),
            ("(o.a ?? String)(5) + 1", "51"),
            ("Math.max(...(o.a ?? (() => [1, 4]))())", "4"),
            (
                "[1, 2].map((i) => (i === 1 ? dbl : String)(i as any))",
                "2,2",
            ),
        ],
    );
}

#[test]
fn a_choice_that_is_no_function_throws_in_v8_words() {
    let three =
        "TypeError: (intermediate value)(intermediate value)(intermediate value) is not a function";
    answers(
        "pt6-words",
        CHOICE,
        &[
            (
                "run({ install: 5 as any })",
                "TypeError: (o.install ?? cur) is not a function",
            ),
            (
                "run({ install: '' as any })",
                "TypeError: (o.install ?? cur) is not a function",
            ),
            (
                "(o.a ?? none)()",
                "TypeError: (o.a ?? none) is not a function",
            ),
            // The arguments run first.
            (
                "(o.a ?? five)(say('A'))",
                "TypeError: (o.a ?? five) is not a function",
            ),
            ("log", "A"),
            (
                "(o.a ?? o.b ?? five)()",
                "TypeError: (o.a ?? o.b ?? five) is not a function",
            ),
            (
                "((o.a ?? o.b) ?? five)()",
                "TypeError: ((o.a ?? o.b) ?? five) is not a function",
            ),
            (
                "(o.a || five && none)()",
                "TypeError: (o.a || (five && none)) is not a function",
            ),
            (
                "(five ?? (() => 1))()",
                "TypeError: (five ?? (intermediate value)) is not a function",
            ),
            (
                "(o?.a ?? five)()",
                "TypeError: ((intermediate value) ?? five) is not a function",
            ),
            (
                "(o['a'] ?? null)()",
                "TypeError: (o.a ?? null) is not a function",
            ),
            ("(five ? none : cur)()", three),
            (
                "((five ? none : cur) ?? five)()",
                "TypeError: ((intermediate value)(intermediate value)(intermediate value) ?? five) is not a function",
            ),
            (
                "((C as any) ?? cur)()",
                "TypeError: Class constructor C cannot be invoked without 'new'",
            ),
        ],
    );
}

/// V8 says `... or its return value is not iterable` where the answer is iterated, and prints some operands in
/// ways that are not measured: both are refused by name.
#[test]
fn a_choice_v8_words_differently_is_refused() {
    let iterated = "a call whose callee is a choice, its answer iterated";
    let words = "a call whose callee V8 words differently";
    for (body, why) in [
        ("return [...(a ?? b)()];", iterated),
        ("for (const x of (a ?? b)()) return x;", iterated),
        ("const [x] = (a ?? b)(); return x;", iterated),
        ("const [x = 1] = (a ? a : b)(); return x;", iterated),
        ("let x; [x] = (a ?? b)(); return x;", iterated),
        ("return (a ?? 'x')();", words),
        ("return (a ?? b)?.();", words),
    ] {
        let source = format!("export function f(a: any, b: any): unknown {{ {body} }}\n");
        b3_support::refused(&[("src/main.ts", &source)], why);
    }
}

const OPTIONAL: &str = "class T {
  onerror?: (e: string) => unknown;
  onclose?: (() => void) | null;
  v = 7;
  private readonly input: unknown;
  constructor(input: unknown) { this.input = input; }
  readonly onstream = (e: string): unknown => this.onerror?.(e);
  close(): unknown { return this.onclose?.(); }
  gone(): unknown { return (this.input as { destroy?: () => void }).destroy?.(); }
}
function make(onerror: any): T { const x = new T({}); x.onerror = onerror; return x; }
interface Wire { paramsRefused?(id: unknown): boolean }
class W { bad: string; constructor(bad: string) { this.bad = bad; } paramsRefused(id: unknown): boolean { return id === this.bad; } }
function ask(wire: Wire, id: unknown): string { return wire.paramsRefused?.(id) === true ? 'refused' : 'ok'; }
let reads = 0;
let made = 0;
const counted: any = { get cb() { reads += 1; return reads < 3 ? (x: number) => x + reads : undefined; } };
const receiver = (): any => { made += 1; return counted; };
let log = '';
const say = (x: any): any => { log += x; return x; };";

#[test]
fn an_optional_call_of_a_member_keeps_its_receiver() {
    answers(
        "pt6-optional",
        OPTIONAL,
        &[
            ("make(undefined).onstream('a')", "undefined"),
            ("make((e: string) => e + '!').onstream('a')", "a!"),
            (
                "make(function (this: any, e: string) { return e + this.v; }).onstream('a')",
                "a7",
            ),
            (
                "make(5).onstream('a')",
                "TypeError: this.onerror is not a function",
            ),
            (
                "(() => { const x = new T({}); x.onclose = null; return x.close(); })()",
                "undefined",
            ),
            ("new T({}).gone()", "undefined"),
            (
                "new T({ q: 3, destroy: function (this: any) { return this.q; } }).gone()",
                "3",
            ),
            (
                "new T({ destroy: 1 }).gone()",
                "TypeError: this.input.destroy is not a function",
            ),
            (
                "new T(null).gone()",
                "TypeError: Cannot read properties of null (reading 'destroy')",
            ),
            ("ask(new W('a'), 'a')", "refused"),
            ("ask(new W('a'), 'b')", "ok"),
            ("ask({}, 'a')", "ok"),
            ("ask({ paramsRefused: () => true }, 1)", "refused"),
            // One read of the getter and one of the receiver each time; no argument runs past an undefined.
            ("receiver().cb?.(1)", "2"),
            ("receiver().cb?.(1)", "3"),
            ("receiver().cb?.(say('A'))", "undefined"),
            ("[reads, made, log.length]", "3,3,0"),
        ],
    );
}

const HOST: &str = r#"adapter_source = "adapters.py"
[[adapter]]
module = "node:path"
name = "join"
py_name = "path_join"
kind = "function"
why = "test: posix join of plain segments"
[[adapter]]
module = "node:path"
name = "dirname"
py_name = "path_dirname"
kind = "function"
why = "test"
[[adapter]]
module = "node:url"
name = "fileURLToPath"
py_name = "file_url_to_path"
kind = "function"
why = "test"
[[adapter]]
name = "import.meta.url"
py_name = "module_url"
kind = "function"
contract = "str"
why = "test: the module's source path, below the folder the package stands in"
"#;

const ADAPTERS: &str = "import pathlib
import posixpath
from urllib.parse import unquote, urlsplit


def path_join(*parts):
    return posixpath.normpath(posixpath.join(*parts))


def path_dirname(path):
    return posixpath.dirname(path)


def file_url_to_path(url):
    return unquote(urlsplit(url).path)


def module_url(source):
    return (pathlib.Path(__file__).resolve().parent / source).as_uri()
";

/// The lines of `probe()` of `src/main.ts` compiled with the host above, the runtime beside it or inside it.
fn hosted(name: &str, source: &str) {
    let folder = std::env::temp_dir().join(format!("crabpot-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(folder.join("src")).unwrap();
    std::fs::write(folder.join("adapters.py"), ADAPTERS).unwrap();
    let host = crabpot::host::Host::parse(HOST, &folder).unwrap();
    std::fs::write(folder.join("src/main.ts"), source).unwrap();
    let run = |program: &str, args: &[&str]| {
        let out = std::process::Command::new(program)
            .args(args)
            .current_dir(&folder)
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "{program}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        String::from_utf8(out.stdout).unwrap()
    };
    let node = run(
        "node",
        &[
            "--input-type=module",
            "-e",
            "const m = await import(process.cwd() + '/src/main.ts'); console.log(m.probe());",
        ],
    );
    let python = std::env::var("CRABPOT_PYTHON").unwrap_or_else(|_| "python3".to_string());
    for layout in ["beside", "inside"] {
        let options = crabpot::Options {
            runtime_module: (layout == "beside").then(|| "._crabpot_runtime".to_string()),
            host: std::sync::Arc::new(host.clone()),
            ..crabpot::Options::default()
        };
        let modules = crabpot::compile_modules(&[("src/main.ts", source)], &options)
            .unwrap_or_else(|lines| panic!("refused:\n{}", lines.join("\n")));
        let package = folder.join(layout);
        std::fs::create_dir_all(&package).unwrap();
        for (file, text) in [
            ("__init__.py", ""),
            ("_crabpot_runtime.py", crabpot::runtime_single()),
            ("_crabpot_adapters.py", ADAPTERS),
            ("main.py", modules[0].code.as_str()),
        ] {
            std::fs::write(package.join(file), text).unwrap();
        }
        let code = format!(
            "import sys; sys.path.insert(0, '.'); from {layout}.main import probe; print(probe())"
        );
        assert_eq!(run(&python, &["-I", "-c", &code]), node, "{layout}");
    }
    std::fs::remove_dir_all(&folder).unwrap();
}

const TRY: &str = "const t = (f: () => unknown): string => { try { return String(f()); } catch (e) { return (e as Error).name + ': ' + (e as Error).message; } };\n";

/// `join` is a host's function here, as in a host file: `parts` is only declared an array.
#[test]
fn a_spread_after_a_fixed_argument_is_checked() {
    let source = format!(
        "import {{ join }} from 'node:path';\n{TRY}\
         function at(root: string, parts: readonly string[]): string {{ return join(root, ...parts); }}\n\
         function mid(parts: readonly string[], name: string): string {{ return join('/r', ...parts, name); }}\n\
         function next(parts: readonly string[], name: string): string[] {{ return [...parts, name]; }}\n\
         export function probe(): string {{\n  const like: any = {{ length: 1, 0: 'a' }};\n  const none: any = undefined;\n\
         \x20 const xs = ['p'];\n  const same = xs;\n  return [\n\
         \x20   t(() => at('/r', ['a', 'b'])), t(() => at('/r', [])), t(() => mid(['a'], 'b')), t(() => next(['a'], 'b')),\n\
         \x20   t(() => {{ same.push('q'); return at('/r', xs) + next(xs, 'z').length + xs.length; }}),\n\
         \x20   t(() => [0, 1, 2].map((i) => at('/r', xs.slice(0, i)))),\n\
         \x20   t(() => at('/r', like)), t(() => mid(like, 'b')), t(() => next(like, 'b')),\n\
         \x20   t(() => at('/r', none)), t(() => mid(none, 'b')), t(() => next(none, 'b')), t(() => at('/r', 5 as any)),\n\
         \x20   t(() => at('/r', 'ab' as any)), t(() => at('/r', new Set(['x', 'y']) as any)),\n\
         \x20 ].join('\\n');\n}}\n"
    );
    hosted("pt6-spread", &source);
}

#[test]
fn import_meta_url_is_the_hosts_answer() {
    // A parameter and a local called what the row's Python function is.
    let source = "import { dirname, join } from 'node:path';\nimport { fileURLToPath } from 'node:url';\n\
         const HERE = dirname(fileURLToPath(import.meta.url));\n\
         function own(module_url: string): string { return module_url + import.meta.url.slice(-12); }\n\
         export function probe(): string {\n  const module_url = 'l';\n\
         \x20 const cli = fileURLToPath(new URL('./cli.js', import.meta.url).href);\n\
         \x20 return [HERE.split('/').pop(), join(HERE, 'x.txt').slice(-9), import.meta.url.startsWith('file:///'), typeof import.meta.url,\n\
         \x20   own('p'), module_url + import.meta.url.slice(-12), cli === join(HERE, 'cli.js'), [1, 2].map(() => import.meta.url === import.meta.url)].join('|');\n}\n";
    hosted("pt6-meta", source);
}

#[test]
fn import_meta_is_refused_without_the_row() {
    let why = "import.meta (only a read of import.meta.url";
    let url = "export const u = import.meta.url;\n";
    b3_support::refused(&[("src/main.ts", url)], why);
    let host = |rows: &str| crabpot::Options {
        host: std::sync::Arc::new(
            crabpot::host::Host::parse(rows, std::path::Path::new(".")).unwrap(),
        ),
        ..crabpot::Options::default()
    };
    let refused = |source: &str, options: &crabpot::Options| {
        let lines = crabpot::compile_modules(&[("src/main.ts", source)], options)
            .err()
            .expect("refused");
        assert!(lines[0].contains(why), "{lines:?}");
    };
    refused(url, &host(""));
    let folder = std::env::temp_dir().join(format!("crabpot-pt6-rows-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join("adapters.py"), ADAPTERS).unwrap();
    let options = crabpot::Options {
        host: std::sync::Arc::new(crabpot::host::Host::parse(HOST, &folder).unwrap()),
        ..crabpot::Options::default()
    };
    std::fs::remove_dir_all(&folder).unwrap();
    for other in [
        "export const m: any = import.meta;\n",
        "export const d: any = (import.meta as any).dirname;\n",
        "export function f(): void { (import.meta as any).url = 'x'; }\n",
        "export function f(): any { const { url } = import.meta; return url; }\n",
    ] {
        refused(other, &options);
    }
}
