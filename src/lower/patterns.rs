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
//! J105-EXX (EXR M2, m1): every object pattern is checked before it reads, worded as V8 words it
//! by the pattern's place (`object_guard`): the assignment's own, a property of it (the key, the
//! source text), a default (its text, applied or not), deeper (`_js_null_guard`); an object
//! literal source prints `{(intermediate value)}`. An array pattern that is a property of the
//! assignment's own object pattern is checked first (`_js_iterable_guard`), one with a default
//! that is a name or a member chain by `_js_iterable_named`. Where V8's text is one the subset does
//! not print (a call, `(a ?? b)`, an array literal), the check raises the subset's refusal at run
//! time, only for a value that fails it.
//!
//! Refused, loudly: a private member target, and as a value wherever a walrus cannot stand.

use oxc_ast::ast::*;
use oxc_span::GetSpan;

use super::temps::{Place, place};
use super::text::v8_render;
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

impl Pat {
    /// A statement's lines.
    fn lines(self, indent: usize, out: &mut Vec<String>) {
        let p = pad(indent);
        let q = pad(indent + 1);
        for step in self.steps {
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
        if self.destructure(a, &mut pat).is_some() {
            pat.lines(indent, out);
        }
    }

    /// J105-GY5: `target`, the pattern head of a for-of, written from `item`, at the top of the loop's body.
    pub(super) fn destructure_item(
        &mut self,
        target: &AssignmentTarget<'_>,
        item: &str,
        indent: usize,
        out: &mut Vec<String>,
    ) {
        let mut pat = Pat {
            statement: true,
            steps: Vec::new(),
        };
        let saved_pre = std::mem::take(&mut self.pre);
        let saved_indent = std::mem::replace(&mut self.cur_indent, indent);
        let done = self.pat_target(target, None, item.to_string(), &mut pat, None);
        self.cur_indent = saved_indent;
        out.extend(std::mem::replace(&mut self.pre, saved_pre));
        if done {
            pat.lines(indent, out);
        }
    }

    /// `(pattern = right)` used as a value: the steps as one tuple whose last item is the right
    /// side's value (the object itself). Refused where a walrus cannot stand.
    pub(super) fn destructure_expr(&mut self, a: &AssignmentExpression<'_>) -> Py {
        if !self.walrus_ok() {
            self.wants_def |= self.in_callback > 0;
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
        if matches!(a.left, AssignmentTarget::ArrayAssignmentTarget(_)) {
            self.iterates_held(&a.right);
        }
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
        let top = v8_text(right);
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
                    // A nested pattern here: V8 words its TypeError by the source text.
                    let parent = Parent {
                        top: top.clone(),
                        key: key_name(&p.name, false),
                    };
                    if !self.pat_target(target, default, read(&key), pat, Some(&parent)) {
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
                    let parent = Parent {
                        top: top.clone(),
                        key: key_name(&p.name, p.computed),
                    };
                    if !self.pat_target(target, default, get, pat, Some(&parent)) {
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
        // The check first, as JS requires an object first (J105-EXX: V8's texts, EXR M2); a
        // nested pattern's check is its caller's (`pat_target`), which knows its context.
        let top_text = top.and_then(v8_text);
        if top.is_some() {
            let guard = object_guard(o, source, &Guard::Top(top_text.clone()));
            pat.steps.push(Step::Eval(guard));
        }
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
                    // A nested pattern of the assignment's own pattern: V8 words its TypeError
                    // with the source text and this property's key.
                    let parent = top.map(|_| Parent {
                        top: top_text.clone(),
                        key: key_name(&p.name, p.computed),
                    });
                    if !self.pat_target(target, default, get, pat, parent.as_ref()) {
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
    /// `parent`: the target is a property of the assignment's own object pattern (its source
    /// text and the property's key word a nested pattern's TypeError, as V8 does).
    fn pat_target(
        &mut self,
        target: &AssignmentTarget<'_>,
        default: Option<&Expression<'_>>,
        get: String,
        pat: &mut Pat,
        parent: Option<&Parent>,
    ) -> bool {
        match target {
            AssignmentTarget::AssignmentTargetIdentifier(id) => {
                self.pat_name(id, default, get, pat)
            }
            AssignmentTarget::ObjectAssignmentTarget(o) => {
                let held = self.pat_hold(pat, get);
                // J105-EXX (EXR M2): V8 words a nested pattern's TypeError by its default's text
                // when it has one (applied or not), else by its place: a property of the
                // assignment's own pattern, or deeper.
                let guard = match default {
                    Some(d) => {
                        let text = v8_text(d);
                        let d = self.exit_expr(d);
                        pat.steps.push(Step::Default(held.clone(), d.code));
                        Guard::Default(text)
                    }
                    None => parent.map_or(Guard::Deep, |p| Guard::Prop(p.clone())),
                };
                pat.steps.push(Step::Eval(object_guard(o, &held, &guard)));
                self.object_pattern(o, &held, None, pat)
            }
            AssignmentTarget::ArrayAssignmentTarget(a) => {
                let held = self.pat_hold(pat, get);
                match (default, parent) {
                    (Some(d), _) => {
                        // J105-EXX: V8 names a default that is a binding or a member chain
                        // (`n is not iterable`), applied or not; a number literal's value is
                        // worded by its kind, as the walk words it; any other default is a
                        // run-time refusal where the value does not iterate.
                        let named = match strip(d) {
                            Expression::NumericLiteral(_) => None,
                            Expression::Identifier(_) | Expression::StaticMemberExpression(_) => {
                                Some(v8_text(d).map_or_else(|| "None".to_string(), |t| py_str(&t)))
                            }
                            _ => Some("None".to_string()),
                        };
                        let d = self.exit_expr(d);
                        pat.steps.push(Step::Default(held.clone(), d.code));
                        if let Some(text) = named {
                            pat.steps
                                .push(Step::Eval(format!("_js_iterable_named({held}, {text})")));
                        }
                    }
                    (None, Some(p)) => {
                        let text = p.top.as_deref().map_or_else(|| "None".to_string(), py_str);
                        pat.steps
                            .push(Step::Eval(format!("_js_iterable_guard({held}, {text})")));
                    }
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
        let get = match self.early_check(name, id.span.start) {
            Some(check) => format!("[{get}, {check}][0]"),
            None => get,
        };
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
        // J105-MOX x EXX: in sloppy code a failed member write is ignored (`_js_put_sloppy`).
        let put = self.write_helper("_js_put", target.span().start);
        let (write, object, key) = match place(target) {
            Place::Static(m) if !m.optional => {
                self.note_object_name(m.property.name.as_str()); // J105-LMF6
                if matches!(strip(&m.object), Expression::ThisExpression(_)) {
                    // The declared-member check, as the statement makes it.
                    self.this_member(m.property.name.as_str(), m.span);
                    if self.class_ctx.is_none() {
                        return false;
                    }
                    let o = self.expr(&m.object);
                    (put, o.code, py_str(m.property.name.as_str()))
                } else {
                    let o = self.expr(&m.object);
                    let o = self.pat_hold(pat, o.code);
                    (put, o, py_str(m.property.name.as_str()))
                }
            }
            Place::Computed(m) if !m.optional => {
                self.note_computed_write(m); // J105-LMF6
                self.note_keyed_write(m, m.span, false);
                let (write, o) = match self.typed_array(&m.object) {
                    Some(name) => ("_js_ta_put", self.local_py(&name)),
                    None => {
                        let o = self.expr(&m.object);
                        (put, self.pat_hold(pat, o.code))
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

/// J105-EXX: a property key as V8 prints it in a destructuring TypeError: a name (`a`, `'a b'`,
/// a number literal in its canonical spelling, `0`, `1.5`), computed, or a spelling the subset
/// does not model (`1e3`, `0x10`), which words nothing (a run-time refusal where it would).
#[derive(Clone)]
enum KeyName {
    Name(String),
    Computed,
    Unknown,
}

fn key_name(key: &PropertyKey<'_>, computed: bool) -> KeyName {
    if computed {
        return KeyName::Computed;
    }
    match key {
        PropertyKey::StaticIdentifier(id) => KeyName::Name(id.name.to_string()),
        PropertyKey::StringLiteral(s) => s
            .value
            .as_str()
            .map_or(KeyName::Unknown, |v| KeyName::Name(v.to_string())),
        PropertyKey::NumericLiteral(n) => n
            .raw
            .as_ref()
            .map(|r| r.as_str())
            .filter(|r| canonical_number(r))
            .map_or(KeyName::Unknown, |r| KeyName::Name(r.to_string())),
        _ => KeyName::Unknown,
    }
}

/// `0`, `12`, `1.5`: a decimal literal JS prints as written (no exponent, sign, leading zero,
/// separator or trailing fractional zero, fewer than 21 integer digits).
pub(super) fn canonical_number(raw: &str) -> bool {
    let (int, frac) = raw.split_once('.').unwrap_or((raw, ""));
    !int.is_empty()
        && int.len() < 21
        && int.bytes().all(|b| b.is_ascii_digit())
        && (int == "0" || !int.starts_with('0'))
        && frac.bytes().all(|b| b.is_ascii_digit())
        && (raw.contains('.') == !frac.is_empty())
        && !frac.ends_with('0')
}

/// A canonical array index (`0`, `10`): V8 leaves such a parent key out of its sentence.
pub(super) fn is_index(key: &str) -> bool {
    (key == "0" || (!key.starts_with('0') && !key.is_empty()))
        && key.bytes().all(|b| b.is_ascii_digit())
        && key.parse::<u64>().is_ok_and(|n| n < 4_294_967_295)
}

/// J105-EXX: a nested pattern that is a property of the assignment's own object pattern: the
/// assignment's source text (`None` where the subset does not model V8's) and the property key.
#[derive(Clone)]
struct Parent {
    top: Option<String>,
    key: KeyName,
}

/// Where an object pattern sits, for V8's sentence when its value is `null` / `undefined`.
enum Guard {
    /// The assignment's own pattern, with its source text.
    Top(Option<String>),
    /// A nested pattern with a default, with the default's text.
    Default(Option<String>),
    /// A nested pattern of the assignment's own pattern, without a default.
    Prop(Parent),
    /// Deeper, or in an array pattern, without a default.
    Deep,
}

/// J105-EXX (EXR M2): the check before an object pattern reads anything, worded as V8 words it
/// (recorded from Node v26.13.0, `J105-EXX-scripts/v8`):
/// - a first property that is a name with its own default: the read (`_js_read_guard`);
/// - the assignment's own pattern, or one with a default: `Cannot destructure property '<first>'
///   of '<text>'` (`Cannot destructure '<text>'` without a static first key);
/// - a property of the assignment's own pattern: a static first key is the read; else `Cannot
///   destructure property '<key>' of '<source>'`, or `Cannot destructure '<source>'` where the
///   key is computed or an index; a rest only: `Cannot read properties of null`;
/// - deeper: a static first key is the read; else `Cannot read properties of null`.
fn object_guard(o: &ObjectAssignmentTarget<'_>, source: &str, at: &Guard) -> String {
    let text = |t: &Option<String>| t.as_deref().map_or_else(|| "None".to_string(), py_str);
    let guard = |t: &Option<String>, key: Option<&str>| {
        format!(
            "_js_destructure_guard({source}, {}, {})",
            text(t),
            key.map_or_else(|| "None".to_string(), py_str)
        )
    };
    let null = format!("_js_null_guard({source})");
    let refuse = format!("_js_destructure_guard({source}, None, None)");
    let parent = |p: &Parent| match &p.key {
        KeyName::Name(k) if !is_index(k) => guard(&p.top, Some(k)),
        KeyName::Name(_) | KeyName::Computed => guard(&p.top, None),
        KeyName::Unknown => refuse.clone(),
    };
    let Some(first) = o.properties.first() else {
        return match at {
            Guard::Top(t) | Guard::Default(t) => guard(t, None),
            Guard::Prop(_) if o.rest.is_some() => null,
            Guard::Prop(p) => parent(p),
            Guard::Deep => null,
        };
    };
    let (key, first_default) = match first {
        AssignmentTargetProperty::AssignmentTargetPropertyIdentifier(p) => {
            (KeyName::Name(p.binding.name.to_string()), p.init.is_some())
        }
        AssignmentTargetProperty::AssignmentTargetPropertyProperty(p) => {
            let key = key_name(&p.name, p.computed);
            // J105-GY2: an object pattern with a default: V8's text is the default's, wherever it stands.
            if let (KeyName::Name(k), (AssignmentTarget::ObjectAssignmentTarget(_), Some(d))) =
                (&key, maybe_default(&p.binding))
            {
                return guard(&v8_render(d), Some(k));
            }
            let default = matches!(
                p.binding,
                AssignmentTargetMaybeDefault::AssignmentTargetWithDefault(_)
            );
            (key, default)
        }
    };
    match key {
        KeyName::Name(k) if first_default => format!("_js_read_guard({source}, {})", py_str(&k)),
        KeyName::Name(k) => match at {
            Guard::Top(t) | Guard::Default(t) => guard(t, Some(&k)),
            Guard::Prop(_) | Guard::Deep => format!("_js_read_guard({source}, {})", py_str(&k)),
        },
        KeyName::Computed => match at {
            Guard::Top(t) | Guard::Default(t) => guard(t, None),
            Guard::Prop(p) => parent(p),
            Guard::Deep => null,
        },
        KeyName::Unknown => refuse,
    }
}

/// J105-EXX: an expression's text as V8 prints it in a destructuring TypeError: an object literal
/// is `{(intermediate value)}` (EXR m1); TypeScript's own syntax is erased first.
fn v8_text(e: &Expression<'_>) -> Option<String> {
    match e {
        // J105-GY2: an empty one is `{}`.
        Expression::ObjectExpression(o) if o.properties.is_empty() => Some("{}".to_string()),
        Expression::ObjectExpression(_) => Some("{(intermediate value)}".to_string()),
        Expression::TSAsExpression(x) => v8_text(&x.expression),
        Expression::TSSatisfiesExpression(x) => v8_text(&x.expression),
        Expression::TSTypeAssertion(x) => v8_text(&x.expression),
        Expression::ParenthesizedExpression(x)
            if !matches!(x.expression, Expression::Identifier(_)) =>
        {
            v8_text(&x.expression)
        }
        _ => printable_source(e),
    }
}
