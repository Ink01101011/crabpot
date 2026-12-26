//! guarded inline expansion of hot helper calls (split out of `src/lower.rs` by J105-LS; no logic changed).

use super::*;

impl<'s> Lowerer<'s> {
    /// J90-P6: guarded inline expansion of a hot helper call (RULES.md, *J90-P6 rules*). Inside a
    /// loop body, `_js_m_get(m, k)`, `_js_strict_eq(a, b)` and `_js_add(a, b)` are rewritten to a
    /// conditional expression whose fast arm is the helper's own first branch under an exact-type
    /// guard at least as strict, and whose slow arm is the unchanged helper call. Operands are
    /// evaluated once each, in their original order: every operand but the first must be a name
    /// or a literal (read again in the slow arm, with no code run in between); the first, if it is
    /// anything else, is bound by `:=` in the guard's first test, which always runs. Where `:=`
    /// cannot stand (a comprehension's iterable, a lambda), the first operand must be simple too.
    pub(super) fn hot(&mut self, value: Py, since: u64) -> Py {
        // Measured (docs/porting.md, *Guarded inline expansion*): a comprehension element and the
        // other helpers (`_js_get`, `_js_num`, `_js_coalesce_value`, `_js_list_at`) moved no
        // path by more than the run's spread and cost the wheel 1.5x its size budget.
        if self.scopes.is_empty() || self.hot_comp > 0 || !self.breaks.contains(&BreakTarget::Loop)
        {
            return value;
        }
        let walrus = self.no_walrus == 0 && self.in_callback == 0;
        let (negate, call) = match value.code.strip_prefix("not ") {
            Some(rest) => (true, rest),
            None => (false, value.code.as_str()),
        };
        let Some((mut helper, mut args)) = split_call(call) else {
            return value;
        };
        // J105-PT94: a class of the call declares `get` / `has` too. An exact `_JsMap` or `_JsSet` takes the builtin
        // there as well (`_js_dispatch`), so the fast arm is the same and the slow one is the dispatch.
        let mut slow = helper.to_string();
        if let Some(builtin) = dispatched(helper, &args) {
            slow = format!("_js_dispatch(@, {}, {builtin}", args[1]);
            args.drain(1..3);
            helper = builtin;
        }
        let slow = |a: &str, k: &str| match slow.split_once('@') {
            Some((open, rest)) => format!("{open}{a}{rest}, {k})"),
            None => format!("{slow}({a}, {k})"),
        };
        let arity = match helper {
            "_js_m_get" | "_js_strict_eq" | "_js_add" => 2,
            // J90-PF: `m.has(k)`, a proven list read by an index, `xs.push(x)` of one item.
            "_js_m_has" | "_js_list_at" | "_js_m_push" => 2,
            _ => return value,
        };
        if args.len() != arity || (negate && helper != "_js_strict_eq") {
            return value;
        }
        if args[1..].iter().any(|a| !simple_operand(a)) {
            return value;
        }
        // A literal operand must be of the fast arm's own type (a literal of another type could
        // never take it), and the first is never a literal: the guard tests no literal's type.
        let literal = |a: &str| simple_operand(a) && !is_name(a);
        let second = &args[1];
        // J90-PF: an index literal is a non-negative int under 16 digits (its own type and range).
        let index_literal = |a: &str| is_int_literal(a) && !a.starts_with('-') && a.len() < 16;
        let literal_ok = match helper {
            "_js_m_get" | "_js_m_has" => {
                !literal(second) || is_str_literal(second) || index_literal(second)
            }
            "_js_strict_eq" => !literal(second),
            "_js_list_at" => !literal(second) || index_literal(second),
            "_js_m_push" => true,
            _ => {
                !literal(second)
                    || (is_int_literal(second) && second.trim_start_matches('-').len() < 16)
            }
        };
        let first = args[0].clone();
        if literal(&first) || !literal_ok {
            return value;
        }
        // J90-PF: `_js_list_at`'s guard tests no receiver, and `xs.append(x) or len(xs)` reads
        // the receiver again after the item: each must be a name.
        if matches!(helper, "_js_list_at" | "_js_m_push") && !is_name(&first) {
            return value;
        }
        // `type(t := x)`: an assignment expression may stand alone as a call's argument.
        let (bind, name) = if simple_operand(&first) {
            (first.clone(), first.clone())
        } else if walrus {
            self.hot_tmp += 1;
            let t = format!("_js_h{}", self.hot_tmp);
            (format!("{t} := {first}"), t)
        } else {
            return value;
        };
        // An addend the fast arm accepts lies within half the safe range (`_JS_SAFE_MAX / 2`), so
        // the exact sum of two is itself a double's exact int and `_js_num` would return it as is.
        const HALF: &str = "4503599627370496";
        // J90-PF: the ints a double holds exactly (`_JS_SAFE_MIN` / `_JS_SAFE_MAX`): each is its own
        // `_js_key` and compares by value under `===`.
        const SAFE: &str = "9007199254740992";
        let a = &name;
        // J91-1 (#341): what the operands' own reads proved (`proven`: names only, so never the
        // `:=`-bound first operand). A test the fact already answers is left out of the guard;
        // a guard with no test left is the fast arm alone.
        let fa = self.proven(&first, since);
        let fb = self.proven(&args[1], since);
        // A guard whose every test is proven: the fast arm. Else `(fast if <tests> else slow)`.
        let guarded = |fast: String, tests: Vec<String>, slow: String| -> String {
            if tests.is_empty() {
                format!("({fast})")
            } else {
                format!("({fast} if {} else {slow})", tests.join(" and "))
            }
        };
        let code = match helper {
            "_js_m_get" | "_js_m_has" => {
                let k = &args[1];
                // J90-PF: a key that is its own `_js_key`: a string, or a safe int (was: strings).
                // J91-1: or a key proven one (a `str`, a safe int).
                let key_test = if is_str_literal(k) || index_literal(k) || fb.str_ || fb.int_ {
                    None
                } else {
                    Some(format!(
                        "(type({k}) is str or type({k}) is int and -{SAFE} <= {k} <= {SAFE})"
                    ))
                };
                // J91-2 (#341): the receiver test stays even for a proven Map: it is what mypyc
                // narrows the receiver by, to read `_entries` from its struct (without it, a
                // generic attribute lookup); a proven Map only drops `has`'s Set arm.
                let map_test = Some(format!("type({bind}) is _JsMap"));
                let tests: Vec<String> = map_test.into_iter().chain(key_test.clone()).collect();
                if helper == "_js_m_get" {
                    guarded(
                        format!("{a}._entries.get({k}, _JS_UNDEFINED)"),
                        tests,
                        slow(a, k),
                    )
                } else if fa.map {
                    // J91-1: a proven Map is never a Set, so its arm alone.
                    guarded(format!("{k} in {a}._entries"), tests, slow(a, k))
                } else {
                    // `has` of a Set too: its items are keyed by the same `_js_key` tags.
                    let key_test = key_test.map_or(String::new(), |t| format!(" and {t}"));
                    format!(
                        "({k} in {a}._entries if type({bind}) is _JsMap{key_test} else {k} in {a}._items if type({a}) is _JsSet{key_test} else {})",
                        slow(a, k)
                    )
                }
            }
            "_js_strict_eq" => {
                let b = &args[1];
                let (op, not) = if negate { ("!=", "not ") } else { ("==", "") };
                if fa.num || fb.num {
                    // J91-1: one side is a proven number, so the two are never two `str`s: only
                    // the int arm is left, less the tests a side proven a safe int answers.
                    let mut tests = Vec::new();
                    // J91-2 (#341): a side proven a safe int keeps `type(x) is int` (mypyc narrows
                    // it by that test) and drops only its range test.
                    for (x, f) in [(a, &fa), (b, &fb)] {
                        let x_bind = if x == a { &bind } else { x };
                        tests.push(format!("type({x_bind}) is int"));
                        if !f.int_ {
                            tests.push(format!("-{SAFE} <= {x} <= {SAFE}"));
                        }
                    }
                    // The `:=` binding of the first operand must stay the guard's first test.
                    if bind != *a && fa.int_ {
                        return value;
                    }
                    guarded(
                        format!("{a} {op} {b}"),
                        tests,
                        format!("{not}_js_strict_eq({a}, {b})"),
                    )
                } else {
                    // J90-PF: and two safe ints (the helper's second branch), compared by value.
                    format!(
                        "({a} {op} {b} if type({bind}) is type({b}) is str or type({a}) is type({b}) is int and -{SAFE} <= {a} <= {SAFE} and -{SAFE} <= {b} <= {SAFE} else {not}_js_strict_eq({a}, {b}))"
                    )
                }
            }
            "_js_list_at" => {
                // J90-PF: a proven list read at an int index inside it: the element (the helper's
                // own first branch). J91-1: less the tests an index proven an int (or an index)
                // answers.
                let i = &args[1];
                let i_test = if index_literal(i) {
                    format!("{i} < len({a})")
                } else if fb.idx {
                    // J91-2: `type(i) is int` stays, the test mypyc narrows `i` by.
                    format!("type({i}) is int and {i} < len({a})")
                } else {
                    // J91-2: a safe int that is not an index keeps every test (mypyc's narrowing).
                    format!("type({i}) is int and 0 <= {i} < len({a})")
                };
                format!("({a}[{i}] if {i_test} else _js_list_at({a}, {i}))")
            }
            "_js_m_push" => {
                // J90-PF: a list's push of one item is its append, and answers the new length
                // (the helper's own first branch). The item is a name or a literal, so reading the
                // receiver again for its length reads the same list.
                let x = &args[1];
                // J91-2 (#341): `type(a) is list` stays even for a proven list, the test mypyc
                // narrows the receiver by (to `PyList_Append`; without it, a generic method call).
                // ADLC B3 (#27): a frozen array is never appended to inline; the helper raises
                // Node's TypeError for it.
                format!(
                    "({a}.append({x}) or len({a}) if type({a}) is list and not (_JS_FROZEN and id({a}) in _JS_FROZEN) else _js_m_push({a}, {x}))"
                )
            }
            _ => {
                let b = &args[1];
                // J91-1: an index lies within half the safe range, so it needs no test either.
                // J91-2 (#341): an index keeps `type(b) is int` (mypyc's narrowing) and drops its
                // range test.
                let b_test = if is_int_literal(b) && b.trim_start_matches('-').len() < 16 {
                    String::new()
                } else if fb.idx {
                    format!(" and type({b}) is int")
                } else {
                    format!(" and type({b}) is int and -{HALF} <= {b} <= {HALF}")
                };
                if fa.idx && bind == *a {
                    let tests: Vec<String> = std::iter::once(format!("type({a}) is int"))
                        .chain(b_test.strip_prefix(" and ").map(|s| s.to_string()))
                        .collect();
                    guarded(format!("{a} + {b}"), tests, format!("_js_add({a}, {b})"))
                } else {
                    format!(
                        "({a} + {b} if type({bind}) is int{b_test} and -{HALF} <= {a} <= {HALF} else _js_add({a}, {b}))"
                    )
                }
            }
        };
        Py {
            code,
            prec: ATOM,
            ..value
        }
    }

