//! literals: templates, arrays, objects (split out of `src/lower.rs` by J105-LS; no logic changed).

use super::*;

impl<'s> Lowerer<'s> {
    pub(super) fn template(&mut self, t: &TemplateLiteral<'_>) -> Py {
        // Each part: its code, and whether its ends are known safe (SUBSET.md, Strings: a junction
        // where a lead surrogate may meet a trail surrogate is joined by `_js_cat`, J86).
        let mut parts: Vec<(String, bool, bool)> = Vec::new();
        for (i, quasi) in t.quasis.iter().enumerate() {
            match quasi.value.cooked {
                Some(cooked) => {
                    let units: Vec<u16> = cooked.encode_utf16().collect();
                    if !units.is_empty() {
                        parts.push((
                            py_str_utf16(units.iter().copied()),
                            !is_trail(units[0]),
                            !is_lead(units[units.len() - 1]),
                        ));
                    }
                }
                None => {
                    return self.refuse(quasi.span, "template escape");
                }
            }
            if let Some(e) = t.expressions.get(i) {
                let value = self.expr(e);
                let code = if value.is_str {
                    value.at(ADD + 1)
                } else {
                    format!("_js_str({})", value.code)
                };
                parts.push((code, value.safe_start, value.safe_end));
            }
        }
        if parts.is_empty() {
            return Py {
                is_str: true,
                pure: true,
                safe_start: true,
                safe_end: true,
                ..Py::atom("\"\"")
            };
        }
        let safe_start = parts[0].1;
        // J94-9P (G6-18): five parts or more, every junction safe (no `_js_cat`): one `"".join`
        // of the parts in order. Each part is an exact `str` (a literal, a proven `str` or
        // `_js_str(...)`), so the join is the `+` chain's string, the parts evaluated left to
        // right as the chain evaluates them; CPython and mypyc copy each `+` intermediate.
        if parts.len() >= TEMPLATE_JOIN_MIN && parts.windows(2).all(|w| w[0].2 || w[1].1) {
            let safe_end = parts[parts.len() - 1].2;
            let items: Vec<String> = parts.into_iter().map(|(code, _, _)| code).collect();
            return Py {
                is_str: true,
                safe_start,
                safe_end,
                ..Py::atom(format!("\"\".join(({}))", items.join(", ")))
            };
        }
        let mut parts = parts.into_iter();
        let (first, _, mut end_safe) = parts.next().expect("not empty");
        let mut code = first;
        let mut prec = ATOM;
        for (part, start_safe, part_end_safe) in parts {
            if end_safe || start_safe {
                code = format!("{code} + {part}");
                prec = ADD;
            } else {
                code = format!("_js_cat({code}, {part})");
                prec = ATOM;
            }
            end_safe = part_end_safe;
        }
        Py {
            is_str: true,
            safe_start,
            safe_end: end_safe,
            ..Py::new(code, prec)
        }
    }

