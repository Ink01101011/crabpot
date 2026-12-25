//! J105-LM8 (spec 5.3): the cases that hold Node, and the row's helper, to what a row says its answer is
//! made of (`returns`' forms of the receiver, `fresh`) and what a predicate proves (`narrows`). An
//! answer's canonical text says neither, so they are asked here: a wrong one is a wrong fast path.

use super::{About, Body, Case, DEFAULT_REPEAT, classed_values, proven_form};
use crate::dictionary::facts::NarrowTo;
use crate::dictionary::{
    Js, Meaning, Returns, V_ALL, V_ARRAY, V_BIGINT, V_BOOL, V_FINITE_FLOAT, V_INDEX, V_INT,
    V_MATCH, V_OBJECT, V_STR,
};

/// What the id of a case that asks a claim of the answer starts with: its answer must be `true`.
const CLAIM: &str = "gen.claim.";
/// And of one that asks the predicate of a value.
const NARROW: &str = "gen.narrow.";

/// Arrays: numbers, strings, a mix, none, and one with a hole (the helper may refuse it).
const ARRAYS: [&str; 6] = [
    "[3, 1, 2]",
    "[\"b\", \"a\", \"c\"]",
    "[1, \"a\", null, undefined, true]",
    "[]",
    "[{ a: 1 }, [1], { a: 2 }]",
    "[2, , 1]",
];
/// Maps whose values are of every kind the claim tells apart: `null`, `undefined`, none at all.
const MAPS: [&str; 3] = [
    "new Map<any, any>([[\"a\", 1], [\"b\", \"x\"], [\"c\", null], [\"d\", undefined], [1, [2]]])",
    "new Map<any, any>([[\"a\", \"only\"]])",
    "new Map<any, any>()",
];
const STRINGS: [&str; 5] = [
    "\"a,b,,c\"",
    "\"\"",
    "\"\u{1F604}a\"",
    "\"abcabc\"",
    "\"undefined,null\"",
];
/// How many hard values (the numbers come first) an argument of any type is asked with.
const ANY: usize = 6;
/// Its answers are no element of a receiver above, so a row that answers what the callback does is told.
const CALLBACK: &str = "(p: any, q: any) => (p < q ? 11 : -11)";

pub(super) fn is_claim(case: &Case) -> bool {
    case.id.starts_with(CLAIM)
}

/// The generated cases of what `row` claims; none of a row that claims none of it.
pub(super) fn cases(row: &Meaning) -> Vec<Case> {
    let mut out = claims(row);
    out.extend(matches(row));
    out.extend(unproven(row));
    out.extend(narrowed(row));
    out
}

/// `r.name(...)` on receivers the claim is about: whether each thing the row says of the answer holds.
fn claims(row: &Meaning) -> Vec<Case> {
    let (Js::Method(name), Some(kind)) = (&row.js, row.returns.filter(|r| r.of_receiver())) else {
        return Vec::new();
    };
    // Everything the answer may hold is read of the receiver before the call, which may change it.
    let (receivers, held, made): (&[&str], &str, &str) = match kind {
        Returns::SameAsReceiver => (
            &ARRAYS,
            "[...r]",
            "Array.isArray(a) && [...a].every((x: any) => held.some((y: any) => Object.is(x, y)))",
        ),
        Returns::ElementOfReceiver => (
            &MAPS,
            "[...r.values()]",
            "(a === undefined || held.some((y: any) => Object.is(a, y)))",
        ),
        _ => (
            &STRINGS,
            "[]",
            "Array.isArray(a) && [...a].every((x: any) => typeof x === \"string\")",
        ),
    };
    let mut out: Vec<Case> = Vec::new();
    for receiver in receivers {
        for args in arguments(row, kind) {
            let call = format!("r.{name}({args})");
            // New: not the receiver, no part of it, and not what the same call answered before.
            let fresh = if row.fresh {
                format!(
                    " && a !== (r as any) && held.every((y: any) => a !== y) && a !== ({call} as any)"
                )
            } else {
                String::new()
            };
            let program = format!(
                "const r = {receiver}; const held: any[] = {held}; const a: any = {call}; result = {made}{fresh};"
            );
            out.push(claim(&out, program));
        }
    }
    out
}

