//! J105-LM7c: a call `r.m(...)` of a builtin method's name on an object that declares `m` itself
//! (an object literal's property, `o.m = f`), or on `Reflect` read as a value (J105-LMX1: `R.has(o, k)`).
//!
//! JS looks the name up on the receiver first, so the object's own function runs, with every
//! argument the call passed. The builtin's helper runs it too where the runtime gives a plain
//! object its own method, but some helpers call it with other arguments than the call passed
//! (`toString(16)` with none, `set(k)` with two) or do not look (`hasOwnProperty`): a wrong answer
//! with no error. Which receiver a site has is known only at run time, so the site asks: a `dict`
//! is called through its property (`_js_call_member`), anything else takes the builtin as before. So does a plain
//! object without the name where the name is `Object.prototype`'s: its keys are asked, which costs no read. A receiver that is a name is tested where it
//! stands; any other is bound by the question's first read (`receiver.rs`), which comes before every argument.
//!
//! An instance of a class that is given the property later (`o.has = f`) is asked for it too, where the helper
//! would call it with other arguments. A function is not: the helper hands its own property every argument.
//! A class's accessor or field of the name (`get m()`, `static m = f`) is asked for the same way: no helper calls it
//! as JS does.
//!
//! The question is written only where a module of the compile declares the name on an object
//! (`ModuleCtx::object_methods`), as a method a class declares is dispatched only then
//! (`ModuleCtx::class_methods`). The lowering notes both sides, the names declared
//! (`object_names`) and the names whose answer would depend on it (`object_asks`); a pass that
//! finds a name in both lowers the modules that asked again (`lib.rs`). How a name is declared is
//! `object_names.rs`'s: a key not known (`o[k] = f`) declares every name.

use oxc_ast::ast::{Argument, Expression};

