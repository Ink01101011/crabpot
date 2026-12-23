//! J105-LMF4: the temporal dead zone of a module-level `const` alias of a builtin (`const M = Map`).
//!
//! A site that means the builtin by a row (`x instanceof M`, `new M()`, `N.isInteger(x)`) does not mention the
//! alias in the Python it writes, so nothing there throws while the alias is not bound yet, where JS's read of the
//! alias does. Such a site reads the alias too, but only where it may run before the declaration:
//!
//! - Code runs before the declaration when it stands above it at module level, or when such code names (in any
//!   position but a member name) a function or class that is bound by then: a function declaration anywhere in the
//!   module, or a `const` function or a class above the alias. What a reached one names is reached too.
//! - In an ordered import cycle a partner may call any of them while this module waits, so all are reached.
//!
//! `const E = (v) => Object.entries(v)` (`new Map(E(x))`) and an alias of `Array.prototype` (`P.slice.call(x)`) are
//! read the same way; a `var` alias has no dead zone, but is `undefined` there.
//!
//! Every other site runs after the declaration and keeps its text. The scan is by text: a word in a string or a
//! comment counts, which can only add a read the site did not need.

use super::*;

/// Code of the module's top level: its span, and the names that must be mentioned for it to run (`None`: it runs
/// where it stands).
struct Unit<'p> {
    at: Span,
    names: Option<Vec<&'p str>>,
    /// A function declaration: bound before anything runs.
    hoisted: bool,
}

