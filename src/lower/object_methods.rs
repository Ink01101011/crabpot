//! J105-LM7c: a call `r.m(...)` of a builtin method's name on an object that declares `m` itself
//! (an object literal's property, `o.m = f`), or on `Reflect` read as a value (J105-LMX1: `R.has(o, k)`).
//!
//! JS looks the name up on the receiver first, so the object's own function runs, with every
//! argument the call passed. The builtin's helper runs it too where the runtime gives a plain
//! object its own method, but some helpers call it with other arguments than the call passed
//! (`toString(16)` with none, `set(k)` with two) or do not look (`hasOwnProperty`): a wrong answer
//! with no error. Which receiver a site has is known only at run time, so the site asks: a `dict`
//! is called through its property (`_js_call_member`), anything else takes the builtin as before.
//!
//! The question is written only where a module of the compile declares the name on an object
//! (`ModuleCtx::object_methods`), as a method a class declares is dispatched only then
//! (`ModuleCtx::class_methods`). The lowering notes both sides, the names declared
//! (`object_names`) and the names whose answer would depend on it (`object_asks`); a pass that
//! finds a name in both lowers the unit again with it (`lib.rs`). A name written only through a
//! key that is no literal (`o[k] = f`) is not seen.

use oxc_ast::ast::{Argument, CallExpression, Expression};

use super::{Lowerer, Py, arg_count, callee_text, callee_text_opt, is_method_row, py_str, strip};

/// Whether the builtin's lowering of `r.method(...)`, `count` arguments (`-1`: a spread) where its
/// row takes `min` to `max`, answers a plain object's own `method` as JS does not.
fn loses(method: &str, count: i64, (min, max): (usize, usize)) -> bool {
    match method {
        "hasOwnProperty" | "propertyIsEnumerable" | "call" | "apply" | "bind" => true,
        "toString" => count != 0,
        "set" => count != 2,
        "has" | "delete" => !(0..=1).contains(&count),
        _ => usize::try_from(count).map_or(true, |count| !(min..=max).contains(&count)),
    }
}

/// Whether `e` is written as something that is never a function.
fn never_function(e: &Expression<'_>) -> bool {
    matches!(
        strip(e),
        Expression::NullLiteral(_)
            | Expression::BooleanLiteral(_)
            | Expression::NumericLiteral(_)
            | Expression::StringLiteral(_)
            | Expression::TemplateLiteral(_)
            | Expression::ArrayExpression(_)
            | Expression::ObjectExpression(_)
            | Expression::RegExpLiteral(_)
            | Expression::BinaryExpression(_)
            | Expression::UnaryExpression(_)
            | Expression::NewExpression(_)
    )
}

/// `_js_dispatch(receiver, method, helper, args)` where the receiver may be an object without a prototype, whose
/// TypeError names the callee (`text`, `null_proto_text_arg`): the builtin is given the text, which `_js_dispatch` cannot
/// pass on.
pub(super) fn dispatch_with_text(
    receiver: &str,
    method: &str,
    helper: &str,
    text: &str,
    args: &[String],
) -> String {
    let name = py_str(method);
    format!(
        "(lambda _js_o: (lambda *_js_a: _js_dispatch(_js_o, {name}, {helper}, *_js_a)) if {name} in _js_class_names(type(_js_o), \"_js_own_methods\") else lambda *_js_a: {helper}(_js_o, *_js_a, {text}))({receiver})({})",
        args.join(", ")
    )
}

impl Lowerer<'_> {
    /// An object of this module has its own `name`, holding `value` (`None`: not known).
    pub(super) fn note_object_name(&mut self, name: &str, value: Option<&Expression<'_>>) {
        if (is_method_row(name) || matches!(name, "call" | "apply" | "bind"))
            && !value.is_some_and(never_function)
            && !self.object_names.contains(name)
        {
            self.object_names.insert(name.to_string());
        }
    }

    /// `Object.defineProperty(o, 'name', ...)` declares `name` on an object.
    pub(super) fn note_defined_name(&mut self, c: &CallExpression<'_>) {
        if let Some(Expression::StringLiteral(key)) = c
            .arguments
            .get(1)
            .and_then(|a| a.as_expression())
            .map(strip)
            && let Some(key) = key.value.as_str()
        {
            self.note_object_name(key, None);
        }
    }

    /// The callee of `receiver.method(...)` where an object may declare `method` itself and
    /// `builtin` (the builtin's call as a function of the arguments, given the receiver's name)
    /// would answer it wrongly; `None` where the builtin's own lowering stands.
    pub(super) fn object_method_callee(
        &mut self,
        (callee, args): (&Expression<'_>, &[Argument<'_>]),
        method: &str,
        receiver: &Py,
        arity: (usize, usize),
        builtin: impl FnOnce(&str) -> String,
    ) -> Option<String> {
        let count = arg_count(args);
        let fact = receiver.fact();
        // A name of a module function is a function, never a plain object.
        let function = matches!(strip(callee), Expression::StaticMemberExpression(m)
            if matches!(strip(&m.object), Expression::Identifier(id)
                if !self.is_scoped(id.name.as_str()) && self.sigs.contains_key(id.name.as_str())));
        if !loses(method, count, arity)
            || function
            || !fact.top
                && (fact.str_
                    || fact.num
                    || fact.bool_
                    || fact.list
                    || fact.map
                    || fact.match_
                    || fact.bigint)
        {
            return None;
        }
        if !self.ctx.object_methods.contains(method) {
            self.object_asks.insert(method.to_string());
            return None;
        }
        // The property's value, called as JS calls it. V8 prints a receiver that is no name, member
        // or call as `(intermediate value)`.
        let text = callee_text(callee)
            .or_else(|| callee_text_opt(callee))
            .unwrap_or_else(|| format!("(intermediate value).{method}"));
        let (name, text) = (py_str(method), py_str(&text));
        let read = |object: &str| format!("_js_call_member({object}, {name}, {text}, {count})");
        if fact.dict_ && !fact.top {
            return Some(read(&receiver.code));
        }
        Some(format!(
            "(lambda _js_o: {} if isinstance(_js_o, dict) else {})({})",
            read("_js_o"),
            builtin("_js_o"),
            receiver.code
        ))
    }
}
