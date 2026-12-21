//! J105-OP1: operators as rows of the meaning dictionary (`dictionary/ecma/operator.toml`,
//! docs/compiler/dictionary.md 2.2 `op:`, 2.3 `binop`). Each fixture under `tests/fixtures/op1/`
//! returns a JSON text from `probe()`; the `.node.txt` beside it is Node v26.13.0's answer (the
//! fixture run as written). The compiled-text tests pin what each row writes.
mod b3_support;

fn code(src: &str) -> String {
    let modules = crabpot::compile_modules(&[("src/app.ts", src)], &b3_support::options())
        .unwrap_or_else(|lines| panic!("refused:\n{}", lines.join("\n")));
    modules[0].code.clone()
}

fn has_line(code: &str, line: &str) {
    assert!(code.lines().any(|l| l == line), "{line}\n{code}");
}

const LOOSE_EQ: &str = include_str!("fixtures/op1/t01_loose_eq.ts");
const LOOSE_EQ_NODE: &str = include_str!("fixtures/op1/t01_loose_eq.node.txt");

/// `==` and `!=` answer as Node: null and undefined, number against string and boolean, BigInt
/// against number and string, objects through ToPrimitive (a class's `valueOf`) and by identity.
#[test]
fn loose_equality_answers_as_node() {
    let got = b3_support::run("op1-t01", &[("src/t01.ts", LOOSE_EQ)], "t01");
    assert_eq!(got, LOOSE_EQ_NODE);
}

/// Two proven strings, numbers or booleans compare natively (the `binop` rows); anything else
/// through `_js_loose_eq` / `_js_loose_ne`; `== null` keeps its text.
#[test]
fn loose_equality_writes_binop_rows_helpers_and_the_null_test() {
    let c = code(
        "export function a(s: string, t: string, n: number, m: number, b: boolean, c: boolean): boolean[] {\n  return [s == t, n != m, b == c];\n}\nexport function b(x: unknown, y: unknown): boolean[] {\n  return [x == y, x != y, x == null, null != x];\n}\n",
    );
    has_line(&c, "    return [s == t, n != m, b == c]");
    has_line(
        &c,
        "    return [_js_loose_eq(x, y), _js_loose_ne(x, y), _js_is_nullish(x), not _js_is_nullish(x)]",
    );
}

const PLUS_VOID: &str = include_str!("fixtures/op1/t02_plus_void.ts");
const PLUS_VOID_NODE: &str = include_str!("fixtures/op1/t02_plus_void.node.txt");

/// `+x` answers as Node (strings, arrays, objects, null, undefined, booleans, -0, a BigInt's
/// TypeError, a class's `valueOf` and `toString` called in Node's order and count), `void x`
/// evaluates `x` then answers `undefined`, and the answers print as Node prints them.
#[test]
fn unary_plus_and_void_answer_as_node() {
    let got = b3_support::run("op1-t02", &[("src/t02.ts", PLUS_VOID)], "t02");
    assert_eq!(got, PLUS_VOID_NODE);
}

/// `+x` is `_js_pos`, `void x` the operand then `_JS_UNDEFINED` (the loanword alone when the
/// operand has no effect).
#[test]
fn unary_plus_and_void_write_their_rows() {
    let c = code(
        "export function a(x: unknown, xs: number[]): unknown[] {\n  return [+x, void 0, void xs.push(1)];\n}\n",
    );
    has_line(
        &c,
        "    return [_js_pos(x), _JS_UNDEFINED, (_js_m_push(xs, 1), _JS_UNDEFINED)[1]]",
    );
}

