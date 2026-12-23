//! J105-G1B (row 1): `Array.prototype`'s methods read as values.
//!
//! lodash-es reads `var arrayProto = Array.prototype; var splice = arrayProto.splice;` and calls
//! `splice.call(data, index, 1)`; events reads `[].slice.call(arguments)`. `Array.prototype` itself is the
//! runtime's identity stand-in (`_js_builtin_prototype("Array")`, row `array.prototype.value`), through which a read answers nothing
//! the subset models, so it is written as a value only where every use is known:
//!
//! - a module-level `var` / `let` / `const X = Array.prototype` whose every other mention in the module is a
//!   member read `X.name` (not a write, not passed along) is an alias: the declaration binds the stand-in, and
//!   each `X.name` is read as `Array.prototype.name` is;
//! - `Array.prototype.name`, `X.name` and `[].name` read as a value is `_js_ob_array_method(name)` (`_object.py`):
//!   one object per method, `typeof` "function", Node's `name` and `length`, and called with `this` an array
//!   (`.call` / `.apply`) that array's method (the dictionary row's helper). A method `_JS_OB_ARRAY_METHODS`
//!   does not list is refused by name (through `[]`, the ordinary read); any other `this` stops loudly at run time;
//! - `[].slice.call(arguments)` / `Array.prototype.slice.call(arguments)` in a function that owns its
//!   `arguments` is a new list of them, as `Array.from(arguments)` is.

use oxc_ast::ast::{Argument, ArrayExpression, CallExpression, Expression, StaticMemberExpression};
use oxc_span::GetSpan;

use super::{Lowerer, Py, ident_refs, strip};
use crate::pyfmt::py_str;

/// The methods `_js_ob_array_method` answers (`_JS_OB_ARRAY_METHODS` in `_object.py`).
const METHODS: &[&str] = &["slice", "splice", "push"];

/// The methods of `Array.prototype` (Node v26.13.0's own keys that are functions, but `constructor`): a
/// member of one of these names read through an alias or `[]` is a method value; any other name keeps the
/// ordinary read.
const ARRAY_PROTO_METHODS: &[&str] = &[
    "at",
    "concat",
    "copyWithin",
    "entries",
    "every",
    "fill",
    "filter",
    "find",
    "findIndex",
    "findLast",
    "findLastIndex",
    "flat",
    "flatMap",
    "forEach",
    "includes",
    "indexOf",
    "join",
    "keys",
    "lastIndexOf",
    "map",
    "pop",
    "push",
    "reduce",
    "reduceRight",
    "reverse",
    "shift",
    "slice",
    "some",
    "sort",
    "splice",
    "toLocaleString",
    "toReversed",
    "toSorted",
    "toSpliced",
    "toString",
    "unshift",
    "values",
    "with",
];

