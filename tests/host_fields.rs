//! J105-PT94: members of an `imported-class` row declared `plain` are read and called as Python (`node.tag`,
//! `node.get("t")`) where the value's `type()` is the class itself, and as before everywhere else.
//!
//! The host here wraps nothing: `Node` IS `xml.etree.ElementTree.Element`, which no runtime helper reads (each is
//! loud on it), so a read that is not plain shows. `stand()` answers another class with the same names, the wrong
//! value behind an annotation. Node's answers are those of `TREE` run by Node itself.

use std::path::PathBuf;
use std::process::Command;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

const ROW: &str = r#"
[[adapter]]
module = "src/tree.ts"
name = "Node"
py_name = "TreeNode"
kind = "imported-class"
methods = ["get", "find", "iter", "findtext"]
why = "test"
"#;

const PLAIN: &str = r#"
plain = [
  { name = "tag", none = "never", is = "str" },
  { name = "text", none = "''", is = "str" },
  { name = "tail", none = "null" },
  { name = "children", py = "list({o})", none = "never", is = "list", of = "Node" },
  { name = "get", args = ["str"], none = "undefined", is = "str" },
  { name = "find", args = ["str"], none = "undefined", is = "Node" },
  { name = "findtext", args = ["str", "str"], none = "never", is = "str" },
  { name = "iter", args = ["str"], required = 0, none = "never", is = "walk", of = "Node" },
]

[[adapter]]
module = "src/tree.ts"
name = "parse"
py_name = "tree_parse"
kind = "function"
why = "test"

[[adapter]]
module = "src/tree.ts"
name = "stand"
py_name = "tree_stand"
kind = "function"
why = "test"
"#;

const ADAPTERS: &str = r#"
import xml.etree.ElementTree as _ET

from __RUNTIME__ import _js_str, _JsObject

TreeNode = _ET.Element


class _Stand(_JsObject):
    _js_name = "Stand"
    _js_own = frozenset({"tag", "text", "tail", "children"})
    _js_own_methods = frozenset({"get", "find", "iter", "findtext"})

    def __init__(self):
        self.tag = "stand"
        self.text = "T"
        self.tail = 5
        self.children = []

    def get(self, name):
        return "got " + _js_str(name)

    def find(self, name):
        return self

    def iter(self, *name):
        yield self

    def findtext(self, name, other):
        return _js_str(name) + _js_str(other)


def tree_parse(text):
    return _ET.fromstring(text)


def tree_stand():
    return _Stand()
"#;