/// J105-LMX2: a match has an `index`; the list a `/g` regex gives `.match` has none, and prints the same.
/// Both ways round: a string's method takes the regex, a regex's the string (the other way throws).
fn matches(row: &Meaning) -> Vec<Case> {
    let (Js::Method(name), Some(Returns::Match)) = (&row.js, row.returns) else {
        return Vec::new();
    };
    let mut out: Vec<Case> = Vec::new();
    for text in ["\"abcabc\"", "\"\""] {
        for regex in ["/b(c)?/", "/[a-c]/g", "/x*/"] {
            for (receiver, arg) in [(text, regex), (regex, text)] {
                let program = format!(
                    "const r: any = {receiver}; const a: any = r.{name}({arg}); result = a === null || typeof a.index === \"number\";"
                );
                out.push(claim(&out, program));
            }
        }
    }
    out
}

/// J105-LMX2: an operator's row that asks nothing of its operands is the row of two BigInts too, where
/// nothing proves them: a number is not its answer unless Node throws there.
fn unproven(row: &Meaning) -> Vec<Case> {
    let Js::Op(op) = &row.js else {
        return Vec::new();
    };
    if row.guarded || !(row.index || row.returns == Some(Returns::Number)) {
        return Vec::new();
    }
    let operands: &[&str] = match row.min_max() {
        (1, 1) => &["x"],
        (2, 2) => &["x", "y"],
        _ => return Vec::new(),
    };
    let names: Vec<String> = operands.iter().map(|o| o.to_string()).collect();
    let Ok(phrase) = super::op_expr(op, &names) else {
        return Vec::new();
    };
    let given = &["7n", "2n"][..operands.len()];
    let program = format!(
        "const f = ({}: any): any => {phrase}; result = typeof f({}) === \"number\";",
        operands.join(": any, "),
        given.join(", ")
    );
    vec![claim(&[], program)]
}

fn claim(before: &[Case], program: String) -> Case {
    case(
        format!("{CLAIM}{}", before.len()),
        Body::Program(program),
        About::Every,
        Vec::new(),
    )
}

/// The argument lists a claim is asked with: the fewest, one, and two, as the row takes them.
fn arguments(row: &Meaning, kind: Returns) -> Vec<String> {
    let (min, max) = row.min_max();
    if kind == Returns::ElementOfReceiver {
        let rest = ", 1".repeat(min.saturating_sub(1));
        return ["\"a\"", "\"b\"", "\"c\"", "\"d\"", "1", "\"none\""]
            .map(|key| format!("{key}{rest}"))
            .to_vec();
    }
    if row.callback == Some(0) {
        let given = (0..=max.min(1)).filter(|n| *n >= min);
        return given.map(|n| CALLBACK.repeat(n)).collect();
    }
    let values = |p: usize| -> Vec<String> {
        let classes = row.guard.arg_values(p);
        let texts = classed_values(classes).into_iter().map(|(t, _)| t);
        if classes == V_ALL {
            texts.take(ANY).collect()
        } else {
            texts
                .map(|t| proven_form(&t))
                .chain((classes == V_STR).then(|| "\",\"".to_string()))
                .collect()
        }
    };
    let mut out: Vec<String> = Vec::new();
    for n in min..=max.min(min.max(2)) {
        let columns: Vec<Vec<String>> = (0..n).map(values).collect();
        let most = columns.iter().map(Vec::len).max().unwrap_or(1);
        for k in 0..most {
            let list: Vec<&str> = columns
                .iter()
                .enumerate()
                .map(|(p, column)| column[(k + p) % column.len()].as_str())
                .collect();
            let list = list.join(", ");
            if !out.contains(&list) {
                out.push(list);
            }
        }
    }
    out
}

