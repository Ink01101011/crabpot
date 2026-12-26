//! J105-LMF4: the temporal dead zone of a module-level `const` alias of a builtin (`const M = Map`).
//!
//! A site that means the builtin by a row (`x instanceof M`, `new M()`, `N.isInteger(x)`) does not mention the
//! alias in the Python it writes, so nothing there throws while the alias is not bound yet, where JS's read of the
//! alias does. Such a site reads the alias too, but only where it may run before the declaration (`dead_zone.rs`):
//! any other keeps its text.
//!
//! `const E = (v) => Object.entries(v)` (`new Map(E(x))`) and an alias of `Array.prototype` (`P.slice.call(x)`) are
//! read the same way; a `var` alias has no dead zone, but is `undefined` there.

use super::*;

impl Lowerer<'_> {
    /// Whether the code at `pos`, where `name` is a module-level alias, may run in the alias's dead zone.
    fn in_alias_dead_zone(&self, name: &str, pos: u32) -> bool {
        (self.module_builtin_inits.contains_key(name)
            || self.entries_aliases.contains(name)
            || self.array_proto_aliases.contains(name))
            && self.scope_of(name, pos).is_none()
            && self.run_times.before(name, pos)
    }

    /// The Python of the alias `id`, where the site must read it (it may run in its dead zone).
    fn early_alias(&mut self, id: &IdentifierReference<'_>) -> Option<String> {
        let name = id.name.as_str();
        self.in_alias_dead_zone(name, id.span.start)
            .then(|| self.resolve(name, id.span).code)
    }

    /// `py`, a method `P.name` of `Array.prototype` read through its alias `P` (`object`), or what such a read is
    /// fused into. A `var` alias is `undefined` until it is bound: there the read throws Node's TypeError.
    pub(super) fn alias_of_proto(&mut self, object: &Expression<'_>, name: &str, py: Py) -> Py {
        let Expression::Identifier(id) = strip(object) else {
            return py;
        };
        if !self.module_vars.iter().any(|v| v == id.name.as_str()) {
            return self.alias_first(id, py);
        }
        match self.early_alias(id) {
            None => py,
            Some(alias) => Py {
                code: format!(
                    "({} if {alias} is not _JS_UNDEFINED else _js_get({alias}, {}))",
                    py.at(OR),
                    py_str(name)
                ),
                prec: ATOM,
                pure: false,
                ..py
            },
        }
    }

    /// `py`, the text of a site that reads the alias `id` before all else it evaluates (`new M(x)`, `N.f(x)`).
    pub(super) fn alias_first(&mut self, id: &IdentifierReference<'_>, py: Py) -> Py {
        if py.code == "None" {
            return py;
        }
        match self.early_alias(id) {
            None => py,
            Some(alias) => Py {
                code: format!("({alias}, {})[1]", py.code),
                prec: ATOM,
                pure: false,
                ..py
            },
        }
    }

    /// `alias_first` where `e` is a name, else `py`.
    pub(super) fn alias_of_callee(&mut self, e: &Expression<'_>, py: Py) -> Py {
        match strip(e) {
            Expression::Identifier(id) => self.alias_first(id, py),
            _ => py,
        }
    }

    /// `alias_first` where `ns` is the namespace of a dotted path (`O.prototype` of `O.prototype.f(x)`).
    pub(super) fn alias_of_path(&mut self, ns: &Expression<'_>, py: Py) -> Py {
        match strip(ns) {
            Expression::StaticMemberExpression(m) => self.alias_of_callee(&m.object, py),
            _ => py,
        }
    }

    /// `py`, the left operand of `x instanceof M`: the alias `id` is read right after it.
    pub(super) fn alias_after(&mut self, id: &IdentifierReference<'_>, py: Py) -> Py {
        match self.early_alias(id) {
            None => py,
            Some(alias) => Py {
                code: format!("({}, {alias})[0]", py.code),
                prec: ATOM,
                pure: false,
                ..py
            },
        }
    }
}