use super::globals::is_object_proto_name;
use super::receiver::Reread;
use super::{
    Lowerer, Py, arg_count, callee_text, callee_text_opt, object_names::Owner, py_str, strip,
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

/// J105-OC3: the methods whose helper stops loudly at any plain object, one with its own function of the name too
/// (`tests/oc3.rs` holds the list to the helpers). Any other helper of a builtin's method calls that function.
pub(super) fn stops_at_objects(method: &str) -> bool {
    STOPS_AT_OBJECTS.binary_search(&method).is_ok()
}

pub const STOPS_AT_OBJECTS: [&str; 54] = [
    "at",
    "charAt",
    "charCodeAt",
    "codePointAt",
    "copyWithin",
    "endsWith",
    "equals",
    "every",
    "exec",
    "fill",
    "filter",
    "find",
    "findIndex",
    "findLast",
    "findLastIndex",
    "flat",
    "flatMap",
    "forEach",
    "indexOf",
    "join",
    "lastIndexOf",
    "localeCompare",
    "map",
    "match",
    "matchAll",
    "normalize",
    "padEnd",
    "padStart",
    "pop",
    "reduce",
    "reduceRight",
    "repeat",
    "replace",
    "replaceAll",
    "reverse",
    "search",
    "slice",
    "some",
    "sort",
    "splice",
    "startsWith",
    "subarray",
    "substr",
    "substring",
    "test",
    "toExponential",
    "toLowerCase",
    "toSorted",
    "toUpperCase",
    "trim",
    "trimEnd",
    "trimStart",
    "unshift",
    "valueOf",
];

/// A `:=` as an operand.
fn in_parens(first: &str) -> String {
    match first.contains(":=") {
        true => format!("({first})"),
        false => first.to_string(),
    }
}

/// The test that `object` is of the kind `owner` and may declare `method` itself (`first`: `object` where the test
/// reads it first). A plain object without the name has the builtin of `Object.prototype`, so for one of those names
/// its own keys are asked (one with a prototype of its own reads the property); any other name it has or calls in
/// vain. An accessor or a field is asked for by name: a method is the builtin helper's or `_js_dispatch`'s, and so is a field over a method of the name (`dispatched`: some class declares one).
fn declares(owner: Owner, first: &str, object: &str, method: &str, dispatched: bool) -> String {
    let name = py_str(method);
    match owner {
        Owner::Object | Owner::Held if is_object_proto_name(method) => {
            format!("({name} in {object} if type({first}) is dict else isinstance({object}, dict))")
        }
        Owner::Object | Owner::Held => format!("isinstance({first}, dict)"),
        Owner::Late => {
            format!("isinstance({first}, _JsObject) and _js_object_has_own({object}, {name})")
        }
        Owner::Instance if dispatched => format!(
            "{name} in _js_class_names(type({first}), \"_js_own\") and {name} not in _js_class_names(type({object}), \"_js_own_methods\")"
        ),
        Owner::Instance | Owner::Local => {
            format!("{name} in _js_class_names(type({first}), \"_js_own\")")
        }
        Owner::Class => format!(
            "isinstance({first}, type) and hasattr({object}, {})",
            py_str(&format!("_js_s_{method}"))
        ),
    }
}

/// `_js_dispatch(receiver, method, helper, args)` where the receiver may be an object without a prototype, whose
/// TypeError names the callee (`text`, `null_proto_text_arg`): the builtin is given the text, which `_js_dispatch` cannot
/// pass on. The helper reads it for these two kinds and no other: any other receiver's own method is `_js_dispatch`'s to
/// find (J105-G6E: a plain object's too).
pub(super) fn dispatch_with_text(
    receiver: &str,
    method: &str,
    helper: &str,
    text: &str,
    args: &[String],
) -> String {
    let name = py_str(method);
    format!(
        "(lambda _js_o: (lambda *_js_a: {helper}(_js_o, *_js_a, {text})) if type(_js_o) in (_JsObj, _JsNullProto) else lambda *_js_a: _js_dispatch(_js_o, {name}, {helper}, *_js_a))({receiver})({})",
        args.join(", ")
    )
}

/// J105-OC1: a call of a callback method's name some class declares too, a value in its callback slot
/// (`repo.find('a')`, `r.find(id)`).
pub(super) enum SlotCall {
    /// The whole call.
    Whole(String),
    /// `<the object's own call> if <it is one>`, to be followed by `else` and the builtin's call on `given`.
    First { test: String, given: String },
}

/// A function written where it stands: the callback slot's own lowering takes it.
pub(super) fn function_literal(e: &Expression<'_>) -> bool {
    matches!(
        strip(e),
        Expression::ArrowFunctionExpression(_) | Expression::FunctionExpression(_)
    )
}

/// A literal that is no function.
pub(super) fn is_data_literal(e: &Expression<'_>) -> bool {
    matches!(
        strip(e),
        Expression::StringLiteral(_)
            | Expression::NumericLiteral(_)
            | Expression::BooleanLiteral(_)
            | Expression::NullLiteral(_)
            | Expression::TemplateLiteral(_)
            | Expression::ObjectExpression(_)
            | Expression::ArrayExpression(_)
            | Expression::RegExpLiteral(_)
    )
}

/// `_js_f` as the builtin is given it, bound to the `thisArg` `_js_t`; `callback`: the one the call lowered.
fn bound_callback(callback: &str) -> String {
    if callback.starts_with("_js_with_this(_js_callback(") {
        "_js_with_this(_js_callback(_js_f), _js_t)".to_string()
    } else {
        "_js_with_this(_js_f, _js_t)".to_string()
    }
}

/// Nothing proves the receiver a primitive, an array, a Map or a match.
pub(super) fn may_be_object(fact: &super::Fact) -> bool {
    fact.top
        || !(fact.str_
            || fact.num
            || fact.bool_
            || fact.list
            || fact.map
            || fact.match_
            || fact.bigint)
}

impl Lowerer<'_> {
    /// J105-OC3: `receiver.method(callback, thisArg)` where a class declares `method`: its instance and a plain object
    /// are given the two arguments (`written`), the builtin the callback bound to the second.
    pub(super) fn this_arg_dispatch(
        receiver: &str,
        method: &str,
        helper: &str,
        written: &[String],
        callback: &str,
    ) -> String {
        let to = format!("_js_dispatch(_js_o, {}, {helper}", py_str(method));
        format!(
            "(lambda _js_o, _js_f, _js_t: {to}, _js_f, _js_t) if isinstance(_js_o, (_JsObject, dict)) else {to}, {}))({receiver}, {})",
            bound_callback(callback),
            written.join(", ")
        )
    }

    /// The call `receiver.method(raw, ...)` of an instance or a plain object: its own method takes the value as it
    /// is, whatever it is, where the builtin takes a function (`args`, whose first is `raw` checked to be one).
    pub(super) fn slot_value_call(
        &mut self,
        receiver: &str,
        method: &str,
        helper: &str,
        raw: &str,
        args: &[String],
    ) -> SlotCall {
        let name = py_str(method);
        let passed: Vec<&str> = std::iter::once(raw)
            .chain(args.iter().skip(1).map(String::as_str))
            .collect();
        let passed = passed.join(", ");
        // An array, the common receiver of these names, is told first.
        let own = "(_JsObject, dict)";
        if passed.len() <= WRITTEN_TWICE
            && let Some(Reread {
                first,
                name: object,
                given,
            }) = self.reread(receiver, &name)
        {
            let test = format!(
                "_js_dispatch({object}, {name}, {helper}, {passed}) if type({first}) is not list and isinstance({object}, {own})"
            );
            return SlotCall::First { test, given };
        }
        let checked = match args[0].starts_with("_js_callback_member(") {
            true => "_js_callback_member(_js_f, True)",
            false => "_js_callback(_js_f)",
        };
        SlotCall::Whole(format!(
            "(lambda _js_o, _js_f, *_js_a: _js_dispatch(_js_o, {name}, {helper}, _js_f, *_js_a) if isinstance(_js_o, {own}) else _js_dispatch(_js_o, {name}, {helper}, {checked}, *_js_a))({receiver}, {passed})"
        ))
    }

    /// J105-OC3: a plain object holds a function under `method`, whose callback slot may then be given any value.
    pub(super) fn object_slot(&mut self, method: &str) -> bool {
        let owners = self.ctx.owners_of(method, false);
        self.object_asks
            .insert((method.to_string(), false), owners.len());
        owners.contains(&Owner::Held) && stops_at_objects(method)
    }

    /// J105-OC3: an object or a class of the compile has its own `method`, which may keep a callback and call it with
    /// any arguments, none too: an arrow handed to it takes `undefined` for each it is not given.
    pub(super) fn own_may_keep(&mut self, method: &str, class_method: bool) -> bool {
        for plain in [false, true] {
            let owners = self.ctx.owners_of(method, plain);
            self.object_asks
                .insert((method.to_string(), plain), owners.len());
        }
        class_method
            || !self.ctx.owners_of(method, false).is_empty()
            || self.ctx.names_object_method(method)
    }

    /// J105-OC3: a class declared in a function of any module has a method `method`: its instance may be the receiver.
    pub(super) fn local_method(&mut self, method: &str) -> bool {
        let owners = self.ctx.owners_of(method, false);
        self.object_asks
            .insert((method.to_string(), false), owners.len());
        owners.contains(&Owner::Local)
    }

    /// `receiver.method(...)` (`args` lowered) where an object may declare `method` itself and
    /// `builtin` (the builtin's call, given the receiver and the arguments) would answer it wrongly;
    /// `None` where the builtin's own lowering stands. `own`: what the row says of it (`Meaning::own_args`), and
    /// whether its helper takes calls it does not hand on (`Meaning::own_partly`).
    pub(super) fn object_method_call(
        &mut self,
        (callee, arguments): (&Expression<'_>, &[Argument<'_>]),
        method: &str,
        receiver: &Py,
        (own, partly): (Option<(usize, usize)>, bool),
        // J105-OC3: and, where they bind a `thisArg` to the callback, the arguments as the call wrote them.
        (args, written): (&[String], Option<&[String]>),
        builtin: impl Fn(&str, &[String]) -> String,
    ) -> Option<String> {
        let count = arg_count(arguments);
        let fact = receiver.fact();
        // A name of a module function is a function, never a plain object.
        let function = matches!(strip(callee), Expression::StaticMemberExpression(m)
            if matches!(strip(&m.object), Expression::Identifier(id)
                if !self.is_scoped(id.name.as_str()) && self.sigs.contains_key(id.name.as_str())));
        if function || !may_be_object(&fact) {
            return None;
        }
        // An accessor is never the helper's to run; a plain object's own method is where it says so.
        let plain = loses(arguments, own);
        let mut owners = self.ctx.owners_of(method, plain);
        self.object_asks
            .insert((method.to_string(), plain), owners.len());
        // The helper hands each call of its arity on, so it stops loudly at a receiver it does not know; and the
        // runtime gives none but a plain object a name of `Object.prototype`.
        if !partly || is_object_proto_name(method) {
            owners.retain(|o| *o != Owner::Late);
        }
        // Where a class declares the name, the dispatch asks for an object's own function.
        let dispatched = builtin(&receiver.code, &[]).starts_with("_js_dispatch(");
        owners.retain(|o| {
            *o != Owner::Local && (*o != Owner::Held || !dispatched && stops_at_objects(method))
        });
        if owners.is_empty() {
            return None;
        }
        // The property's value, called as JS calls it. V8 prints a receiver that is no name, member
        // or call as `(intermediate value)`, an object literal as one for each property, in braces.
        let text = callee_text(callee)
            .or_else(|| callee_text_opt(callee))
            .unwrap_or_else(|| {
                let object = match strip(callee) {
                    Expression::StaticMemberExpression(m) => strip(&m.object),
                    _ => callee,
                };
                let object = match object {
                    Expression::ObjectExpression(o) => {
                        format!("{{{}}}", "(intermediate value)".repeat(o.properties.len()))
                    }
                    _ => "(intermediate value)".to_string(),
                };
                format!("{object}.{method}")
            });
        let (name, text) = (py_str(method), py_str(&text));
        let read = |object: &str| format!("_js_call_member({object}, {name}, {text}, {count})");
        let passed = written.unwrap_or(args).join(", ");
        let plain = fact.dict_ && !fact.top;
        if plain && !owners.contains(&Owner::Object) && !owners.contains(&Owner::Held) {
            return None;
        }
        if plain && !is_object_proto_name(method) {
            return Some(format!("{}({passed})", read(&receiver.code)));
        }
        let dispatched = self.class_method(method);
        // `first`: the receiver where the question reads it first.
        let asks = |first: &str, object: &str| {
            if plain {
                return format!(
                    "{name} in {} or type({object}) is not dict",
                    in_parens(first)
                );
            }
            let of: Vec<String> = owners
                .iter()
                .enumerate()
                .map(|(at, o)| {
                    declares(
                        *o,
                        if at == 0 { first } else { object },
                        object,
                        method,
                        dispatched,
                    )
                })
                .collect();
            of.join(" or ")
        };
        // The arguments stand in both branches where that is short, and nothing is made to call one.
        if (passed.len() <= WRITTEN_TWICE || written.is_some())
            && let Some(Reread { first, name, given }) = self.reread(&receiver.code, &name)
        {
            return Some(format!(
                "({}({passed}) if {} else {})",
                read(&name),
                asks(&first, &name),
                builtin(&given, args)
            ));
        }
        if written.is_some() {
            return Some(format!(
                "(lambda _js_o, _js_f, _js_t: {}(_js_f, _js_t) if {} else {})({}, {passed})",
                read("_js_o"),
                asks("_js_o", "_js_o"),
                builtin("_js_o", &[bound_callback(&args[0])]),
                receiver.code
            ));
        }
        Some(format!(
            "(lambda _js_o: {} if {} else lambda *_js_a: {})({})({passed})",
            read("_js_o"),
            asks("_js_o", "_js_o"),
            builtin("_js_o", &["*_js_a".to_string()]),
            receiver.code
        ))
    }
}
