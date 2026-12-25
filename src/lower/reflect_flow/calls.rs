//! J105-G1CXa (`reflect_flow.rs`): calls: the host statics that only read their arguments (D1-D4), a function of the
//! module (D3), anything else (E1, E4).

use oxc_ast::ast::*;

use super::arrays::apply_list;
use super::*;

impl<'a> Walk<'a> {
    pub(super) fn args(&mut self, args: &'a [Argument<'a>], to: Use) {
        for a in args {
            match a {
                Argument::SpreadElement(s) => self.expr(&s.argument, Use::flag(ITER)),
                a => match a.as_expression() {
                    Some(e) => self.expr(e, to),
                    None => self.opaque = true,
                },
            }
        }
    }

    pub(super) fn call(&mut self, c: &'a CallExpression<'a>, to: Use) {
        let callee = strip(&c.callee);
        if let Expression::StaticMemberExpression(m) = callee
            && let Some(host) = global(&m.object)
            && self.host_call(host, m.property.name.as_str(), c, to)
        {
            return;
        }
        // `Object.prototype.hasOwnProperty.call(o, k)`.
        if let Expression::StaticMemberExpression(call) = callee
            && call.property.name == "call"
            && let Expression::StaticMemberExpression(method) = strip(&call.object)
            && matches!(
                method.property.name.as_str(),
                "hasOwnProperty" | "propertyIsEnumerable"
            )
            && let Expression::StaticMemberExpression(proto) = strip(&method.object)
            && proto.property.name == "prototype"
            && global(&proto.object) == Some("Object")
        {
            self.host("Object");
            self.args(&c.arguments, Use::flag(COERCE));
            self.value(Made::Other, to);
            return;
        }
        // What an untyped value answers is one too (J105-G1K).
        let node = self.whole(to);
        match callee {
            Expression::Identifier(id) => {
                let name = id.name.as_str();
                let host = match name {
                    "Boolean" => Some(("Boolean", 0)),
                    "Number" => Some(("Number", COERCE)),
                    "String" => Some(("String", COERCE)),
                    "isNaN" => Some(("isNaN", COERCE)),
                    "parseFloat" => Some(("parseFloat", COERCE)),
                    "parseInt" => Some(("parseInt", COERCE)),
                    _ => None,
                };
                if let Some((host, flags)) = host {
                    // `String(symbol)` answers a string too.
                    self.host(host);
                    self.args(&c.arguments, Use::flag(flags));
                    self.value(Made::Primitive, to);
                    return;
                }
                if name == "Array" {
                    self.host("Array");
                    self.args(&c.arguments, Use::flag(ESC));
                    self.value(Made::Array, to);
                    return;
                }
                self.called.push((name, self.scope, c.span.start));
                let cast = if is_cast(&c.callee) { UNTYPED } else { 0 };
                if name == "eval" {
                    self.opaque = true;
                }
                let callee = Use { flags: cast, node };
                self.reads.push((name, self.scope, callee, id.span.start));
                if c.arguments.iter().any(|a| a.is_spread()) {
                    self.args(&c.arguments, Use::flag(ESC));
                } else {
                    let mut nodes = Vec::new();
                    for a in &c.arguments {
                        let n = self.make(None, Use::SAFE);
                        nodes.push(n);
                        if let Some(e) = a.as_expression() {
                            self.expr(e, Use::node(n));
                        }
                    }
                    if nodes.len() == 1 {
                        let answer = self.make(Some(Made::Other), to);
                        self.parts.extend(node.map(|callee| (callee, answer)));
                        let made = (answer, nodes[0], c.span.start);
                        self.single.push((name, self.scope, made));
                        self.calls.push((name, self.scope, nodes));
                        return;
                    }
                    self.calls.push((name, self.scope, nodes));
                }
            }
            callee => {
                let read = Use { flags: 0, node };
                match callee.as_member_expression() {
                    Some(m) => self.member(m, read, THIS | self.array_method(c, to)),
                    None => self.expr(callee, read),
                }
                let list = apply_list(callee);
                for (i, a) in c.arguments.iter().enumerate() {
                    let read = Some(i) == list;
                    let to = Use::flag(if read { ITER } else { ESC });
                    self.args(std::slice::from_ref(a), to);
                }
            }
        }
        self.part(node, to);
    }

    /// A static of a host global that only reads its arguments (D1-D4), or hands one back; `false`
    /// when the call is none of these.
    pub(super) fn host_call(
        &mut self,
        host: &str,
        name: &str,
        c: &'a CallExpression<'a>,
        to: Use,
    ) -> bool {
        if c.arguments.iter().any(|a| a.is_spread()) {
            return false;
        }
        let args: Vec<&'a Expression<'a>> = c
            .arguments
            .iter()
            .filter_map(|a| a.as_expression())
            .collect();
        let first = args.first().copied();
        let host: &'static str = match (host, name) {
            (
                "Object",
                "keys"
                | "values"
                | "entries"
                | "hasOwn"
                | "is"
                | "isFrozen"
                | "isSealed"
                | "isExtensible"
                | "getOwnPropertyDescriptor"
                | "getOwnPropertyDescriptors"
                | "getOwnPropertyNames"
                | "getOwnPropertySymbols"
                | "getPrototypeOf"
                | "freeze"
                | "assign"
                | "create"
                | "defineProperty"
                | "defineProperties"
                | "fromEntries",
            ) => "Object",
            (
                "Reflect",
                "ownKeys"
                | "has"
                | "getPrototypeOf"
                | "getOwnPropertyDescriptor"
                | "isExtensible"
                | "defineProperty",
            ) => "Reflect",
            ("JSON", "stringify") => "JSON",
            ("Array", "isArray") => "Array",
            _ => return false,
        };
        self.host(host);
        let made = match name {
            "keys" | "getOwnPropertyNames" => Made::Array,
            _ => Made::Other,
        };
        match name {
            "freeze" => {
                for (i, e) in args.iter().enumerate() {
                    self.expr(e, if i == 0 { to } else { Use::SAFE });
                }
                return true;
            }
            "assign" => {
                // The target takes the sources' symbol keys and their `toString`; it is the answer.
                let target = self.both(to, Use::flag(SYM | HOOK));
                for (i, e) in args.iter().enumerate() {
                    self.expr(e, if i == 0 { target } else { Use::SAFE });
                }
                return true;
            }
            "stringify" => {
                let plain = args.get(1).is_none_or(|e| {
                    matches!(
                        strip(e),
                        Expression::NullLiteral(_) | Expression::ArrayExpression(_)
                    ) || global(e) == Some("undefined")
                });
                for (i, e) in args.iter().enumerate() {
                    let flags = if i == 0 && !plain { ESC } else { COERCE };
                    self.expr(e, Use::flag(flags));
                }
            }
            "create" => {
                if creates_null(c) {
                    self.tables.insert(c.span.start);
                    self.make(Some(Made::Object(c.span.start)), to);
                    return true;
                }
                let proto = self.make(None, Use::flag(PROTO));
                if let Some(e) = first {
                    self.expr(e, Use::node(proto));
                }
                self.descriptors(args.get(1).copied());
                if args.len() == 1 {
                    // J105-G1CXd: with `Object.prototype` it answers a plain object.
                    let answer = self.make(Some(Made::Other), to);
                    self.creates.push((answer, proto, c.span.start));
                    return true;
                }
            }
            "defineProperty" | "defineProperties" => {
                if let Some(e) = first {
                    let target = self.both(to, Use::flag(ESC));
                    self.expr(e, target);
                }
                if name == "defineProperties" {
                    self.descriptors(args.get(1).copied());
                } else {
                    // D2: a descriptor is only read.
                    for (i, e) in args.iter().enumerate().skip(1) {
                        self.expr(e, Use::flag(if i == 1 { COERCE } else { 0 }));
                    }
                }
            }
            "fromEntries" => {
                let site = self.make(Some(Made::Object(c.span.start)), to);
                self.nodes[site].flags |= HOOK;
                for e in args {
                    self.expr(e, Use::flag(ESC));
                }
                return true;
            }
            _ => {
                let key = if name == "is" { 0 } else { COERCE };
                for (i, e) in args.iter().enumerate() {
                    self.expr(e, Use::flag(if i == 0 { 0 } else { key }));
                }
            }
        }
        self.value(made, to);
        true
    }

    /// D2: the descriptors of `Object.create` / `Object.defineProperties`, a literal of literals.
    pub(super) fn descriptors(&mut self, e: Option<&'a Expression<'a>>) {
        match e.map(strip) {
            Some(Expression::ObjectExpression(o)) => self.object(o, Use::SAFE, Use::SAFE),
            Some(e) => self.expr(e, Use::SAFE),
            None => {}
        }
    }
}

/// `Object.create(null)`.
fn creates_null(c: &CallExpression<'_>) -> bool {
    c.arguments.len() == 1
        && matches!(
            c.arguments[0].as_expression().map(strip),
            Some(Expression::NullLiteral(_))
        )
}
