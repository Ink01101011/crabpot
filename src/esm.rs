//! J105-MA1 (C02): ESM forms the lowering compiles as forms it already knows, by a rewrite of
//! the module's TEXT that keeps every byte offset (so every span, line and column of the second
//! parse is the source's own; diagnostics and function source texts are read from the source).
//!
//! - `export default function f` / `export default class C` (a named declaration): the
//!   `export default` words are blanked; the declaration is the module's own, exported as
//!   `default` (`default_name`).
//! - `export default <expression>` (anything but a name the module declares as a class, function
//!   or `const`): `const <fresh> = <expression>`, exported as `default`; `<fresh>` (`_dflt`,
//!   `_dfl0`..`_dfl9`) is a name the source does not spell anywhere. The expression is evaluated
//!   where the statement stands, once, as Node evaluates it.
//! - `export * as ns from './m'`: `import * as ns from './m'` (the same length), with `ns`
//!   exported (`ns_exported`).
//! - `ns.x` where `ns` is a namespace import of a compiled module of the call: the identifier
//!   `ns$x` (the `.` becomes `$`), which the lowering binds as `import { x as ns$x }` would bind
//!   it (`ns_members`). A spelling the source already uses as a name is not rewritten, nor is any
//!   `ns.x` of a namespace whose name a binding of the module also binds (J105-MAX, B1: a
//!   parameter may shadow it). Any other use of `ns` reads the namespace object (`ns_values`).
//!
//! A module whose rewrite would not fit, or that has none of these forms, is left as it is.
use std::collections::{BTreeMap, BTreeSet};

use oxc_ast::ast::{
    Argument, ArrayExpressionElement, ArrowFunctionBody, AssignmentTarget,
    AssignmentTargetMaybeDefault, AssignmentTargetProperty, BindingIdentifier, BindingPattern,
    ChainElement, Class, ClassElement, Declaration, ExportDefaultDeclarationKind, Expression,
    ForStatementInit, ForStatementLeft, FormalParameters, Function, ImportDeclarationSpecifier,
    MemberExpression, ObjectPropertyKind, Program, PropertyKey, Statement, TSNamespaceDeclaration,
    TSNamespaceDeclarationBody, VariableDeclaration, VariableDeclarationKind,
};
use oxc_parser::{Kind, Token};
use oxc_span::GetSpan;

use crate::lower::{Package, resolve_module};

/// What the rewrite did to one module.
#[derive(Clone, Debug, Default)]
pub struct Desugar {
    /// The rewritten text, when anything was rewritten (the same length as the source).
    pub text: Option<String>,
    /// The module-level name the module exports as `default`, when the rewrite made one.
    pub default_name: Option<String>,
    /// Per namespace import of a compiled module: the member names read as `ns.x`.
    pub ns_members: BTreeMap<String, BTreeSet<String>>,
    /// The namespaces read as a value (not only as `ns.x`), or exported.
    pub ns_values: BTreeSet<String>,
    /// The namespaces `export * as ns` exports.
    pub ns_exported: BTreeSet<String>,
    /// J105-MO1: the names of an `export * as ns` that the module spells elsewhere too (not
    /// rewritten: `export * as` binds no local name).
    pub ns_spelled: BTreeSet<String>,
    /// The Python name of the `const` `export default <expression>` makes (`_jsd_<module>`, set
    /// by `lib.rs` once the module's Python name is known): distinct in every module, so that
    /// modules re-exporting several defaults never bind one name twice.
    pub default_py: Option<String>,
    /// J105-MS2 (C01): the module is CommonJS (`cjs::rewrite`); what that rewrite found.
    pub cjs: Option<crate::cjs::CjsInfo>,
    /// J105-MO1 (C01): Node runs the module as an ES module for certain (`esm_for_certain`), so
    /// `module`, `exports` and `require` are no bindings of it: `typeof` answers `"undefined"`
    /// and a read throws Node's ReferenceError.
    pub esm_free: bool,
}

