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
//!   it (`ns_members`). A spelling the source already uses as a name is not rewritten. Any other
//!   use of `ns` reads the namespace object (`ns_values`).
//!
//! A module whose rewrite would not fit, or that has none of these forms, is left as it is.
use std::collections::{BTreeMap, BTreeSet};

use oxc_ast::ast::{
    BindingPattern, Declaration, ExportDefaultDeclarationKind, ImportDeclarationSpecifier, Program,
    Statement, VariableDeclarationKind,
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
    /// The Python name of the `const` `export default <expression>` makes (`_jsd_<module>`, set
    /// by `lib.rs` once the module's Python name is known): distinct in every module, so that
    /// modules re-exporting several defaults never bind one name twice.
    pub default_py: Option<String>,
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
const FRESH: [&str; 11] = [
    "_dflt", "_dfl0", "_dfl1", "_dfl2", "_dfl3", "_dfl4", "_dfl5", "_dfl6", "_dfl7", "_dfl8",
    "_dfl9",
];

/// Overwrite `bytes[start..end]` with `with`, padded with spaces; line breaks inside the range
/// are kept where they are (so every line and column after it is unchanged). False when `with`
/// does not fit before the first line break.
fn overwrite(bytes: &mut [u8], start: usize, end: usize, with: &str) -> bool {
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
                if compiled
                    && e.with_clause.is_none()
                    && is_plain_name(name.as_str())
                    && &source[start..start + 6] == "export"
                {
                    bytes[start..start + 6].copy_from_slice(b"import");
                    changed = true;
                    namespaces.insert(name.to_string(), exported.span().start);
                    out.ns_exported.insert(name.to_string());
                    out.ns_values.insert(name.to_string());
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
        // A namespace whose name a declaration also binds (a shadowing local, refused by the
        // lowering) is not rewritten: its `ns.x` may be the local's.
        for (at, t) in tokens.iter().enumerate() {
            if at > 0
                && t.kind() == Kind::Ident
                && matches!(
                    tokens[at - 1].kind(),
                    Kind::Const | Kind::Let | Kind::Var | Kind::Function | Kind::Class
                )
            {
                namespaces.remove(text(t));
            }
        }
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
                Some((dot, member)) if !spelled.contains(format!("{name}${member}").as_str()) => {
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

/// An ASCII identifier with no escape (what `ns$x` can spell).
fn is_plain_name(name: &str) -> bool {
    let mut chars = name.chars();
    chars
        .next()
        .is_some_and(|c| c.is_ascii_alphabetic() || c == '_' || c == '$')
        && chars.all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '$')
}

/// The classes, functions and `const`s a module declares at its top level.
fn top_level_names(program: &Program<'_>) -> BTreeSet<String> {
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