    /// J90-P6 / J90-PF: where a guarded inline expansion may be written: a loop body of a
    /// function, outside a comprehension element.
    pub(super) fn hot_here(&self) -> bool {
        !self.scopes.is_empty() && self.hot_comp == 0 && self.breaks.contains(&BreakTarget::Loop)
    }

    /// J90-PF: guarded inline expansion of a helper call that stands as a statement in a loop
    /// body of a function (RULES.md, *J90-PF rules*; where `hot` applies): `m.set(k, v)`,
    /// `xs.push(x)` and `xs[i] = v` are each written as an `if` whose first arm is the helper's
    /// own first branch under a guard at least as strict and whose `else` is the unchanged call.
    /// The receiver, key and value of `set` and of a store must each be a name or a literal (read
    /// again in the arm with no code run in between). J105-LMF2: a push's one item is quiet, its names bound, so the
    /// frozen test may come before it; any other item is bound first, as JS evaluates it before it
    /// tests the array, where nothing assigns the receiver's name (`fixed`). The result is discarded, as the statement discards the call's.
    pub(super) fn hot_stmt(
        &mut self,
        code: &str,
        p: &str,
        since: u64,
        push: Push,
    ) -> Option<Vec<String>> {
        if !self.hot_here() {
            return None;
        }
        let Push { fixed, settled } = push;
        // J105-LMF5: a tested receiver is tested in a statement before this one.
        if let Some((mut lines, bare)) = receiver::test_apart(code, p) {
            lines.extend(self.hot_stmt(&bare, p, since, push)?);
            return Some(lines);
        }
        let (helper, args) = split_call(code)?;
        let name = |a: &str| is_name(a) && !matches!(a, "True" | "False" | "None");
        let index_literal = |a: &str| is_int_literal(a) && !a.starts_with('-') && a.len() < 16;
        const SAFE: &str = "9007199254740992";
        let q = format!("{p}    ");
        match (helper, args.as_slice()) {
            ("_js_m_set", [m, k, v]) if name(m) && (simple_value(v) || name_out_of_name(v)) => {
                // J91-1 (#341): less the tests the receiver's and the key's facts answer (a
                // proven Map; a key proven a `str` or a safe int). `_keys is None` is a property of
                // the Map's contents, which a binding's fact does not prove, so it stays.
                let fk = self.proven(k, since);
                let key_test = if is_str_literal(k) || index_literal(k) {
                    String::new()
                } else if name(k) {
                    if fk.str_ || fk.int_ {
                        String::new()
                    } else {
                        format!(
                            "(type({k}) is str or type({k}) is int and -{SAFE} <= {k} <= {SAFE}) and "
                        )
                    }
                } else {
                    return None;
                };
                // J91-2 (#341): the receiver test stays for a proven Map, as for `get` (mypyc's
                // narrowing).
                let map_test = format!("type({m}) is _JsMap and ");
                Some(vec![
                    format!("{p}if {map_test}{key_test}{m}._keys is None:"),
                    format!("{q}{m}._entries[{k}] = {v}"),
                    format!("{p}else:"),
                    format!("{q}{code}"),
                ])
            }
            ("_js_m_push", [xs, _]) if name(xs) => {
                let item = &args[1];
                let mut lines = Vec::new();
                let item = if settled && (quiet_text(item) || name_out_of_name(item)) {
                    item.clone()
                } else if fixed {
                    let name = self.bound_item();
                    lines.push(format!("{p}{name} = {item}"));
                    name
                } else {
                    return None;
                };
                lines.extend([
                    format!(
                        "{p}if type({xs}) is list and not (_JS_FROZEN and id({xs}) in _JS_FROZEN):"
                    ),
                    format!("{q}{xs}.append({item})"),
                    format!("{p}else:"),
                    format!("{q}_js_m_push({xs}, {item})"),
                ]);
                Some(lines)
            }
            ("_js_put", [xs, i, v]) if name(xs) && (simple_operand(v) || name_out_of_name(v)) => {
                // J91-1 (#341): less the tests a receiver proven a list, and an index proven a
                // safe int (or an index), answer.
                let fi = self.proven(i, since);
                let i_test = if index_literal(i) {
                    format!("{i} < len({xs})")
                } else if name(i) && fi.idx {
                    // J91-2: `type(i) is int` stays, mypyc's narrowing.
                    format!("type({i}) is int and {i} < len({xs})")
                } else if name(i) {
                    // J91-2: a safe int that is not an index keeps every test (mypyc's narrowing).
                    format!("type({i}) is int and 0 <= {i} < len({xs})")
                } else {
                    return None;
                };
                // J91-2 (#341): the list test stays for a proven list (mypyc's narrowing).
                let list_test = format!(
                    "type({xs}) is list and not (_JS_FROZEN and id({xs}) in _JS_FROZEN) and "
                );
                Some(vec![
                    format!("{p}if {list_test}{i_test}:"),
                    format!("{q}{xs}[{i}] = {v}"),
                    format!("{p}else:"),
                    format!("{q}{code}"),
                ])
            }
            _ => None,
        }
    }
}

