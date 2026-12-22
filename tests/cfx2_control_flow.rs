//! J105-CFX2: job CF's last silent forms (driver rulings 2026-12-22, "CFX leftovers"). Each fixture
//! under `tests/fixtures/cfx2/` returns a text from `probe()`; the `.node.txt` beside it is Node
//! v26.13.0's answer (the fixture run as written, recorded by J105-CFX or J105-CFX2). The
//! compiled-text tests pin what each row writes.
mod b3_support;

fn code(src: &str) -> String {
    let modules = crabpot::compile_modules(&[("src/app.ts", src)], &b3_support::options())
        .unwrap_or_else(|lines| panic!("refused:\n{}", lines.join("\n")));
    modules[0].code.clone()
}

fn has_line(code: &str, line: &str) {
    assert!(code.lines().any(|l| l == line), "{line}\n{code}");
}

macro_rules! node_probe {
    ($test:ident, $file:literal) => {
        #[test]
        fn $test() {
            let src = include_str!(concat!("fixtures/cfx2/", $file, ".ts"));
            let node = include_str!(concat!("fixtures/cfx2/", $file, ".node.txt"));
            let got = b3_support::run(
                concat!("cfx2-", $file),
                &[(concat!("src/", $file, ".ts"), src)],
                $file,
            );
            assert_eq!(got, node);
        }
    };
}

// ------------------------------------------ row 1 (row 6b, ruling 1): V8 names a bare initializer

node_probe!(
    destructuring_names_a_bare_initializer_that_does_not_iterate,
    "r32b_destructure_not_iterable"
);
node_probe!(
    destructuring_words_a_wrapped_initializer_by_its_kind,
    "r32f_destructure_wrapped_forms"
);

/// A declaration whose initializer is a bare name hands its source text to `_js_destructure`; a
/// call of a bare name adds `True` (V8's "is not a function or its return value is not
/// iterable"); a member, a parenthesized value or an assignment pattern passes no text (V8 words
/// those by the value's kind).
#[test]
fn destructuring_passes_the_bare_initializer_text() {
    let c = code(
        "export function f(n: any, o: any, mk: () => any): number {\n  const [a, b] = n;\n  const [c, d] = mk();\n  const [e] = o.v;\n  const [g] = (n);\n  let h: any;\n  let i: any;\n  [h, i] = n;\n  return a + b + c + d + e + g + h + i;\n}\n",
    );
    has_line(&c, "    a, b = _js_destructure(n, 2, \"n\")");
    has_line(&c, "    c, d = _js_destructure(mk(), 2, \"mk\", True)");
    has_line(&c, "    [e] = _js_destructure(_js_get(o, \"v\"), 1)");
    has_line(&c, "    [g] = _js_destructure(n, 1)");
    has_line(&c, "    h, i = _js_destructure(n, 2)");
}