/// A scratch copy of `tests/fixtures/host_ops/`, its row stamped as `dict verify --config` stamps it.
fn host_ops_copy(name: &str) -> std::path::PathBuf {
    let from = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/host_ops");
    let to = std::env::temp_dir().join(format!("crabpot-op1-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&to);
    std::fs::create_dir_all(to.join("proofs")).unwrap();
    std::fs::copy(from.join("crabpot.toml"), to.join("crabpot.toml")).unwrap();
    for entry in std::fs::read_dir(from.join("proofs")).unwrap() {
        let path = entry.unwrap().path();
        std::fs::copy(&path, to.join("proofs").join(path.file_name().unwrap())).unwrap();
    }
    let text = std::fs::read_to_string(to.join("crabpot.toml")).unwrap();
    let host = crabpot::Host::parse_named(&text, &to, "crabpot.toml", false).unwrap();
    for (row, _, name, canonical) in
        crabpot::dictverify::host_checks(&host, "crabpot.toml").unwrap()
    {
        let proof = row.proof.unwrap();
        let bytes = std::fs::read(to.join(&proof)).unwrap();
        std::fs::write(
            crabpot::dictionary::stamp_path(&to, &proof),
            crabpot::dictionary::stamp_text(&name, &canonical, &bytes),
        )
        .unwrap();
    }
    to
}

/// J105-OP1 row 1: an `op:` row of the host layer loads (J105-DXX refused it at load) and is
/// selected where its guard holds, the core row elsewhere; its proof agrees with Node's recording.
#[test]
fn a_host_operator_row_is_selected_where_its_guard_holds() {
    let dir = host_ops_copy("host");
    let host = std::sync::Arc::new(
        crabpot::Host::load(&dir.join("crabpot.toml")).unwrap_or_else(|e| panic!("{e}")),
    );
    let options = crabpot::Options {
        runtime_module: Some("._crabpot_runtime".to_string()),
        host,
        ..crabpot::Options::default()
    };
    let src = "export function a(s: string, x: unknown): number[] {\n  return [+s, +x];\n}\n";
    let out = crabpot::compile_modules(&[("src/app.ts", src)], &options)
        .unwrap_or_else(|e| panic!("{e:?}"))
        .remove(0);
    has_line(&out.code, "    return [_js_number(s), _js_pos(x)]");
    let text = std::fs::read_to_string(dir.join("crabpot.toml")).unwrap();
    let parsed = crabpot::Host::parse_named(&text, &dir, "crabpot.toml", false).unwrap();
    let tools = crabpot::dictverify::Tools {
        node: "node".to_string(),
        python: std::env::var("CRABPOT_PYTHON").unwrap_or_else(|_| "python3".to_string()),
    };
    for (row, setup, name, _) in crabpot::dictverify::host_checks(&parsed, "crabpot.toml").unwrap()
    {
        let outcome = crabpot::dictverify::verify_row_with(
            &row,
            &dir,
            &tools,
            crabpot::dictverify::NodeSource::Recorded,
            &setup,
        )
        .unwrap();
        assert!(outcome.ok(), "{name}: {:?}", outcome.failures);
        assert!(outcome.matched >= 7, "{name}: {outcome:?}");
    }
    std::fs::remove_dir_all(&dir).unwrap();
}

const TRUTHY: &str = include_str!("fixtures/op1/t03_truthy.ts");
const TRUTHY_NODE: &str = include_str!("fixtures/op1/t03_truthy.node.txt");

/// ToBoolean in `if`, `?:`, `!` and `while`, of proven and unproven values, answers as Node.
#[test]
fn truthiness_answers_as_node() {
    let got = b3_support::run("op1-t03", &[("src/t03.ts", TRUTHY)], "t03");
    assert_eq!(got, TRUTHY_NODE);
}

/// The `op:truthy` row is written by the lowering's own code: today's text for a proven boolean,
/// string and number, `_js_truthy` for the rest.
#[test]
fn truthiness_keeps_its_text() {
    let c = code(
        "export function a(b: boolean, s: string, n: number, x: unknown): boolean[] {\n  return [!b, !s, !n, !x];\n}\n",
    );
    has_line(
        &c,
        "    return [not b, not s != \"\", not (n != 0 and n == n), not _js_truthy(x)]",
    );
}