    pub(super) fn array(&mut self, a: &ArrayExpression<'_>) -> Py {
        if a.elements.is_empty() && self.ctx.reflect.holey(&self.ctx.path, a.span.start) {
            return self.growable_array();
        }
        let mut items = Vec::new();
        let mut facts = Vec::new();
        let mut spread = false;
        let mut single_str = None;
        let mut holes: Vec<usize> = Vec::new();
        for element in &a.elements {
            match element {
                // J105-FM2b (FM1 spec 5.5): `[...arguments]`.
                ArrayExpressionElement::SpreadElement(s)
                    if self.is_arguments(&s.argument) && self.arguments_fn =>
                {
                    items.push(format!("*{}", self.args_now()));
                    spread = true;
                }
                ArrayExpressionElement::SpreadElement(s) => {
                    self.generator_call_ok =
                        matches!(strip(&s.argument), Expression::CallExpression(_));
                    // J103-U3: `[...xs]` iterates `xs` where it is read (`Seal::Use`).
                    self.seal_next(&s.argument, Seal::Use);
                    self.iterates(&s.argument);
                    let value = self.expr(&s.argument);
                    self.generator_call_ok = false;
                    // ADLC B3 (#27): a value proven an array, a string or a Map, or a `new Set`,
                    // iterates as Python's `*` does; anything else through `_js_spread_list`, which
                    // is Node's TypeError for what does not iterate (a dict's keys are not items).
                    let raw = value.is_list
                        || value.is_str
                        || value.is_map
                        || value.code.starts_with("_JsSet(");
                    if raw {
                        items.push(format!("*{}", value.at(ATOM)));
                    } else {
                        let (text, call) = match strip(&s.argument) {
                            Expression::CallExpression(c) => (callee_text(&c.callee), "True"),
                            other => (callee_text(other), "False"),
                        };
                        let text = text
                            .filter(|t| !t.contains("(...)"))
                            .map_or("None".to_string(), |t| py_str(&t));
                        items.push(format!("*_js_spread_list({}, {text}, {call})", value.code));
                    }
                    spread = true;
                    if a.elements.len() == 1 && value.is_str && !value.top {
                        single_str = Some(value.at(ATOM));
                    }
                }
                // J105-G1B (row 3): a hole, a slot of `_js_ob_array_holes`'s holey array (below).
                ArrayExpressionElement::Elision(_) => {
                    holes.push(items.len());
                }
                other => {
                    let e = other
                        .as_expression()
                        .expect("an array element is an expression");
                    // J105-FX2 row 3: an element a Python caller reads as it stands.
                    let value = self.exit_expr(e);
                    facts.push(value.fact());
                    items.push(value.code);
                }
            }
        }
        if !holes.is_empty() {
            return self.array_with_holes(a, &holes, items, spread);
        }
        // J87: a fresh list; without a spread, its exact length and each element's facts.
        // J105-LM7b: of a bounded depth (`Fact::bounded`).
        let bounded = |f: Fact| f.bounded(types::CONTENTS_DEPTH - 1);
        let tuple = (!spread).then(|| facts.into_iter().map(bounded).collect::<Vec<_>>());
        // J91-3 (#341): no element at all is vacuously anything (`Fact::top`, the identity of a
        // meet), so `[]` met with an `own` list keeps that list's `elem`.
        let elem = tuple.as_ref().map(|facts| {
            let mut all = facts.iter();
            Box::new(match all.next() {
                Some(first) => all.fold(first.clone(), |acc, f| acc.meet(f)),
                None => Fact::top(),
            })
        });
        self.str_spread = single_str;
        Py {
            pure: items.is_empty(),
            is_list: true,
            // J91-3: a list just made: nothing else holds it.
            own: true,
            tuple,
            elem,
            ..Py::atom(format!("[{}]", items.join(", ")))
        }
    }

