//! J105-LM8b: the text of a call whose receiver may have an own method of the name. The site claims
//! nothing of the answer (`answers.rs`), so its reader needs a helper that takes any value. Inside a loop
//! of a function the usual case is told in line, by one test, and only the rest calls that helper
//! (dictionary.md 2.7, *An own method in a loop*). No meaning is here: each arm is what the lowering
//! writes where the test's answer is proven.

use super::inline::{simple_operand, split_call};
use super::{ATOM, Lowerer, Py, Ret, is_int_literal};

impl Lowerer<'_> {
    /// A name for `code`, read twice: `code` itself where it is a name or a literal, else a temporary that
    /// `:=` binds. `(binding, name)`; `None` where `:=` cannot stand or the text is not in a loop.
    fn once(&mut self, code: &str) -> Option<(String, String)> {
        if !self.hot_here() {
            return None;
        }
        if simple_operand(code) {
            return Some((code.to_string(), code.to_string()));
        }
        if self.no_walrus > 0 || self.in_callback > 0 {
            return None;
        }
        let name = self.fresh_usual();
        Some((format!("{name} := {code}"), name))
    }

    /// ToBoolean of an answer that is a boolean unless it is an own method's.
    pub(super) fn usual_truthy(&mut self, value: &Py) -> Option<Py> {
        if value.usual != Ret::Bool || value.top {
            return None;
        }
        // `has` as `hot` wrote it: both arms before the helper's are booleans.
        const HELPER: &str = " else _js_m_has(";
        let code = value.code.as_str();
        let text = match code.rfind(HELPER) {
            Some(at) if code.starts_with('(') => {
                let call = code[at + " else ".len()..].strip_suffix(')')?;
                split_call(call).filter(|(_, args)| args.iter().all(|a| simple_operand(a)))?;
                format!("{} else _js_truthy({call}))", &code[..at])
            }
            _ => {
                let (bind, name) = self.once(code)?;
                let bind = if bind == name {
                    bind
                } else {
                    format!("({bind})")
                };
                format!("({bind} is True or {name} is not False and _js_truthy({name}))")
            }
        };
        Some(Py::boolean(text, ATOM))
    }

    /// `s.split(sep).length` (`split`: the call, `value`: its length read): a string has no own method, so its
    /// parts are counted (`_js_split_len`).
    pub(super) fn usual_length(&mut self, split: &str, value: &Py) -> Option<String> {
        let (receiver, sep) = split_of(split)?;
        if value.code != format!("_js_len({split})") {
            return None;
        }
        let (bind, name) = self.once(&receiver)?;
        Some(format!(
            "(_js_split_len({name}, {sep}) if type({bind}) is str else _js_len(_js_m_split({name}, {sep})))"
        ))
    }

    /// What a `for`-of walks (`right`: the call, `walk`: the text): a method of a string, an array, a Map or a
    /// Set answers what Python's own `for` walks.
    pub(super) fn usual_walk(&mut self, right: &Py, walk: String) -> String {
        if right.usual != Ret::List || right.top {
            return walk;
        }
        let Some((helper, args)) = split_call(&right.code) else {
            return walk;
        };
        let Some((before, after)) = walk.split_once(&right.code) else {
            return walk;
        };
        // Nothing runs between the test of the receiver and the call.
        let [receiver, rest @ ..] = args.as_slice() else {
            return walk;
        };
        if !rest.iter().all(|a| simple_operand(a)) {
            return walk;
        }
        let Some((bind, name)) = self.once(receiver) else {
            return walk;
        };
        let args = [std::slice::from_ref(&name), rest].concat().join(", ");
        let call = format!("{helper}({args})");
        // Only a string has a `split`.
        let builtin = if helper == "_js_m_split" {
            "is str"
        } else {
            "in _JS_FOR_OF_TYPES"
        };
        format!("({call} if type({bind}) {builtin} else {before}{call}{after})")
    }

    /// `left + right`, one of them a number unless it is a BigInt or an own method's (`Py::usual`): two ints
    /// far inside the exact range add as they are, anything else through `_js_add`. Both are read once, left
    /// first (`is` is chained: the right one is read whatever the left one is).
    pub(super) fn usual_sum(&mut self, left: &Py, right: &Py, sum: Py) -> Py {
        const HALF: &str = "4503599627370496";
        let usual = |p: &Py| p.usual == Ret::Num && !p.is_num;
        if !(usual(left) || usual(right))
            || left.top
            || right.top
            || sum.code != format!("_js_add({}, {})", left.code, right.code)
        {
            return sum;
        }
        // `hot` has a text of its own for a second operand read twice.
        if simple_operand(&right.code)
            || !self.hot_here()
            || self.no_walrus > 0
            || self.in_callback > 0
        {
            return sum;
        }
        let (a, b) = (self.fresh_usual(), self.fresh_usual());
        let (l, r) = (&left.code, &right.code);
        Py {
            code: format!(
                "({a} + {b} if type({a} := {l}) is type({b} := {r}) is int and -{HALF} <= {a} <= {HALF} and -{HALF} <= {b} <= {HALF} else _js_add({a}, {b}))"
            ),
            ..sum
        }
    }

    /// `left < n` (and `<=`, `>`, `>=`) of an integer literal `n`, where `left` is a number unless it is a BigInt
    /// or an own method's: an int compares as Python does.
    pub(super) fn usual_order(&mut self, op: &str, left: &Py, right: &Py, order: Py) -> Py {
        if left.usual != Ret::Num || left.is_num || left.top || !is_int_literal(&right.code) {
            return order;
        }
        let Some((helper, _)) = split_call(&order.code)
            .filter(|(_, args)| args.as_slice() == [left.code.as_str(), right.code.as_str()])
        else {
            return order;
        };
        let helper = helper.to_string();
        let Some((bind, name)) = self.once(&left.code) else {
            return order;
        };
        let n = &right.code;
        Py {
            code: format!("({name} {op} {n} if type({bind}) is int else {helper}({name}, {n}))"),
            ..order
        }
    }

    fn fresh_usual(&mut self) -> String {
        self.usual_tmp += 1;
        format!("_js_usual{}", self.usual_tmp)
    }
}

/// The receiver and the separator of `_js_m_split(receiver, separator)`; the separator a name or a literal,
/// so that nothing runs between the test of the receiver and the call.
fn split_of(code: &str) -> Option<(String, String)> {
    match split_call(code)? {
        ("_js_m_split", args) => {
            let [receiver, sep] = <[String; 2]>::try_from(args).ok()?;
            simple_operand(&sep).then_some((receiver, sep))
        }
        _ => None,
    }
}
