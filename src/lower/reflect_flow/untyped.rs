//! J105-G1CXe (`reflect_flow.rs`): where a function imported from a TypeScript module gets out of the
//! type checker's sight, so that it may be called with fewer arguments than it declares: cast
//! (`f as any`), bound to a name whose written type holds an `any` or an `unknown` (`const g: any = f`,
//! a parameter `f: any`, an element of `const all: any[]`), or named at all in a JavaScript module.

use oxc_ast::ast::*;
use oxc_span::GetSpan;

use super::*;

impl<'a> Walk<'a> {
    /// `UNTYPED` when the written type `t` holds an `any` or an `unknown`.
    pub(super) fn untyped(&self, t: Option<&TSTypeAnnotation<'_>>) -> u16 {
        match t {
            Some(t) if self.loose_type(&t.type_annotation) => UNTYPED,
            _ => 0,
        }
    }

    fn loose_type(&self, t: &TSType<'_>) -> bool {
        let text = t.span().source_text(self.text);
        ["any", "unknown"]
            .iter()
            .any(|word| !ident_refs(text, word).is_empty())
    }

    /// `e`, a cast, goes to `to`: what is cast to anything is out of sight (`f as unknown as T`).
    pub(super) fn cast(&mut self, e: &'a Expression<'a>, to: Use) {
        let to = Use {
            flags: to.flags | UNTYPED,
            ..to
        };
        self.expr(e, to);
    }

    /// The function parameters declared by the binding `name` of the module's scope: whether each
    /// takes a value out of sight.
    pub(super) fn note_params(&mut self, id: usize, params: &FormalParameters<'_>) {
        let typed = self.typed;
        let loose = params.items.iter().map(|p| {
            !typed || p.type_annotation.is_none() || self.untyped(p.type_annotation.as_deref()) != 0
        });
        self.functions[id].loose = loose.collect();
    }

    /// `e` names a namespace imported (`import * as ns`).
    pub(super) fn namespace(&self, e: &Expression<'_>) -> bool {
        global(e)
            .and_then(|name| self.resolve(name, self.scope))
            .is_some_and(|n| self.namespaces.contains(&n))
    }

    /// `Flow::untyped`, `Flow::passed` and `Flow::loose_params`, once every node has its flags.
    pub(super) fn out_of_sight(&self, passed: Vec<(&'a str, usize, usize)>, flow: &mut Flow) {
        let imports = self
            .imports
            .iter()
            .map(|n| (*n, self.classes[n].to_string()));
        let members = self.members.iter();
        let members = members.map(|(ns, name, n)| (*n, format!("{ns}.{name}")));
        let names: HashMap<usize, String> = imports.chain(members).collect();
        for (n, name) in &names {
            if !self.typed || self.nodes[*n].flags & UNTYPED != 0 {
                flow.untyped.insert(name.clone());
            }
        }
        for (callee, i, arg) in passed {
            for f in &self.nodes[arg].from {
                if let Some(name) = names.get(f) {
                    flow.passed.push((name.clone(), callee.to_string(), i));
                }
            }
        }
        for (name, &n) in &self.scopes[0].names {
            if let [Made::Function(f)] = self.holds(n)[..] {
                let loose = self.functions[f].loose.clone();
                if loose.contains(&true) {
                    flow.loose_params.insert(name.to_string(), loose);
                }
            }
        }
    }
}
