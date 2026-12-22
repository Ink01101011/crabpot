//! J105-EX1: destructuring assignment (`({a, b: o.x = 1, ...r} = e)`, `[a, , [b], o[k] = d] = e`),
//! as a statement and as a value. JS's own order, step by step:
//!
//! - The right side is evaluated first and held in a temporary (a target may write the binding it
//!   was read from: `({n, m = n} = n)`); as a value the expression is that object itself.
//! - An object pattern requires an object first (`_js_destructure_guard`, V8's sentence with the
//!   source text and the first key; a first property with a default is worded as the read V8
//!   makes, `_js_get`'s). Then, per property: its computed key (ToPropertyKey once), the target's
//!   reference (a member's receiver and key, each held), the read, the default (only for
//!   `undefined`), the write. `...rest` copies what is left (`_js_object_rest`).
//! - An array pattern of names and holes only reads its items at once (`_js_destructure`, as the
//!   statement always did); any other steps the iterator one element at a time
//!   (`_js_pattern_walk` / `_js_pattern_next`), so a write or a default of one element runs before
//!   the next item is read, as JS steps it (an element written back into the source is seen).
//! - A name target is `local_target`'s (const, module-level and closure rules included); a member
//!   target is written with `_js_put` (`_js_ta_put` for a Float64Array element).
//!
//! `[a, ...r] = e` collects every item left (`_js_pattern_rest`).
//!
//! Fast paths (J105-EX1 perf): a right side proven a `dict` (`Fact::dict_`) needs no check and
//! reads each static key as `dict_read` does (`(t["k"] if "k" in t else _JS_UNDEFINED)`); one
//! proven a `list`, into names and holes only (no default), reads by index
//! (`(t[i] if i < len(t) else _JS_UNDEFINED)`) and a rest as `t[n:]`: a list's iteration has no
//! effect a name write could observe. Defaults are lowered as exits (`exit_expr`, FX4).
//!
//! An array pattern that is a property of the assignment's own object pattern is checked first
//! (`_js_iterable_guard`): V8 words its TypeError with that pattern's source text.
//!
//! Refused, loudly: a nested object pattern with nothing before its rest or a computed first key (V8
//! words their TypeErrors with text the subset does not model), a private member target, and as a
//! value wherever a walrus cannot stand.

use oxc_ast::ast::*;
use oxc_span::GetSpan;

use super::temps::{Place, place};
use super::{Lowerer, Py, dict_read, is_literal, pad, printable_source, py_str, strip};
use crate::types::Fact;

const VALUE_REFUSAL: &str = "assignment inside an expression";

/// One step of a destructuring, rendered as a line (statement) or a tuple element (value).
enum Step {
    /// `target = value` / `(target := value)`.
    Bind(String, String),
    /// An expression evaluated for its effect.
    Eval(String),
    /// `if t is _JS_UNDEFINED: t = d` / `(t := (d if t is _JS_UNDEFINED else t))`.
    Default(String, String),
}

/// A pattern being lowered: its steps and whether they are a statement's lines.
struct Pat {
    statement: bool,
    steps: Vec<Step>,
}

