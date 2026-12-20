//! ADLC B3 (#27): what ex-flow's `utils/diagnostics.ts` and `core/exFlow.ts` need.
//! - An optional chain of several links (`d?.inner?.ids?.join(",")`, `o?.k.j`): the rest of the
//!   chain after each optional link lowers inside `_js_opt_then(object, lambda p: rest)`, so a
//!   null or undefined object short-circuits all of it, its arguments never evaluated.
//! - A default in an object destructuring declaration (`const { sep = "." } = options`): the
//!   default evaluated, in order, only when the property reads `undefined`.
//! - The `Number` constants (`POSITIVE_INFINITY`, `NEGATIVE_INFINITY`, `NaN`, `EPSILON`,
//!   `MAX_VALUE`, `MIN_VALUE`).
//! - `Object.prototype.hasOwnProperty.call(o, k)`, a key proven a string or number: `Object.hasOwn`.
//!
//! The expected values are Node 26.13.0's, pinned below.
use std::process::Command;

const SOURCE: &str = "interface Diag {\n  path?: string[];\n  inner?: { ids?: string[]; n?: number } | null;\n}\n\ninterface Opts {\n  prefix?: string;\n  separator?: string;\n  map?: Record<string, string>;\n  nulls?: boolean | null;\n}\n\nconst calls: string[] = [];\n\nfunction note(tag: string): number {\n  calls.push(tag);\n  return 1;\n}\n\nfunction chains(d: Diag | undefined): unknown[] {\n  return [\n    d?.path?.join(\"->\"),\n    d?.inner?.ids?.join(\",\"),\n    d?.inner?.n,\n    d?.path?.[note(\"idx\")],\n    d?.inner?.ids?.length,\n    d?.path?.slice(note(\"arg\")).length,\n  ];\n}\n\nfunction mapper(options: Opts = {}): (k: string) => string {\n  const { prefix, separator = \".\", map = {}, nulls = note(\"default\") === 1 } = options;\n  const key = (k: string): string => {\n    const mapped = map[k] ?? k;\n    return prefix ? `${prefix}${separator}${mapped}` : mapped;\n  };\n  return (k: string): string => key(k) + \"/\" + String(nulls);\n}\n\nexport function probe(): string {\n  const m1 = mapper();\n  const m2 = mapper({ prefix: \"p\", map: { k: \"K\" } });\n  const m3 = mapper({ prefix: \"p\", separator: undefined, nulls: null });\n  const m4 = mapper({ separator: \"::\", prefix: \"q\", nulls: false });\n  const out: unknown[] = [\n    chains(undefined),\n    chains({}),\n    chains({ path: [\"a\", \"b\"], inner: null }),\n    chains({ path: [\"a\", \"b\"], inner: { ids: [\"x\", \"y\"], n: 3 } }),\n    calls.splice(0),\n    m1(\"k\"),\n    m2(\"k\"),\n    m3(\"z\"),\n    m4(\"z\"),\n    calls.splice(0),\n    Number.POSITIVE_INFINITY,\n    Number.NEGATIVE_INFINITY < -1e308,\n    Number.isNaN(Number.NaN),\n    Number.EPSILON === 2.220446049250313e-16,\n    Number.MAX_VALUE,\n    Number.MIN_VALUE > 0,\n    Object.prototype.hasOwnProperty.call({ a: 1 }, \"a\"),\n    Object.prototype.hasOwnProperty.call({ a: 1 }, \"b\"),\n    Object.prototype.hasOwnProperty.call({ a: 1 }, \"toString\"),\n    Object.prototype.hasOwnProperty.call([\"x\"], 0),\n    Object.prototype.hasOwnProperty.call([\"x\"], \"length\"),\n  ];\n  try {\n    Object.prototype.hasOwnProperty.call(null, \"a\");\n  } catch (e) {\n    out.push(e instanceof TypeError ? \"TypeError\" : \"?\");\n  }\n  return JSON.stringify(out);\n}\n";
// Node 26.13.0.
const NODE: &str = "[[null,null,null,null,null,null],[null,null,null,null,null,null],[\"a->b\",null,null,\"b\",null,1],[\"a->b\",\"x,y\",3,\"b\",2,1],[\"default\",\"default\",\"idx\",\"arg\",\"idx\",\"arg\"],\"k/true\",\"p.K/true\",\"p.z/null\",\"q::z/false\",[],null,true,true,true,1.7976931348623157e+308,true,true,false,false,true,true,\"TypeError\"]\n";

fn options() -> crabpot::Options {
    crabpot::Options {
        runtime_module: Some("._crabpot_runtime".to_string()),
        ..crabpot::Options::default()
    }
}

fn refused(source: &str, expected: &str) {
    match crabpot::compile_modules(&[("t.ts", source)], &options()) {
        Ok(_) => panic!("compiled, not refused: {source}"),
        Err(lines) => assert!(
            lines.iter().any(|l| l.contains(expected)),
            "{source}: {lines:?}"
        ),
    }
}

#[test]
fn the_exflow_constructs_answer_as_node() {
    let modules = crabpot::compile_modules(&[("t.ts", SOURCE)], &options())
        .unwrap_or_else(|lines| panic!("refused:\n{}", lines.join("\n")));
    let dir = std::env::temp_dir().join(format!("crabpot-optchain-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let package = dir.join("pkg");
    std::fs::create_dir_all(&package).unwrap();
    std::fs::write(package.join("__init__.py"), "").unwrap();
    std::fs::write(
        package.join("_crabpot_runtime.py"),
        crabpot::runtime_single(),
    )
    .unwrap();
    std::fs::write(package.join("t.py"), &modules[0].code).unwrap();
    let out = Command::new(std::env::var("CRABPOT_PYTHON").unwrap_or_else(|_| "python3".into()))
        .current_dir(&dir)
        .args(["-c", "from pkg.t import probe; print(probe())"])
        .output()
        .unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(String::from_utf8(out.stdout).unwrap(), NODE);
}

#[test]
fn the_rest_stays_refused() {
    // A builtin method of an optional call's callee (`.call`).
    refused(
        "export function f(o: { m?: () => number }): unknown { return o.m?.call(o); }\n",
        "unsupported builtin method .call",
    );
    // A default that reads its own binding (a ReferenceError in JS).
    refused(
        "export function f(o: { a?: number }): number {\n  const { a = a } = o;\n  return a;\n}\n",
        "unsupported destructuring default that names its own binding",
    );
    // A default in an array pattern, and a nested pattern.
    refused(
        "export function f(xs: number[]): number {\n  const [a = 1] = xs;\n  return a;\n}\n",
        "unsupported",
    );
    refused(
        "export function f(o: { a: { b: number } }): number {\n  const { a: { b } } = o;\n  return b;\n}\n",
        "unsupported nested, computed or defaulted destructuring",
    );
    // `hasOwnProperty.call` with a key not proven a string or a number.
    refused(
        "export function f(o: object, k: unknown): boolean {\n  return Object.prototype.hasOwnProperty.call(o, k);\n}\n",
        "unsupported Object.prototype.hasOwnProperty.call with a key not proven a string or a number",
    );
}