impl Desugar {
    /// The rewrite made `default_name` a fresh `const` (not a declaration of the source).
    pub fn default_is_fresh(&self) -> bool {
        self.default_name
            .as_deref()
            .is_some_and(|name| FRESH.contains(&name))
    }
}

/// The fresh names `export default <expression>` may take, each at most 5 bytes so that
/// `const <name> = ` fits in the 14 bytes `export default` takes at least.
pub(crate) const FRESH: [&str; 11] = [
    "_dflt", "_dfl0", "_dfl1", "_dfl2", "_dfl3", "_dfl4", "_dfl5", "_dfl6", "_dfl7", "_dfl8",
    "_dfl9",
];

/// Overwrite `bytes[start..end]` with `with`, padded with spaces; line breaks inside the range
/// are kept where they are (so every line and column after it is unchanged). False when `with`
/// does not fit before the first line break.
pub(crate) fn overwrite(bytes: &mut [u8], start: usize, end: usize, with: &str) -> bool {
    let first_break = bytes[start..end]
        .iter()
        .position(|b| *b == b'\n' || *b == b'\r')
        .map_or(end, |at| start + at);
    if start + with.len() > first_break {
        return false;
    }
    bytes[start..start + with.len()].copy_from_slice(with.as_bytes());
    for b in &mut bytes[start + with.len()..end] {
        if *b != b'\n' && *b != b'\r' {
            *b = b' ';
        }
    }
    true
}