impl Lowerer<'_> {
    /// `pattern = right` as a statement: its lines, or `false` if the pattern is not one this
    /// lowers (a refusal has been recorded).
    pub(super) fn destructure_stmt(
        &mut self,
        a: &AssignmentExpression<'_>,
        indent: usize,
        out: &mut Vec<String>,
    ) {
        let mut pat = Pat {
            statement: true,
            steps: Vec::new(),
        };
        if self.destructure(a, &mut pat).is_none() {
            return;
        }
        let p = pad(indent);
        let q = pad(indent + 1);
        for step in pat.steps {
            match step {
                Step::Bind(t, v) => out.push(format!("{p}{t} = {v}")),
                Step::Eval(e) => out.push(format!("{p}{e}")),
                Step::Default(t, d) => {
                    out.push(format!("{p}if {t} is _JS_UNDEFINED:"));
                    out.push(format!("{q}{t} = {d}"));
                }
            }
        }
    }

    /// `(pattern = right)` used as a value: the steps as one tuple whose last item is the right
    /// side's value (the object itself). Refused where a walrus cannot stand.
    pub(super) fn destructure_expr(&mut self, a: &AssignmentExpression<'_>) -> Py {
        if !self.walrus_ok() {
            return self.refuse(a.span, VALUE_REFUSAL);
        }
        let mut pat = Pat {
            statement: false,
            steps: Vec::new(),
        };
        let Some(value) = self.destructure(a, &mut pat) else {
            return Py::atom("None");
        };
        let mut items: Vec<String> = pat
            .steps
            .into_iter()
            .map(|step| match step {
                Step::Bind(t, v) => format!("({t} := {v})"),
                Step::Eval(e) => e,
                Step::Default(t, d) => {
                    format!("({t} := ({d}) if {t} is _JS_UNDEFINED else {t})")
                }
            })
            .collect();
        items.push(value);
        Py {
            pure: false,
            ..Py::atom(format!("({})[-1]", items.join(", ")))
        }
    }

    /// The steps of `a` into `pat`; the code that reads the right side's value again.
    fn destructure(&mut self, a: &AssignmentExpression<'_>, pat: &mut Pat) -> Option<String> {
        let right = self.expr(&a.right);
        let dict = right.is_dict && !right.top;
        let list = right.is_list && !right.top;
        let source = self.pat_hold(pat, right.code);
        let done = match &a.left {
            AssignmentTarget::ObjectAssignmentTarget(o) if dict => {
                self.dict_pattern(o, &source, &a.right, pat)
            }
            AssignmentTarget::ObjectAssignmentTarget(o) => {
                self.object_pattern(o, &source, Some(&a.right), pat)
            }
            AssignmentTarget::ArrayAssignmentTarget(t) if list && list_names(t) => {
                self.list_pattern(t, &source, pat)
            }
            AssignmentTarget::ArrayAssignmentTarget(t) => self.array_pattern(t, &source, pat),
            other => {
                self.refuse(other.span(), "assignment target");
                false
            }
        };
        done.then_some(source)
    }

    /// The assignment's own object pattern over a source proven a `dict`: no check (a dict is an
    /// object), each static key read as `dict_read` reads it; every other step as
    /// `object_pattern` takes it.
    fn dict_pattern(
        &mut self,
        o: &ObjectAssignmentTarget<'_>,
        source: &str,
        right: &Expression<'_>,
        pat: &mut Pat,
    ) -> bool {
        let src = Py {
            is_dict: true,
            ..Py::atom(source.to_string())
        };
        let read = |key: &str| {
            dict_read(&src, key)
                .map_or_else(|| format!("_js_get({source}, {})", py_str(key)), |p| p.code)
        };
        let named = printable_source(right).map_or_else(|| "None".to_string(), |t| py_str(&t));
        let mut taken = Vec::new();
        for property in &o.properties {
            match property {
                AssignmentTargetProperty::AssignmentTargetPropertyIdentifier(p) => {
                    let name = p.binding.name.as_str();
                    taken.push(py_str(name));
                    if !self.pat_name(&p.binding, p.init.as_ref(), read(name), pat) {
                        return false;
                    }
                }
                AssignmentTargetProperty::AssignmentTargetPropertyProperty(p)
                    if !p.computed && static_key(&p.name).is_some() =>
                {
                    let key = static_key(&p.name).expect("checked");
                    taken.push(py_str(&key));
                    let (target, default) = maybe_default(&p.binding);
                    // An array pattern here: V8 words its TypeError by the source text.
                    if !self.pat_target(target, default, read(&key), pat, Some(&named)) {
                        return false;
                    }
                }
                AssignmentTargetProperty::AssignmentTargetPropertyProperty(p) => {
                    let Some(e) = p.name.as_expression() else {
                        self.refuse(p.span, "destructuring key");
                        return false;
                    };
                    let k = self.expr(e);
                    let key = self.pat_hold(pat, format!("_js_property_key({})", k.code));
                    taken.push(key.clone());
                    let get = format!("_js_get({source}, {key})");
                    let (target, default) = maybe_default(&p.binding);
                    if !self.pat_target(target, default, get, pat, Some(&named)) {
                        return false;
                    }
                }
            }
        }
        if let Some(rest) = &o.rest {
            let tuple = match taken.as_slice() {
                [] => "()".to_string(),
                [one] => format!("({one},)"),
                many => format!("({})", many.join(", ")),
            };
            let get = format!("_js_object_rest({source}, {tuple})");
            if !self.pat_target(&rest.target, None, get, pat, None) {
                return false;
            }
        }
        true
    }

    /// An array pattern of names and holes (no default, a rest a name) over a source proven a
    /// `list`: each item read by index, the rest a slice.
    fn list_pattern(&mut self, t: &ArrayAssignmentTarget<'_>, source: &str, pat: &mut Pat) -> bool {
        for (i, element) in t.elements.iter().enumerate() {
            if let Some(AssignmentTargetMaybeDefault::AssignmentTargetIdentifier(id)) = element {
                let get = format!("({source}[{i}] if {i} < len({source}) else _JS_UNDEFINED)");
                if !self.pat_name(id, None, get, pat) {
                    return false;
                }
            }
        }
        if let Some(rest) = &t.rest
            && let AssignmentTarget::AssignmentTargetIdentifier(id) = &rest.target
        {
            let get = format!("{source}[{}:]", t.elements.len());
            if !self.pat_name(id, None, get, pat) {
                return false;
            }
        }
        true
    }

    /// A fresh temporary holding `value` (a line, or a walrus).
    fn pat_hold(&mut self, pat: &mut Pat, value: String) -> String {
        let t = self.pat_temp(pat);
        pat.steps.push(Step::Bind(t.clone(), value));
        t
    }

    fn pat_temp(&mut self, pat: &Pat) -> String {
        if pat.statement {
            self.tmp += 1;
            format!("_js_t{}", self.tmp)
        } else {
            self.hot_tmp += 1;
            format!("_js_u{}", self.hot_tmp)
        }
    }

    /// An object pattern read from `source`. `top` is the right side when the pattern is the
    /// assignment's own (its text words V8's TypeError); `None` for a nested one.
    fn object_pattern(
        &mut self,
        o: &ObjectAssignmentTarget<'_>,
        source: &str,
        top: Option<&Expression<'_>>,
        pat: &mut Pat,
    ) -> bool {
        let first = o.properties.first();
        let first_default = first.is_some_and(|p| match p {
            AssignmentTargetProperty::AssignmentTargetPropertyIdentifier(p) => p.init.is_some(),
            AssignmentTargetProperty::AssignmentTargetPropertyProperty(p) => matches!(
                p.binding,
                AssignmentTargetMaybeDefault::AssignmentTargetWithDefault(_)
            ),
        });
        let first_key = first.and_then(|p| match p {
            AssignmentTargetProperty::AssignmentTargetPropertyIdentifier(p) => {
                Some(p.binding.name.to_string())
            }
            AssignmentTargetProperty::AssignmentTargetPropertyProperty(p) if !p.computed => {
                static_key(&p.name)
            }
            AssignmentTargetProperty::AssignmentTargetPropertyProperty(_) => None,
        });
        match top {
            Some(right) => {
                // V8 words a first property with a default as the read it makes (`_js_get`'s
                // sentence); the check still comes first, as JS requires an object first.
                if first_default && let Some(key) = &first_key {
                    pat.steps.push(Step::Eval(format!(
                        "_js_read_guard({source}, {})",
                        py_str(key)
                    )));
                } else if !first_default {
                    let text =
                        printable_source(right).map_or_else(|| "None".to_string(), |t| py_str(&t));
                    let key = first_key
                        .as_deref()
                        .map_or_else(|| "None".to_string(), py_str);
                    pat.steps.push(Step::Eval(format!(
                        "_js_destructure_guard({source}, {text}, {key})"
                    )));
                } else {
                    self.refuse(
                        o.span,
                        "destructuring whose first key is computed and defaulted",
                    );
                    return false;
                }
            }
            None => {
                // A nested pattern: V8's TypeError is the read of its first key.
                let Some(key) = &first_key else {
                    self.refuse(
                        o.span,
                        "destructuring of a nested object pattern whose first key is computed or missing",
                    );
                    return false;
                };
                pat.steps.push(Step::Eval(format!(
                    "_js_read_guard({source}, {})",
                    py_str(key)
                )));
            }
        }
        // V8 words an array pattern that is a property of the assignment's own object pattern
        // (no default) by this pattern's source text (`_js_iterable_guard`).
        let named = top.map(|right| {
            printable_source(right).map_or_else(|| "None".to_string(), |t| py_str(&t))
        });
        let mut taken = Vec::new();
        for property in &o.properties {
            match property {
                AssignmentTargetProperty::AssignmentTargetPropertyIdentifier(p) => {
                    let key = py_str(p.binding.name.as_str());
                    taken.push(key.clone());
                    let get = format!("_js_get({source}, {key})");
                    if !self.pat_name(&p.binding, p.init.as_ref(), get, pat) {
                        return false;
                    }
                }
                AssignmentTargetProperty::AssignmentTargetPropertyProperty(p) => {
                    let key = if p.computed {
                        let Some(e) = p.name.as_expression() else {
                            self.refuse(p.span, "destructuring key");
                            return false;
                        };
                        let k = self.expr(e);
                        self.pat_hold(pat, format!("_js_property_key({})", k.code))
                    } else {
                        match static_key(&p.name) {
                            Some(k) => py_str(&k),
                            None => match p.name.as_expression() {
                                Some(e) => {
                                    let k = self.expr(e);
                                    self.pat_hold(pat, format!("_js_property_key({})", k.code))
                                }
                                None => {
                                    self.refuse(p.span, "destructuring key");
                                    return false;
                                }
                            },
                        }
                    };
                    taken.push(key.clone());
                    let get = format!("_js_get({source}, {key})");
                    let (target, default) = maybe_default(&p.binding);
                    if !self.pat_target(target, default, get, pat, named.as_deref()) {
                        return false;
                    }
                }
            }
        }
        if let Some(rest) = &o.rest {
            let tuple = match taken.as_slice() {
                [] => "()".to_string(),
                [one] => format!("({one},)"),
                many => format!("({})", many.join(", ")),
            };
            let get = format!("_js_object_rest({source}, {tuple})");
            if !self.pat_target(&rest.target, None, get, pat, None) {
                return false;
            }
        }
        true
    }

    /// An array pattern read from `source`.
    fn array_pattern(
        &mut self,
        t: &ArrayAssignmentTarget<'_>,
        source: &str,
        pat: &mut Pat,
    ) -> bool {
        let simple = t.rest.is_none()
            && t.elements.iter().all(|e| {
                matches!(
                    e,
                    None | Some(AssignmentTargetMaybeDefault::AssignmentTargetIdentifier(_))
                )
            });
        if simple {
            // Names and holes: every item read at once, as the statement form reads them.
            let items = self.pat_hold(
                pat,
                format!("_js_destructure({source}, {})", t.elements.len()),
            );
            for (i, element) in t.elements.iter().enumerate() {
                if let Some(AssignmentTargetMaybeDefault::AssignmentTargetIdentifier(id)) = element
                    && !self.pat_name(id, None, format!("{items}[{i}]"), pat)
                {
                    return false;
                }
            }
            return true;
        }
        let walk = self.pat_hold(pat, format!("_js_pattern_walk({source})"));
        let next = format!("_js_pattern_next({walk})");
        for element in &t.elements {
            match element {
                None => pat.steps.push(Step::Eval(next.clone())),
                Some(element) => {
                    let (target, default) = maybe_default(element);
                    if !self.pat_target(target, default, next.clone(), pat, None) {
                        return false;
                    }
                }
            }
        }
        // `...rest`: a new array of every item left (its target's reference first, as JS).
        if let Some(rest) = &t.rest {
            let get = format!("_js_pattern_rest({walk})");
            if !self.pat_target(&rest.target, None, get, pat, None) {
                return false;
            }
        }
        true
    }

    /// One target written with `get` (its read) or, when that reads `undefined`, its default.
    /// `named`: the target is a property of the assignment's own object pattern, whose source
    /// text (Python code: a string or `None`) words an array pattern's TypeError.
    fn pat_target(
        &mut self,
        target: &AssignmentTarget<'_>,
        default: Option<&Expression<'_>>,
        get: String,
        pat: &mut Pat,
        named: Option<&str>,
    ) -> bool {
        match target {
            AssignmentTarget::AssignmentTargetIdentifier(id) => {
                self.pat_name(id, default, get, pat)
            }
            AssignmentTarget::ObjectAssignmentTarget(o) => {
                let held = self.pat_hold(pat, get);
                if let Some(d) = default {
                    let d = self.exit_expr(d);
                    pat.steps.push(Step::Default(held.clone(), d.code));
                }
                self.object_pattern(o, &held, None, pat)
            }
            AssignmentTarget::ArrayAssignmentTarget(a) => {
                let held = self.pat_hold(pat, get);
                match (default, named) {
                    (Some(d), _) => {
                        let d = self.exit_expr(d);
                        pat.steps.push(Step::Default(held.clone(), d.code));
                    }
                    (None, Some(text)) => pat
                        .steps
                        .push(Step::Eval(format!("_js_iterable_guard({held}, {text})"))),
                    (None, None) => {}
                }
                self.array_pattern(a, &held, pat)
            }
            other => self.pat_member(other, default, get, pat),
        }
    }

    /// A name target: `local_target`'s binding, written with the read or its default. A default
    /// that is not a literal is evaluated before the write (it may read the name: `{a = a}`).
    fn pat_name(
        &mut self,
        id: &IdentifierReference<'_>,
        default: Option<&Expression<'_>>,
        get: String,
        pat: &mut Pat,
    ) -> bool {
        let name = id.name.as_str();
        if !pat.statement {
            // As `assign_expr`: a walrus binds a local of this function, or a module-level
            // `let` declared `global` here.
            let module_let = !self.is_scoped(name)
                && self.module_lets.contains(name)
                && (!self.def_globals.is_empty() || !self.global_writes.is_empty());
            if !(self.is_scoped(name) || module_let) {
                self.refuse(id.span, VALUE_REFUSAL);
                return false;
            }
        }
        let target = self.local_target(name, id.span).code;
        match default {
            None => pat.steps.push(Step::Bind(target, get)),
            Some(d) if is_literal(strip(d)) => {
                pat.steps.push(Step::Bind(target.clone(), get));
                let d = self.exit_expr(d);
                pat.steps.push(Step::Default(target, d.code));
            }
            Some(d) => {
                let held = self.pat_hold(pat, get);
                let d = self.exit_expr(d);
                pat.steps.push(Step::Default(held.clone(), d.code));
                pat.steps.push(Step::Bind(target, held));
            }
        }
        self.check_carried(name, &Py::default());
        self.bind(name, Fact::default());
        true
    }

    /// A member target (`o.k`, `o[k]`, `this.k`): its receiver and key evaluated (and held) before
    /// the read, then written with `_js_put` (`_js_ta_put` for a Float64Array element).
    fn pat_member(
        &mut self,
        target: &AssignmentTarget<'_>,
        default: Option<&Expression<'_>>,
        get: String,
        pat: &mut Pat,
    ) -> bool {
        let (write, object, key) = match place(target) {
            Place::Static(m) if !m.optional => {
                if matches!(strip(&m.object), Expression::ThisExpression(_)) {
                    // The declared-member check, as the statement makes it.
                    self.this_member(m.property.name.as_str(), m.span);
                    if self.class_ctx.is_none() {
                        return false;
                    }
                    let o = self.expr(&m.object);
                    ("_js_put", o.code, py_str(m.property.name.as_str()))
                } else {
                    let o = self.expr(&m.object);
                    let o = self.pat_hold(pat, o.code);
                    ("_js_put", o, py_str(m.property.name.as_str()))
                }
            }
            Place::Computed(m) if !m.optional => {
                let (write, o) = match self.typed_array(&m.object) {
                    Some(name) => ("_js_ta_put", self.local_py(&name)),
                    None => {
                        let o = self.expr(&m.object);
                        ("_js_put", self.pat_hold(pat, o.code))
                    }
                };
                let k = self.expr(&m.expression);
                let k = if is_literal(strip(&m.expression)) {
                    k.code
                } else {
                    self.pat_hold(pat, k.code)
                };
                (write, o, k)
            }
            _ => {
                self.refuse(target.span(), "destructuring assignment target");
                return false;
            }
        };
        let value = match default {
            None => get,
            Some(d) => {
                let held = self.pat_hold(pat, get);
                let d = self.exit_expr(d);
                pat.steps.push(Step::Default(held.clone(), d.code));
                held
            }
        };
        pat.steps
            .push(Step::Eval(format!("{write}({object}, {key}, {value})")));
        true
    }
}