impl Lowerer<'_> {
    /// `e` is `Array.prototype`, `Array` the unshadowed global.
    fn is_array_prototype(&self, e: &Expression<'_>) -> bool {
        matches!(strip(e), Expression::StaticMemberExpression(p) if self.is_array_prototype_member(p))
    }

    fn is_array_prototype_member(&self, p: &StaticMemberExpression<'_>) -> bool {
        !p.optional
            && p.property.name == "prototype"
            && matches!(strip(&p.object), Expression::Identifier(id)
                if id.name == "Array" && self.names_global("Array"))
    }

    /// Module pre-scan: `name` (a module-level binding) bound to `init`. An alias of `Array.prototype` is
    /// recorded when every other mention of `name` in the module text is a member read `name.key`.
    pub(super) fn note_array_proto_alias(
        &mut self,
        name: &str,
        decl_at: u32,
        init: Option<&Expression<'_>>,
    ) {
        let Some(init) = init else {
            return;
        };
        if !self.is_array_prototype(init) {
            return;
        }
        let src = self.src;
        let b = src.as_bytes();
        let next = |mut j: usize| {
            while j < b.len() && b[j].is_ascii_whitespace() {
                j += 1;
            }
            j
        };
        let ident = |c: u8| c.is_ascii_alphanumeric() || c == b'_' || c == b'$' || c >= 0x80;
        let only_reads = ident_refs(src, name).into_iter().all(|at| {
            if at == decl_at as usize {
                return true;
            }
            // `name . key` and then no assignment (`=` that is not `==`, a compound one, `++` / `--`).
            let dot = next(at + name.len());
            if b.get(dot) != Some(&b'.') || b.get(dot + 1) == Some(&b'.') {
                return false;
            }
            let mut j = next(dot + 1);
            if !b.get(j).is_some_and(|&c| ident(c)) {
                return false;
            }
            while j < b.len() && ident(b[j]) {
                j += 1;
            }
            let k = next(j);
            let rest = &src[k..];
            let assigns = (rest.starts_with('=') && !rest.starts_with("=="))
                || [
                    "+=", "-=", "*=", "/=", "%=", "**=", "<<=", ">>=", "&=", "|=", "^=", "&&=",
                    "||=", "??=", "++", "--",
                ]
                .iter()
                .any(|op| rest.starts_with(op));
            !assigns
        });
        if only_reads {
            self.array_proto_aliases.insert(name.to_string());
            self.array_proto_inits.insert(init.span().start);
        }
    }

    /// `object` names the alias of `Array.prototype` here (not shadowed by an inner binding).
    fn array_proto_alias(&self, object: &Expression<'_>) -> bool {
        matches!(strip(object), Expression::Identifier(id)
            if self.array_proto_aliases.contains(id.name.as_str()) && !self.is_scoped(id.name.as_str()))
    }

    /// `[]`, the empty array literal.
    fn empty_array(object: &Expression<'_>) -> bool {
        matches!(strip(object), Expression::ArrayExpression(a) if is_empty(a))
    }

    /// `m` is a method of `Array.prototype` read through `Array.prototype`, an alias of it or `[]`.
    pub(super) fn array_proto_method_read(&self, m: &StaticMemberExpression<'_>) -> bool {
        !m.optional
            && ARRAY_PROTO_METHODS.contains(&m.property.name.as_str())
            && (self.is_array_prototype(&m.object)
                || self.array_proto_alias(&m.object)
                || Self::empty_array(&m.object))
    }

    /// `m` read as a value: the alias declaration's `Array.prototype` (the stand-in), or a method of it
    /// (`_js_ob_array_method`); `None` for any other member.
    pub(super) fn array_proto_member(&mut self, m: &StaticMemberExpression<'_>) -> Option<Py> {
        if self.array_proto_inits.contains(&m.span.start)
            && self.is_array_prototype_member(m)
            // J105-LM1b: its row, `array.prototype.value`.
            && let Some(py) = self.member_row("Array", "prototype", m.span)
        {
            return Some(Py { pure: true, ..py });
        }
        if !self.array_proto_method_read(m) {
            return None;
        }
        let name = m.property.name.as_str();
        if !METHODS.contains(&name) {
            // `[].map` keeps the ordinary read (`typeof [].map`; read as a value, the runtime's loud stop);
            // through `Array.prototype` or its alias the stand-in would answer nothing, so it is refused.
            if Self::empty_array(&m.object) {
                return None;
            }
            return Some(self.refuse(m.span, format!("Array.prototype.{name} read as a value")));
        }
        let method = Py {
            pure: true,
            ..Py::atom(format!("_js_ob_array_method({})", py_str(name)))
        };
        Some(self.alias_of_proto(&m.object, name, method))
    }

    /// `[].slice.call(arguments)` (or through `Array.prototype` / an alias) in a function that owns its
    /// `arguments`: a new list of them.
    pub(super) fn array_slice_of_arguments(
        &mut self,
        c: &CallExpression<'_>,
        m: &StaticMemberExpression<'_>,
    ) -> Option<Py> {
        let Expression::StaticMemberExpression(inner) = strip(&m.object) else {
            return None;
        };
        if m.property.name != "call"
            || inner.property.name != "slice"
            || !self.array_proto_method_read(inner)
            || !self.arguments_fn
        {
            return None;
        }
        match c.arguments.as_slice() {
            [Argument::SpreadElement(_)] => None,
            [arg] if arg.as_expression().is_some_and(|e| self.is_arguments(e)) => {
                let list = Py::atom(format!("list({})", self.args_now()));
                Some(self.alias_of_proto(&inner.object, "slice", list))
            }
            _ => None,
        }
    }
}

fn is_empty(a: &ArrayExpression<'_>) -> bool {
    a.elements.is_empty()
}