/// The numbered temporaries (`_js_<word>` and digits) whose number alone keeps no typed twin apart. A new
/// one belongs here: `every_temporary_is_known` fails for a word that neither this list nor the test's names.
const TEMPS: &[&str] = &[
    "arg", "caught", "e", "error", "first", "fn", "item", "o", "obj", "switch", "t", "usual", "v",
    "view",
];

/// J90-P3: the lines with every compiler temporary (`TEMPS`, as a whole name) renumbered in the order it
/// first appears: two bodies that differ only in which numbers their temporaries got are equal here.
pub(super) fn canonical_temps(lines: &[&String]) -> Vec<String> {
    let word = |c: u8| c.is_ascii_alphanumeric() || c == b'_';
    let mut seen: HashMap<String, usize> = HashMap::new();
    let mut out = Vec::with_capacity(lines.len());
    for line in lines {
        let bytes = line.as_bytes();
        let mut text = String::with_capacity(line.len());
        let mut at = 0;
        while at < bytes.len() {
            let start_ok = at == 0 || !word(bytes[at - 1]);
            let mut taken = None;
            if start_ok && line[at..].starts_with("_js_") {
                for temp in TEMPS {
                    let rest = &line[at + 4..];
                    if let Some(digits) = rest.strip_prefix(temp) {
                        let n = digits.bytes().take_while(u8::is_ascii_digit).count();
                        let end = at + 4 + temp.len() + n;
                        if n > 0 && (end == bytes.len() || !word(bytes[end])) {
                            taken = Some(end);
                            break;
                        }
                    }
                }
            }
            match taken {
                Some(end) => {
                    let name = &line[at..end];
                    let next = seen.len();
                    let k = *seen.entry(name.to_string()).or_insert(next);
                    text.push_str(&format!("\u{0}{k}"));
                    at = end;
                }
                None => {
                    let ch = line[at..].chars().next().unwrap();
                    text.push(ch);
                    at += ch.len_utf8();
                }
            }
        }
        out.push(text);
    }
    out
}

