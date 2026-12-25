//! J105-MYC2: which `startsWith` / `endsWith` calls are only tested, never kept.
//!
//! mypyc answers a C `int` for `s.startswith("a")` on a receiver it knows to be a `str`, and in a function with
//! no annotation it keeps that `int` as the value: `1` for `true`. A tuple of prefixes takes its other
//! primitive, which answers a `bool` (`tests/myc2_compiled_values.rs` holds both). A test reads `1` and `True` alike,
//! so only an answer that is kept is written with the tuple.

use super::rows::all_core;
use super::{Lowerer, strip};
use oxc_ast::ast::{Expression, LogicalOperator};
use oxc_span::Span;

impl Lowerer<'_> {
    /// `e` stands where its answer is only tested: note the calls that answer for it.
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

    /// The one argument of Python's `startswith` / `endswith` in the call at `call`.
    pub(super) fn affix(&self, literal: &str, call: Span) -> String {
        if self.tested_calls.contains(&call) {
            literal.to_string()
        } else {
            format!("({literal},)")
        }
    }
}
