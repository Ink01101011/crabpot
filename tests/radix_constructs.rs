//! ADLC B3 (#27): the constructs exsorted's radixSort closure needs. A function's overload
//! signatures are erased when the module implements it; `new Array(n).fill(v)` / `Array(n).fill(v)`
//! is `n` copies of `v` (no hole; Node's RangeError for an invalid length; a non-number `n`
//! is `[n]`, filled); `o[k]++` / `--o[k]` (`o` a local, `k` a local or a literal) reads, ToNumeric
//! once, puts back and answers the new or old value; a one-argument `Math` function is a callback
//! by name (`xs.map(Math.abs)`). The expected values are Node 26.13.0's, pinned below.
use std::process::Command;

const SOURCE: &str = "export function pick(x: number): number;\nexport function pick(x: string): string;\nexport function pick(x: any): any { return x; }\n\nexport function probe(): string {\n  const count = new Array<number>(4).fill(0);\n  const keys = [3, 1, 3, 0, 3];\n  for (const k of keys) {\n    count[k]++;\n  }\n  const s: string[] = Array(2).fill('x');\n  const o: { [k: string]: any } = { n: '5' };\n  o['n']++;\n  const firstBefore = count[3]--;\n  const after = --count[0];\n  const abs = [-2, 3.5, -0].map(Math.abs);\n  const odd = new Array<unknown>('3').fill(7);\n  let err = '';\n  try {\n    new Array(-1).fill(0);\n  } catch (e) {\n    err = (e as Error).name + ':' + (e as Error).message;\n  }\n  return JSON.stringify([pick(2), pick('a'), count, s, o, firstBefore, after, abs, odd, err]);\n}\n";
// Node 26.13.0.
const NODE: &str = "[2,\"a\",[0,1,0,2],[\"x\",\"x\"],{\"n\":6},3,0,[2,3.5,0],[7],\"RangeError:Invalid array length\"]\n";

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
fn the_radix_constructs_answer_as_node() {
    assert_eq!(run(SOURCE), NODE);
}

// J105-SY2 (driver gate on feat/class-syntax): an update of a private field (`this.#n++`, `++this.#n`,
// `this.#n--` as a value, on a string field, on another instance) compiles since J105-SY1/SYX. Node
// v26.13.0's answer, recorded by the SY2 probes r01-r06.
const PRIVATE_UPDATE: &str = "class C {\n  #n = 5;\n  #s: any = '5';\n  post(): number { return this.#n++; }\n  pre(): number { return ++this.#n; }\n  dec(): number { return this.#n--; }\n  bump(o: C): number { o.#n++; this.#s++; return o.#n; }\n  get n(): number { return this.#n; }\n  get s(): any { return this.#s; }\n}\nexport function probe(): string {\n  const c = new C();\n  const a = c.post();\n  const b = c.pre();\n  const d = c.dec();\n  const o = new C();\n  return JSON.stringify([a, b, d, c.n, c.bump(o), o.n, c.s, typeof c.s]);\n}\n";
const PRIVATE_UPDATE_NODE: &str = "[5,7,7,6,6,6,6,\"number\"]\n";

#[test]
fn a_private_field_update_answers_as_node() {
    assert_eq!(run(PRIVATE_UPDATE), PRIVATE_UPDATE_NODE);
}

fn run(source: &str) -> String {
    let modules = crabpot::compile_modules(&[("t.ts", source)], &options())
        .unwrap_or_else(|lines| panic!("refused:\n{}", lines.join("\n")));
    // One directory per call: the tests run in parallel threads of one process.
    static CALLS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let call = CALLS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!("crabpot-radix-{}-{call}", std::process::id()));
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
    String::from_utf8(out.stdout).unwrap()
}

#[test]
fn the_rest_stays_refused() {
    // An overload signature with no implementation.
    refused(
        "export function g(): number;\n",
        "unsupported function overload signature",
    );
    // `new Array` with other than one argument (`tests/holey_array.rs` has one) is J105-FM4's builtin
    // value's `new` (`tests/fm4_builtins.rs`).
    // `.fill` with a range was refused here until J105-VR3's `method.fill` row, whose proof holds it
    // (`dictionary/proofs/method.fill.jsonl`, `array-holes-range`).
    // J105-OP2: `g().n++` and `c[0]++ + c[1]` are accepted (`tests/fixtures/op2/t06_lifted.ts`);
    // J105-EX1: so is an update of an element of `this` (fixture `ex1/m07`). J105-SY1/SYX: so is an
    // update of a private field (`a_private_field_update_answers_as_node` above); an update of a
    // private accessor with no setter stays refused.
    refused(
        "class C {\n  get #g(): number {\n    return 1;\n  }\n  f(): void {\n    this.#g++;\n  }\n}\n",
        "unsupported assignment target",
    );
    // A Math function with no value row (J105-GF6: `Math.max` has one).
    refused(
        "export function f(xs: number[]): number[] { return xs.map(Math.sumPrecise); }\n",
        "unsupported callback that is not an inline arrow function",
    );
    // J105-FM2b row 5: a shadowed Math is a module binding, so `Math.abs` is a member read
    // (`_js_callback_member`): the module's own function, not the builtin.
    let shadowed = crabpot::compile_modules(
        &[(
            "t.ts",
            "const Math = { abs: (x: number): number => x };\nexport function f(xs: number[]): number[] { return xs.map(Math.abs); }\n",
        )],
        &options(),
    )
    .unwrap_or_else(|lines| panic!("refused:\n{}", lines.join("\n")));
    assert!(shadowed[0].code.contains("_js_callback_member("));
}
