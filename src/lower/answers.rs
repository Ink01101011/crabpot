//! J105-LM8 (M28): what a dictionary row says of its answer (`returns`, `fresh`) as the facts the site's
//! value carries (dictionary.md 2.7, R). A row says it, `dict verify` holds Node to it, and nothing here
//! reads a method's name.

use super::{Fact, Lowerer, Py, Ret, returned};
use crate::dictionary::{Meaning, Returns};

/// J105-DX2: what a dictionary row's `returns` lets the lowering assume (`Ret`); `function` (VR)
/// has no fact yet.
/// J105-DTX (DTR M1, driver ruling 2026-12-22): what a row's site claims of its answer. A method
/// row of `Date.prototype` (`protos = ["Date"]`) claims its `returns` only for a Date: on any other
/// receiver its helper calls the receiver's own method and passes the answer through, as Node
/// does, and no receiver is proven a Date here, so the site claims no type.
pub(super) fn row_ret(row: &Meaning) -> Ret {
    if matches!(row.protos.as_slice(), [p] if p == "Date") {
        Ret::Any
    } else {
        ret_of(row.returns)
    }
}

/// J105-LM8: whether no object's own method can answer a call on `receiver`: a primitive, or an array,
/// Map or Set the lowering proved (`own` is one of these that nothing else reaches; no property is
/// written on it).
fn is_builtins(receiver: &Py) -> bool {
    receiver.is_str
        || receiver.is_num
        || receiver.is_bool
        || receiver.is_big
        || receiver.is_list
        || receiver.is_map
        || receiver.is_set
        || receiver.own
}

pub(super) fn ret_of(returns: Option<Returns>) -> Ret {
    match returns {
        Some(Returns::Boolean) => Ret::Bool,
        Some(Returns::String) => Ret::Str,
        Some(Returns::Number) => Ret::Num,
        Some(Returns::Array | Returns::ArrayOfString) => Ret::List,
        Some(Returns::Match) => Ret::Match,
        // J105-LM0a (R1): `undefined`, `bigint`, `proto` and `same` carry their facts where a row
        // writes the site (`rows.rs` `write`); the lowering's own code for a row sets its own.
        // J105-LM8 (R): the forms of the receiver say nothing without it (`answered`).
        Some(
            Returns::Any
            | Returns::Function
            | Returns::Undefined
            | Returns::Bigint
            | Returns::Proto
            | Returns::Same
            | Returns::SameAsReceiver
            | Returns::ElementOfReceiver,
        )
        | None => Ret::Any,
    }
}

impl Lowerer<'_> {
    /// J105-GF2: the answer of `row`'s call on `args` may be the first argument's own symbol method's
    /// (`'a,b'.split({ [Symbol.split]: () => 1 })`), so the site claims nothing of it. A primitive has none, and a regex
    /// is given none (the write is refused at run time).
    pub(super) fn symbol_answers(&self, row: &Meaning, args: &[Py]) -> bool {
        let builtin = |p: &Py| {
            p.is_str || p.is_num || p.is_bool || p.is_big || p.code.starts_with("_js_regexp_")
        };
        row.own_symbol && self.ctx.symbol_methods && !args.first().is_some_and(builtin)
    }
}

/// The value of `receiver.name(...)` written as `code` by `row`: what `row` says of its answer on
/// this receiver.
pub(super) fn answered(row: &Meaning, receiver: &Py, code: String) -> Py {
    // The helper passes on what an object's own method answers (`{ split: () => 1 }.split(',')`).
    if row.own_method && !is_builtins(receiver) {
        return Py {
            usual: row_ret(row),
            ..Py::atom(code)
        };
    }
    let result = returned(row_ret(row), code);
    match made_of(row, receiver) {
        Some(fact) => result.with_fact(Some(&fact)),
        None => result,
    }
}

/// J105-LM8 (R): what the answer is made of, where `row` says it of the receiver. None: nothing beyond
/// `row_ret`; an optimistic receiver proves nothing.
fn made_of(row: &Meaning, receiver: &Py) -> Option<Fact> {
    if receiver.top {
        return None;
    }
    let array = |elem: Option<Box<Fact>>| Fact {
        list: true,
        own: row.fresh,
        elem,
        ..Fact::default()
    };
    match row.returns? {
        // J94-5P (G6-13): what the receiver's elements are proven to be, the answer's are too.
        // `[]` of `own` elements that never got one (`top`) is told on only by a new array.
        Returns::SameAsReceiver if receiver.is_list => {
            Some(array(receiver.elem.clone().filter(|e| row.fresh || !e.top)))
        }
        Returns::ElementOfReceiver if receiver.is_map => map_value(receiver),
        // J94-4P: each part is an exact `str` (`str.split`, or `_js_from_units`).
        Returns::ArrayOfString if receiver.is_str => Some(array(Some(Box::new(Fact::str_())))),
        _ => None,
    }
}

/// J91-3 (#341): a value of a Map whose entries are proven `[K, V]` pairs is a `V`, or `undefined`.
fn map_value(receiver: &Py) -> Option<Fact> {
    let undefined = Fact {
        is_undef: true,
        ..Fact::default()
    };
    let entry = receiver.elem.as_deref()?;
    if entry.top {
        // No entry was ever set.
        return Some(undefined);
    }
    let value = entry.tuple.as_ref().filter(|t| t.len() == 2)?[1].shallow();
    Some(value.meet(&undefined))
}