/// J105-FX4: where ` else ` starts the fallback of an inline guarded add (`hot`'s `(<l> + <r> if
/// type(<l>) is int and type(<r>) is int and ... else _js_add(<l>, <r>))`): `c` is one parenthesised
/// conditional whose last arm is one `_js_add(...)` call.
pub(super) fn guarded_add_fallback(c: &str) -> Option<usize> {
    if !c.starts_with('(') || !c.ends_with("))") || !balanced_call(&format!("f{c}")) {
        return None;
    }
    let at = c.rfind(" else _js_add(")?;
    let tail = &c[at + " else ".len()..c.len() - 1];
    (balanced_call(tail) && c[..at].contains(" if type(") && c[..at].contains(") is int and "))
        .then_some(at)
}

/// J90-P6: `name(arg, ...)` spanning all of `code`: the name and the top-level arguments, split at
/// commas outside brackets and string literals. `None` for anything else (a call followed by more
/// code, a keyword argument, a starred argument, an unbalanced text).
pub(super) fn split_call(code: &str) -> Option<(&str, Vec<String>)> {
    let open = code.find('(')?;
    let name = &code[..open];
    if name.is_empty() || !name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
        return None;
    }
    let inner = code[open + 1..].strip_suffix(')')?;
    let mut args = Vec::new();
    let mut depth = 0i32;
    let mut quote: Option<char> = None;
    let mut escaped = false;
    let mut start = 0;
    for (i, c) in inner.char_indices() {
        if let Some(q) = quote {
            if escaped {
                escaped = false;
            } else if c == '\\' {
                escaped = true;
            } else if c == q {
                quote = None;
            }
            continue;
        }
        match c {
            '"' | '\'' => quote = Some(c),
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' => {
                depth -= 1;
                if depth < 0 {
                    return None;
                }
            }
            ',' if depth == 0 => {
                args.push(inner[start..i].trim().to_string());
                start = i + 1;
            }
            _ => {}
        }
    }
    if depth != 0 || quote.is_some() {
        return None;
    }
    let last = inner[start..].trim();
    if !last.is_empty() {
        args.push(last.to_string());
    }
    if args
        .iter()
        .any(|a| a.is_empty() || a.starts_with('*') || is_keyword_arg(a))
    {
        return None;
    }
    Some((name, args))
}