/// The predicate asked of every hard value, each of a known kind.
fn narrowed(row: &Meaning) -> Vec<Case> {
    let Some(said) = row.narrows else {
        return Vec::new();
    };
    // No type of the guard's vocabulary: a callback, and a typed array, which is no array.
    let mut values = classed_values(V_ALL & !(1 << 13));
    values.push(("(() => 1)".to_string(), 0));
    values.push(("new Uint8Array(2)".to_string(), 0));
    values.push(("new Set([1])".to_string(), 0));
    values.push(("\"1\"".to_string(), V_STR));
    let (min, _) = row.min_max();
    let mut out = Vec::new();
    for (k, (value, class)) in values.into_iter().enumerate() {
        let mut args = vec!["1".to_string(); min];
        let mut classes = vec![Some(V_INDEX); min];
        args[said.arg] = value;
        classes[said.arg] = Some(class);
        if let Ok(call) = super::call_expr(row, None, &args) {
            let about = About::Phrase(call.clone());
            out.push(case(
                format!("{NARROW}{k}"),
                Body::Expr(call),
                about,
                classes,
            ));
        }
    }
    // J105-LM8b (J105-LMR5 M1): `Array.isArray` is true of a Proxy of an array, so what the lowering writes
    // after the test must hold of one.
    if said.to == NarrowTo::Array {
        let mut args = vec!["1".to_string(); min];
        args[said.arg] = "p".to_string();
        if let Ok(call) = super::call_expr(row, None, &args) {
            out.push(case(
                format!("{NARROW}proxy"),
                Body::Program(format!(
                    "const p: any = new Proxy([1, 2], {{}}); if ({call}) {{ const seen: any[] = []; for (const x of p) seen.push(x); result = [p.length, [...p].join('-'), p.push(3), seen]; }} else {{ result = 0; }}"
                )),
                About::Phrase(call),
                Vec::new(),
            ));
        }
    }
    out
}

fn case(id: String, body: Body, about: About, arg_classes: Vec<Option<u16>>) -> Case {
    Case {
        id,
        hand: false,
        body,
        about,
        expect_refused: false,
        props: Vec::new(),
        repeat: DEFAULT_REPEAT,
        receiver_class: None,
        arg_classes,
        guard_off: false,
        tz: None,
        host: None,
    }
}

/// What the cases of one row showed of its claims.
#[derive(Default)]
pub(super) struct Shown {
    /// Claims both answered `true`.
    pub claims: usize,
    /// Answers that prove something of the argument (`true`, or a word the lowering reads).
    narrowed: usize,
}

impl Shown {
    /// Node's answer `node` to `case` of `row`: why it is not what the row says, if it is not.
    pub fn told(&mut self, row: &Meaning, case: &Case, node: &str) -> Option<String> {
        if is_claim(case) {
            // A throw answers nothing, so nothing is claimed of it.
            if node.starts_with("throw(") {
                return None;
            }
            let fresh = if row.fresh { ", fresh = true" } else { "" };
            return (node != "true").then(|| {
                format!(
                    "returns = {:?}{fresh}, but Node answers {node} where the claim holds with true",
                    row.returns_name()
                )
            });
        }
        let said = row.narrows?;
        let class = (*case.arg_classes.get(said.arg)?)?;
        let (allowed, what) = match said.to {
            NarrowTo::Array if node == "true" => (V_ARRAY | V_MATCH, "an array"),
            NarrowTo::FiniteNumber if node == "true" => {
                (V_INDEX | V_INT | V_FINITE_FLOAT, "a finite number")
            }
            NarrowTo::Typeof => match node {
                "\"string\"" => (V_STR, "a string"),
                "\"boolean\"" => (V_BOOL, "a boolean"),
                "\"bigint\"" => (V_BIGINT, "a BigInt"),
                // The other way round: a plain object answers this word and no other.
                "\"object\"" => {
                    self.narrowed += 1;
                    return None;
                }
                _ if class == V_OBJECT => (0, "`object` of a plain object"),
                _ => return None,
            },
            _ => return None,
        };
        self.narrowed += 1;
        (class == 0 || class & !allowed != 0).then(|| {
            format!(
                "narrows to {:?}, but Node's answer {node} is of an argument that is not {what}",
                said.to.name()
            )
        })
    }

    /// What `row` claims that no case showed.
    pub fn missing(&self, row: &Meaning) -> Option<String> {
        if row.returns.is_some_and(Returns::of_receiver) && self.claims == 0 {
            return Some(format!(
                "returns = {:?}: no case of the claim matches Node",
                row.returns_name()
            ));
        }
        let said = row.narrows.filter(|_| self.narrowed == 0)?;
        Some(format!(
            "narrows to {:?}: no case where the predicate holds",
            said.to.name()
        ))
    }
}