/// The rewrite of one module (`path`, its `source`, its first parse and that parse's tokens).
/// `declared` answers whether a name is a class, function or `const` the module declares at its
/// top level (the names `export default <name>` exports as they are).
pub fn desugar(
    path: &str,
    source: &str,
    program: &Program<'_>,
    tokens: &[Token],
    packages: &[Package],
    known: &dyn Fn(&str) -> bool,
) -> Desugar {
    let mut out = Desugar::default();
    let mut bytes = source.as_bytes().to_vec();
    let mut changed = false;
    let declared = top_level_names(program);
    // Namespace imports (and `export * as`) of compiled modules of the call: local name -> the
    // span of its binding (not a use).
    let mut namespaces: BTreeMap<String, u32> = BTreeMap::new();
    for stmt in &program.body {
        match stmt {
            Statement::ExportDefaultDeclaration(e) => {
                let start = e.span.start as usize;
                match &e.declaration {
                    ExportDefaultDeclarationKind::FunctionDeclaration(f) if f.id.is_some() => {
                        let id = f.id.as_ref().expect("checked");
                        if overwrite(&mut bytes, start, f.span.start as usize, "") {
                            out.default_name = Some(id.name.to_string());
                            changed = true;
                        }
                    }
                    ExportDefaultDeclarationKind::ClassDeclaration(c) if c.id.is_some() => {
                        let id = c.id.as_ref().expect("checked");
                        if overwrite(&mut bytes, start, c.span.start as usize, "") {
                            out.default_name = Some(id.name.to_string());
                            changed = true;
                        }
                    }
                    ExportDefaultDeclarationKind::Identifier(id)
                        if declared.contains(id.name.as_str()) => {}
                    ExportDefaultDeclarationKind::FunctionDeclaration(_)
                    | ExportDefaultDeclarationKind::ClassDeclaration(_)
                    | ExportDefaultDeclarationKind::TSInterfaceDeclaration(_) => {}
                    kind => {
                        let Some(expr) = kind.as_expression() else {
                            continue;
                        };
                        let Some(fresh) = FRESH.iter().find(|n| !source.contains(*n)) else {
                            continue;
                        };
                        let with = format!("const {fresh} = ");
                        if overwrite(&mut bytes, start, expr.span().start as usize, &with) {
                            out.default_name = Some(fresh.to_string());
                            changed = true;
                        }
                    }
                }
            }
            Statement::ExportAllDeclaration(e) if !e.export_kind.is_type() => {
                let (Some(exported), Some(spec)) = (&e.exported, e.source.value.as_str()) else {
                    continue;
                };
                let compiled =
                    resolve_module(path, spec, packages, known).is_some_and(|m| known(&m));
                let name = exported.name();
                let start = e.span.start as usize;
                // J105-MO1 (C02): `export * as ns` binds no local name, so a module that spells
                // `ns` anywhere else (another binding, or a global) is not rewritten into the
                // import that would bind it: refused (`lower::export_star`).
                let spelled_elsewhere = tokens.iter().any(|t| {
                    t.kind().is_identifier_name()
                        && t.start() != exported.span().start
                        && &source[t.start() as usize..t.end() as usize] == name.as_str()
                });
                if spelled_elsewhere {
                    out.ns_spelled.insert(name.to_string());
                }
                if compiled
                    && !spelled_elsewhere
                    && e.with_clause.is_none()
                    && is_plain_name(name.as_str())
                    && &source[start..start + 6] == "export"
                {
                    bytes[start..start + 6].copy_from_slice(b"import");
                    changed = true;
                    namespaces.insert(name.to_string(), exported.span().start);
                    out.ns_exported.insert(name.to_string());
                    out.ns_values.insert(name.to_string());
                } else if !compiled
                    && !spelled_elsewhere
                    && e.with_clause.is_none()
                    && is_plain_name(name.as_str())
                {
                    // J105-EV2: a stand-in is exported (`lower::export_star`).
                    out.ns_exported.insert(name.to_string());
                }
            }
            Statement::ImportDeclaration(i) if !i.import_kind.is_type() => {
                let (Some(spec), Some(specifiers)) = (i.source.value.as_str(), &i.specifiers)
                else {
                    continue;
                };
                for s in specifiers {
                    if let ImportDeclarationSpecifier::ImportNamespaceSpecifier(ns) = s
                        && resolve_module(path, spec, packages, known).is_some_and(|m| known(&m))
                    {
                        namespaces.insert(ns.local.name.to_string(), ns.local.span.start);
                    }
                }
            }
            _ => {}
        }
    }
    if !namespaces.is_empty() {
        let text = |t: &Token| &source[t.start() as usize..t.end() as usize];
        let spelled: BTreeSet<&str> = tokens
            .iter()
            .filter(|t| t.kind().is_identifier_name())
            .map(text)
            .collect();
        // J105-MAX (B1): a namespace whose name any binding of the module also binds (a
        // parameter of a function, arrow, method or constructor, a catch parameter, a `for`
        // head, a destructured name, a declaration) is not rewritten: its `ns.x` may be the
        // local's. It is read as the namespace object, a module-level name, so the lowering
        // refuses a block or loop local that shadows it and compiles a parameter that does.
        let bound = bound_names(program);
        let shadowed: BTreeSet<String> = namespaces
            .keys()
            .filter(|name| bound.contains(*name))
            .cloned()
            .collect();
        for (at, t) in tokens.iter().enumerate() {
            if t.kind() != Kind::Ident {
                continue;
            }
            let name = text(t);
            let Some(binding) = namespaces.get(name) else {
                continue;
            };
            if t.start() == *binding {
                continue;
            }
            let after_member =
                at > 0 && matches!(tokens[at - 1].kind(), Kind::Dot | Kind::QuestionDot);
            if after_member {
                continue;
            }
            let member = match (tokens.get(at + 1), tokens.get(at + 2)) {
                (Some(dot), Some(m))
                    if dot.kind() == Kind::Dot
                        && dot.start() == t.end()
                        && m.start() == dot.end()
                        && m.kind().is_identifier_name()
                        && is_plain_name(text(m)) =>
                {
                    Some((dot.start() as usize, text(m)))
                }
                _ => None,
            };
            match member {
                Some((dot, member))
                    if !shadowed.contains(name)
                        && !spelled.contains(format!("{name}${member}").as_str()) =>
                {
                    bytes[dot] = b'$';
                    changed = true;
                    out.ns_members
                        .entry(name.to_string())
                        .or_default()
                        .insert(member.to_string());
                }
                _ => {
                    out.ns_values.insert(name.to_string());
                }
            }
        }
    }
    if changed {
        out.text = Some(String::from_utf8(bytes).expect("only ASCII bytes were written"));
    }
    out
}

