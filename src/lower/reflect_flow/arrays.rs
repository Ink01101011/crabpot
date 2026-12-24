//! J105-G1CXe (`reflect_flow.rs`): the `[]` literals a computed-key write whose key is not proven can
//! reach (`set([], '[1]', 9)`, lodash-es): such a write may land past the end and leave holes, which a
//! plain `list` cannot carry, so the literal starts as a `_JsHoleyArray` (`Plan::lists`).
//!
//! The write (`INDEX`) counts only where nothing says what its key is: a primitive the walk sees
//! made is none, and in a TypeScript module neither is a key whose type is not a written `any`. A
//! site is reached by a write of its own module (`INDEX` flows back to it), or it leaves (`ESC`,
//! `LEAK`) in a unit with such a write on a receiver the walk does not know. A site missed is the
//! runtime's loud stop, a site too many costs speed.

use oxc_ast::ast::*;

use super::*;

/// The `Array.prototype` methods that hand their receiver to nothing.
const QUIET: &[&str] = &[
    "at",
    "concat",
    "entries",
    "flat",
    "includes",
    "indexOf",
    "join",
    "keys",
    "lastIndexOf",
    "pop",
    "push",
    "shift",
    "slice",
    "splice",
    "toReversed",
    "toSorted",
    "toSpliced",
    "toString",
    "unshift",
    "values",
    "with",
];

/// Those that hand it to a callback, and after how many other arguments.
const CALLBACK: &[(&str, usize)] = &[
    ("every", 2),
    ("filter", 2),
    ("find", 2),
    ("findIndex", 2),
    ("findLast", 2),
    ("findLastIndex", 2),
    ("flatMap", 2),
    ("forEach", 2),
    ("map", 2),
    ("reduce", 3),
    ("reduceRight", 3),
    ("some", 2),
];

/// Those that answer it.
const ANSWERS: &[&str] = &["copyWithin", "fill", "reverse", "sort"];

impl<'a> Walk<'a> {
    /// What the method call `c`, whose answer goes to `to`, is to its receiver if that is an array.
    pub(super) fn array_method(&self, c: &CallExpression<'_>, to: Use) -> u16 {
        let Some(name) = strip(&c.callee)
            .as_member_expression()
            .and_then(|m| m.static_property_name()?.as_str())
        else {
            return LEAK;
        };
        let quiet = QUIET.contains(&name)
            || ANSWERS.contains(&name) && to.flags == 0 && to.node.is_none()
            || CALLBACK.iter().any(|(method, before)| {
                *method == name && self.takes(c.arguments.first(), *before)
            });
        if quiet { 0 } else { LEAK }
    }

    /// `callback` is a function that sees at most its first `before` arguments.
    fn takes(&self, callback: Option<&Argument<'_>>, before: usize) -> bool {
        let params = match callback.and_then(|a| a.as_expression()).map(strip) {
            Some(Expression::ArrowFunctionExpression(f)) => &f.params,
            Some(Expression::FunctionExpression(f))
                if ident_refs(f.span.source_text(self.text), "arguments").is_empty() =>
            {
                &f.params
            }
            _ => return false,
        };
        params.rest.is_none() && params.items.len() <= before
    }

    /// The key of a computed-key write is declared `any`, or cast to it.
    pub(super) fn any_key(&self, e: &Expression<'_>) -> bool {
        match e {
            Expression::TSAsExpression(e) => is_any(&e.type_annotation),
            Expression::TSTypeAssertion(e) => is_any(&e.type_annotation),
            Expression::TSNonNullExpression(e) => self.any_key(&e.expression),
            Expression::ParenthesizedExpression(e) => self.any_key(&e.expression),
            Expression::Identifier(id) => self
                .resolve(id.name.as_str(), self.scope)
                .is_some_and(|n| self.anys.contains(&n)),
            _ => false,
        }
    }

    /// `to` is where the name annotated `annotation` is bound.
    pub(super) fn note_any(&mut self, annotation: Option<&TSTypeAnnotation<'_>>, to: Use) {
        if let Some(n) = to.node
            && annotation.is_some_and(|t| is_any(&t.type_annotation))
        {
            self.anys.insert(n);
        }
    }
}

fn is_any(t: &TSType<'_>) -> bool {
    matches!(t, TSType::TSAnyKeyword(_))
}

/// `f.apply(t, list)` and `f.apply.call(f, t, list)`: which argument is only read as a list.
pub(super) fn apply_list(callee: &Expression<'_>) -> Option<usize> {
    let Expression::StaticMemberExpression(m) = callee else {
        return None;
    };
    match m.property.name.as_str() {
        "apply" if global(&m.object) == Some("Reflect") => Some(2),
        "apply" => Some(1),
        "call" => apply_list(strip(&m.object)).map(|_| 2),
        _ => None,
    }
}
