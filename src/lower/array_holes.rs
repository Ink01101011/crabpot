//! J105-G1B (row 3): an array literal with a hole (`[, -0]`, `[a, , b]`, `[a, ,]`). Each elision is a slot of
//! `_js_ob_array_holes` (`_object.py`), the `_JsHoleyArray` that `new Array(n)` makes (ADLC B3 #27): a hole
//! reads as `undefined`, `in` / `Object.keys` / `Object.hasOwn` leave it out, JSON writes `null`, and what
//! tells a hole from `undefined` stops outside the subset at run time while one is left. As `new Array(n)`'s,
//! the value carries the list fact (a `_JsHoleyArray` is a `list`). A literal with a hole beside a spread element
//! is refused (`array hole`).

use oxc_ast::ast::ArrayExpression;

use super::{Lowerer, Py};
use crate::pyfmt::py_str;

impl Lowerer<'_> {
    /// `a`'s value: `items` the code of its elements in order, `holes` the slot of each elision (counted
    /// among the slots before it).
    pub(super) fn array_with_holes(
        &mut self,
        a: &ArrayExpression<'_>,
        holes: &[usize],
        items: Vec<String>,
        spread: bool,
    ) -> Py {
        // The refusal keeps its sentence (`array hole`, C07 in classify.py) for the one form left.
        if spread {
            return self.refuse(a.span, "array hole");
        }
        let slots = items.len() + holes.len();
        let mut pattern = String::with_capacity(slots);
        let mut next_hole = holes.iter().peekable();
        let mut seen_items = 0;
        for _ in 0..slots {
            if next_hole.peek().is_some_and(|&&h| h == seen_items) {
                next_hole.next();
                pattern.push('1');
            } else {
                pattern.push('0');
                seen_items += 1;
            }
        }
        let mut args = vec![py_str(&pattern)];
        args.extend(items);
        // The list fact (`isinstance(v, list)`, which a `_JsHoleyArray` meets): every inline path for a list
        // either tests `type(xs) is list` or is hole-correct (`array_holey`'s note), so a method row guarded
        // on an array receiver is chosen as for any array.
        Py {
            pure: false,
            is_list: true,
            ..Py::atom(format!("_js_ob_array_holes({})", args.join(", ")))
        }
    }

    /// J105-G1CXe: a `[]` a write past the end may reach (`reflect::Plan::lists`): an array that can hold
    /// holes, without one yet. It has the list fact only: a hole answers `undefined`, whatever the
    /// elements written are.
    pub(super) fn growable_array(&mut self) -> Py {
        self.str_spread = None;
        Py {
            pure: false,
            is_list: true,
            ..Py::atom("_js_array_holey(0)")
        }
    }
}
