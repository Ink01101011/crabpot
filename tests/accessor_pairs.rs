//! A setter stands directly behind its getter, whatever the source declaration order. #107
//! constructs the property dynamically because mypyc rejects @x.setter on non-native classes.
//! `tests/fixtures/accessor_pairs/pairs.node.txt` is what Node v26.13.0 answered.
mod b3_support;

const PAIRS: &str = include_str!("fixtures/accessor_pairs/pairs.ts");
const NODE: &str = include_str!("fixtures/accessor_pairs/pairs.node.txt");

/// The names of the `def`s of `py`, in order, each setter as `<name>=`.
fn defs(py: &str) -> Vec<String> {
    let mut out = Vec::new();
    for line in py.lines().map(str::trim_start) {
        if let Some(name) = line.strip_prefix("def ").and_then(|l| l.split('(').next()) {
            out.push(match name.strip_prefix("_js_set_") {
                Some(key) => format!("{key}="),
                None => name.strip_prefix("_js_get_").unwrap_or(name).to_string(),
            });
        }
    }
    out
}

#[test]
fn a_setter_is_written_behind_its_getter() {
    let py = crabpot::compile(PAIRS, "src/pairs.ts", &b3_support::options()).unwrap();
    let defs = defs(&py);
    let setters: Vec<usize> = (0..defs.len())
        .filter(|&i| defs[i].ends_with('='))
        .collect();
    // `w` of both classes, `x`, `only`, `#q`, and the setter that `#ro` has not.
    assert_eq!(setters.len(), 6, "{defs:?}");
    for at in setters {
        assert_eq!(
            format!("{}=", defs[at - 1]),
            defs[at],
            "not behind its getter: {defs:?}"
        );
    }
    let get = defs.iter().position(|d| d == "_js_sg_s").unwrap();
    assert_eq!(defs[get + 1], "_js_ss_s", "the static pair: {defs:?}");
}

#[test]
fn the_accessors_answer_as_in_node() {
    let sources = [("src/pairs.ts", PAIRS)];
    let split = b3_support::try_run_split("accessors", &sources, "pairs");
    assert_eq!(split.as_deref(), Ok(NODE), "split");
    let inlined = b3_support::try_run_inlined("accessors", &sources, "pairs");
    assert_eq!(inlined.as_deref(), Ok(NODE), "inlined");
}