impl Lowerer<'_> {
    /// For each module-level alias (`module_builtin_inits`, `entries_aliases`, `array_proto_aliases`), the source
    /// ranges that may run in its dead zone.
    pub(super) fn note_alias_dead_zones(&mut self, program: &Program<'_>) {
        if self.module_builtin_inits.is_empty()
            && self.entries_aliases.is_empty()
            && self.array_proto_aliases.is_empty()
        {
            return;
        }
        let units = units(program);
        for stmt in &program.body {
            let Some(Declaration::VariableDeclaration(v)) = declaration(stmt) else {
                continue;
            };
            for d in &v.declarations {
                if let BindingPattern::BindingIdentifier(id) = &d.id
                    && (self.module_builtin_inits.contains_key(id.name.as_str())
                        || self.entries_aliases.contains(id.name.as_str())
                        || self.array_proto_aliases.contains(id.name.as_str()))
                {
                    let early = self.early_ranges(&units, d.span.start);
                    if !early.is_empty() {
                        self.alias_dead_zones.insert(id.name.to_string(), early);
                    }
                }
            }
        }
    }

    /// The spans of the units that may run before the source position `cut`.
    fn early_ranges(&self, units: &[Unit<'_>], cut: u32) -> Vec<Span> {
        let mut waiting: Vec<&Unit<'_>> = units
            .iter()
            .filter(|u| u.hoisted || u.at.start < cut)
            .collect();
        let mut early: Vec<Span> = Vec::new();
        let mut all = self.ctx.ordered_cycle;
        // The texts found to run in the last round, whose words the next one looks up.
        let mut fresh: Vec<&str> = Vec::new();
        loop {
            // An identifier may be spelled with an escape (`\u0066()` calls `f`).
            all |= fresh.iter().any(|text| text.contains("\\u"));
            let said: HashSet<&str> = fresh.iter().flat_map(|text| words(text)).collect();
            fresh.clear();
            waiting.retain(|u| {
                let runs = all
                    || u.names
                        .as_ref()
                        .is_none_or(|names| names.iter().any(|n| said.contains(n)));
                if runs {
                    early.push(u.at);
                    fresh.push(&self.src[u.at.start as usize..u.at.end as usize]);
                }
                !runs
            });
            if fresh.is_empty() {
                return early;
            }
        }
    }

    /// Whether the code at `pos`, where `name` is a module-level alias, may run in the alias's dead zone.
    fn in_alias_dead_zone(&self, name: &str, pos: u32) -> bool {
        self.alias_dead_zones
            .get(name)
            .is_some_and(|early| early.iter().any(|at| at.start <= pos && pos < at.end))
            && self.scope_of(name, pos).is_none()
    }

    /// A read of the module-level name `name` at `pos`: one that may run in an alias's dead zone puts the alias in
    /// the module's `_JS_TDZ_NAMES`, so that Python's `NameError` there is Node's `ReferenceError`.
    pub(super) fn note_alias_read(&mut self, name: &str, pos: u32) {
        if self.in_alias_dead_zone(name, pos) {
            self.early_alias_reads.insert(name.to_string());
        }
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
                    py.code,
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

/// The words of `text` that may be a reference to a name (not a member name `.w`).
fn words(text: &str) -> impl Iterator<Item = &str> {
    let ident = |c: char| c.is_alphanumeric() || c == '_' || c == '$' || !c.is_ascii();
    text.split(move |c: char| !ident(c)).filter(move |w| {
        let at = w.as_ptr() as usize - text.as_ptr() as usize;
        let before = &text[..at];
        !w.is_empty() && (!before.ends_with('.') || before.ends_with("..."))
    })
}

fn declaration<'p, 'a>(stmt: &'p Statement<'a>) -> Option<&'p Declaration<'a>> {
    match stmt {
        Statement::ExportDeclaration(e) => Some(&e.declaration),
        _ => stmt.as_declaration(),
    }
}

fn units<'p>(program: &'p Program<'_>) -> Vec<Unit<'p>> {
    let mut out = Vec::new();
    for stmt in &program.body {
        let (names, hoisted) = match (declaration(stmt), stmt) {
            (Some(Declaration::VariableDeclaration(v)), _) => {
                out.extend(v.declarations.iter().filter_map(variable));
                continue;
            }
            (Some(Declaration::FunctionDeclaration(f)), _) => (Some(named(f.id.as_ref())), true),
            (Some(Declaration::ClassDeclaration(c)), _) => (class_names(c), false),
            (
                Some(
                    Declaration::TSTypeAliasDeclaration(_) | Declaration::TSInterfaceDeclaration(_),
                ),
                _,
            )
            | (
                None,
                Statement::ImportDeclaration(_)
                | Statement::ExportNamedDeclaration(_)
                | Statement::ExportFromDeclaration(_)
                | Statement::ExportAllDeclaration(_),
            ) => continue,
            (None, Statement::ExportDefaultDeclaration(e)) => match &e.declaration {
                ExportDefaultDeclarationKind::FunctionDeclaration(f) => {
                    (Some(named(f.id.as_ref())), true)
                }
                ExportDefaultDeclarationKind::ClassDeclaration(c) => (class_names(c), false),
                _ => (None, false),
            },
            _ => (None, false),
        };
        out.push(Unit {
            at: stmt.span(),
            names,
            hoisted,
        });
    }
    out
}

/// The code of one declarator; `None` for one that runs nothing and names nothing (no value, a literal).
fn variable<'p>(d: &'p VariableDeclarator<'_>) -> Option<Unit<'p>> {
    let init = strip(d.init.as_ref()?);
    let names = match (&d.id, init) {
        (BindingPattern::BindingIdentifier(_), init) if init.is_literal() => return None,
        (
            BindingPattern::BindingIdentifier(id),
            Expression::ArrowFunctionExpression(_) | Expression::FunctionExpression(_),
        ) => Some(vec![id.name.as_str()]),
        _ => None,
    };
    Some(Unit {
        at: d.span,
        names,
        hoisted: false,
    })
}

fn named<'p>(id: Option<&'p BindingIdentifier<'_>>) -> Vec<&'p str> {
    id.iter().map(|id| id.name.as_str()).collect()
}

/// The name a class declaration's code waits for; `None` when some of it runs where the class stands (a static
/// member's value or block, a computed key, a decorator, a computed superclass).
fn class_names<'p>(c: &'p Class<'_>) -> Option<Vec<&'p str>> {
    let quiet = c.decorators.is_empty()
        && c.heritage
            .as_ref()
            .is_none_or(|h| matches!(strip(&h.expression), Expression::Identifier(_)))
        && c.body.body.iter().all(|m| match m {
            ClassElement::MethodDefinition(m) => !m.computed && m.decorators.is_empty(),
            ClassElement::PropertyDefinition(p) => {
                !p.computed && p.decorators.is_empty() && !(p.r#static && p.value.is_some())
            }
            ClassElement::TSIndexSignature(_) => true,
            _ => false,
        });
    quiet.then(|| named(c.id.as_ref()))
}