/// J105-MO1 (C01): whether Node v26.13.0 runs `path` as an ES module whatever loads it: a
/// `.mjs` / `.mts` file; a `.js` file the compile reads as one (`cjs::module_kind`: its
/// package's `"type": "module"`, or syntax detection); a `.ts` file under `"type": "module"`
/// (`typed_module`), or one with a value `import` / `export` statement that type stripping
/// keeps (with no `"type"`, Node detects it as an ES module by that statement; type-only forms
/// are stripped first, so they decide nothing).
pub fn esm_for_certain(path: &str, program: &Program<'_>, typed_module: bool) -> bool {
    if path.ends_with(".mjs") || path.ends_with(".mts") || path.ends_with(".js") {
        return true;
    }
    if !path.ends_with(".ts") {
        return false;
    }
    typed_module
        || program.body.iter().any(|stmt| match stmt {
            Statement::ImportDeclaration(i) => {
                !i.import_kind.is_type()
                    && i.specifiers.as_ref().is_none_or(|s| {
                        s.is_empty()
                            || s.iter().any(|s| match s {
                                ImportDeclarationSpecifier::ImportSpecifier(s) => {
                                    !s.import_kind.is_type()
                                }
                                _ => true,
                            })
                    })
            }
            Statement::ExportAllDeclaration(e) => !e.export_kind.is_type(),
            Statement::ExportFromDeclaration(e) => {
                !e.export_kind.is_type() && e.specifiers.iter().any(|s| !s.export_kind.is_type())
            }
            Statement::ExportNamedDeclaration(e) => {
                !e.export_kind.is_type()
                    && (e.specifiers.is_empty()
                        || e.specifiers.iter().any(|s| !s.export_kind.is_type()))
            }
            Statement::ExportDefaultDeclaration(e) => !matches!(
                e.declaration,
                ExportDefaultDeclarationKind::TSInterfaceDeclaration(_)
            ),
            Statement::ExportDeclaration(e) => {
                !matches!(
                    e.declaration,
                    Declaration::TSTypeAliasDeclaration(_) | Declaration::TSInterfaceDeclaration(_)
                ) && !e.declaration.declare()
            }
            _ => false,
        })
}

/// An ASCII identifier with no escape (what `ns$x` can spell).
fn is_plain_name(name: &str) -> bool {
    let mut chars = name.chars();
    chars
        .next()
        .is_some_and(|c| c.is_ascii_alphabetic() || c == '_' || c == '$')
        && chars.all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '$')
}

/// The classes, functions and `const`s a module declares at its top level.
pub(crate) fn top_level_names(program: &Program<'_>) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for stmt in &program.body {
        let decl = match stmt {
            Statement::ExportDeclaration(e) => Some(&e.declaration),
            _ => stmt.as_declaration(),
        };
        match decl {
            Some(Declaration::FunctionDeclaration(f)) => {
                if let Some(id) = &f.id {
                    out.insert(id.name.to_string());
                }
            }
            Some(Declaration::ClassDeclaration(c)) => {
                if let Some(id) = &c.id {
                    out.insert(id.name.to_string());
                }
            }
            Some(Declaration::VariableDeclaration(v))
                if v.kind == VariableDeclarationKind::Const =>
            {
                for d in &v.declarations {
                    if let BindingPattern::BindingIdentifier(id) = &d.id {
                        out.insert(id.name.to_string());
                    }
                }
            }
            _ => {}
        }
    }
    out
}

