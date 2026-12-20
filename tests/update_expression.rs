//! ADLC B3 (#27): `++` / `--` of a local name as a statement, and, for a local proven a number,
//! as a value inside an expression, declaration, `return` or `throw` statement. JS evaluation
//! order and the old (postfix) or new (prefix) value are kept; every other shape stays refused.
use std::process::Command;

fn check_parity(name: &str, source: &str, expected: &[u8]) {
    let options = crabpot::Options::default();
    let generated = crabpot::compile(source, "probe.ts", &options)
        .unwrap_or_else(|e| panic!("{}", e.join("\n")));
    assert_eq!(
        generated,
        crabpot::compile(source, "probe.ts", &options).unwrap()
    );
    let dir = std::env::temp_dir().join(format!("crabpot-update-{name}-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("probe.ts"), source).unwrap();
    std::fs::write(dir.join("probe.py"), generated).unwrap();
    let node = Command::new("node")
        .current_dir(&dir)
        .args([
            "--input-type=module",
            "-e",
            "import {probe} from './probe.ts'; console.log(probe('a'));",
        ])
        .output()
        .unwrap();
    let py = Command::new(std::env::var("CRABPOT_PYTHON").unwrap_or_else(|_| "python3".into()))
        .current_dir(&dir)
        .args(["-c", "from probe import probe; print(probe('a'))"])
        .output()
        .unwrap();
    std::fs::remove_dir_all(dir).unwrap();
    assert!(
        node.status.success(),
        "{}",
        String::from_utf8_lossy(&node.stderr)
    );
    assert!(
        py.status.success(),
        "{}",
        String::from_utf8_lossy(&py.stderr)
    );
    assert_eq!(node.stdout, py.stdout);
    assert_eq!(node.stdout, expected);
}

fn refused(source: &str, diagnostic: &str) {
    let errors = crabpot::compile(source, "probe.ts", &crabpot::Options::default())
        .expect_err("must stay refused");
    assert!(
        errors.iter().any(|e| e.contains(diagnostic)),
        "expected {diagnostic:?} in\n  {}",
        errors.join("\n  ")
    );
}

#[test]
fn statement_updates_of_a_local_match_node() {
    let source = r#"
export function probe(value: unknown): string {
    let n = 1;
    n++;
    ++n;
    n--;
    let s = value as number;
    s++;
    let t = "1" as unknown as number;
    t++;
    return JSON.stringify([n, s, t]);
}
"#;
    check_parity("statement", source, b"[2,null,2]\n");
}

#[test]
fn postfix_and_prefix_values_match_node() {
    let source = r#"
function merge(left: number[], right: number[]): number[] {
    const merged: number[] = [];
    let leftIndex = 0;
    let rightIndex = 0;
    while (leftIndex < left.length && rightIndex < right.length) {
        if (left[leftIndex] <= right[rightIndex]) {
            merged.push(left[leftIndex++]);
        } else {
            merged.push(right[rightIndex++]);
        }
    }
    for (let index = leftIndex; index < left.length; index += 1) merged.push(left[index]);
    for (let k = rightIndex; k < right.length; k += 1) merged.push(right[k]);
    return merged;
}
function gallop(arr: number[], left: number[]): number[] {
    let dest = 0;
    let leftIndex = 0;
    while (leftIndex < left.length) {
        arr[dest++] = left[leftIndex++];
    }
    return arr;
}
export function probe(value: unknown): string {
    let a = 5;
    const old = a++;
    const now = ++a;
    let b = 9007199254740992;
    const big = b++;
    let c = 0.1;
    const tenth = c--;
    let d = 3;
    const out = [d--, --a];
    return JSON.stringify([
        merge([1, 4, 4, 9], [2, 4, 8]), gallop([0, 0, 0], [7, 8]),
        old, now, a, big, b, tenth, c, d, out, String(value),
    ]);
}
"#;
    check_parity(
        "values",
        source,
        b"[[1,2,4,4,4,8,9],[7,8,0],5,7,6,9007199254740992,9007199254740992,0.1,-0.9,2,[3,6],\"a\"]\n",
    );
}

#[test]
fn a_value_not_proven_a_number_goes_through_to_numeric_once() {
    // timSort's `arr[dest++] = arr[rightIndex++]`, `dest` bound to a `number` parameter: the
    // general body proves nothing of it. ToNumeric runs once; the old value is a number.
    let source = r#"
function gallop(arr: number[], base1: number, base2: number, len2: number): number[] {
    let dest = base1;
    let rightIndex = base2;
    const rightEnd = base2 + len2;
    while (rightIndex < rightEnd) {
        arr[dest++] = arr[rightIndex++];
    }
    return arr;
}
export function probe(value: unknown): string {
    let s = value as number;
    const a = s++;
    let t = "1" as unknown as number;
    const b = t++;
    let u = "4" as unknown as number;
    const c = --u;
    return JSON.stringify([a, s, b, t, c, u, gallop([0, 1, 2, 3, 4], 0, 2, 3)]);
}
"#;
    check_parity("to-numeric", source, b"[null,null,1,2,3,3,[2,3,4,3,4]]\n");
}

#[test]
fn update_in_a_throw_keeps_order() {
    let source = r#"
export function probe(value: unknown): string {
    let i = 0;
    try {
        throw new Error(String(i++) + String(value));
    } catch (e) {
        return JSON.stringify([(e as Error).message, i]);
    }
}
"#;
    check_parity("throw", source, b"[\"0a\",1]\n");
}

#[test]
fn unsupported_update_shapes_stay_refused() {
    // A property, a value read twice in one statement, a lambda / callback, a binding not proven
    // a number, and a loop header: each still fails closed.
    refused(
        "export function f(g: () => {n: number}): number { return g().n++; }",
        "update expression (++/--)",
    );
    refused(
        "export function f(o: { a: number[] }): number[] { o.a[0]++; return o.a; }",
        "update of anything but a local name or an element of a local",
    );
    refused(
        "export function f(xs: number[], ys: number[]): number[] { let i = 0; xs[i] = ys[i++]; return xs; }",
        "update expression (++/--)",
    );
    refused(
        "export function f(x: boolean): number { let i = 0; const y = x && i++; return i; }",
        "update expression (++/--)",
    );
    refused(
        "export function f(xs: number[]): number[] { let i = 0; return xs.map((x) => x + i++); }",
        "update expression (++/--)",
    );
    refused(
        "export function f(xs: number[]): number { let i = 0; while (xs[i++] > 0) {} return i; }",
        "update expression (++/--)",
    );
}

#[test]
fn a_decremented_index_is_no_longer_proven_an_index() {
    // Before this fix the `for` update `i--` (J89-2) kept `let i = 2`'s index fact, so a guard
    // without `0 <=` read `xs[-1]` as Python's last element where JS reads `undefined`.
    let source = r#"
export function probe(value: unknown): string {
    const xs = [10, 20, 30];
    const loop: unknown[] = [];
    for (let i = 2; i > -3; i--) {
        loop.push(xs[i]);
    }
    const stmt: unknown[] = [];
    let j = 2;
    let n = 0;
    while (j < xs.length && n < 5) {
        stmt.push(xs[j]);
        j--;
        n += 1;
    }
    const expr: unknown[] = [];
    let k = 2;
    let m = 0;
    while (k < xs.length && m < 5) {
        expr.push(xs[k]);
        expr.push(xs[k--]);
        m += 1;
    }
    return JSON.stringify([loop, stmt, expr, j, k, String(value)]);
}
"#;
    check_parity(
        "index-fact",
        source,
        b"[[30,20,10,null,null],[30,20,10,null,null],[30,30,20,20,10,10,null,null,null,null],-3,-3,\"a\"]\n",
    );
}
