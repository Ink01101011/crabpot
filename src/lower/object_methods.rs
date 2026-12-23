//! J105-LM7c: a call `r.m(...)` of a builtin method's name on an object that declares `m` itself
//! (an object literal's property, `o.m = f`).
//!
//! JS looks the name up on the receiver first, so the object's own function runs, with every
//! argument the call passed. The builtin's helper runs it too where the runtime gives a plain
//! object its own method, but some helpers call it with other arguments than the call passed
//! (`toString(16)` with none, `set(k)` with two) or do not look (`hasOwnProperty`): a wrong answer
//! with no error. Which receiver a site has is known only at run time, so the site asks: a `dict`
//! is called through its property (`_js_call_member`), anything else takes the builtin as before. A
//! receiver that is a name is tested where it stands (one `isinstance`); any other is bound first.
//!
//! A class's accessor of the name (`get m()`, `static get m()`) is asked for the same way: no helper runs it.
//!
//! The question is written only where a module of the compile declares the name on an object
//! (`ModuleCtx::object_methods`), as a method a class declares is dispatched only then
//! (`ModuleCtx::class_methods`). The lowering notes both sides, the names declared
//! (`object_names`) and the names whose answer would depend on it (`object_asks`); a pass that
//! finds a name in both lowers the modules that asked again (`lib.rs`). How a name is declared is
//! `object_names.rs`'s: a key not known (`o[k] = f`) declares every name.

use oxc_ast::ast::{Argument, Expression};

use super::{
    Lowerer, Py, arg_count, callee_text, callee_text_opt, literals::is_name, object_names::Owner,
    py_str, strip,
};

/// The longest arguments (in bytes) written in both branches of the question.
const WRITTEN_TWICE: usize = 60;

/// Whether a call with `arguments` may pass a plain object's own method what its row's helper does not hand it
/// (`Meaning::own_args`): a count outside `own`, or a spread that may reach one.
fn loses(arguments: &[Argument<'_>], own: Option<(usize, usize)>) -> bool {
    let spreads = arguments
        .iter()
        .filter(|a| matches!(a, Argument::SpreadElement(_)))
        .count();
    let least = arguments.len() - spreads;
    let most = if spreads > 0 { usize::MAX } else { least };
    own.is_none_or(|(min, max)| least < min || most > max)
}

/// The test that `object` is of the kind `owner`, and so may declare `method` itself. An accessor is
/// asked for by name: any other member of a class is the builtin helper's or `_js_dispatch`'s, and
/// so is an accessor over a method of the name (`dispatched`: some class declares one).
fn declares(owner: Owner, object: &str, method: &str, dispatched: bool) -> String {
    match owner {
        Owner::Object => format!("isinstance({object}, dict)"),
        Owner::Instance if dispatched => format!(
            "isinstance(getattr(type({object}), {0}, None), _js_b_property) and {0} not in _js_class_names(type({object}), \"_js_own_methods\")",
            py_str(method)
        ),
        Owner::Instance => format!(
            "isinstance(getattr(type({object}), {}, None), _js_b_property)",
            py_str(method)
        ),
        Owner::Class => format!(
            "isinstance({object}, type) and type(getattr({object}, {}, None)) is _js_static_accessor",
            py_str(&format!("_js_s_{method}"))
        ),
    }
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
    /// `receiver.method(...)` (`args` lowered) where an object may declare `method` itself and
    /// `builtin` (the builtin's call, given the receiver and the arguments) would answer it wrongly;
    /// `None` where the builtin's own lowering stands. `own`: what the row says of it (`Meaning::own_args`).
    pub(super) fn object_method_call(
        &mut self,
        (callee, arguments): (&Expression<'_>, &[Argument<'_>]),
        method: &str,
        receiver: &Py,
        own: Option<(usize, usize)>,
        args: &[String],
        builtin: impl Fn(&str, &[String]) -> String,
    ) -> Option<String> {
        let count = arg_count(arguments);
        let fact = receiver.fact();
        // A name of a module function is a function, never a plain object.
        let function = matches!(strip(callee), Expression::StaticMemberExpression(m)
            if matches!(strip(&m.object), Expression::Identifier(id)
                if !self.is_scoped(id.name.as_str()) && self.sigs.contains_key(id.name.as_str())));
        if function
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
        // An accessor is never the helper's to run; a plain object's own method is where it says so.
        let plain = loses(arguments, own);
        let owners = self.ctx.owners_of(method, plain);
        self.object_asks
            .insert((method.to_string(), plain), owners.len());
        if owners.is_empty() {
            return None;
        }
        // The property's value, called as JS calls it. V8 prints a receiver that is no name, member
        // or call as `(intermediate value)`.
        let text = callee_text(callee)
            .or_else(|| callee_text_opt(callee))
            .unwrap_or_else(|| format!("(intermediate value).{method}"));
        let (name, text) = (py_str(method), py_str(&text));
        let read = |object: &str| format!("_js_call_member({object}, {name}, {text}, {count})");
        let passed = args.join(", ");
        if fact.dict_ && !fact.top {
            return owners
                .contains(&Owner::Object)
                .then(|| format!("{}({passed})", read(&receiver.code)));
        }
        let asks = |object: &str| {
            let of: Vec<String> = owners
                .iter()
                .map(|o| declares(*o, object, method, self.class_method(method)))
                .collect();
            of.join(" or ")
        };
        // The arguments stand in both branches where that is short, and nothing is made to call one.
        if is_name(&receiver.code) && passed.len() <= WRITTEN_TWICE {
            let object = &receiver.code;
            return Some(format!(
                "({}({passed}) if {} else {})",
                read(object),
                asks(object),
                builtin(object, args)
            ));
        }
        Some(format!(
            "(lambda _js_o: {} if {} else lambda *_js_a: {})({})({passed})",
            read("_js_o"),
            asks("_js_o"),
            builtin("_js_o", &["*_js_a".to_string()]),
            receiver.code
        ))
    }
}