/// J105-MAX (B1): every name a binding identifier of `program` binds, at any depth, except the
/// bindings of its imports: function, arrow, method and constructor parameters, catch
/// parameters, `for` heads, destructuring, variable, function, class, enum and namespace names.
/// A namespace import whose name is in this set may be shadowed somewhere, so its `ns.x` is not
/// rewritten (the lowering reads the namespace object, and refuses a local that shadows it).
pub(crate) fn bound_names(program: &Program<'_>) -> BTreeSet<String> {
    let mut walk = Bound::default();
    walk.stmts(&program.body);
    walk.names
}

#[derive(Default)]
struct Bound {
    names: BTreeSet<String>,
}

impl Bound {
    fn id(&mut self, id: &BindingIdentifier<'_>) {
        self.names.insert(id.name.to_string());
    }

    fn pattern(&mut self, p: &BindingPattern<'_>) {
        match p {
            BindingPattern::BindingIdentifier(id) => self.id(id),
            BindingPattern::ArrayPattern(a) => {
                for element in a.elements.iter().flatten() {
                    self.pattern(element);
                }
                if let Some(rest) = &a.rest {
                    self.pattern(&rest.argument);
                }
            }
            BindingPattern::ObjectPattern(o) => {
                for property in &o.properties {
                    self.key(&property.key);
                    self.pattern(&property.value);
                }
                if let Some(rest) = &o.rest {
                    self.pattern(&rest.argument);
                }
            }
            BindingPattern::AssignmentPattern(a) => {
                self.pattern(&a.left);
                self.expr(&a.right);
            }
        }
    }

    fn key(&mut self, key: &PropertyKey<'_>) {
        if let Some(e) = key.as_expression() {
            self.expr(e);
        }
    }

    fn params(&mut self, params: &FormalParameters<'_>) {
        for p in &params.items {
            self.pattern(&p.pattern);
            if let Some(init) = &p.initializer {
                self.expr(init);
            }
        }
        if let Some(rest) = &params.rest {
            self.pattern(&rest.rest.argument);
        }
    }

    fn function(&mut self, f: &Function<'_>) {
        if let Some(id) = &f.id {
            self.id(id);
        }
        self.params(&f.params);
        if let Some(body) = &f.body {
            self.stmts(&body.statements);
        }
    }

    fn class(&mut self, c: &Class<'_>) {
        if let Some(id) = &c.id {
            self.id(id);
        }
        if let Some(heritage) = &c.heritage {
            self.expr(&heritage.expression);
        }
        for element in &c.body.body {
            match element {
                ClassElement::StaticBlock(b) => self.stmts(&b.body),
                ClassElement::MethodDefinition(m) => {
                    self.key(&m.key);
                    self.function(&m.value);
                }
                ClassElement::PropertyDefinition(p) => {
                    self.key(&p.key);
                    if let Some(value) = &p.value {
                        self.expr(value);
                    }
                }
                ClassElement::AccessorProperty(p) => {
                    self.key(&p.key);
                    if let Some(value) = &p.value {
                        self.expr(value);
                    }
                }
                ClassElement::TSIndexSignature(_) => {}
            }
        }
    }

    fn var(&mut self, v: &VariableDeclaration<'_>) {
        for d in &v.declarations {
            self.pattern(&d.id);
            if let Some(init) = &d.init {
                self.expr(init);
            }
        }
    }

    fn decl(&mut self, d: &Declaration<'_>) {
        match d {
            Declaration::VariableDeclaration(v) => self.var(v),
            Declaration::FunctionDeclaration(f) => self.function(f),
            Declaration::ClassDeclaration(c) => self.class(c),
            Declaration::TSEnumDeclaration(e) => self.id(&e.id),
            Declaration::TSNamespaceDeclaration(n) => self.namespace(n),
            Declaration::TSImportEqualsDeclaration(i) => self.id(&i.id),
            Declaration::TSExternalModuleDeclaration(m) => {
                if let Some(body) = &m.body {
                    self.stmts(&body.body);
                }
            }
            Declaration::TSGlobalDeclaration(g) => self.stmts(&g.body.body),
            Declaration::TSTypeAliasDeclaration(_) | Declaration::TSInterfaceDeclaration(_) => {}
        }
    }

