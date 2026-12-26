//! J105-MYC2: which `startsWith` / `endsWith` calls are only tested, never kept.
//!
//! mypyc answers a C `int` for `s.startswith("a")` on a receiver it knows to be a `str`, and in a function with
//! no annotation it keeps that `int` as the value: `1` for `true`. A tuple of prefixes takes its other
//! primitive, which answers a `bool` (`tests/myc2_compiled_values.rs` holds both). A test reads `1` and `True` alike,
//! so only an answer that is kept is written with the tuple. J105-PT103: an `&&` or `||` that is only tested
//! is noted the same way (`tested_logical`).

use super::rows::all_core;
use super::{AND, Lowerer, OR, Py, strip};
use oxc_ast::ast::{Expression, LogicalExpression, LogicalOperator};
use oxc_span::Span;

impl Lowerer<'_> {
    /// `e` stands where its answer is only tested: note the calls, and the operators, that answer for it.
    pub(super) fn only_tested(&mut self, e: &Expression<'_>) {
        // A host's own row of the test is handed the value itself.
        if !all_core("truthy") || !all_core("!") {
            return;
        }
        match strip(e) {
            Expression::CallExpression(c) => {
                self.tested_calls.insert(c.span);
            }
            Expression::LogicalExpression(l) if l.operator != LogicalOperator::Coalesce => {
                self.tested_calls.insert(l.span);
                self.only_tested(&l.left);
                self.only_tested(&l.right);
            }
            Expression::ConditionalExpression(c) => {
                self.only_tested(&c.consequent);
                self.only_tested(&c.alternate);
            }
            _ => {}
        }
    }

    /// J105-PT103: `l`, an `&&` or `||` that is only tested, of two operands lowered: the test of `a && b` is the test
    /// of `a` and that of `b`, so it is written as Python's own `and`, without a function for the right side.
    pub(super) fn tested_logical(
        &mut self,
        l: &LogicalExpression<'_>,
        left: &Py,
        right: &Py,
    ) -> Option<Py> {
        let (word, prec) = match l.operator {
            LogicalOperator::And => ("and", AND),
            LogicalOperator::Or => ("or", OR),
            LogicalOperator::Coalesce => return None,
        };
        if !self.tested_calls.contains(&l.span) {
            return None;
        }
        let left = self.truthy(left.clone(), &l.left);
        let right = self.truthy(right.clone(), &l.right);
        let code = format!("{} {word} {}", left.at(prec), right.at(prec + 1));
        Some(Py::boolean(code, prec))
    }

    /// The one argument of Python's `startswith` / `endswith` in the call at `call`.
    pub(super) fn affix(&self, literal: &str, call: Span) -> String {
        if self.tested_calls.contains(&call) {
            literal.to_string()
        } else {
            format!("({literal},)")
        }
    }
}
