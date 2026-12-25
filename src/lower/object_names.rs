//! J105-LM7c, J105-LMF6: the builtin method names an object of this module declares itself, however
//! the name is written (`object_methods.rs` asks a call's receiver where one is declared).
//!
//! A name is written by a literal's key, `o.m = f`, a computed key, a destructuring target
//! (`[o.m] = [f]`), `Object.defineProperty`, `Reflect.defineProperty`, `Reflect.set` and
//! `Object.fromEntries`, and by a key of a text given to `JSON.parse`. (`Object.defineProperties` and `Object.create` take an object whose own
//! keys are noted where it is made.) A computed key spells a name when it is a string literal, a
//! template without expressions, or a `const` bound to one: the binding is looked up when the
//! module is lowered, as a function may write through a `const` declared below it.

use std::collections::HashSet;

use oxc_ast::ast::{
    Argument, ArrayExpressionElement, BinaryOperator, BindingPattern, CallExpression,
    ComputedMemberExpression, Expression, ObjectPropertyKind, VariableDeclaration,
    VariableDeclarationKind,
};

use super::object_methods::function_literal;
use super::{Lowerer, ModuleCtx, is_method_row, strip};
use crate::dictionary;
use crate::dictverify::Json;
use crate::types::Key;

/// What declares a method's name itself, so that a receiver of that kind is asked for its property.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Owner {
    /// A plain object: its own property, a function or an accessor.
    Object,
    /// J105-OC3: a plain object given a function under the name where the text shows it (`{ test: (s) => ... }`): asked
    /// for where the builtin's helper stops at any object (`object_methods::stops_at_objects`), and it may keep a callback.
    Held,
    /// J105-LMX3: anything else that holds properties of its own (a class's instance), given one later: by
    /// any of the ways an object is, or by `this[k] = f`.
    Late,
    /// J105-OC3: an instance of a class declared in a function, whose method another module may be handed.
    Local,
    /// J105-OC11: a plain object given a `toString` the text does not show to be a function: a call of `toString` hands
    /// the helper its callee's text, which V8's TypeError prints (`null_proto_text_arg`).
    Data,
    /// A class's instances: a `get` / `set` member or a field (`Lowerer::note_own_names`).
    Instance,
    /// A class itself: a `static get` / `static set` member or a static field.
    Class,
}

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

/// In the place of a name: `this[k] = f` of a key not known.
const ANY: &str = "*";

impl ModuleCtx {
    /// What in the compile may declare `name` itself, as far as it is lowered; a plain object only
    /// where `plain`.
    pub fn owners_of(&self, name: &str, plain: bool) -> Vec<Owner> {
        let noted = |owner, name: &str| self.object_methods.contains(&(owner, name.to_string()));
        let object = plain && (self.any_object_method || noted(Owner::Object, name));
        let late = object || plain && (noted(Owner::Late, name) || noted(Owner::Late, ANY));
        [
            (Owner::Object, object),
            (Owner::Held, !object && noted(Owner::Held, name)),
            (Owner::Late, late),
            (Owner::Local, noted(Owner::Local, name)),
            (Owner::Data, noted(Owner::Data, name)),
            (Owner::Instance, noted(Owner::Instance, name)),
            (Owner::Class, noted(Owner::Class, name)),
        ]
        .into_iter()
        .filter_map(|(owner, declares)| declares.then_some(owner))
        .collect()
    }

    /// The names an object of the module `lowered` declares. Not `settled`: a round whose facts a
    /// later one may change, so what a key's binding holds is not known yet.
    pub fn note_object_names(&mut self, lowered: &Lowerer<'_>, settled: bool) {
        let (names, any) = lowered.declared_object_names(settled);
        self.object_methods.extend(names);
        self.any_object_method |= any;
    }
}