    fn namespace(&mut self, n: &TSNamespaceDeclaration<'_>) {
        self.id(&n.id);
        match &n.body {
            TSNamespaceDeclarationBody::TSNamespaceDeclaration(inner) => self.namespace(inner),
            TSNamespaceDeclarationBody::TSModuleBlock(block) => self.stmts(&block.body),
        }
    }

    fn stmts(&mut self, stmts: &[Statement<'_>]) {
        for s in stmts {
            self.stmt(s);
        }
    }

    fn for_left(&mut self, left: &ForStatementLeft<'_>) {
        match left {
            ForStatementLeft::VariableDeclaration(v) => self.var(v),
            _ => {
                if let Some(target) = left.as_assignment_target() {
                    self.target(target);
                }
            }
        }
    }

    fn stmt(&mut self, s: &Statement<'_>) {
        match s {
            Statement::BlockStatement(b) => self.stmts(&b.body),
            Statement::BreakStatement(_)
            | Statement::ContinueStatement(_)
            | Statement::DebuggerStatement(_)
            | Statement::EmptyStatement(_)
            | Statement::ImportDeclaration(_)
            | Statement::ExportAllDeclaration(_)
            | Statement::ExportNamedDeclaration(_)
            | Statement::ExportFromDeclaration(_)
            | Statement::TSNamespaceExportDeclaration(_) => {}
            Statement::DoWhileStatement(w) => {
                self.stmt(&w.body);
                self.expr(&w.test);
            }
            Statement::WhileStatement(w) => {
                self.expr(&w.test);
                self.stmt(&w.body);
            }
            Statement::ExpressionStatement(e) => self.expr(&e.expression),
            Statement::ForInStatement(f) => {
                self.for_left(&f.left);
                self.expr(&f.right);
                self.stmt(&f.body);
            }
            Statement::ForOfStatement(f) => {
                self.for_left(&f.left);
                self.expr(&f.right);
                self.stmt(&f.body);
            }
            Statement::ForStatement(f) => {
                match &f.init {
                    Some(ForStatementInit::VariableDeclaration(v)) => self.var(v),
                    Some(init) => {
                        if let Some(e) = init.as_expression() {
                            self.expr(e);
                        }
                    }
                    None => {}
                }
                if let Some(test) = &f.test {
                    self.expr(test);
                }
                if let Some(update) = &f.update {
                    self.expr(update);
                }
                self.stmt(&f.body);
            }
            Statement::IfStatement(i) => {
                self.expr(&i.test);
                self.stmt(&i.consequent);
                if let Some(alternate) = &i.alternate {
                    self.stmt(alternate);
                }
            }
            Statement::LabeledStatement(l) => self.stmt(&l.body),
            Statement::ReturnStatement(r) => {
                if let Some(argument) = &r.argument {
                    self.expr(argument);
                }
            }
            Statement::SwitchStatement(sw) => {
                self.expr(&sw.discriminant);
                for case in &sw.cases {
                    if let Some(test) = &case.test {
                        self.expr(test);
                    }
                    self.stmts(&case.consequent);
                }
            }
            Statement::ThrowStatement(t) => self.expr(&t.argument),
            Statement::TryStatement(t) => {
                self.stmts(&t.block.body);
                if let Some(handler) = &t.handler {
                    if let Some(param) = &handler.param {
                        self.pattern(&param.pattern);
                    }
                    self.stmts(&handler.body.body);
                }
                if let Some(finalizer) = &t.finalizer {
                    self.stmts(&finalizer.body);
                }
            }
            Statement::WithStatement(w) => {
                self.expr(&w.object);
                self.stmt(&w.body);
            }
            Statement::ExportDefaultDeclaration(e) => match &e.declaration {
                ExportDefaultDeclarationKind::FunctionDeclaration(f) => self.function(f),
                ExportDefaultDeclarationKind::ClassDeclaration(c) => self.class(c),
                ExportDefaultDeclarationKind::TSInterfaceDeclaration(_) => {}
                kind => {
                    if let Some(e) = kind.as_expression() {
                        self.expr(e);
                    }
                }
            },
            Statement::ExportDeclaration(e) => self.decl(&e.declaration),
            Statement::TSExportAssignment(a) => self.expr(&a.expression),
            _ => {
                if let Some(d) = s.as_declaration() {
                    self.decl(d);
                }
            }
        }
    }

    fn args(&mut self, args: &[Argument<'_>]) {
        for a in args {
            match a {
                Argument::SpreadElement(s) => self.expr(&s.argument),
                _ => {
                    if let Some(e) = a.as_expression() {
                        self.expr(e);
                    }
                }
            }
        }
    }

    fn member(&mut self, m: &MemberExpression<'_>) {
        match m {
            MemberExpression::ComputedMemberExpression(c) => {
                self.expr(&c.object);
                self.expr(&c.expression);
            }
            MemberExpression::StaticMemberExpression(s) => self.expr(&s.object),
            MemberExpression::PrivateFieldExpression(p) => self.expr(&p.object),
        }
    }

    fn target(&mut self, t: &AssignmentTarget<'_>) {
        if let Some(m) = t.as_member_expression() {
            self.member(m);
            return;
        }
        match t {
            AssignmentTarget::TSAsExpression(e) => self.expr(&e.expression),
            AssignmentTarget::TSSatisfiesExpression(e) => self.expr(&e.expression),
            AssignmentTarget::TSNonNullExpression(e) => self.expr(&e.expression),
            AssignmentTarget::TSTypeAssertion(e) => self.expr(&e.expression),
            AssignmentTarget::ArrayAssignmentTarget(a) => {
                for element in a.elements.iter().flatten() {
                    self.target_default(element);
                }
                if let Some(rest) = &a.rest {
                    self.target(&rest.target);
                }
            }
            AssignmentTarget::ObjectAssignmentTarget(o) => {
                for property in &o.properties {
                    match property {
                        AssignmentTargetProperty::AssignmentTargetPropertyIdentifier(p) => {
                            if let Some(init) = &p.init {
                                self.expr(init);
                            }
                        }
                        AssignmentTargetProperty::AssignmentTargetPropertyProperty(p) => {
                            self.key(&p.name);
                            self.target_default(&p.binding);
                        }
                    }
                }
                if let Some(rest) = &o.rest {
                    self.target(&rest.target);
                }
            }
            _ => {}
        }
    }

    fn target_default(&mut self, t: &AssignmentTargetMaybeDefault<'_>) {
        match t {
            AssignmentTargetMaybeDefault::AssignmentTargetWithDefault(d) => {
                self.target(&d.binding);
                self.expr(&d.init);
            }
            _ => {
                if let Some(target) = t.as_assignment_target() {
                    self.target(target);
                }
            }
        }
    }

    fn expr(&mut self, e: &Expression<'_>) {
        if let Some(m) = e.as_member_expression() {
            self.member(m);
            return;
        }
        match e {
            Expression::BooleanLiteral(_)
            | Expression::NullLiteral(_)
            | Expression::NumericLiteral(_)
            | Expression::BigIntLiteral(_)
            | Expression::RegExpLiteral(_)
            | Expression::StringLiteral(_)
            | Expression::Identifier(_)
            | Expression::Super(_)
            | Expression::ThisExpression(_)
            | Expression::ImportMeta(_)
            | Expression::NewTarget(_)
            | Expression::JSXElement(_)
            | Expression::JSXFragment(_) => {}
            Expression::TemplateLiteral(t) => {
                for e in &t.expressions {
                    self.expr(e);
                }
            }
            Expression::TaggedTemplateExpression(t) => {
                self.expr(&t.tag);
                for e in &t.quasi.expressions {
                    self.expr(e);
                }
            }
            Expression::ArrayExpression(a) => {
                for element in &a.elements {
                    match element {
                        ArrayExpressionElement::SpreadElement(s) => self.expr(&s.argument),
                        ArrayExpressionElement::Elision(_) => {}
                        _ => {
                            if let Some(e) = element.as_expression() {
                                self.expr(e);
                            }
                        }
                    }
                }
            }
            Expression::ArrowFunctionExpression(a) => {
                self.params(&a.params);
                match &a.body {
                    ArrowFunctionBody::FunctionBody(body) => self.stmts(&body.statements),
                    body => {
                        if let Some(e) = body.as_expression() {
                            self.expr(e);
                        }
                    }
                }
            }
            Expression::AssignmentExpression(a) => {
                self.target(&a.left);
                self.expr(&a.right);
            }
            Expression::AwaitExpression(a) => self.expr(&a.argument),
            Expression::BinaryExpression(b) => {
                self.expr(&b.left);
                self.expr(&b.right);
            }
            Expression::LogicalExpression(b) => {
                self.expr(&b.left);
                self.expr(&b.right);
            }
            Expression::CallExpression(c) => {
                self.expr(&c.callee);
                self.args(&c.arguments);
            }
            Expression::NewExpression(c) => {
                self.expr(&c.callee);
                self.args(&c.arguments);
            }
            Expression::ChainExpression(c) => match &c.expression {
                ChainElement::CallExpression(call) => {
                    self.expr(&call.callee);
                    self.args(&call.arguments);
                }
                ChainElement::TSNonNullExpression(n) => self.expr(&n.expression),
                element => {
                    if let Some(m) = element.as_member_expression() {
                        self.member(m);
                    }
                }
            },
            Expression::ClassExpression(c) => self.class(c),
            Expression::FunctionExpression(f) => self.function(f),
            Expression::ConditionalExpression(c) => {
                self.expr(&c.test);
                self.expr(&c.consequent);
                self.expr(&c.alternate);
            }
            Expression::ImportExpression(i) => {
                self.expr(&i.source);
                if let Some(options) = &i.options {
                    self.expr(options);
                }
            }
            Expression::ObjectExpression(o) => {
                for property in &o.properties {
                    match property {
                        ObjectPropertyKind::ObjectProperty(p) => {
                            self.key(&p.key);
                            self.expr(&p.value);
                        }
                        ObjectPropertyKind::SpreadProperty(s) => self.expr(&s.argument),
                    }
                }
            }
            Expression::ParenthesizedExpression(p) => self.expr(&p.expression),
            Expression::SequenceExpression(s) => {
                for e in &s.expressions {
                    self.expr(e);
                }
            }
            Expression::UnaryExpression(u) => self.expr(&u.argument),
            Expression::UpdateExpression(u) => {
                if let Some(m) = u.argument.as_member_expression() {
                    self.member(m);
                }
            }
            Expression::YieldExpression(y) => {
                if let Some(argument) = &y.argument {
                    self.expr(argument);
                }
            }
            Expression::PrivateInExpression(p) => self.expr(&p.right),
            Expression::TSAsExpression(e) => self.expr(&e.expression),
            Expression::TSSatisfiesExpression(e) => self.expr(&e.expression),
            Expression::TSTypeAssertion(e) => self.expr(&e.expression),
            Expression::TSNonNullExpression(e) => self.expr(&e.expression),
            Expression::TSInstantiationExpression(e) => self.expr(&e.expression),
            // The member expressions, handled above.
            _ => {}
        }
    }
}