    pub(super) fn object(&mut self, o: &ObjectExpression<'_>) -> Py {
        let mut items = Vec::new();
        // J105-RF1 (object model 2.3, rule P): the literal is the runtime's `_JsObj` when the unit's
        // plan promotes it or a computed key is written as a symbol; `pairs` is its
        // `_js_ob_build` form, used when a key is computed or a spread copies symbol keys too.
        // J105-RFX (merge of AS #93): a method under a symbol key too (`[Symbol.asyncIterator]()
        // {...}`, `*[Symbol.iterator]() {...}`; SY2's computed-key method).
        let promoted = self.ctx.reflect.promotes(&self.ctx.path, o.span.start)
            || o.properties.iter().any(|p| {
                matches!(p, ObjectPropertyKind::ObjectProperty(p)
                    if p.computed
                        && p.key.as_expression().is_some_and(|k| self.is_symbol_expr(k)))
            })
            || self.spreads_symbols(o);
        let mut pairs: Vec<String> = Vec::new();
        let mut built = false;
        // J87: what every property value is (kept only by a frozen module object).
        let mut values: Option<Fact> = None;
        let mut spread = false;
        let mut proto_key = false;
        let mut accessors = false;
        for property in &o.properties {
            match property {
                // J86: `{...x}` copies x's own enumerable properties (`_js_spread`), in place.
                ObjectPropertyKind::SpreadProperty(s) => {
                    let value = self.expr(&s.argument);
                    items.push(format!("**_js_spread({})", value.code));
                    pairs.push(format!("*_js_ob_pairs({})", value.code));
                    built = true;
                    spread = true;
                }
                ObjectPropertyKind::ObjectProperty(p) => {
                    // J105-LM7c: a key that spells a builtin method (`object_names.rs`).
                    match &p.key {
                        PropertyKey::StaticIdentifier(id) => {
                            self.note_object_name(id.name.as_str());
                            self.note_held(id.name.as_str(), &p.value);
                        }
                        key => {
                            if let Some(key) = key.as_expression() {
                                self.note_object_key(key);
                                self.note_keyed_data(key, &p.value);
                            }
                        }
                    }
                    if p.kind != PropertyKind::Init {
                        // J105-SY3 (row 1): `get k() {...}` / `set k(v) {...}`: an accessor property
                        // ([[DefineOwnProperty]] of its get or set half, enumerable and configurable),
                        // in source order with the data properties. The literal is then a `_JsObj`
                        // built by `_js_cls_obj_build`, with no `dict_` fact: every read of it takes
                        // `_js_get`'s path, which runs the getter with the object as `this`.
                        let Expression::FunctionExpression(f) = &p.value else {
                            self.refuse(p.span, "object method or accessor");
                            continue;
                        };
                        let text = self.code_text(f.span);
                        if f.body.is_none() || names_receiver(&text.replace("this", "    ")) {
                            self.refuse(p.span, "object method that uses this, super or arguments");
                            continue;
                        }
                        let key = if p.computed {
                            match p.key.as_expression().map(strip) {
                                Some(Expression::StringLiteral(s)) => match s.value.as_str() {
                                    Some(text) => py_str(text),
                                    None => {
                                        self.refuse(s.span, "property key with a lone surrogate");
                                        continue;
                                    }
                                },
                                Some(other) => self.expr(other).code,
                                None => {
                                    self.refuse(p.span, "computed property key");
                                    continue;
                                }
                            }
                        } else {
                            match &p.key {
                                PropertyKey::StaticIdentifier(id) => py_str(id.name.as_str()),
                                PropertyKey::StringLiteral(s) => match s.value.as_str() {
                                    Some(text) => py_str(text),
                                    None => {
                                        self.refuse(s.span, "property key with a lone surrogate");
                                        continue;
                                    }
                                },
                                PropertyKey::NumericLiteral(n)
                                    if n.value >= 0.0
                                        && n.value.fract() == 0.0
                                        && n.value < 9_007_199_254_740_992.0 =>
                                {
                                    py_str(&format!("{}", n.value as u64))
                                }
                                other => {
                                    self.refuse(other.span(), "property key");
                                    continue;
                                }
                            }
                        };
                        let function = self.hoisted_method(f);
                        let half = if p.kind == PropertyKind::Get {
                            "_JsClsGet"
                        } else {
                            "_JsClsSet"
                        };
                        pairs.push(format!("({key}, {half}({}))", function.code));
                        accessors = true;
                        continue;
                    }
                    if p.method {
                        // ADLC B3 (#27), R2.7: a plain method that names no `this`, `super`,
                        // `arguments` or `new.target` is the arrow `name: (params) => { body }`.
                        let plain = match &p.value {
                            // J105-AS2: in package mode an async method answers a promise.
                            // J105-ASX: and an `async *m()` its async generator.
                            Expression::FunctionExpression(f)
                                if (!f.r#async || self.ctx.promise_model)
                                    && (!f.generator || (f.r#async && self.ctx.promise_model))
                                    && f.body.is_some() =>
                            {
                                Some(f)
                            }
                            _ => None,
                        };
                        let Some(f) = plain else {
                            self.refuse(p.span, "object method or accessor");
                            continue;
                        };
                        // R2.24: a comment that names `this` (or `super`, `arguments`,
                        // `new.target`) is not a use of it.
                        // J105-FM3: `this` is the method's own (`_js_this`, passed by the call).
                        let text = self.code_text(f.span);
                        if names_receiver(&text.replace("this", "    ")) {
                            self.refuse(p.span, "object method that uses this, super or arguments");
                            continue;
                        }
                    }
                    if p.computed {
                        // ADLC B3 (#27), R2.8: `[expr]: value`. A Python dict display evaluates
                        // each key then its value, in source order; a later duplicate keeps the
                        // first position, as in JS. An integer-like key reads back in index order
                        // (`_js_own_keys`). A string literal folds; any other key is ToPropertyKey
                        // at run time. No fact is kept for an object with such a key.
                        let Some(key) = p.key.as_expression() else {
                            self.refuse(p.span, "computed property key");
                            continue;
                        };
                        let (key, raw) = match strip(key) {
                            Expression::StringLiteral(s) => match s.value.as_str() {
                                Some(text) => (py_str(text), py_str(text)),
                                None => {
                                    self.refuse(s.span, "property key with a lone surrogate");
                                    continue;
                                }
                            },
                            other => {
                                let code = self.expr(other).code;
                                built = true;
                                (format!("_js_property_key({code})"), code)
                            }
                        };
                        // J105-SY2 (PM2 q07): `[k]() {...}`, a plain method (it names no `this`,
                        // checked above) under a computed key, as a named one is.
                        let value = match &p.value {
                            Expression::FunctionExpression(f) if p.method => self.hoisted_method(f),
                            other => self.exit_expr(other),
                        };
                        items.push(format!("{key}: {}", value.code));
                        pairs.push(format!("({raw}, {})", value.code));
                        spread = true;
                        continue;
                    }
                    let key = match &p.key {
                        PropertyKey::StaticIdentifier(id) => id.name.to_string(),
                        PropertyKey::StringLiteral(s) => match s.value.as_str() {
                            Some(text) => text.to_string(),
                            None => {
                                self.refuse(s.span, "property key with a lone surrogate");
                                continue;
                            }
                        },
                        // J105-FM2: `{ 0: v }` (qs, unmasked by function expressions): an integer
                        // literal key is the string ToPropertyKey makes of it, its decimal digits.
                        PropertyKey::NumericLiteral(n)
                            if n.value >= 0.0
                                && n.value.fract() == 0.0
                                && n.value < 9_007_199_254_740_992.0 =>
                        {
                            format!("{}", n.value as u64)
                        }
                        other => {
                            self.refuse(other.span(), "property key");
                            continue;
                        }
                    };
                    // J105-PM1 (object model 5.6, o34): `__proto__: p` / `'__proto__': p` (not
                    // computed, not shorthand, not a method) sets the literal's prototype, in
                    // source order with the other values: the `_js_ob_build` form, its marker key.
                    if key == "__proto__" && !p.shorthand && !p.method {
                        let value = self.exit_expr(&p.value);
                        pairs.push(format!("(_JS_OB_PROTO_KEY, {})", value.code));
                        proto_key = true;
                        continue;
                    }
                    // J105-MA3: an integer-like string key (`'0': v`) is a dict key as written:
                    // every reflective read (`_js_own_keys`) answers array indices first, ascending,
                    // as Node does, and reads by key need no order. As for a computed key, no fact
                    // is kept for the object.
                    if is_array_index(&key) {
                        spread = true;
                    }
                    // J105-FX2 row 3: a property value a Python caller reads as it stands.
                    let value = match &p.value {
                        Expression::FunctionExpression(f) if p.method => self.hoisted_method(f),
                        other => self.exit_expr(other),
                    };
                    let fact = value.fact();
                    values = Some(match values {
                        Some(all) => all.meet(&fact),
                        None => fact,
                    });
                    items.push(format!("{}: {}", py_str(&key), value.code));
                    pairs.push(format!("({}, {})", py_str(&key), value.code));
                }
            }
        }
        if accessors {
            return Py::atom(format!("_js_cls_obj_build({})", pairs.join(", ")));
        }
        if promoted || proto_key {
            // No `dict_` fact: a promoted object may gain a side record, so every read of it
            // takes `_js_get`'s path.
            return Py::atom(if built || proto_key {
                format!("_js_ob_build({})", pairs.join(", "))
            } else {
                format!("_JsObj({{{}}})", items.join(", "))
            });
        }
        // J103-U3: a dict display (a `**_js_spread` item included) is a `dict` itself.
        Py {
            pure: items.is_empty(),
            is_dict: true,
            elem: values
                .filter(|_| !spread)
                .map(|v| Box::new(v.bounded(types::CONTENTS_DEPTH - 1))),
            ..Py::atom(format!("{{{}}}", items.join(", ")))
        }
    }
}

/// J105-CFX (CFR m2): V8's text for a literal operand in `<text> is not iterable`: `true`,
/// `false`, `null`, or a number (a `-` / `+` of one folded in) as JS prints it, for the numbers
/// whose JS text Rust's shortest form spells the same (0, and magnitudes from 1e-6 up to 1e21);
/// `None` for anything else.
pub(super) fn literal_text(e: &Expression<'_>) -> Option<String> {
    let number = |e: &Expression<'_>| match strip(e) {
        Expression::NumericLiteral(n) => Some(n.value),
        _ => None,
    };
    let value = match strip(e) {
        Expression::BooleanLiteral(b) => return Some(b.value.to_string()),
        Expression::NullLiteral(_) => return Some("null".to_string()),
        Expression::NumericLiteral(n) => n.value,
        Expression::UnaryExpression(u) if u.operator == UnaryOperator::UnaryNegation => {
            -number(&u.argument)?
        }
        Expression::UnaryExpression(u) if u.operator == UnaryOperator::UnaryPlus => {
            number(&u.argument)?
        }
        _ => return None,
    };
    if value == 0.0 {
        return Some("0".to_string());
    }
    (value.is_finite() && (1e-6..1e21).contains(&value.abs())).then(|| format!("{value}"))
}

/// J105-CFX (CFR B1): a literal (a string, number, bigint, boolean or `null`, or a template
/// without substitutions).
pub(super) fn is_literal(e: &Expression<'_>) -> bool {
    match e {
        Expression::NumericLiteral(_)
        | Expression::StringLiteral(_)
        | Expression::BigIntLiteral(_)
        | Expression::BooleanLiteral(_)
        | Expression::NullLiteral(_) => true,
        Expression::TemplateLiteral(t) => t.expressions.is_empty(),
        _ => false,
    }
}

/// G6-18 (J94-9P): the fewest parts a template literal joins with one `"".join` instead of a
/// `+` chain (measured: from five parts the join is faster pure and compiled).
const TEMPLATE_JOIN_MIN: usize = 5;

/// A Python name, never a keyword.
pub(super) fn is_name(code: &str) -> bool {
    let mut chars = code.chars();
    chars
        .next()
        .is_some_and(|c| c.is_ascii_alphabetic() || c == '_')
        && chars.all(|c| c.is_ascii_alphanumeric() || c == '_')
        && !is_py_keyword(code)
}

pub(super) fn is_int_literal(code: &str) -> bool {
    let digits = code.strip_prefix('-').unwrap_or(code);
    !digits.is_empty() && digits.chars().all(|c| c.is_ascii_digit())
}

/// J105-TF2: `code` is a float literal `_js_double_out` keeps as it is: not integral, -0, past
/// 2^53, or not finite (the compiler spells every other number literal as an int).
pub(super) fn float_literal_exact(code: &str) -> bool {
    is_float_literal(code)
        && code.parse::<f64>().is_ok_and(|v| {
            !v.is_finite()
                || v.fract() != 0.0
                || v.abs() > 9_007_199_254_740_992.0
                || v == 0.0 && v.is_sign_negative()
        })
}

pub(super) fn is_float_literal(code: &str) -> bool {
    let body = code.strip_prefix('-').unwrap_or(code);
    !body.is_empty()
        && body.chars().next().is_some_and(|c| c.is_ascii_digit())
        && body
            .chars()
            .all(|c| c.is_ascii_digit() || matches!(c, '.' | 'e' | 'E' | '+' | '-'))
}

/// A `py_str` literal: `"`, then no unescaped `"` until the closing one.
pub(super) fn is_str_literal(code: &str) -> bool {
    let Some(body) = code.strip_prefix('"').and_then(|b| b.strip_suffix('"')) else {
        return false;
    };
    let mut escaped = false;
    for c in body.chars() {
        if escaped {
            escaped = false;
        } else if c == '\\' {
            escaped = true;
        } else if c == '"' {
            return false;
        }
    }
    !escaped
}

/// J105-EXX: `code`'s first character is a `[` whose matching `]` is its last character (one list
/// display, not `[a][0]` or `[a] + [b]`); brackets inside string literals are skipped.
pub(super) fn bracket_closes_at_end(code: &str) -> bool {
    let mut depth = 0i32;
    let mut quote: Option<char> = None;
    let mut escaped = false;
    for (i, c) in code.char_indices() {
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
            '[' | '(' | '{' => depth += 1,
            ']' | ')' | '}' => {
                depth -= 1;
                if depth == 0 {
                    return i + c.len_utf8() == code.len() && code.starts_with('[');
                }
            }
            _ => {}
        }
    }
    false
}
