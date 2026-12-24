//! J105-OP2: assignments that need temporaries (`src/lower/temps.rs`). Each fixture under
//! `tests/fixtures/op2/` returns a JSON text from `probe()`; the `.node.txt` beside it is Node
//! v26.13.0's answer (the fixture run as written). The compiled-text tests pin the lowering, and
//! the refusal tests what stays refused.
mod b3_support;

fn code(src: &str) -> String {
    let modules = crabpot::compile_modules(&[("src/app.ts", src)], &b3_support::options())
        .unwrap_or_else(|lines| panic!("refused:\n{}", lines.join("\n")));
    modules[0].code.clone()
}

fn has_line(code: &str, line: &str) {
    assert!(code.lines().any(|l| l == line), "{line}\n{code}");
}

/// TS's non-null `!` on a member target is erased, for every assignment kind; a name under `!`
/// stays refused.
#[test]
fn non_null_member_targets() {
    let c = code(
        "export function a(o: Record<string, number>, xs: number[], i: number, phase: string | undefined): void {\n  o[\"k\"]! += 1;\n  o.j! = 2;\n  xs[i]!++;\n  o[phase!]! -= 1;\n}\n",
    );
    has_line(&c, "    _js_put(o, \"k\", _js_add(_js_get(o, \"k\"), 1))");
    has_line(&c, "    _js_put(o, \"j\", 2)");
    has_line(&c, "    _js_update_at(xs, i, 1, False)");
    has_line(&c, "    _js_put(o, phase, _js_sub(_js_get(o, phase), 1))");
    b3_support::refused(
        &[(
            "src/a.ts",
            "export function f(x: number | undefined): number {\n  x! = 3;\n  return x;\n}\n",
        )],
        "assignment target: x!",
    );
}

const COMPOUND: &str = include_str!("fixtures/op2/t01_compound.ts");
const COMPOUND_NODE: &str = include_str!("fixtures/op2/t01_compound.node.txt");

/// Every compound operator answers as Node: `%` takes the dividend's sign, `/` by zero, `**` with
/// NaN, -0 and overflow, int32/uint32 wrapping of the shifts and bitwise operators, BigInts and
/// their RangeErrors; a member's receiver and key evaluated once, before the right side.
#[test]
fn compound_assignment_answers_as_node() {
    let got = b3_support::run("op2-t01", &[("src/t01.ts", COMPOUND)], "t01");
    assert_eq!(got, COMPOUND_NODE);
}

/// `o.k op= v` / `o[k] op= v` with any receiver and key: a temporary for each that is not a name
/// or a literal, then one `_js_put` of the operator's helper.
#[test]
fn compound_assignment_holds_receiver_and_key() {
    let c = code(
        "export function a(o: Record<string, number>, f: () => Record<string, number>, k: () => string, n: number): void {\n  o[k()] %= n;\n  f().x **= 2;\n  o.y >>>= 1;\n  n |= 0;\n}\n",
    );
    has_line(&c, "    _js_t3 = k()");
    has_line(&c, "    _js_put(o, _js_t3, _js_mod(_js_get(o, _js_t3), n))");
    has_line(&c, "    _js_t4 = f()");
    has_line(
        &c,
        "    _js_put(_js_t4, \"x\", _js_pow(_js_get(_js_t4, \"x\"), 2))",
    );
    has_line(&c, "    _js_put(o, \"y\", _js_ushr(_js_get(o, \"y\"), 1))");
    has_line(&c, "    n = _js_bor(n, 0)");
}

const LOGICAL: &str = include_str!("fixtures/op2/t02_logical.ts");
const LOGICAL_NODE: &str = include_str!("fixtures/op2/t02_logical.node.txt");

/// `??=`, `||=`, `&&=` answer as Node on locals, members and elements, as statements and as
/// values: the right side only when taken, no write (no frozen-object TypeError) when kept, and a
/// module-level `let` filled on first use.
#[test]
fn logical_assignment_answers_as_node() {
    let got = b3_support::run("op2-t02", &[("src/t02.ts", LOGICAL)], "t02");
    assert_eq!(got, LOGICAL_NODE);
}

/// A logical assignment statement is an `if` around the write; as a value, a conditional
/// expression that reads the target once.
#[test]
fn logical_assignment_writes_under_the_test() {
    let c = code(
        "export function a(o: Record<string, unknown>, x: unknown, k: string): unknown {\n  x ??= 1;\n  o.k ||= 2;\n  o[k] &&= 3;\n  return (o.j ??= 4);\n}\n",
    );
    has_line(&c, "    if _js_is_nullish(x):");
    has_line(&c, "        x = 1");
    has_line(&c, "    if not _js_truthy(_js_get(o, \"k\")):");
    has_line(&c, "        _js_put(o, \"k\", 2)");
    has_line(&c, "    if _js_truthy(_js_get(o, k)):");
    has_line(&c, "        _js_put(o, k, 3)");
    has_line(
        &c,
        "    return (_js_u1 if not _js_is_nullish((_js_u1 := _js_get(o, \"j\"))) else _js_set(o, \"j\", 4))",
    );
}