/// What Node runs for `./tree.js`.
const TREE: &str = r#"
export class Node {
  constructor(tag) { this.tag = tag; this.text = ''; this.tail = null; this.children = []; this.attrs = new Map(); }
  get(name) { return this.attrs.get(name); }
  find(name) { return this.children.find((c) => c.tag === name); }
  findtext(name, other) { const c = this.find(name); return c ? c.text : other; }
  *iter(tag) { if (tag === undefined || this.tag === tag) yield this; for (const c of this.children) yield* c.iter(tag); }
}
export function parse(text) {
  const stack = []; let last; let root;
  for (const m of text.matchAll(/<(\/?)([a-z]+)((?: [a-z]+="[^"]*")*)>|([^<]+)/g)) {
    if (m[4] !== undefined) { if (last) last.tail = m[4]; else stack.at(-1).text += m[4]; continue; }
    if (m[1] === '/') { last = stack.pop(); continue; }
    const n = new Node(m[2]);
    for (const a of m[3].matchAll(/ ([a-z]+)="([^"]*)"/g)) n.attrs.set(a[1], a[2]);
    if (stack.length > 0) stack.at(-1).children.push(n); else root = n;
    stack.push(n); last = undefined;
  }
  return root;
}
class Stand {
  constructor() { this.tag = 'stand'; this.text = 'T'; this.tail = 5; this.children = []; }
  get(name) { return 'got ' + String(name); }
  find() { return this; }
  findtext(name, other) { return String(name) + String(other); }
  *iter() { yield this; }
}
export function stand() { return new Stand(); }
"#;

const APP: &str = r#"
import { Node, parse, stand } from './tree.js';
const X = '<a id="1">hi<b id="2">x</b>t<b>y<c z="q"></c></b><c></c></a>';
const top: Node = parse(X);
const topTag = top.tag + top.get('id') + top.find('b')!.get('id') + String(top.find('b')?.get('id'));
class TreeNode { tag = 'mine'; }
export function names(root: Node): string {
  const out: string[] = [];
  for (const n of root.iter()) out.push(n.tag + ':' + n.text + ':' + String(n.tail) + ':' + (n.get('id') ?? '-'));
  return out.join('|');
}
export function only(root: Node, tag: string): string {
  let out = '';
  for (const n of root.iter('b')) { for (const c of n.children) { if (c.tag === tag) out += c.get('z') ?? 'no'; } }
  return out + String(root.children.length);
}
function chain(n: Node): string {
  const b = n.find('b'); const none = n.find('zz');
  return [b?.text, none?.text, none === undefined, b ? 'T' : 'F', n.find('c') ? 'T' : 'F', b === n.find('b'),
    n.find('b')?.get('id'), n.find('b')?.find('c')?.get('z'), n.children[1]?.find('c')?.get('z'),
    n.children[9]?.text, n.children[9]?.get('id')?.length].map(String).join();
}
function deep(n: Node): string {
  try { return n.find('nope')!.text; } catch (e) { return (e as Error).message; }
}
let count = 0;
function next(): string { count += 1; return 'id'; }
function order(n: Node): string {
  count = 0; const a = n.get(next()); let b = '';
  try { b = String(n.find('nope')!.get(next())); } catch (e) { b = 'threw'; }
  return String(a) + b + count;
}
let ran = '';
function told(v: any): any { ran += v; return v; }
function first(n: Node): string {
  ran = ''; let b = '';
  try { b = n.find('nope')!.get(told('A')) as string; } catch (e) { b = 'threw'; }
  return b + ran;
}
function two(n: Node): string { ran = ''; return n.findtext(told('b'), told('q')) + n.findtext(told('zz'), told('d')) + ran; }
function late(root: Node): string {
  let n: Node = root; const seen: string[] = [];
  while (n.children.length > 0 && seen.length < 5) { seen.push(n.tag); n = n.children[n.children.length - 1]!; }
  n = stand(); seen.push(n.tag, String(n.get('k')), n.text);
  return seen.join();
}
function shadow(Node: { tag: string }, n: Node): string { const TreeNode = { tag: 'in' }; return Node.tag + TreeNode.tag + n.tag; }
function hidden(n: Node): string { let o = ''; for (const m of n.children) { const n = m.find('c'); o += n ? n.tag : 'x'; } return o; }
function cb(n: Node): string { return n.children.map((c) => c.tag + c.get('id') + String(c.find('c')?.tag)).join(); }
function brk(n: Node): string { for (const c of n.iter('b')) { if (c.text === 'x') return c.tag; } return ''; }
function clos(n: Node): string { const fs: (() => string)[] = []; for (const c of n.children) fs.push(() => c.text + c.tag); return fs.map((f) => f()).join('|'); }
function held(n: Node): string { const f = () => n.tag + n.get('id'); n = stand(); return f(); }
function second(n: Node): Node { return n.children[1]!; }
function called(n: Node): string { let o = ''; for (const c of second(n).children) o += c.tag; return o + second(n).tag; }
function kids(n: Node): string { const b = n.find('b'); let o = ''; for (const c of b ? b.children : []) o += c.tag; const k = n.children[1]; for (const c of k ? k.children : []) o += c.tag + c.get('z'); return o; }
function* walk(n: Node): Generator<string> { for (const x of n.iter()) for (const y of x.iter('c')) yield x.tag + y.tag; }
function dflt(n: Node, t: string = n.tag): string { return t + String(n.get(t + 'x')); }
function all(n: Node): string {
  return [names(n), only(n, 'c'), chain(n), deep(n), order(n), first(n), two(n), shadow({ tag: 'q' }, n), hidden(n), cb(n), brk(n), clos(n), [...walk(n)].join(), dflt(n), kids(n), n.children.length > 0 ? called(n) : '', String(n instanceof Node)].join(' / ');
}
export function real(): string { return topTag + new TreeNode().tag + all(parse(X)); }
export function wrong(): string { return all(stand()); }
export function mixed(): string { return late(parse(X)) + held(parse(X)) + late(stand()); }
export function nothing(): string {
  const out: string[] = [];
  for (const v of [null, undefined] as any[]) {
    for (const f of [names, deep, brk]) { try { out.push(f(v)); } catch (e) { out.push((e as Error).message); } }
  }
  return out.join('|');
}
export function own(): string { const s = stand() as any; s.get = (k: string) => 'own' + k; s.tag = 'set'; return dflt(s); }
export function proxied(): string { return dflt(new Proxy(stand(), { get: (_t, k) => (k === 'tag' ? 'P' : (x: string) => 'p' + x) }) as Node); }
export function primitive(): string { return String((5 as any as Node).tag) + hidden([] as any).length; }
"#;

/// Each of these changes or replaces the member of a real element: no answer but Node's or `crabpot: ...`.
const CHANGED: &str = r#"
import { Node, parse } from './tree.js';
function tag(n: Node): string { return n.tag + String(n.get('id')); }
export function assigned(): string { const n = parse('<a></a>'); n.tag = 'w'; return tag(n); }
export function method(): string { const n = parse('<a></a>') as any; n.get = () => 'mine'; return tag(n); }
export function deleted(): string { const n = parse('<a></a>') as any; delete n.tag; return tag(n); }
// The first argument is no string, so the other arm reads both: loud, as Python's class would answer otherwise.
function told(v: any): any { return v; }
function both(n: Node): string { let o = ''; for (const c of n.children) o += c.findtext(told(5), told('q')); return o; }
export function texts(): string { return both(parse('<a><b>1</b></a>')); }
export function getter(): string { const n = parse('<a></a>') as any; Object.defineProperty(n, 'tag', { get: () => 'g' }); return tag(n); }
export function proxy(): string { return tag(new Proxy(parse('<a></a>'), { get: () => 'p' }) as Node); }
"#;

/// A class of the module declares `get` and `has` too, so a call of either asks the receiver (`_js_dispatch`).
const MAPS: &str = r#"
class Own { get(k: unknown): string { return 'own' + String(k); } has(k: unknown): string { return 'has' + String(k); } }
const NAN = 0 / 0;
const HELD = {};
const KEYS: any[] = ['a', '1', 1, 1.0, true, NAN, 0, -0, 0.5, null, undefined, 9007199254740993, HELD, 'zz'];
export function ask(m: any, keys: any[]): string {
  const out: string[] = [];
  for (const k of keys) out.push(String(m.get(k)) + (m.has(k) ? 'y' : 'n'));
  return out.join();
}
function asked(s: any, keys: any[]): string { let o = ''; for (const k of keys) { if (s.has(k)) o += 'y'; else o += 'n'; } return o; }
function filled(m: Map<any, any>): Map<any, any> { for (const k of KEYS.slice(0, 13)) m.set(k, String(k) + '!'); return m; }
export function kinds(): string {
  return [ask(filled(new Map()), KEYS), ask(new Own(), KEYS),
    asked(new Set(KEYS), KEYS), asked(new Set(['a']), KEYS), asked(filled(new Map()), KEYS)].join(' / ');
}
export function patched(): string { const m = filled(new Map()) as any; m.get = () => 'patched'; return ask(m, ['a', 'q']); }
export function changed(): string {
  const m: any = new Map([['a', 1], ['b', 2], ['c', 3]]); const out: string[] = [];
  for (const k of m.keys()) { out.push(k + String(m.get('b')) + m.has('c')); if (k === 'a') { m.delete('b'); m.set('d', 4); } if (k === 'c') m.clear(); }
  return out.join() + String(m.size);
}
export function once(): string {
  let n = 0; const m: any = new Map([[1, 'x']]); const next = () => { n += 1; return m; }; let o = '';
  for (let i = 0; i < 3; i++) o += next().get(i) + String(next().has(i));
  return o + n;
}
export function nullish(): string {
  const out: string[] = [];
  for (const m of [null, undefined] as any[]) { try { out.push(m.get('k')); } catch (e) { out.push((e as Error).message); } try { out.push(m.has('k')); } catch (e) { out.push((e as Error).message); } }
  return out.join('|');
}
"#;

fn scratch(name: &str) -> PathBuf {
    static RUNS: AtomicUsize = AtomicUsize::new(0);
    let run = RUNS.fetch_add(1, Ordering::SeqCst);
    let dir = std::env::temp_dir().join(format!(
        "crabpot-host-fields-{name}-{}-{run}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("pkg")).unwrap();
    dir
}

fn host(dir: &std::path::Path, text: &str) -> Result<crabpot::host::Host, String> {
    std::fs::write(dir.join("adapters.py"), ADAPTERS).unwrap();
    let text = format!("generator = \"crabpot\"\nadapter_source = \"adapters.py\"\n{text}");
    crabpot::host::Host::parse(&text, dir)
}

/// `app` compiled with the row above, the runtime inlined or beside it.
fn compiled(dir: &std::path::Path, app: &str, inlined: bool) -> String {
    let host = host(dir, &format!("{ROW}{PLAIN}")).unwrap();
    let options = crabpot::Options {
        runtime_module: (!inlined).then(|| "._crabpot_runtime".to_string()),
        host: Arc::new(host),
        ..crabpot::Options::default()
    };
    let built = crabpot::compile_modules(&[("src/app.ts", app)], &options)
        .unwrap_or_else(|lines| panic!("refused:\n{}", lines.join("\n")));
    let shipped = options.host.shipped(crabpot::runtime_single());
    let adapters = options.host.adapters_module("._crabpot_runtime").unwrap();
    std::fs::write(dir.join("pkg/__init__.py"), "").unwrap();
    std::fs::write(dir.join("pkg/_crabpot_runtime.py"), shipped).unwrap();
    std::fs::write(dir.join("pkg/_crabpot_adapters.py"), adapters).unwrap();
    std::fs::write(dir.join("pkg/app.py"), &built[0].code).unwrap();
    built[0].code.clone()
}

/// One line per function of `names`: what it answers, or the message it raises.
fn answers(dir: &std::path::Path, app: &str, names: &[&str]) -> (Vec<String>, Vec<String>) {
    let list = names.join("','");
    let python =
        Command::new(std::env::var("CRABPOT_PYTHON").unwrap_or_else(|_| "python3".into()))
            .arg("-c")
            .arg(format!(
                "from pkg import app\nfor k in ['{list}']:\n    try:\n        print(getattr(app, k)())\n    except Exception as e:\n        print(e)\n"
            ))
            .current_dir(dir)
            .output()
            .expect("CRABPOT_PYTHON must name a working Python interpreter");
    std::fs::write(dir.join("tree.mjs"), TREE).unwrap();
    std::fs::write(dir.join("app.ts"), app.replace("./tree.js", "./tree.mjs")).unwrap();
    let run = format!(
        "const m = await import('./app.ts');\nfor (const k of ['{list}']) {{ try {{ console.log(m[k]()); }} catch (e) {{ console.log(e.message); }} }}\n"
    );
    std::fs::write(dir.join("run.mjs"), run).unwrap();
    let node = Command::new("node")
        .arg("run.mjs")
        .current_dir(dir)
        .output()
        .expect("Node is required to check JS semantics");
    let lines = |out: std::process::Output, who: &str| -> Vec<String> {
        let err = String::from_utf8_lossy(&out.stderr);
        assert!(out.status.success(), "{who} failed:\n{err}");
        let text = String::from_utf8(out.stdout).unwrap();
        text.lines().map(str::to_string).collect()
    };
    (lines(node, "node"), lines(python, "python"))
}

/// The Python of `name`'s `def`, up to the next one.
fn function<'a>(code: &'a str, name: &str) -> &'a str {
    let at = code
        .find(&format!("\ndef {name}("))
        .unwrap_or_else(|| panic!("no {name} in\n{code}"));
    let body = &code[at + 1..];
    body.find("\n\n\n").map_or(body, |end| &body[..end])
}

#[test]
fn a_declared_member_is_plain_python_on_the_class_itself() {
    let dir = scratch("plain");
    let code = compiled(&dir, APP, false);
    let names = function(&code, "_names__typed");
    assert!(names.contains("for n in root.iter():"), "{names}");
    assert!(
        names.contains("n.tag + \":\" + (n.text or \"\")"),
        "{names}"
    );
    let only = function(&code, "_only__typed");
    assert!(only.contains("for c in list(n):"), "{only}");
    for body in [names, only] {
        assert!(
            !body.contains("_js_get") && !body.contains("TreeNode"),
            "{body}"
        );
    }
    // The claim is tested where the value enters.
    let entry = function(&code, "names");
    assert!(entry.contains("if type(root) is TreeNode:"), "{entry}");
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn every_value_behind_the_annotation_answers_as_on_node() {
    let names = [
        "real",
        "nothing",
        "mixed",
        "wrong",
        "own",
        "proxied",
        "primitive",
    ];
    for inlined in [false, true] {
        let dir = scratch("equal");
        compiled(&dir, APP, inlined);
        // Inlined, the adapter's own class is of the other runtime: only the element itself is asked.
        let asked = &names[..if inlined { 2 } else { names.len() }];
        let (node, python) = answers(&dir, APP, asked);
        for ((name, node), python) in asked.iter().zip(&node).zip(&python) {
            assert_eq!(node, python, "{name}, inlined: {inlined}");
        }
        assert_eq!(node.len(), asked.len());
        std::fs::remove_dir_all(&dir).unwrap();
    }
}

#[test]
fn a_changed_member_of_the_class_itself_is_loud() {
    let names = ["assigned", "method", "deleted", "getter", "proxy", "texts"];
    for inlined in [false, true] {
        let dir = scratch("changed");
        compiled(&dir, CHANGED, inlined);
        let (_, python) = answers(&dir, CHANGED, &names);
        assert_eq!(python.len(), names.len());
        for (name, python) in names.iter().zip(&python) {
            assert!(python.starts_with("crabpot: "), "{name}: {python}");
        }
        std::fs::remove_dir_all(&dir).unwrap();
    }
}

#[test]
fn a_row_that_does_not_say_enough_is_refused() {
    let dir = scratch("rows");
    let cases = [
        (
            r#"{ name = "tag" }"#,
            "none must say what Python's None reads as",
        ),
        (r#"{ name = "tag", none = "''" }"#, "needs is = \"str\""),
        (
            r#"{ name = "get", none = "never" }"#,
            "args is for a name methods lists",
        ),
        (
            r#"{ name = "tag", args = [], none = "never" }"#,
            "args is for a name methods lists",
        ),
        (
            r#"{ name = "tag", none = "never", is = "Other" }"#,
            "Other is no imported-class row of its module",
        ),
        (
            r#"{ name = "tag", none = "never", is = "walk" }"#,
            "a walk is a method's",
        ),
        (
            r#"{ name = "kids", none = "null", is = "list", of = "Node" }"#,
            "a list or a walk is never None",
        ),
        (
            r#"{ name = "tag", none = "never", is = "str", of = "Node" }"#,
            "of is for a list or a walk",
        ),
        (
            r#"{ name = "tag", py = "len({o}, {o})", none = "never" }"#,
            "once each and in this order",
        ),
        (
            r#"{ name = "get", args = ["str"], py = "{o}.get()", none = "never" }"#,
            "once each and in this order",
        ),
        (
            r#"{ name = "tag", none = "never" }, { name = "tag", none = "never" }"#,
            "declared twice",
        ),
        (
            r#"{ name = "get", args = ["int"], none = "never" }"#,
            "unknown argument int",
        ),
        (
            r#"{ name = "tag", none = "never", why = "" }"#,
            "unknown field `why`",
        ),
    ];
    for (entry, want) in cases {
        let error = host(&dir, &format!("{ROW}plain = [{entry}]\n")).unwrap_err();
        assert!(error.contains(want), "{entry}: {error}");
    }
    let row = ROW.replace("imported-class", "class");
    let error = host(&dir, &format!("{row}plain = []\n")).unwrap_err();
    assert!(
        error.contains("plain is for kind imported-class"),
        "{error}"
    );
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_map_asked_through_the_dispatch_answers_as_on_node() {
    let names = ["kinds", "changed", "once", "nullish"];
    for inlined in [false, true] {
        let dir = scratch("maps");
        let code = compiled(&dir, MAPS, inlined);
        let asked = &code[code.find("\ndef ask(").unwrap()..];
        assert!(
            asked.contains("m._entries.get(k, _JS_UNDEFINED) if type(m) is _JsMap and")
                && asked.contains(r#"else _js_dispatch(m, "get", _js_m_get, k))"#)
                && asked.contains(r#"else _js_dispatch(m, "has", _js_m_has, k))"#),
            "{asked}"
        );
        let (node, python) = answers(&dir, MAPS, &names);
        let (_, patched) = answers(&dir, MAPS, &["patched"]);
        assert!(patched[0].starts_with("crabpot: "), "{patched:?}");
        for ((name, node), python) in names.iter().zip(&node).zip(&python) {
            assert_eq!(node, python, "{name}, inlined: {inlined}");
        }
        assert_eq!(node.len(), names.len());
        std::fs::remove_dir_all(&dir).unwrap();
    }
}

/// J105-PT111: a template may write an argument beside an operator, where a conditional needs its own brackets.
#[test]
fn an_argument_beside_an_operator_keeps_its_brackets() {
    let dir = scratch("template");
    let row = r#"plain = [{ name = "find", args = ["str"], none = "never", is = "Node" }, { name = "ask", args = ["any", "any"], py = "{o}.get({0}, 0) + {1}", none = "never" }]"#;
    let named = ROW.replace("\"findtext\"]", "\"findtext\", \"ask\"]");
    let options = crabpot::Options {
        runtime_module: Some("._crabpot_runtime".to_string()),
        host: Arc::new(host(&dir, &format!("{named}{row}\n")).unwrap()),
        ..crabpot::Options::default()
    };
    let app = "import { Node } from './tree.js';\nexport function ask(n: Node, c: any): unknown { const m = n.find('m'); return m.ask(c ? 'a' : 'b', c ? 1 : 2); }\n";
    let built = crabpot::compile_modules(&[("src/app.ts", app)], &options)
        .unwrap_or_else(|lines| panic!("refused:\n{}", lines.join("\n")));
    let code = &built[0].code;
    assert!(
        code.contains(".get(\"a\" if _js_truthy(c) else \"b\", 0) + (1 if _js_truthy(c) else 2)"),
        "{code}"
    );
    std::fs::remove_dir_all(&dir).unwrap();
}