/// `name=value` at the top level of an argument (not `==`, `<=`, `>=`, `!=`, `:=`).
fn is_keyword_arg(arg: &str) -> bool {
    let head: String = arg
        .chars()
        .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
        .collect();
    !head.is_empty() && arg[head.len()..].starts_with('=') && !arg[head.len()..].starts_with("==")
}

/// J90-P6: an operand `hot` may read twice: a Python name (never a keyword other than the three
/// constants), an int or float literal, or a plain double-quoted string literal. Reading one runs
/// no code, so a second read gives the same value.
pub(super) fn simple_operand(code: &str) -> bool {
    matches!(code, "True" | "False" | "None")
        || is_name(code)
        || is_int_literal(code)
        || is_float_literal(code)
        || is_str_literal(code)
}

/// J90-PF: a value a statement expansion may store after its guard: a `simple_operand`, or a list
/// display of them (`[row]`), whose evaluation reads names and runs no code.
/// J105-FX4: `code` is a name's int-when-exact read (`name_out`: `s if type(s) is not float else
/// _js_double_out(s)`), which runs no code but `type` and the runtime's own `_js_double_out`: a
/// guarded inline store (`hot_stmt`) may write it as it writes the name.
fn name_out_of_name(code: &str) -> bool {
    let Some((name, rest)) = code.split_once(" if type(") else {
        return false;
    };
    is_name(name)
        && !matches!(name, "True" | "False" | "None")
        && rest == format!("{name}) is not float else _js_double_out({name})")
}