const ASSIGN_EXPR: &str = include_str!("fixtures/op2/t03_assign_expr.ts");
const ASSIGN_EXPR_NODE: &str = include_str!("fixtures/op2/t03_assign_expr.node.txt");

/// Assignment as a value answers as Node: `while ((m = re.exec(s)))`, `out[k] = []` as a
/// receiver, chains through members (targets evaluated left to right, written right to left), a
/// compound member assignment's value, and `x[k]! op= v` targets.
#[test]
fn assignment_as_a_value_answers_as_node() {
    let got = b3_support::run("op2-t03", &[("src/t03.ts", ASSIGN_EXPR)], "t03");
    assert_eq!(got, ASSIGN_EXPR_NODE);
}

/// A member chain is the outer write of the inner one's value (`_js_set`); TS's `!` on a member
/// target is erased.
#[test]
fn member_chains_and_non_null_targets() {
    let c = code(
        "export function a(t: Record<string, boolean>, xs: number[], i: number, o: Record<string, number>): void {\n  t.open = t.glob = true;\n  xs[i] = xs[i + 1] = 9;\n  o[\"k\"]! += 1;\n  o.j! = 2;\n}\n",
    );
    has_line(&c, "    _js_put(t, \"open\", _js_set(t, \"glob\", True))");
    has_line(&c, "    _js_put(xs, i, _js_set(xs, _js_add(i, 1), 9))");
    has_line(&c, "    _js_put(o, \"k\", _js_add(_js_get(o, \"k\"), 1))");
    has_line(&c, "    _js_put(o, \"j\", 2)");
}

const UPDATE: &str = include_str!("fixtures/op2/t04_update.ts");
const UPDATE_NODE: &str = include_str!("fixtures/op2/t04_update.node.txt");

/// `++` / `--` as a value answers as Node: `a[i++] = i`, `i = i++ + ++i`, loop tests, ToNumeric
/// of the old value, members and elements with any receiver, a module-level `let`.
#[test]
fn update_as_a_value_answers_as_node() {
    let got = b3_support::run("op2-t04", &[("src/t04.ts", UPDATE)], "t04");
    assert_eq!(got, UPDATE_NODE);
}

const GETTER: &str = include_str!("fixtures/op2/t05_getter.ts");
const GETTER_NODE: &str = include_str!("fixtures/op2/t05_getter.node.txt");

/// A write to a getter-only class property throws TypeError through every assignment form; a kept
/// logical assignment writes nothing.
#[test]
fn getter_only_property_writes_answer_as_node() {
    let got = b3_support::run("op2-t05", &[("src/t05.ts", GETTER)], "t05");
    assert_eq!(got, GETTER_NODE);
}

/// What stays refused: a walrus where it would bind another scope (a callback), a name under
/// `!` (a setter compiles since J105-SY1: `compound_write_through_a_setter_answers_as_node`).
#[test]
fn temporaries_refuse_where_they_cannot_stand() {
    b3_support::refused(
        &[(
            "src/a.ts",
            "export function f(xs: string[]): unknown[] {\n  let n: any = null;\n  return xs.map((k) => (n ??= k));\n}\n",
        )],
        "assignment inside an expression: n ??= k",
    );
    // J105-EX1: a member's compound or logical value inside a callback is lowered now
    // (`_js_update_with` / `_js_logical_with`, fixture `ex1/m06`); a name's is not.
    b3_support::refused(
        &[(
            "src/a.ts",
            "export function f(xs: number[]): unknown[] {\n  let n = 0;\n  return xs.map((k) => (n += k));\n}\n",
        )],
        "assignment inside an expression: n += k",
    );
    b3_support::refused(
        &[(
            "src/a.ts",
            "export function f(x: number | undefined): number {\n  x! = 3;\n  return x;\n}\n",
        )],
        "assignment target: x!",
    );
}

/// J105-SY1 / J105-SYX: setters compile now, so the compound write through a setter that was
/// pinned above as refused answers as Node: the missing getter reads `undefined`, `+ 1` is `NaN`,
/// and the setter stores it (Node v26.13.0: `[null,true]`).
#[test]
fn compound_write_through_a_setter_answers_as_node() {
    let got = b3_support::run(
        "tmp-setter",
        &[(
            "src/a.ts",
            "class B {\n  v = 0;\n  set k(x: number) {\n    this.v = x;\n  }\n}\nexport function f(b: B): void {\n  b.k += 1;\n}\nexport function probe(): string {\n  const b = new B();\n  f(b);\n  return JSON.stringify([b.v, Number.isNaN(b.v)]);\n}\n",
        )],
        "a",
    );
    assert_eq!(got, "[null,true]\n");
}

