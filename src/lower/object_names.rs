//! J105-LM7c, J105-LMF6: the builtin method names an object of this module declares itself, however
//! the name is written (`object_methods.rs` asks a call's receiver where one is declared).
//!
//! A name is written by a literal's key, `o.m = f`, a computed key, a destructuring target
//! (`[o.m] = [f]`), `Object.defineProperty`, `Reflect.defineProperty`, `Reflect.set` and
//! `Object.fromEntries`. (`Object.defineProperties` and `Object.create` take an object whose own
//! keys are noted where it is made.) A computed key spells a name when it is a string literal, a
//! template without expressions, or a `const` bound to one: the binding is looked up when the
//! module is lowered, as a function may write through a `const` declared below it.

use std::collections::HashSet;

use oxc_ast::ast::{
    Argument, ArrayExpressionElement, BinaryOperator, BindingPattern, CallExpression,
    ComputedMemberExpression, Expression, VariableDeclaration, VariableDeclarationKind,
};

use super::{Lowerer, is_method_row, strip};
use crate::types::Key;

/// What ToPropertyKey of a key expression answers.
#[derive(Clone, Debug)]
pub enum KeyText {
    /// This text.
    Text(String),
    /// The value of this binding (`Lowerer::const_keys`).
    Of(Key),
    /// Never the name of a method: a number's digits, `true`, a symbol, a `typeof` answer.
    Never,
}

impl Lowerer<'_> {
    /// An object of this module has its own `name`, whatever it holds: a call of a value that is no
    /// function is Node's TypeError, never the builtin's answer.
    pub(super) fn note_object_name(&mut self, name: &str) {
        if (is_method_row(name) || matches!(name, "call" | "apply" | "bind"))
            && !self.object_names.contains(name)
        {
            self.object_names.insert(name.to_string());
        }
    }

    /// `[key]: value`, or a key given to a builtin that defines a property.
    pub(super) fn note_object_key(&mut self, key: &Expression<'_>) {
        match self.key_text(key) {
            Some(KeyText::Text(name)) => self.note_object_name(&name),
            Some(KeyText::Of(binding)) => {
                self.key_reads.insert(binding);
            }
            Some(KeyText::Never) | None => {}
        }
    }

    /// `o[key] = value`, a statement's or a pattern's target.
    pub(super) fn note_computed_write(&mut self, m: &ComputedMemberExpression<'_>) {
        self.note_object_key(&m.expression);
    }

    /// `Object.<method>(...)` / `Reflect.<method>(...)` of the host's globals.
    pub(super) fn note_defining_call(&mut self, method: &str, c: &CallExpression<'_>) {
        let at = |i: usize| c.arguments.get(i).and_then(Argument::as_expression);
        match method {
            "defineProperty" | "set" => {
                if let Some(key) = at(1) {
                    self.note_object_key(key);
                }
            }
            "fromEntries" => {
                let Some(Expression::ArrayExpression(entries)) = at(0).map(strip) else {
                    return;
                };
                for entry in &entries.elements {
                    if let Some(Expression::ArrayExpression(pair)) =
                        entry.as_expression().map(strip)
                        && let Some(key) = pair
                            .elements
                            .first()
                            .and_then(ArrayExpressionElement::as_expression)
                    {
                        self.note_object_key(key);
                    }
                }
            }
            _ => {}
        }
    }

    /// The `const`s of a declaration whose values a key may read.
    pub(super) fn note_const_keys(&mut self, v: &VariableDeclaration<'_>) {
        if v.kind == VariableDeclarationKind::Const {
            for d in &v.declarations {
                if let BindingPattern::BindingIdentifier(id) = &d.id {
                    self.note_const_key(id.name.as_str(), d.init.as_ref());
                }
            }
        }
    }

    /// `const name = init`, bound already.
    pub(super) fn note_const_key(&mut self, name: &str, init: Option<&Expression<'_>>) {
        if let Some(text) = init.and_then(|init| self.key_text(init))
            && let Some(key) = self.var_key(name)
        {
            self.const_keys.insert(key, text);
        }
    }

    /// `None`: not known.
    fn key_text(&mut self, e: &Expression<'_>) -> Option<KeyText> {
        match strip(e) {
            Expression::StringLiteral(s) => Some(
                s.value
                    .as_str()
                    .map_or(KeyText::Never, |text| KeyText::Text(text.to_string())),
            ),
            Expression::TemplateLiteral(t) if t.expressions.is_empty() => Some(
                t.quasis
                    .first()
                    .and_then(|q| q.value.cooked.as_ref())
                    .and_then(|cooked| cooked.as_str())
                    .map_or(KeyText::Never, |text| KeyText::Text(text.to_string())),
            ),
            Expression::NumericLiteral(_)
            | Expression::BooleanLiteral(_)
            | Expression::NullLiteral(_)
            | Expression::UnaryExpression(_)
            | Expression::UpdateExpression(_) => Some(KeyText::Never),
            // Every binary operator but `+` answers a number, a BigInt or a boolean.
            Expression::BinaryExpression(b) if b.operator != BinaryOperator::Addition => {
                Some(KeyText::Never)
            }
            e if self.is_symbol_expr(e) => Some(KeyText::Never),
            Expression::Identifier(id) => {
                let key = self.var_key(id.name.as_str())?;
                if self.current(&key).is_some_and(|f| !f.top && f.num) {
                    return Some(KeyText::Never);
                }
                Some(KeyText::Of(key))
            }
            _ => None,
        }
    }

    /// Every name an object of this module declares, once the module is lowered.
    pub fn declared_object_names(&self) -> HashSet<String> {
        let mut names = self.object_names.clone();
        for read in &self.key_reads {
            let mut at = read;
            // A `const` bound to a `const`: each step is another binding.
            for _ in 0..=self.const_keys.len() {
                match self.const_keys.get(at) {
                    Some(KeyText::Of(next)) => at = next,
                    Some(KeyText::Text(name)) => {
                        names.insert(name.clone());
                        break;
                    }
                    Some(KeyText::Never) | None => break,
                }
            }
        }
        names
    }
}