/// What `hot_stmt` must know of the statement `xs.push(item)`: nothing assigns `xs` (`Lowerer::push_to_fixed`), and
/// no name of `item` may be in its dead zone (`Lowerer::settled`).
#[derive(Clone, Copy, Default)]
pub(super) struct Push {
    pub(super) fixed: bool,
    pub(super) settled: bool,
}

fn simple_value(code: &str) -> bool {
    if simple_operand(code) {
        return true;
    }
    let Some(inner) = code.strip_prefix('[').and_then(|c| c.strip_suffix(']')) else {
        return false;
    };
    !inner.trim().is_empty()
        && !inner.contains(['[', ']', '(', ')', '"', '\''])
        && inner.split(',').all(|item| simple_operand(item.trim()))
}

/// J105-PT94: the builtin of `_js_dispatch(m, "get", _js_m_get, k)` or `_js_dispatch(m, "has", _js_m_has, k)`.
fn dispatched(helper: &str, args: &[String]) -> Option<&'static str> {
    let [_, name, builtin, _] = args else {
        return None;
    };
    match (helper, name.as_str(), builtin.as_str()) {
        ("_js_dispatch", "\"get\"", "_js_m_get") => Some("_js_m_get"),
        ("_js_dispatch", "\"has\"", "_js_m_has") => Some("_js_m_has"),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::{TEMPS, canonical_temps};

    /// Temporaries of a body whose number does keep a twin apart (needlessly: the two bodies do the same).
    /// They were written so before the list was checked, and compiled packages hold such twins.
    const APART: &[&str] = &[
        "c", "case", "fa", "fin", "h", "it", "jump", "key", "l", "live", "r", "u",
    ];

    /// Numbered names that are no temporary of a body: a parameter's or a hole's place, counted from 0 in
    /// each list; a function or a statement of the module.
    const PLACES: &[&str] = &["a", "hole", "static", "top"];

    fn sources(dir: &std::path::Path, out: &mut Vec<String>) {
        for entry in std::fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                sources(&path, out);
            } else if path.extension().is_some_and(|e| e == "rs") {
                out.push(std::fs::read_to_string(path).unwrap());
            }
        }
    }

    /// The words of the names `_js_<word>{...}` that the compiler's own source writes.
    fn written(source: &str) -> Vec<String> {
        let names = source.split("_js_").skip(1).filter_map(|rest| {
            let end = rest.find(|c: char| !c.is_ascii_lowercase())?;
            (end > 0 && rest[end..].starts_with('{') && !rest[end..].starts_with("{{"))
                .then(|| rest[..end].to_string())
        });
        names.collect()
    }

    #[test]
    fn every_temporary_is_known() {
        let mut texts = Vec::new();
        let src = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        sources(&src, &mut texts);
        let mut words: Vec<String> = texts.iter().flat_map(|t| written(t)).collect();
        words.sort();
        words.dedup();
        let known = [TEMPS, APART, PLACES].concat();
        for word in &words {
            assert!(
                known.contains(&word.as_str()),
                "`_js_{word}N` is written and TEMPS does not name it"
            );
        }
        for word in known {
            assert!(
                words.iter().any(|w| w == word),
                "nothing writes `_js_{word}N`"
            );
        }
    }

    #[test]
    fn only_a_temporarys_number_is_taken_away() {
        let same = |a: &str, b: &str| {
            canonical_temps(&[&a.to_string()]) == canonical_temps(&[&b.to_string()])
        };
        for word in TEMPS {
            let line = |n: u32, m: u32| format!("_js_{word}{n} + _js_{word}{m}");
            assert!(same(&line(1, 2), &line(7, 9)), "{word}");
            assert!(!same(&line(1, 2), &line(7, 7)), "{word}");
        }
        assert!(!same("_js_log2(x)", "_js_log10(x)"));
        assert!(!same("_js_top1(x)", "_js_top2(x)"));
        assert!(!same("_js_t1x", "_js_t2x"));
    }
}