const LIFTED: &str = include_str!("fixtures/op2/t06_lifted.ts");
const LIFTED_NODE: &str = include_str!("fixtures/op2/t06_lifted.node.txt");

/// Forms earlier units pinned as refusals (`b3_comma`, `b3_prop_update`, `radix_constructs`,
/// `j103_u6`, `b3_assign_expr`) answer as Node now.
#[test]
fn formerly_refused_forms_answer_as_node() {
    let got = b3_support::run("op2-t06", &[("src/t06.ts", LIFTED)], "t06");
    assert_eq!(got, LIFTED_NODE);
}

/// J105-TST: numbered names `canonical_temps` (`src/lower/inline.rs`) does not renumber, and why. A new numbered
/// temporary joins its list; it comes here only with a reason.
const NOT_RENUMBERED: &[(&str, &str)] = &[
    (
        "a",
        "counted from 0 in each callback: equal bodies have equal numbers",
    ),
    (
        "hole",
        "counted from 0 in each pattern: equal bodies have equal numbers",
    ),
    (
        "top",
        "a module-level `def`, never inside a function's body",
    ),
    ("static", "a class's static block, a `def` of its own"),
    // Gaps when this test was written: two bodies that differ only in one of these numbers are both
    // written, which is longer and answers the same. A new name does not join these.
    ("c", "gap"),
    ("case", "gap"),
    ("fa", "gap (its names end in `x`, `e` and `c` too)"),
    ("fin", "gap"),
    ("h", "gap"),
    ("it", "gap"),
    ("jump", "gap"),
    ("key", "gap"),
    ("l", "gap"),
    ("live", "gap"),
    ("r", "gap"),
    ("u", "gap"),
    ("usual", "gap"),
];

/// The words of every `_js_<word>{` a string of `dir`'s sources writes; a word ending in `_` is followed by a
/// name (`_js_class_{py}`), not a number, and is left out.
fn numbered_words(dir: &std::path::Path, out: &mut std::collections::BTreeMap<String, String>) {
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            numbered_words(&path, out);
            continue;
        }
        let text = std::fs::read_to_string(&path).unwrap();
        for (at, line) in text.lines().enumerate() {
            if line.trim_start().starts_with("//") {
                continue;
            }
            for (start, _) in line.match_indices("_js_") {
                let rest = &line[start + 4..];
                let len = rest
                    .bytes()
                    .take_while(|c| c.is_ascii_alphanumeric() || *c == b'_')
                    .count();
                if rest[len..].starts_with('{') && !rest[len..].starts_with("{{") {
                    let place = format!("{}:{}", path.display(), at + 1);
                    assert!(
                        len > 0,
                        "{place}: a `_js_` name whose word is not written out"
                    );
                    if !rest[..len].ends_with('_') {
                        out.entry(rest[..len].to_string()).or_insert(place);
                    }
                }
            }
        }
    }
}

/// J105-TST: `canonical_temps` calls a typed and an untyped body one body when they differ only in the numbers of
/// their temporaries, by a list of words kept by hand. Two units added a temporary and missed the list; nothing
/// but the size of an output showed it. Every numbered name the lowering writes is in the list, or above.
#[test]
fn every_numbered_temporary_is_renumbered() {
    let lower = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/lower");
    let mut written = std::collections::BTreeMap::new();
    numbered_words(&lower, &mut written);
    let inline = std::fs::read_to_string(lower.join("inline.rs")).unwrap();
    let list = inline.split_once("const TEMPS: [&str; ").unwrap().1;
    let list = list.split_once("= [").unwrap().1;
    let list = list.split_once("];").unwrap().0;
    let listed: Vec<&str> = list.split('"').skip(1).step_by(2).collect();
    let excused = |word: &str| NOT_RENUMBERED.iter().any(|(w, _)| *w == word);
    for (word, place) in &written {
        assert!(
            listed.contains(&word.as_str()) != excused(word),
            "`_js_{word}<n>` ({place}) is in exactly one of `canonical_temps`'s TEMPS and NOT_RENUMBERED"
        );
    }
    let words = NOT_RENUMBERED.iter().map(|(w, _)| w);
    for word in listed.iter().chain(words) {
        assert!(
            written.contains_key(*word),
            "nothing writes `_js_{word}<n>`"
        );
    }
}
