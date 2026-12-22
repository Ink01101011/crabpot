//! J105-EX1: expression forms (C07): an update or an assignment used as a value where the lowering
//! used to refuse it. Each fixture under `tests/fixtures/ex1/` returns a text from `probe()`; the
//! `.node.txt` beside it is Node v26.13.0's answer (the fixture run as written). The compiled-text
//! tests pin what each row writes.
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
            let src = include_str!(concat!("fixtures/ex1/", $file, ".ts"));
            let node = include_str!(concat!("fixtures/ex1/", $file, ".node.txt"));
            let got = b3_support::run(
                concat!("ex1-", $file),
                &[(concat!("src/", $file, ".ts"), src)],
                $file,
            );
            assert_eq!(got, node);
        }
    };
}

// ----------------------------------- row 1: an update as a value on the right of `&&` / `||` / `??`

node_probe!(
    update_on_the_right_of_and_in_a_test,
    "u01_and_update_condition"
);
node_probe!(
    update_on_the_right_runs_only_where_js_runs_it,
    "u02_short_circuit"
);
node_probe!(
    update_on_the_right_converts_its_operand_as_js,
    "u03_tonumeric_operands"
);
node_probe!(update_on_the_right_keeps_a_bigint, "u04_bigint");
node_probe!(
    update_on_the_right_in_an_arrow_writes_the_enclosing_binding,
    "u05_closure_and_nested"
);
node_probe!(
    update_of_an_element_on_the_right_evaluates_in_order,
    "u06_order_of_effects"
);
node_probe!(
    update_of_a_member_on_the_right_inside_a_callback,
    "u07_member_in_callback"
);
node_probe!(
    update_as_a_value_in_conditionals_templates_and_arguments,
    "u08_conditional_and_template"
);

/// Two proven booleans keep Python's `and`, with the walrus inline on its right; any other right
/// side holding a write is a conditional expression, never a thunk (whose walrus would bind the
/// lambda's own scope).
#[test]
fn an_update_on_the_right_of_and_stays_inline() {
    let c = code(
        "export function f(s: string): number {\n  let p = 2;\n  let n = 0;\n  const t: any = s;\n  for (let i = 0; i < s.length; i++) {\n    const c = s.charCodeAt(i);\n    if (c === 41 && --p === 0) return i;\n    if (t && ++n) p = 2;\n  }\n  return n;\n}\n",
    );
    has_line(&c, "        if c == 41 and (p := _js_num(p - 1)) == 0:");
    assert!(!c.contains("lambda"), "{c}");
}

/// Inside a callback (a lambda) a name's update on the right of `&&` stays refused: a walrus there
/// would bind the lambda's scope.
#[test]
fn a_name_updated_on_the_right_inside_a_callback_stays_refused() {
    b3_support::refused(
        &[(
            "src/app.ts",
            "export function f(xs: number[]): number {\n  let n = 0;\n  xs.filter((x) => x > 0 && n++ >= 0);\n  return n;\n}\n",
        )],
        "update expression (++/--) used as a value",
    );
}

// ------------------------------------------------- row 2: a member assignment used as a value

node_probe!(this_member_assigned_as_a_value, "m01_this_member_as_value");
node_probe!(
    this_member_compound_and_logical_as_values,
    "m02_this_compound_logical"
);
node_probe!(
    this_member_without_a_setter_throws_as_node,
    "m03_this_getter_only"
);
node_probe!(
    chained_member_assignments_as_values,
    "m04_chained_member_values"
);
node_probe!(
    member_assignments_in_conditions_and_short_circuits,
    "m05_assignment_in_conditions"
);

/// `this.k = v` as a value is `_js_set(self, "k", v)` (the value assigned); a compound form reads
/// `self.k` once.
#[test]
fn this_member_as_a_value_writes_through_js_set() {
    let c = code(
        "class S {\n  d: any = null;\n  n = 0;\n  constructor(e: number) {\n    var x = this.d = { e };\n    const y = (this.n += e);\n    this.n = x.e + y;\n  }\n}\nexport function f(): number {\n  return new S(2).n;\n}\n",
    );
    has_line(&c, "        x = _js_set(self, \"d\", {\"e\": e})");
    has_line(&c, "        y = _js_set(self, \"n\", _js_add(self.n, e))");
}