/// A target and its default (`x = d`), if it has one.
fn maybe_default<'b, 'a>(
    t: &'b AssignmentTargetMaybeDefault<'a>,
) -> (&'b AssignmentTarget<'a>, Option<&'b Expression<'a>>) {
    match t {
        AssignmentTargetMaybeDefault::AssignmentTargetWithDefault(d) => (&d.binding, Some(&d.init)),
        other => (
            other
                .as_assignment_target()
                .expect("every other variant is an assignment target"),
            None,
        ),
    }
}

/// A non-computed key's string: a name or a string literal (any other literal is converted at
/// run time, `_js_property_key`, as JS converts it).
fn static_key(key: &PropertyKey<'_>) -> Option<String> {
    match key {
        PropertyKey::StaticIdentifier(id) => Some(id.name.to_string()),
        PropertyKey::StringLiteral(s) => s.value.as_str().map(str::to_string),
        _ => None,
    }
}

/// J105-EX1: an array pattern of names and holes only (no default), its rest (if any) a name.
fn list_names(t: &ArrayAssignmentTarget<'_>) -> bool {
    t.elements.iter().all(|e| {
        matches!(
            e,
            None | Some(AssignmentTargetMaybeDefault::AssignmentTargetIdentifier(_))
        )
    }) && t
        .rest
        .as_ref()
        .is_none_or(|r| matches!(r.target, AssignmentTarget::AssignmentTargetIdentifier(_)))
}