impl Lowerer<'_> {
    /// An object of this module has its own `name`, whatever it holds: a call of a value that is no
    /// function is Node's TypeError, never the builtin's answer.
    pub(super) fn note_object_name(&mut self, name: &str) {
        self.note_own_name(Owner::Object, name);
    }

    /// J105-OC3: a property `name` of an object holds `value`.
    pub(super) fn note_held(&mut self, name: &str, value: &Expression<'_>) {
        let function = match strip(value) {
            Expression::ArrowFunctionExpression(_) | Expression::FunctionExpression(_) => true,
            Expression::Identifier(id) => {
                !self.is_scoped(id.name.as_str()) && self.sigs.contains_key(id.name.as_str())
            }
            _ => false,
        };
        if function {
            self.note_own_name(Owner::Held, name);
        } else {
            self.note_data(name);
        }
    }

    /// J105-OC11: a property `name` of an object may hold no function.
    pub(super) fn note_data(&mut self, name: &str) {
        if name == "toString" {
            self.note_own_name(Owner::Data, name);
        }
    }

    /// The same of `[key]: value`, `o[key] = value` and a defined property.
    pub(super) fn note_keyed_data(&mut self, key: &Expression<'_>, value: &Expression<'_>) {
        if let Some(KeyText::Text(name)) = self.key_text(key)
            && !function_literal(value)
        {
            self.note_data(&name);
        }
    }

    pub(super) fn note_own_name(&mut self, owner: Owner, name: &str) {
        // A method whose every row is guarded (`charAt`, `fill`) counts for the two J105-OC3 asks about.
        let guarded = matches!(owner, Owner::Held | Owner::Local)
            && dictionary::active()
                .rows_of(&format!(".{name}"))
                .next()
                .is_some();
        if guarded || is_method_row(name) || matches!(name, "call" | "apply" | "bind") {
            self.object_names.insert((owner, name.to_string()));
        }
    }

    /// A class's accessors and fields of a builtin's name: a call of one reads it, then calls what it holds.
    pub(super) fn note_own_names<'n>(
        &mut self,
        owner: Owner,
        names: impl IntoIterator<Item = &'n String>,
    ) {
        for name in names {
            self.note_own_name(owner, name);
        }
    }

    /// `[key]: value`, or a key given to a builtin that defines a property.
    pub(super) fn note_object_key(&mut self, key: &Expression<'_>) {
        match self.key_text(key) {
            Some(KeyText::Text(name)) => self.note_object_name(&name),
            Some(KeyText::Of(binding)) => {
                self.key_reads.insert(binding);
            }
            Some(KeyText::Never) => {}
            None => self.any_object_name = true,
        }
    }

    /// J105-LMF6b: `JSON.parse` of a text written here makes objects with its keys.
    pub(super) fn note_parsed_text(&mut self, c: &CallExpression<'_>) {
        let Some(text) = c.arguments.first().and_then(Argument::as_expression) else {
            return;
        };
        let known = self.key_text(text);
        if !matches!(known, Some(KeyText::Text(_))) {
            // A text not known here may name any method; of a plain object only the inherited ones answer.
            for name in [
                "hasOwnProperty",
                "isPrototypeOf",
                "propertyIsEnumerable",
                "toLocaleString",
                "toString",
            ] {
                self.note_object_name(name);
            }
        }
        if let Some(KeyText::Text(text)) = known
            && let Ok(value) = Json::parse(&text)
        {
            let mut left = vec![value];
            while let Some(value) = left.pop() {
                match value {
                    Json::Arr(items) => left.extend(items),
                    Json::Obj(members) => {
                        for (name, held) in members {
                            self.note_object_name(&name);
                            self.note_data(&name);
                            left.push(held);
                        }
                    }
                    _ => {}
                }
            }
        }
    }

    /// `o[key] = value`, a statement's or a pattern's target.
    pub(super) fn note_computed_write(&mut self, m: &ComputedMemberExpression<'_>) {
        if !self.never_object(&m.object) {
            self.note_object_key(&m.expression);
        } else if matches!(strip(&m.object), Expression::ThisExpression(_)) {
            let name = match self.key_text(&m.expression) {
                Some(KeyText::Text(name)) => name,
                Some(KeyText::Never) => return,
                _ => ANY.to_string(),
            };
            self.object_names.insert((Owner::Late, name));
        }
    }

    /// `e` is never a plain object: an array, a Map, a primitive, an instance's `this`.
    pub(super) fn never_object(&mut self, e: &Expression<'_>) -> bool {
        if self.typed_array(e).is_some() {
            return true;
        }
        match strip(e) {
            Expression::ThisExpression(_) => self.class_this(e),
            Expression::Identifier(id) => self
                .var_key(id.name.as_str())
                .and_then(|key| self.current(&key))
                .is_some_and(|f| f.top || f.list || f.map || f.str_ || f.num || f.match_),
            _ => false,
        }
    }

    /// `Object.<method>(...)` / `Reflect.<method>(...)` of the host's globals.
    pub(super) fn note_defining_call(&mut self, method: &str, c: &CallExpression<'_>) {
        let at = |i: usize| c.arguments.get(i).and_then(Argument::as_expression);
        match method {
            "defineProperty" | "set" => match at(1) {
                Some(key) => {
                    self.note_object_key(key);
                    // `{ value: v }`, or what `Reflect.set` writes.
                    match at(2).map(strip) {
                        Some(Expression::ObjectExpression(o)) if method == "defineProperty" => {
                            for property in &o.properties {
                                if let ObjectPropertyKind::ObjectProperty(p) = property
                                    && p.key.is_specific_static_name("value")
                                {
                                    self.note_keyed_data(key, &p.value);
                                }
                            }
                        }
                        Some(value) if method == "set" => self.note_keyed_data(key, value),
                        _ => {}
                    }
                }
                None => self.any_object_name = true,
            },
            "fromEntries" => {
                let Some(Expression::ArrayExpression(entries)) = at(0).map(strip) else {
                    self.any_object_name = true;
                    return;
                };
                for entry in &entries.elements {
                    let key = match entry.as_expression().map(strip) {
                        Some(Expression::ArrayExpression(pair)) => pair
                            .elements
                            .first()
                            .and_then(ArrayExpressionElement::as_expression),
                        _ => None,
                    };
                    match key {
                        Some(key) => self.note_object_key(key),
                        None => self.any_object_name = true,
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
                // An optimistic fact (`Fact::top`) is a number until a later round knows it.
                if !self.const_keys.contains_key(&key)
                    && self.current(&key).is_some_and(|f| f.top || f.num)
                {
                    return Some(KeyText::Never);
                }
                Some(KeyText::Of(key))
            }
            _ => None,
        }
    }

    /// Every name an object or a class of this module declares, once the module is lowered, and whether
    /// an object may have any name: a key not known writes one.
    fn declared_object_names(&self, settled: bool) -> (HashSet<(Owner, String)>, bool) {
        let mut names = self.object_names.clone();
        let mut any = self.any_object_name;
        for read in &self.key_reads {
            let mut at = read;
            // A `const` bound to a `const`: each step is another binding.
            for _ in 0..=self.const_keys.len() {
                match self.const_keys.get(at) {
                    Some(KeyText::Of(next)) => at = next,
                    Some(KeyText::Text(name)) => {
                        names.insert((Owner::Object, name.clone()));
                        break;
                    }
                    Some(KeyText::Never) => break,
                    None => {
                        any |= settled;
                        break;
                    }
                }
            }
        }
        (names, any)
    }
}
