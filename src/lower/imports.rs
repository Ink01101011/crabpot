//! imports, exports and module resolution (ESM, CommonJS, packages, barrels) (split out of `src/lower.rs` by J105-LS; no logic changed).

use super::*;

/// J105-MS2 (C01): the Python name of a CommonJS module's `module.exports` binding (`cjs.rs`).
pub const MODULE_EXPORTS_PY: &str = "_js_module_exports";
/// J105-MSX: what an ES import of a CommonJS module (the dynamic form) reads as `default`: its
/// `module.exports` as it was when the module's body ended, as Node's ES wrapper of it holds it
/// (a later `module.exports = ...` changes what a `require` returns, not the import).
pub const ESM_DEFAULT_PY: &str = "_js_esm_default";

/// What one compiled module exports, as another compiled module imports it (J86).
#[derive(Clone, Default)]
pub struct ModuleExports {
    /// The Python module name (the TypeScript file's stem).
    pub py_module: String,
    /// ADLC B3 (#27): in the package layout, the module's dotted path below the package root
    /// (`lib.rs`); `None` in the flat layout, where `py_module` is its sibling module's name.
    pub dotted: Option<Vec<String>>,
    /// ADLC B3 (#27): the value names the module exports through a re-export, `export { a } from`
    /// or `export * from` (`close_re_exports`): name -> (the compiled module it is imported from,
    /// the module that declares it, it came through `export *`). Its entry in `names` is that
    /// module's. In source-name order, so the generated imports are stable.
    pub re_exports: BTreeMap<String, (String, String, bool)>,
    /// ADLC B3 (#27): for each `re_exports` name, the name it has in the module it is imported
    /// from, and the name it has in the module that declares it (`export { default as X }` and
    /// `export { a as b }` rename it; `origin_of` follows them).
    pub re_names: BTreeMap<String, (String, String)>,
    /// ADLC B3 (#27): the type aliases and interfaces the module exports (`exported_type_names`).
    /// An import of one without `type` names no value: TypeScript erases it, as `import type`.
    pub type_names: HashSet<String>,
    /// Source name -> (Python name, is a class).
    pub names: HashMap<String, (String, bool)>,
    /// J105-MA3: the module-level `let`s, by source name (`module_lets`). One is offered to
    /// importers (`names`) as a `const` is; a module that imports one the module assigns is
    /// refused after the compile (`lib.rs`, `Lowerer::let_imports` / `let_writes`).
    pub lets: HashSet<String>,
    /// J89-4a: the module's generator functions (`function*`), by source name.
    pub generators: HashSet<String>,
    /// J89-5: the data fields each named object type declares (`types::TypeDecls::fields`), so a
    /// module that imports the type (`import { type Pool }`) reads `pool.facts` as the data field
    /// the declaring module reads it as.
    pub type_fields: BTreeMap<String, BTreeSet<String>>,
    /// J91-3 (#341): per exported function, what a call of it from another module proves of its
    /// answer: what every return of the body that call runs proved (`Lowerer::export_rets`), from
    /// the previous round of the whole compile (`lib.rs`). Empty in the first round.
    pub rets: HashMap<String, Fact>,
    /// J94-8: the module's classes that extend `Error`, directly or through another Error class
    /// (one it declares, or one it imports from a compiled module of the call), by source name.
    /// A module importing one may extend it in turn (`class InstallError extends SkillFileError`).
    pub error_classes: HashSet<String>,
    /// J103-C1: the module's `async function`s, by source name (`async_names`). A module
    /// importing one must await every call of it, as this module must (SUBSET.md, *Async
    /// functions*).
    pub asyncs: HashSet<String>,
    /// J103-UM5 (owner ruling 2026-12-13): the module's EXPORTED functions an `[[async_kept]]` row
    /// names, by source name -> the private Python name of the kept body (`kept_py_name`). A
    /// module importing one imports that name and awaits it for real.
    pub kept: HashMap<String, String>,
    /// J103-U5: each name the module binds to a class (its own, or imported from a compiled
    /// module or a class adapter row), by key (`class_keys`).
    pub class_keys: BTreeMap<String, String>,
    /// J103-U5: each module-level function's declared return type (`fn_decls`).
    pub fn_decls: HashMap<String, DeclTy>,
    /// ADLC B3 (#27): the module-level name `export default <name>;` exports as `default`
    /// (`default_export_name`). `names["default"]` is that name's entry; every other fact of it
    /// stays under the declared name (`declared`).
    pub default_of: Option<String>,
    /// J105-MA1 (C02): a renamed export of a name the module declares (`export { a as b }`):
    /// exported name -> declared name. `names[b]` is `a`'s entry; every other fact stays under `a`.
    pub aliases: BTreeMap<String, String>,
    /// J105-MS1: the module-level `let`s/`var`s (declared names) a function or statement of the
    /// module assigns, as the previous whole-compile pass found (`lib.rs`): an importer reads
    /// each through the module object at every read (a live binding).
    pub live: HashSet<String>,
    /// J105-MS2 (C01): the module is CommonJS: its `default` is its `module.exports`.
    pub cjs: bool,
    /// J105-G1A (row 3): a CommonJS module's export names as Node's lexer finds them
    /// (`cjs_names`), its re-exports resolved to the modules of the call (`None`: not compiled).
    pub cjs_names: Option<(cjs_names::CjsNames, Vec<Option<String>>)>,
}
impl ModuleExports {
    /// J105-MO1 (C02): the name a module of an ordered import cycle (`ModuleCtx::ordered_cycle`)
    /// gives its export bound as `py` in its `ReferenceError` before that binding is initialized
    /// (its module's `__getattr__`, `_js_cycle_getattr`): the declared name of the first export
    /// (in source-name order) bound as `py`. An importer whose local name differs reads through
    /// `_js_cycle_get`, which names its own.
    pub fn cycle_name(&self, py: &str) -> Option<String> {
        let mut exported: Vec<&String> = self
            .names
            .iter()
            .filter(|(_, (p, _))| p == py)
            .map(|(n, _)| n)
            .collect();
        exported.sort();
        exported.first().map(|n| self.declared(n).to_string())
    }

    /// ADLC B3 (#27): the name the module declares for an export: `default` is the name
    /// `export default <name>` names, any other export is itself.
    pub fn declared<'a>(&'a self, exported: &'a str) -> &'a str {
        match &self.default_of {
            Some(name) if exported == "default" => name,
            _ => self.aliases.get(exported).map_or(exported, String::as_str),
        }
    }
}

/// ADLC B3 (#27): the module that declares what `module` exports as `name`, and the name it
/// exports it as there (`re_exports`, `re_names`): `(module, name)` itself when it declares it.
pub fn origin_of(
    modules: &HashMap<String, ModuleExports>,
    module: &str,
    name: &str,
) -> (String, String) {
    match modules.get(module).and_then(|m| {
        let (_, origin, _) = m.re_exports.get(name)?;
        let (_, at) = m.re_names.get(name)?;
        Some((origin.clone(), at.clone()))
    }) {
        Some(found) => found,
        None => (module.to_string(), name.to_string()),
    }
}

pub type ClassBase = (String, String, Option<(String, String)>);

/// J105-MO1: a module of an ordered cycle read through a stand-in (`Lowerer::pending_objects`):
/// its alias, its relative reference and its export table (Python name, JS name).
pub(super) type PendingObject = (String, String, Vec<(String, String)>);

/// J105-MO1 (C02): where an ordered cycle's module body places its imports (`lib.rs` writes them
/// there): after its functions, `var`s and `__getattr__`, before the rest of its body.
pub const IMPORTS_MARK: &str = "# crabpot: imports\n";

/// J94-8: each top-level class of `program` that extends a plain name: (the class, that name,
/// and where the name is imported from when it is: the resolved module path and the name that
/// module exports). `lib.rs` closes `ModuleExports::error_classes` over these.
pub fn class_bases(program: &Program<'_>, path: &str) -> Vec<ClassBase> {
    class_bases_in(program, path, &[], &|_| false)
}

/// ADLC B3 (#27): `class_bases`, an extensionless import resolved among `known` (`resolve_module`).
pub fn class_bases_in(
    program: &Program<'_>,
    path: &str,
    packages: &[Package],
    known: &dyn Fn(&str) -> bool,
) -> Vec<ClassBase> {
    let mut imported: HashMap<String, (String, String)> = HashMap::new();
    for stmt in &program.body {
        let Statement::ImportDeclaration(i) = stmt else {
            continue;
        };
        if i.import_kind.is_type() {
            continue;
        }
        let (Some(spec), Some(specifiers)) = (i.source.value.as_str(), &i.specifiers) else {
            continue;
        };
        let Some(target) = resolve_module(path, spec, packages, known) else {
            continue;
        };
        for s in specifiers {
            match s {
                ImportDeclarationSpecifier::ImportSpecifier(s) if !s.import_kind.is_type() => {
                    imported.insert(
                        s.local.name.to_string(),
                        (target.clone(), s.imported.name().to_string()),
                    );
                }
                // ADLC B3 (#27): `default`, read through `ModuleExports::declared`.
                ImportDeclarationSpecifier::ImportDefaultSpecifier(d) => {
                    imported.insert(
                        d.local.name.to_string(),
                        (target.clone(), "default".to_string()),
                    );
                }
                _ => {}
            }
        }
    }
    let mut out = Vec::new();
    for stmt in &program.body {
        let decl = match stmt {
            Statement::ExportDeclaration(e) => Some(&e.declaration),
            _ => stmt.as_declaration(),
        };
        let Some(Declaration::ClassDeclaration(c)) = decl else {
            continue;
        };
        let (Some(id), Some(h)) = (&c.id, &c.heritage) else {
            continue;
        };
        if let Expression::Identifier(base) = strip(&h.expression) {
            let base = base.name.to_string();
            let from = imported.get(&base).cloned();
            out.push((id.name.to_string(), base, from));
        }
    }
    out
}
impl<'s> Lowerer<'s> {
    /// J105-MO1 (C01): `name` is `module`, `exports` or `require`, bound nowhere in this module,
    /// which Node runs as an ES module for certain (`esm::esm_for_certain`): no binding at all.
    /// J105-MO1 (C02): an export of a `node:` builtin module read as a value: its `position =
    /// "value"` row, if one holds; else refused (its rows are calls).
    pub(super) fn node_import_value(&mut self, module: &str, export: &str, span: Span) -> Py {
        let call = rows::RowCall {
            phrase: rows::Phrase::Node(module, export),
            position: dictionary::Position::Value,
            receiver: None,
            args: &[],
            span,
            callee: None,
        };
        match self.pick(&call) {
            rows::Pick::Done(py) => py,
            rows::Pick::Base(_) | rows::Pick::None => {
                let construct = format!(
                    "import of {export} from node:{module} read as a value (no dictionary row reads it so)"
                );
                self.refuse(span, construct)
            }
        }
    }

    /// J105-SCX (MOR f02): a block's binding of the name out of reach at `pos` (`scope_of`) is no
    /// binding there.
    pub(super) fn free_cjs_global(&self, name: &str, pos: u32) -> bool {
        matches!(name, "module" | "exports" | "require")
            && self.ctx.esm.esm_free
            && self.ctx.esm.cjs.is_none()
            && !self.globals.contains_key(name)
            && self.scope_of(name, pos).is_none()
            && !self.catch_params.iter().any(|(n, _)| n == name)
            && !self.node_imports.contains_key(name)
            && !self.namespaces.contains_key(name)
            && self.self_name(name).is_none()
    }
    /// ADLC B3 (#27): the module `spec` names from this one, extensionless specifiers resolved
    /// among the modules of the call (`resolve_module`).
    pub(super) fn resolve_compiled(&self, spec: &str) -> Option<String> {
        let modules = &self.ctx.modules;
        resolve_module(&self.ctx.path, spec, &self.ctx.packages, &|m| {
            modules.contains_key(m)
        })
    }

    /// A value import: from a compiled module (`from .<module> import <names>`), or through the
    /// adapter seam (`adapters.rs`). Anything else is refused, naming the import.
    pub(super) fn import(&mut self, i: &ImportDeclaration<'_>) {
        self.import_type_fields(i);
        if i.import_kind.is_type() {
            return;
        }
        let Some(spec) = i.source.value.as_str() else {
            self.refuse(i.span, "import specifier with a lone surrogate");
            return;
        };
        let Some(specifiers) = &i.specifiers else {
            self.refuse(i.span, "side-effect import");
            return;
        };
        let resolved = self.resolve_compiled(spec);
        // J105-MS2 (C01): an import a CommonJS `require` became loads the module that require
        // resolves to (CommonJS's rules), written where the statement stands.
        let inplace = self
            .ctx
            .esm
            .cjs
            .as_ref()
            .filter(|c| c.inplace.contains(&i.span.start))
            .map(|c| c.resolved.get(spec).cloned());
        let resolved = match &inplace {
            Some(target) => target.clone(),
            None => resolved,
        };
        self.inplace_at = inplace.map(|_| i.span.start);
        self.import_specifiers(i, spec, specifiers, resolved);
        self.inplace_at = None;
    }

    /// J105-MS2 (C01): an import of `m` (the module a CommonJS `require(spec)` loads) binding
    /// `(imported, local)` pairs, written where the statement at `at` stands.
    pub(super) fn inplace_import(
        &mut self,
        at: u32,
        spec: &str,
        pairs: &[(&str, &str)],
        span: Span,
    ) {
        let resolved = self
            .ctx
            .esm
            .cjs
            .as_ref()
            .and_then(|c| c.resolved.get(spec).cloned());
        let Some(module) = resolved
            .as_ref()
            .and_then(|path| self.ctx.modules.get(path))
            .cloned()
        else {
            self.refuse(
                span,
                "global require (a require of a module the call does not compile)",
            );
            return;
        };
        self.inplace_at = Some(at);
        for (imported, local) in pairs {
            self.import_compiled(spec, &resolved, module.clone(), imported, local, span, None);
        }
        self.inplace_at = None;
    }

    fn import_specifiers(
        &mut self,
        i: &ImportDeclaration<'_>,
        spec: &str,
        specifiers: &oxc_allocator::Vec<'_, ImportDeclarationSpecifier<'_>>,
        resolved: Option<String>,
    ) {
        // J105-DX4 (K2a patch `lower.rs` hunk 1): an import from a host facade (`[[facade]]`) is an
        // import from the module it stands for, namespace or named.
        let facade = resolved
            .as_deref()
            .and_then(|path| self.ctx.adapters.facade(path))
            .map(str::to_string);
        // J105-DXX (DXR m3): a refusal names the module as written, and the one it stands for.
        let shown = match &facade {
            Some(of) => format!("{spec} (a facade of {of})"),
            None => spec.to_string(),
        };
        let (spec, resolved) = match &facade {
            Some(of) => (of.as_str(), Some(of.clone())),
            None => (spec, resolved),
        };
        for specifier in specifiers {
            // J88-2: `import * as fs from 'node:fs'`: `fs.name(...)` is that module's adapter row.
            if let ImportDeclarationSpecifier::ImportNamespaceSpecifier(ns) = specifier
                && spec.starts_with("node:")
            {
                let local = ns.local.name.as_str();
                self.claim(local, local, ns.span);
                self.namespaces.insert(local.to_string(), spec.to_string());
                // J103-UM3: a namespace of a module with a registration adapter.
                if self.ctx.callback_adapters.keys().any(|(m, _)| m == spec) {
                    self.registers = true;
                }
                continue;
            }
            // ADLC B3 (#27): `import X from './m'` imports what `m` exports as `default`.
            let (imported, local, span) = match specifier {
                ImportDeclarationSpecifier::ImportSpecifier(s) => {
                    if s.import_kind.is_type() {
                        continue;
                    }
                    (s.imported.name().to_string(), s.local.name.as_str(), s.span)
                }
                ImportDeclarationSpecifier::ImportDefaultSpecifier(d) => {
                    ("default".to_string(), d.local.name.as_str(), d.span)
                }
                ImportDeclarationSpecifier::ImportNamespaceSpecifier(ns) => {
                    // J105-MA1 (C02): a namespace of a compiled module of the call.
                    match resolved
                        .as_ref()
                        .and_then(|path| self.ctx.modules.get(path))
                        .cloned()
                    {
                        Some(module) => self.import_namespace(
                            spec,
                            &resolved,
                            module,
                            ns.local.name.as_str(),
                            ns.span,
                            i.span.start,
                        ),
                        None => {
                            self.refuse(ns.span, "namespace import");
                        }
                    }
                    continue;
                }
            };
            let imported = imported.as_str();
            let compiled = resolved
                .as_ref()
                .and_then(|path| self.ctx.modules.get(path))
                .cloned();
            if let Some(module) = compiled {
                self.import_compiled(spec, &resolved, module, imported, local, span, None);
                continue;
            }
            match resolved
                .as_deref()
                .and_then(|path| self.ctx.adapters.import(path, imported))
            {
                Some(adapter) => {
                    let class =
                        !matches!(adapter.kind, AdapterKind::Function | AdapterKind::Constant);
                    let (py, entry) =
                        renamed_py(imported, local, adapter.py_name.to_string(), class);
                    self.claim(local, &py, span);
                    self.imports
                        .entry(self.ctx.adapter_module.clone())
                        .or_default()
                        .insert(entry);
                    self.globals.insert(local.to_string(), py.clone());
                    match adapter.kind {
                        AdapterKind::Class(_) => {
                            self.classes.insert(local.to_string(), py);
                        }
                        // J87-3: an adapter Error class a compiled class may extend.
                        AdapterKind::ErrorClass => {
                            self.classes.insert(local.to_string(), py);
                            self.error_classes.insert(local.to_string());
                        }
                        AdapterKind::Function => {
                            self.adapter_fns.insert(local.to_string());
                            // J103-UX2 (e5): its answer carries the TypeScript return type.
                            if let Some(path) = resolved.as_deref()
                                && let Some(d) = self
                                    .ctx
                                    .adapter_fn_decls
                                    .get(&(path.to_string(), imported.to_string()))
                            {
                                self.adapter_decls.insert(local.to_string(), d.clone());
                            }
                            // J103-UM3: a registration adapter an `[[async_callback]]` row names.
                            if let Some(path) = resolved.as_deref()
                                && let Some(params) = self
                                    .ctx
                                    .callback_adapters
                                    .get(&(path.to_string(), imported.to_string()))
                            {
                                self.callback_locals
                                    .insert(local.to_string(), params.clone());
                                self.registers = true;
                            }
                            if adapter.promise {
                                self.async_fns.insert(local.to_string());
                            }
                            // J103-UM1: an adapter an `[[async_kept]]` row names is an `async def`.
                            if let Some(path) = resolved.as_deref()
                                && self
                                    .ctx
                                    .kept_adapters
                                    .contains(&(path.to_string(), imported.to_string()))
                            {
                                self.kept_callees.insert(local.to_string());
                            }
                            if adapter.contract == Some(Contract::CompareCodepoints) {
                                self.codepoint_fns.insert(local.to_string());
                            }
                            if let Some(takes) = self.ctx.adapters.arities.get(&adapter.py_name) {
                                self.host_arities.insert(local.to_string(), *takes);
                            }
                            if adapter.contract == Some(Contract::Str) {
                                self.str_fns.insert(local.to_string());
                            }
                            if adapter.contract == Some(Contract::Bool) {
                                self.bool_fns.insert(local.to_string());
                            }
                            if adapter.is(Some("node:crypto"), "createHash") {
                                self.hash_fns.insert(local.to_string());
                            }
                        }
                        AdapterKind::Constant => {}
                        // J89-4a: its methods dispatch in this module only.
                        AdapterKind::ImportedClass(ref methods) => {
                            if !adapter.plain.is_empty()
                                && let Some(row) = self.ctx.adapters.index(&adapter)
                            {
                                self.types.hosts.insert(local.to_string(), row);
                            }
                            self.classes.insert(local.to_string(), py);
                            self.imported_methods
                                .extend(methods.iter().map(|m| m.to_string()));
                        }
                    }
                }
                // J105-MO1 (C02): the `node:` module seam: an export of a Node builtin module with
                // a dictionary row group (`dictionary/node/<module>.toml`) is bound to its rows; an
                // export with no row keeps the refusal below.
                None if spec.strip_prefix("node:").is_some_and(|m| {
                    let d = crate::dictionary::active();
                    d.is_node_module(m) && d.rows_of(&format!("{spec}.{imported}")).next().is_some()
                }) =>
                {
                    let module = spec.trim_start_matches("node:").to_string();
                    self.claim(local, &py_name(local, false, false), span);
                    self.node_imports
                        .insert(local.to_string(), (module, imported.to_string()));
                }
                None => {
                    // J105-MOX (MOR m2): where Node's resolver throws for a mapped package, its
                    // reason and error code.
                    let modules = &self.ctx.modules;
                    let why = crate::cjs::package_entry(
                        spec,
                        &self.ctx.packages,
                        crate::cjs::IMPORT_CONDITIONS,
                        false,
                        &|m| modules.contains_key(m),
                    )
                    .and_then(Result::err);
                    let construct = match why {
                        Some(why) => format!("import of {imported} from {shown} ({why})"),
                        None => format!(
                            "import of {imported} from {shown}: no compiled module and no declared adapter"
                        ),
                    };
                    self.refuse(span, construct);
                    // Bound anyway, so each use is not refused again as an unknown global.
                    self.globals
                        .insert(local.to_string(), py_name(local, true, false));
                }
            }
        }
    }

    /// J105-PT101: the adapter module's `py_name`, for a row the program does not import by name (`process.pid`,
    /// `Buffer.from`, a namespace's member, a hash chain): under a name of the compiler's own, `_jsh_<py_name>`. The
    /// TypeScript never spelled the row's name, so a parameter, a local or a declaration of it is another thing.
    pub(super) fn host_row(&mut self, py_name: &str) -> String {
        let name = format!("_jsh_{py_name}");
        self.imports
            .entry(self.ctx.adapter_module.clone())
            .or_default()
            .insert(format!("{py_name} as {name}"));
        name
    }

    /// A value import of `imported` from the compiled `module` (`resolved` from `spec`) as
    /// `local`. J105-MA1: `alias` names the Python binding instead of `local`'s spelling (a
    /// namespace member `ns$x`).
    #[allow(clippy::too_many_arguments)]
    fn import_compiled(
        &mut self,
        spec: &str,
        resolved: &Option<String>,
        module: ModuleExports,
        imported: &str,
        local: &str,
        span: Span,
        alias: Option<&str>,
    ) {
        // ADLC B3 (#27): a type the module exports, imported without `type`: erased.
        if !module.names.contains_key(imported) && module.type_names.contains(imported) {
            return;
        }
        // J105-MS2 (C01): an import a CommonJS `require` became is a copy of `module.exports`
        // as it is when the statement runs, written there (`inplace_imports`). In a module whose
        // `module.exports = E` is static, one that loads a module of an import cycle before that
        // statement would hand the cycle Node's partial `{}` (`E` is not assigned yet): refused.
        let inplace = self.inplace_at;
        let cyclic_target = resolved
            .as_ref()
            .is_some_and(|path| self.ctx.cyclic_imports.contains(path));
        if let Some(at) = inplace
            && cyclic_target
            && self
                .ctx
                .esm
                .cjs
                .as_ref()
                .and_then(|c| c.export_at)
                .is_some_and(|e| at < e)
        {
            self.refuse(
                span,
                "global require (a require of a module in an import cycle before this module assigns module.exports, where Node hands the cycle a partial exports object)",
            );
            return;
        }
        // J105-MS2: an ES import of a CommonJS module imports its `module.exports` as `default`;
        // a named import (Node's names are the ones cjs-module-lexer finds) and one in a cycle
        // are refused.
        // J105-G1A (row 3): Node's `module.exports` export is the default; any other name is
        // one Node's CommonJS export lexer finds, read off `module.exports` once (`cjs_names`).
        let imported = if module.cjs && inplace.is_none() && imported == "module.exports" {
            "default"
        } else {
            imported
        };
        if module.cjs && inplace.is_none() {
            if imported != "default" && !cyclic_target {
                self.import_cjs_name(spec, resolved, &module, imported, local, span);
                return;
            }
            if cyclic_target {
                self.refuse(
                    span,
                    format!(
                        "global module (an import of the CommonJS module {spec} in an import cycle)"
                    ),
                );
                return;
            }
        }
        // The module that declares it, through any chain of re-exports, and the name it
        // declares (`default` is the name `export default` names): what a class's fields,
        // Error ancestry and the like are keyed by.
        let (origin, origin_name) = match &resolved {
            Some(path) => origin_of(&self.ctx.modules, path, imported),
            None => (String::new(), imported.to_string()),
        };
        let origin_module = self.ctx.modules.get(&origin).unwrap_or(&module).clone();
        let reexported =
            resolved.as_ref().is_some_and(|path| *path != origin) || origin_name != imported;
        let declared = origin_module.declared(&origin_name).to_string();
        let declared = declared.as_str();
        let Some((py, is_class)) = module.names.get(imported).cloned().map(|(py, class)| {
            // J105-MSX: an ES import reads the module's `module.exports` as its body left it.
            if module.cjs && inplace.is_none() && py == MODULE_EXPORTS_PY {
                (ESM_DEFAULT_PY.to_string(), class)
            } else {
                (py, class)
            }
        }) else {
            // J105-MA1: Node reads `undefined` for a member the namespace does not hold; the
            // subset refuses it.
            let construct = match alias {
                Some(_) => format!(
                    "namespace import member {imported} that {spec} does not export (Node reads undefined)"
                ),
                None => {
                    format!("import of {imported} from {spec}, which that module does not export")
                }
            };
            self.refuse(span, construct);
            return;
        };
        // J103-UM5: a kept export is imported under its private name (the kept body):
        // awaited for real from a kept body, crossed into from a boundary.
        let kept = module
            .kept
            .get(if reexported { imported } else { declared })
            .cloned();
        let (py, entry) = match (&kept, alias) {
            (Some(k), Some(alias)) => (alias.to_string(), format!("{k} as {alias}")),
            (None, Some(alias)) if alias == py => (py.clone(), py),
            (None, Some(alias)) => (alias.to_string(), format!("{py} as {alias}")),
            (Some(k), None) if declared == local => (k.clone(), k.clone()),
            (Some(k), None) => {
                let alias = kept_py_name(&py_name(local, true, false));
                (alias.clone(), format!("{k} as {alias}"))
            }
            (None, None) => renamed_py(declared, local, py, is_class),
        };
        // J105-MS1 (C03): a `let`/`var` its module assigns is read through the module object at
        // each read (`m.x`, the binding's current value), as an ES import is a live binding.
        if kept.is_none()
            && inplace.is_none()
            && !module.cjs
            && let Some(path) = &resolved
            && let Some((alias, attr)) = self.live_binding(path, imported)
        {
            // No Python name is bound here (each read names the module object), so nothing is
            // claimed but the alias (`_jsm_`: no source name is spelled so).
            let read = format!("{alias}.{attr}");
            self.globals.insert(local.to_string(), read);
            self.import_sources
                .insert(local.to_string(), (path.clone(), imported.to_string()));
            self.imported_from
                .insert(local.to_string(), (origin.clone(), declared.to_string()));
            self.live_reads.insert(local.to_string());
            return;
        }
        // J105-MO1 (C02): in an ordered cycle, a binding of a module of the cycle is read
        // through its module object at every read (`ModuleCtx::ordered_cycle`); every fact of it
        // is kept.
        let cycle_read = if self.ctx.ordered_cycle
            && kept.is_none()
            && inplace.is_none()
            && !module.cjs
            && let Some(path) = resolved
                .as_ref()
                .filter(|p| self.ctx.cyclic_imports.contains(*p))
        {
            let object = self.module_object(path, &module);
            let attr = module
                .names
                .get(imported)
                .map_or(py.clone(), |(p, _)| p.clone());
            let named = if alias.is_some() { imported } else { local };
            let read = if alias.is_none() && module.cycle_name(&attr).as_deref() == Some(local) {
                format!("{object}.{attr}")
            } else {
                format!(
                    "_js_cycle_get({object}, {}, {})",
                    py_str(&attr),
                    py_str(named)
                )
            };
            Some(read)
        } else {
            None
        };
        if let Some(read) = cycle_read {
            if let Some(path) = &resolved {
                self.import_sources
                    .insert(local.to_string(), (path.clone(), imported.to_string()));
                self.imported_from
                    .insert(local.to_string(), (origin.clone(), declared.to_string()));
            }
            self.globals.insert(local.to_string(), read.clone());
            if let Some(fact) = origin_module.rets.get(declared) {
                self.imported_rets.insert(local.to_string(), fact.clone());
            }
            if origin_module.generators.contains(declared) {
                self.generator_fns.insert(local.to_string());
            }
            if origin_module.asyncs.contains(declared) {
                self.async_fns.insert(local.to_string());
            }
            if is_class && origin_module.error_classes.contains(declared) {
                self.error_classes.insert(local.to_string());
            }
            if is_class {
                self.classes.insert(local.to_string(), read);
            }
            return;
        }
        let binding = resolved
            .as_deref()
            .and_then(|path| self.binding_of(Some(path), imported));
        self.claim_binding(local, &py, binding, span);
        if let Some(path) = &resolved {
            self.import_sources
                .insert(local.to_string(), (path.clone(), imported.to_string()));
            self.imported_from
                .insert(local.to_string(), (origin.clone(), declared.to_string()));
            if kept.is_some() {
                self.kept_callees.insert(local.to_string());
                self.kept_imports.insert(local.to_string(), path.clone());
            }
        }
        let cyclic = resolved
            .as_ref()
            .is_some_and(|path| self.ctx.cyclic_imports.contains(path));
        let into = if let Some(at) = inplace {
            self.inplace_imports.entry(at).or_default()
        } else if cyclic {
            self.cyclic_py.insert(py.clone());
            &mut self.late_imports
        } else {
            note_order(
                &mut self.import_order,
                &module_ref(&self.ctx, &module),
                None,
            );
            &mut self.imports
        };
        into.entry(module_ref(&self.ctx, &module))
            .or_default()
            .insert(entry);
        self.globals.insert(local.to_string(), py.clone());
        // J105-G1A (row 3): Node reads a CommonJS module's names off `module.exports` when the
        // first ES import of it evaluates, whatever that import names.
        if module.cjs
            && inplace.is_none()
            && !cyclic
            && let Some(path) = &resolved
            && let Ok(names) = self.cjs_export_names(path)
            && !names.is_empty()
        {
            self.cjs_snapshot(path, &module, &names);
        }
        if let Some(fact) = origin_module.rets.get(declared) {
            self.imported_rets.insert(local.to_string(), fact.clone());
        }
        if origin_module.generators.contains(declared) {
            self.generator_fns.insert(local.to_string());
        }
        if origin_module.lets.contains(declared) && inplace.is_none() && !module.cjs {
            self.let_imports
                .push((origin.clone(), declared.to_string(), span));
        }
        if origin_module.asyncs.contains(declared) {
            self.async_fns.insert(local.to_string());
        }
        if is_class && origin_module.error_classes.contains(declared) {
            self.error_classes.insert(local.to_string());
        }
        if is_class {
            self.classes.insert(local.to_string(), py);
        }
    }

    /// J105-G1A (row 3): the names Node offers to a named ES import of the CommonJS module
    /// `path`: those its lexer finds in the module (`cjs_names`) and, through each re-export of a
    /// compiled CommonJS module, in that one. `Err`: why Node's lexer may read one of them otherwise.
    fn cjs_export_names(&self, path: &str) -> Result<BTreeSet<String>, String> {
        let mut names = BTreeSet::new();
        let mut seen: HashSet<String> = HashSet::new();
        let mut todo = vec![path.to_string()];
        while let Some(at) = todo.pop() {
            if !seen.insert(at.clone()) {
                continue;
            }
            let Some((found, targets)) = self
                .ctx
                .modules
                .get(&at)
                .and_then(|m| m.cjs_names.as_ref().filter(|_| m.cjs))
            else {
                continue;
            };
            if let Some(why) = &found.doubt {
                return Err(format!("{at}: {why}"));
            }
            names.extend(found.names.iter().cloned());
            todo.extend(targets.iter().flatten().cloned());
        }
        names.remove("default");
        Ok(names)
    }

    /// J105-G1X (G1R m2): the first re-export form the lexer port leaves out in the CommonJS
    /// module `path` or a module it re-exports (`CjsNames::unported`).
    fn cjs_unported(&self, path: &str) -> Option<&'static str> {
        let mut seen: HashSet<String> = HashSet::new();
        let mut todo = vec![path.to_string()];
        while let Some(at) = todo.pop() {
            if !seen.insert(at.clone()) {
                continue;
            }
            let Some((found, targets)) = self
                .ctx
                .modules
                .get(&at)
                .and_then(|m| m.cjs_names.as_ref().filter(|_| m.cjs))
            else {
                continue;
            };
            if found.unported.is_some() {
                return found.unported;
            }
            todo.extend(targets.iter().flatten().cloned());
        }
        None
    }

    /// J105-G1A (row 3): the snapshot of the CommonJS module `path`'s names (`names`), bound once
    /// per importing module right after the `from` line that imports its `module.exports`
    /// (`cjs_after`): `_js_ob_cjs_ns` reads them off `module.exports` the first time any module
    /// imports it so, as Node's ES wrapper of a CommonJS module does when it evaluates. Returns
    /// the snapshot's variable.
    fn cjs_snapshot(
        &mut self,
        path: &str,
        module: &ModuleExports,
        names: &BTreeSet<String>,
    ) -> Option<String> {
        if let Some(ns) = self.cjs_ns.get(path) {
            return Some(ns.clone());
        }
        let exports_py = match module.names.get("default") {
            Some((py, _)) if py == MODULE_EXPORTS_PY => ESM_DEFAULT_PY.to_string(),
            Some((py, _)) => py.clone(),
            None => return None,
        };
        let n = self.cjs_ns.len();
        let alias = format!("_jsc{n}_exports");
        let ns = format!("_jsc{n}_ns");
        let target = module_ref(&self.ctx, module);
        let entry = format!("{exports_py} as {alias}");
        note_order(&mut self.import_order, &target, None);
        self.imports
            .entry(target.clone())
            .or_default()
            .insert(entry.clone());
        let listed: Vec<String> = names.iter().map(|n| py_str(n)).collect();
        let line = format!(
            "{ns} = _js_ob_cjs_ns({alias}, {}, __package__, ({},))",
            py_str(&target),
            listed.join(", ")
        );
        self.cjs_after.push((target, entry, vec![line]));
        self.cjs_ns.insert(path.to_string(), ns.clone());
        Some(ns)
    }

    /// J105-G1A (row 3): `import { name as local } from '<CommonJS module>'`. A name Node's lexer
    /// finds is bound to its value in the snapshot; any other is Node's link-time SyntaxError,
    /// refused.
    fn import_cjs_name(
        &mut self,
        spec: &str,
        resolved: &Option<String>,
        module: &ModuleExports,
        imported: &str,
        local: &str,
        span: Span,
    ) {
        let found = resolved
            .as_deref()
            .ok_or_else(|| "a module the call does not compile".to_string())
            .and_then(|path| self.cjs_export_names(path));
        let names = match found {
            Ok(names) => names,
            Err(why) => {
                self.refuse(
                    span,
                    format!(
                        "global module (an import of {imported} from the CommonJS module {spec}, whose export names Node's CommonJS lexer may read otherwise: {why})"
                    ),
                );
                return;
            }
        };
        if !names.contains(imported) {
            // J105-G1X (G1R m2): a re-export form the port does not read may hold the name.
            let unported = resolved.as_deref().and_then(|path| self.cjs_unported(path));
            let why = match unported {
                Some(form) => format!(
                    "{form} is a re-export form the subset does not port, and the name may come from it"
                ),
                None => format!(
                    "Node's CommonJS export lexer does not find that name, and Node throws SyntaxError: Named export '{imported}' not found"
                ),
            };
            self.refuse(
                span,
                format!(
                    "global module (an import of {imported} from the CommonJS module {spec}: {why})"
                ),
            );
            return;
        }
        let path = resolved.as_deref().unwrap_or_default();
        let Some(ns) = self.cjs_snapshot(path, module, &names) else {
            self.refuse(
                span,
                format!(
                    "global module (an import of {imported} from the CommonJS module {spec}, which exports no module.exports)"
                ),
            );
            return;
        };
        let py = py_name(local, true, false);
        self.claim(local, &py, span);
        self.globals.insert(local.to_string(), py.clone());
        let line = format!("{py} = {ns}[{}]", py_str(imported));
        if let Some((_, _, lines)) = self
            .cjs_after
            .iter_mut()
            .find(|(_, _, lines)| lines[0].starts_with(&format!("{ns} = ")))
        {
            lines.push(line);
        }
    }

    /// J105-MA1 (C02): `import * as ns from './m'` (or `export * as ns from './m'`, rewritten to
    /// it by `esm::desugar`), `m` a compiled module of the call. Each `ns.x` the module reads
    /// (`ns$x` after the rewrite) is bound as `import { x as ns$x }` would bind it, every fact
    /// kept. Where `ns` is read as a value (or exported), it is the namespace object: a
    /// `_JsModuleNs` of every value name `m` exports, in code-unit order as Node orders a module
    /// namespace's keys, written where the import stands. Its members are the values `m`'s
    /// bindings hold once `m` has run (`m` exports only bindings that are never assigned again,
    /// so these are the live values); a namespace of a module in an import cycle, read as a
    /// value, is refused (`m` may not have run yet).
    fn import_namespace(
        &mut self,
        spec: &str,
        resolved: &Option<String>,
        module: ModuleExports,
        ns: &str,
        span: Span,
        at: u32,
    ) {
        // J105-MS2 (C01): Node's namespace of a CommonJS module holds `default`,
        // `module.exports` and the names cjs-module-lexer finds: not compiled.
        if module.cjs {
            self.refuse(
                span,
                format!("global module (a namespace import of the CommonJS module {spec}: Node's namespace holds the names cjs-module-lexer finds, which the subset does not compile)"),
            );
            return;
        }
        self.esm_namespaces.insert(ns.to_string());
        let ns_py = py_name(ns, true, false);
        let member_alias = |x: &str| format!("_jsn_{ns_py}__{}", py_name(x, true, false));
        let members: Vec<String> = self
            .ctx
            .esm
            .ns_members
            .get(ns)
            .map(|m| m.iter().cloned().collect())
            .unwrap_or_default();
        for x in &members {
            let alias = member_alias(x);
            self.import_compiled(
                spec,
                resolved,
                module.clone(),
                x,
                &format!("{ns}${x}"),
                span,
                Some(&alias),
            );
        }
        let exported = self.ctx.esm.ns_exported.contains(ns);
        if !(exported || self.ctx.esm.ns_values.contains(ns)) {
            return;
        }
        let cyclic = resolved
            .as_ref()
            .is_some_and(|path| self.ctx.cyclic_imports.contains(path));
        if cyclic {
            self.refuse(
                span,
                "namespace import read as a value, of a module in an import cycle",
            );
            return;
        }
        let mut names: Vec<&String> = module.names.keys().collect();
        names.sort_by(|a, b| a.encode_utf16().cmp(b.encode_utf16()));
        let mut entries = Vec::new();
        for name in names {
            let local = format!("{ns}${name}");
            if !self.globals.contains_key(&local) {
                let alias = member_alias(name);
                self.import_compiled(
                    spec,
                    resolved,
                    module.clone(),
                    name,
                    &local,
                    span,
                    Some(&alias),
                );
            }
            if self.live_reads.contains(&local) {
                self.refuse(
                    span,
                    format!(
                        "namespace import read as a value, of a module whose let {name} is assigned (the object would copy it)"
                    ),
                );
                return;
            }
            if let Some(py) = self.globals.get(&local) {
                entries.push(format!("{}: {py}", py_str(name)));
            }
        }
        // J105-MO1 (C02): one namespace object per module, as Node's: every importer (and every
        // `export * as`) reads the one the module object holds (`_js_module_ns`).
        let Some(path) = resolved.as_ref() else {
            return;
        };
        let target = self.module_object(path, &module);
        self.claim(ns, &ns_py, span);
        self.globals.insert(ns.to_string(), ns_py.clone());
        if exported && !self.exports.contains(&ns_py) {
            self.exports.push(ns_py.clone());
        }
        self.ns_lines.entry(at).or_default().push(format!(
            "{ns_py} = _js_module_ns({target}, {{{}}})",
            entries.join(", ")
        ));
    }

    /// J89-5: a type imported from a compiled module of the call (`import type { Fact }`,
    /// `import { type Pool }`) declares the data fields it declares there, under the local name. A
    /// type the module itself declares under that name keeps its own (TypeScript refuses both).
    fn import_type_fields(&mut self, i: &ImportDeclaration<'_>) {
        let Some(spec) = i.source.value.as_str() else {
            return;
        };
        let Some(specifiers) = &i.specifiers else {
            return;
        };
        let Some(module) = self
            .resolve_compiled(spec)
            .as_ref()
            .and_then(|path| self.ctx.modules.get(path))
        else {
            return;
        };
        for specifier in specifiers {
            let ImportDeclarationSpecifier::ImportSpecifier(s) = specifier else {
                continue;
            };
            if !(i.import_kind.is_type() || s.import_kind.is_type()) {
                continue;
            }
            let imported = s.imported.name();
            let Some(fields) = module.type_fields.get(imported.as_str()) else {
                continue;
            };
            let local = s.local.name.to_string();
            if !self.types.fields.contains_key(&local) {
                self.types.fields.insert(local.clone(), fields.clone());
                self.types.data.insert(local);
            }
        }
    }

    /// `export { a, b }`: each a module-level name (declared or imported), exported as itself.
    /// J90-3: `export { a, type T } from './m.js'` (storage/index.ts): each value name imported
    /// as `import { a } from './m.js'` would import it (a compiled module of the call, or an
    /// adapter row), then exported. A renamed re-export, `export *`, and a name already bound here
    /// are refused. Another compiled module cannot import a name through the re-export (the
    /// re-exporting module's export table lists only what it declares): such an import is refused
    /// as one the module does not export.
    pub(super) fn re_export(&mut self, e: &ExportFromDeclaration<'_>) {
        if e.with_clause.is_some() {
            self.refuse(e.span, "re-export with an import attribute");
            return;
        }
        let Some(spec) = e.source.value.as_str() else {
            self.refuse(e.span, "re-export specifier with a lone surrogate");
            return;
        };
        let resolved = self.resolve_compiled(spec);
        for specifier in &e.specifiers {
            if specifier.export_kind.is_type() {
                continue;
            }
            let local = specifier.local.name();
            let local = local.as_str();
            let exported = specifier.exported.name();
            let exported = exported.as_str();
            let compiled = resolved
                .as_ref()
                .and_then(|path| self.ctx.modules.get(path))
                .cloned();
            let py = if let Some(module) = compiled {
                let Some((py, _)) = module.names.get(local).cloned() else {
                    let construct = format!(
                        "re-export of {local} from {spec}, which that module does not export"
                    );
                    self.refuse(specifier.span, construct);
                    continue;
                };
                if module.kept.contains_key(local) {
                    self.refuse(specifier.span, KEPT_RE_EXPORT_REFUSAL);
                    continue;
                }
                // J105-MS1: a live binding re-exported under its own name is served by this
                // module's `__getattr__` from its module object (no copy is bound here).
                if let Some(path) = resolved.as_ref()
                    && local == exported
                    && let Some((alias, attr)) = self.live_binding(path, local)
                {
                    self.live_exports.push((py.clone(), alias, attr));
                    let binding = self.binding_of(resolved.as_deref(), local);
                    self.claim_binding(exported, &py, binding, specifier.span);
                    if !self.exports.contains(&py) {
                        self.exports.push(py);
                    }
                    continue;
                }
                // J105-MO1 (C02): in an ordered cycle, a re-export of a module of the cycle is
                // served by `__getattr__` from its module object (Node's indirect binding).
                if self.ctx.ordered_cycle
                    && let Some(path) = resolved.as_ref()
                    && self.ctx.cyclic_imports.contains(path)
                    && !module.cjs
                {
                    let object = self.module_object(path, &module);
                    self.live_exports.push((py.clone(), object, py.clone()));
                    let binding = self.binding_of(resolved.as_deref(), local);
                    self.claim_binding(exported, &py, binding, specifier.span);
                    if !self.exports.contains(&py) {
                        self.exports.push(py);
                    }
                    continue;
                }
                if let Some(path) = resolved.as_ref() {
                    self.note_let(path, local, specifier.span);
                }
                // ADLC B3 (#27): the module's export table must list this re-export: a name it
                // exports twice (another re-export of it, or a declaration) is a link error in
                // Node, refused here.
                let listed = self.ctx.modules.get(&self.ctx.path).is_some_and(|me| {
                    me.re_exports
                        .get(exported)
                        .is_some_and(|(via, _, star)| !*star && Some(via) == resolved.as_ref())
                });
                if !listed {
                    let construct = format!(
                        "re-export of {exported} from {spec}, a name this module already exports"
                    );
                    self.refuse(specifier.span, construct);
                    continue;
                }
                let cyclic = resolved
                    .as_ref()
                    .is_some_and(|path| self.ctx.cyclic_imports.contains(path));
                let into = if cyclic {
                    self.cyclic_py.insert(py.clone());
                    &mut self.late_imports
                } else {
                    note_order(
                        &mut self.import_order,
                        &module_ref(&self.ctx, &module),
                        None,
                    );
                    &mut self.imports
                };
                into.entry(module_ref(&self.ctx, &module))
                    .or_default()
                    .insert(py.clone());
                py
            } else if let Some(adapter) = resolved
                .as_deref()
                .and_then(|path| self.ctx.adapters.import(path, local))
            {
                let py = adapter.py_name.to_string();
                self.imports
                    .entry(self.ctx.adapter_module.clone())
                    .or_default()
                    .insert(py.clone());
                py
            } else {
                let construct = format!(
                    "re-export of {local} from {spec}: no compiled module and no declared adapter"
                );
                self.refuse(specifier.span, construct);
                continue;
            };
            // J105-MA1: one binding exported under two names (`export { a, a as b }` in its
            // module) is one Python name: the claim is the binding's, not the export's.
            let binding = self.binding_of(resolved.as_deref(), local);
            self.claim_binding(exported, &py, binding, specifier.span);
            if !self.exports.contains(&py) {
                self.exports.push(py);
            }
        }
    }

    /// J105-MA1: the binding `name` names in the compiled module `path` (`origin_of`: the
    /// declaring module and its declared name), when `path` is one.
    fn binding_of(&self, path: Option<&str>, name: &str) -> Option<String> {
        let path = path.filter(|p| self.ctx.modules.contains_key(*p))?;
        let (origin, at) = origin_of(&self.ctx.modules, path, name);
        let declared = self
            .ctx
            .modules
            .get(&origin)
            .map_or(at.as_str(), |m| m.declared(&at));
        Some(format!("{origin}#{declared}"))
    }

    /// `claim`, except that a Python name already bound to the same imported `binding` (one
    /// binding a module exports under two names: `export { a, a as b }`) is no collision.
    fn claim_binding(&mut self, src: &str, py: &str, binding: Option<String>, span: Span) {
        if let Some(b) = &binding
            && self.py_binding.get(py) == Some(b)
        {
            return;
        }
        self.claim(src, py, span);
        if let Some(b) = binding {
            self.py_binding.entry(py.to_string()).or_insert(b);
        }
    }

    /// ADLC B3 (#27): `export * from './m'`, `m` a compiled module of the call: every value name
    /// the module exports through this statement (`close_re_exports`: not `default`, not a name
    /// it exports itself, not an ambiguous one) is imported from `m` and exported, as
    /// `export { a, b } from './m'` would be. `export * as ns`, an import attribute, a source
    /// that is no compiled module of the call, and a kept async function are refused.
    pub(super) fn export_star(&mut self, e: &ExportAllDeclaration<'_>, out: &mut Vec<String>) {
        // J105-MO1 (C02): `export * as ns` of a compiled module is rewritten into the namespace
        // import it exports (`esm::desugar`); what is left here is refused, saying why.
        if let Some(exported) = &e.exported {
            let name = exported.name();
            // J105-EV2: of a module not in the call: a stand-in every use of which stops loudly.
            if self.ctx.esm.ns_exported.contains(name.as_str()) {
                let spec = e.source.value.as_str().unwrap_or_default();
                let py = crate::pyfmt::py_name(name.as_str(), true, false);
                self.claim(name.as_str(), &py, e.span);
                out.push(format!("{py} = _js_ns_absent({})", py_str(spec)));
                self.exports.push(py);
                self.rows.warnings.push((
                    e.span,
                    format!("{spec} is not compiled in the same call: its code does not run, and a use of {name} stops at run time"),
                ));
                return;
            }
            let construct = if self.ctx.esm.ns_spelled.contains(name.as_str()) {
                format!(
                    "export * as a namespace, {name}, which the module also spells as a name (export * as binds no local name)"
                )
            } else if e.with_clause.is_some() {
                "export * as a namespace with an import attribute".to_string()
            } else if self
                .resolve_compiled(e.source.value.as_str().unwrap_or_default())
                .is_some_and(|p| self.ctx.modules.contains_key(&p))
            {
                "export * as a namespace whose name is not a plain identifier".to_string()
            } else {
                "export * as a namespace of a module not compiled in the same call".to_string()
            };
            self.refuse(e.span, construct);
            return;
        }
        if e.with_clause.is_some() {
            self.refuse(e.span, "re-export with an import attribute");
            return;
        }
        let Some(spec) = e.source.value.as_str() else {
            self.refuse(e.span, "re-export specifier with a lone surrogate");
            return;
        };
        // A module `barrel_skips` left out re-exports nothing (no kept module needs its names).
        let skipped = &self.ctx.skipped;
        let modules = &self.ctx.modules;
        let left_out = resolve_module(&self.ctx.path, spec, &self.ctx.packages, &|m| {
            modules.contains_key(m) || skipped.contains(m)
        })
        .is_some_and(|path| skipped.contains(&path));
        if left_out {
            return;
        }
        let resolved = self.resolve_compiled(spec);
        let Some((path, module)) =
            resolved.and_then(|path| self.ctx.modules.get(&path).cloned().map(|m| (path, m)))
        else {
            self.refuse(
                e.span,
                "export * from a module not compiled in the same call",
            );
            return;
        };
        let names: Vec<String> = self
            .ctx
            .modules
            .get(&self.ctx.path)
            .map(|me| {
                me.re_exports
                    .iter()
                    .filter(|(_, (via, _, star))| *star && *via == path)
                    .map(|(name, _)| name.clone())
                    .collect()
            })
            .unwrap_or_default();
        for name in names {
            if module.kept.contains_key(&name) {
                self.refuse(e.span, KEPT_RE_EXPORT_REFUSAL);
                continue;
            }
            let Some((py, _)) = module.names.get(&name).cloned() else {
                continue;
            };
            // J105-MS1: a live binding is served by `__getattr__` (`re_export`).
            if let Some((alias, attr)) = self.live_binding(&path, &name) {
                self.live_exports.push((py.clone(), alias, attr));
                let binding = self.binding_of(Some(&path), &name);
                self.claim_binding(&name, &py, binding, e.span);
                if !self.exports.contains(&py) {
                    self.exports.push(py);
                }
                continue;
            }
            // J105-MO1 (C02): in an ordered cycle, served by `__getattr__` (`re_export`).
            if self.ctx.ordered_cycle && self.ctx.cyclic_imports.contains(&path) && !module.cjs {
                let object = self.module_object(&path, &module);
                self.live_exports.push((py.clone(), object, py.clone()));
                let binding = self.binding_of(Some(&path), &name);
                self.claim_binding(&name, &py, binding, e.span);
                if !self.exports.contains(&py) {
                    self.exports.push(py);
                }
                continue;
            }
            self.note_let(&path, &name, e.span);
            let into = if self.ctx.cyclic_imports.contains(&path) {
                self.cyclic_py.insert(py.clone());
                &mut self.late_imports
            } else {
                note_order(
                    &mut self.import_order,
                    &module_ref(&self.ctx, &module),
                    None,
                );
                &mut self.imports
            };
            into.entry(module_ref(&self.ctx, &module))
                .or_default()
                .insert(py.clone());
            let binding = self.binding_of(Some(&path), &name);
            self.claim_binding(&name, &py, binding, e.span);
            if !self.exports.contains(&py) {
                self.exports.push(py);
            }
        }
    }

    /// ADLC B3 (#27): `export default <name>;`, `name` a class, function or `const` this module
    /// declares (`scan_module`): `default` is that name, exported as `export { name }` would be
    /// (no code; another compiled module imports it as `import X from`). Every other form (a
    /// declaration, an expression, an imported or `let` name) is refused.
    pub(super) fn export_default(&mut self, e: &ExportDefaultDeclaration<'_>) {
        let declared = self
            .ctx
            .modules
            .get(&self.ctx.path)
            .and_then(|me| me.default_of.clone());
        let py = declared.and_then(|name| self.globals.get(&name).cloned());
        let Some(py) = py else {
            self.refuse(
                e.span,
                "export default of anything but a class, function or const this module declares",
            );
            return;
        };
        if !self.exports.contains(&py) {
            self.exports.push(py);
        }
    }

    pub(super) fn export_list(&mut self, e: &ExportNamedDeclaration<'_>) {
        for specifier in &e.specifiers {
            if specifier.export_kind.is_type() {
                continue;
            }
            let local = specifier.local.name();
            let exported = specifier.exported.name();
            // J103-UM5: an imported kept export listed here would publish its private kept body.
            // J105-MA1: so would a kept function exported under another name.
            if self.kept_imports.contains_key(local.as_str())
                || (exported != local && self.ctx.kept_public.contains_key(local.as_str()))
            {
                self.refuse(specifier.span, KEPT_RE_EXPORT_REFUSAL);
                continue;
            }
            // J105-MA1 (C02): an imported binding of a compiled module is re-exported (an
            // indirect export): this module binds the Python name that module exports it under,
            // which is what a module importing it from here imports (`close_re_exports`).
            if let Some((path, imported)) = self.import_sources.get(local.as_str()).cloned()
                && let Some(module) = self.ctx.modules.get(&path).cloned()
                && let Some((py, _)) = module.names.get(&imported).cloned()
            {
                // J105-MS1: a live binding is served by `__getattr__` (no copy bound here).
                if self.live_reads.contains(local.as_str())
                    && let Some((alias, attr)) = self.live_binding(&path, &imported)
                {
                    self.live_exports.push((py.clone(), alias, attr));
                    if !self.exports.contains(&py) {
                        self.exports.push(py);
                    }
                    continue;
                }
                // J105-MO1 (C02): in an ordered cycle, served by `__getattr__` (`re_export`).
                if self.ctx.ordered_cycle && self.ctx.cyclic_imports.contains(&path) && !module.cjs
                {
                    let object = self.module_object(&path, &module);
                    self.live_exports.push((py.clone(), object, py.clone()));
                    if !self.exports.contains(&py) {
                        self.exports.push(py);
                    }
                    continue;
                }
                if self.globals.get(local.as_str()) != Some(&py) {
                    let owner = format!("{local} (re-exported as {exported})");
                    self.claim(&owner, &py, specifier.span);
                    let into = if self.ctx.cyclic_imports.contains(&path) {
                        self.cyclic_py.insert(py.clone());
                        &mut self.late_imports
                    } else {
                        note_order(
                            &mut self.import_order,
                            &module_ref(&self.ctx, &module),
                            None,
                        );
                        &mut self.imports
                    };
                    into.entry(module_ref(&self.ctx, &module))
                        .or_default()
                        .insert(py.clone());
                }
                if !self.exports.contains(&py) {
                    self.exports.push(py);
                }
                continue;
            }
            // J105-MA1 (C02): `export { a as b }` of a name the module binds: the module
            // exports `a`'s binding as `b` (`scan_module`, `ModuleExports::aliases`).
            match self.globals.get(local.as_str()) {
                Some(py) => {
                    if !self.exports.contains(py) {
                        self.exports.push(py.clone());
                    }
                }
                None => {
                    self.refuse(specifier.span, "export of a name this module does not bind");
                }
            }
        }
    }
}

/// J103-U5: each module-level function's declared return type (`types::decl_ty`).
pub fn fn_decls(
    program: &Program<'_>,
    decls: &TypeDecls,
    classes: &BTreeMap<String, String>,
    infos: &BTreeMap<String, ClassInfo>,
) -> HashMap<String, DeclTy> {
    let mut out = HashMap::new();
    for stmt in &program.body {
        let decl = match stmt {
            Statement::ExportDeclaration(e) => Some(&e.declaration),
            _ => stmt.as_declaration(),
        };
        if let Some(Declaration::FunctionDeclaration(f)) = decl
            && let Some(id) = &f.id
            && !f.r#async
            && !f.generator
            && f.body.is_some()
            && let Some(ret) = &f.return_type
        {
            let d = types::decl_ty(&ret.type_annotation, decls, classes, infos);
            if !d.is_empty() {
                out.insert(id.name.to_string(), d);
            }
        }
    }
    out
}

/// J103-U5 (row 4): every compiled module `program` imports or re-exports from, type-only
/// imports included (`compiled_imports` keeps the value imports only).
pub fn imported_modules(
    program: &Program<'_>,
    path: &str,
    modules: &HashMap<String, ModuleExports>,
    packages: &[Package],
) -> HashSet<String> {
    let mut out = HashSet::new();
    for stmt in &program.body {
        let source = match stmt {
            Statement::ImportDeclaration(i) => &i.source,
            Statement::ExportFromDeclaration(e) => &e.source,
            Statement::ExportAllDeclaration(e) => &e.source,
            _ => continue,
        };
        if let Some(spec) = source.value.as_str()
            && let Some(target) = resolve_module(path, spec, packages, &|m| modules.contains_key(m))
            && modules.contains_key(&target)
        {
            out.insert(target);
        }
    }
    out
}

pub fn compiled_imports(
    program: &Program<'_>,
    path: &str,
    modules: &HashMap<String, ModuleExports>,
    packages: &[Package],
) -> HashSet<String> {
    let mut out = HashSet::new();
    for stmt in &program.body {
        // J90-3: a value re-export binds what an import of the same names would.
        if let Statement::ExportFromDeclaration(e) = stmt
            && !e.export_kind.is_type()
            && e.specifiers.iter().any(|s| !s.export_kind.is_type())
        {
            if let Some(spec) = e.source.value.as_str()
                && let Some(target) =
                    resolve_module(path, spec, packages, &|m| modules.contains_key(m))
                && modules.contains_key(&target)
            {
                out.insert(target);
            }
            continue;
        }
        // ADLC B3 (#27): so does `export * from` (its names are imported where they are written).
        if let Statement::ExportAllDeclaration(e) = stmt
            && !e.export_kind.is_type()
        {
            if let Some(spec) = e.source.value.as_str()
                && let Some(target) =
                    resolve_module(path, spec, packages, &|m| modules.contains_key(m))
                && modules.contains_key(&target)
            {
                out.insert(target);
            }
            continue;
        }
        let Statement::ImportDeclaration(i) = stmt else {
            continue;
        };
        if i.import_kind.is_type() {
            continue;
        }
        let values = i.specifiers.as_ref().is_some_and(|specifiers| {
            specifiers.iter().any(|s| match s {
                ImportDeclarationSpecifier::ImportSpecifier(s) => !s.import_kind.is_type(),
                _ => true,
            })
        });
        if !values {
            continue;
        }
        if let Some(spec) = i.source.value.as_str()
            && let Some(target) = resolve_module(path, spec, packages, &|m| modules.contains_key(m))
            && modules.contains_key(&target)
        {
            out.insert(target);
        }
    }
    out
}

/// ADLC B3 (#27, owner ruling 2026-12-18): a package the call maps opt-in (`--package`), so a
/// bare specifier (`exsorted/base`) names modules of the call. Its modules' paths, as printed,
/// start `<name>/` (the CLI spells them so), and they compile to the Python package `<name>`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Package {
    /// The bare specifier's first segment (`exsorted`).
    pub name: String,
    /// Its export map as the package declares it: subpath (`base`) -> path below the package
    /// (`sorted/base`). Empty: every subpath is its path below the package. Not empty: only the
    /// subpaths listed import (Node refuses any other), each the longest listed prefix.
    pub exports: Vec<(String, String)>,
    /// J105-MO1 (C02): the text of its own `package.json` (`<name>/package.json`), when the call
    /// has it (`lib.rs` fills it): with no `exports` above, a bare specifier of the package
    /// resolves through its `exports`, `main` and `index.js` as Node does (`cjs::package_entry`).
    pub json: Option<String>,
}

/// ADLC B3 (#27): a bare specifier through the mapped packages: `name` is `<name>` (its
/// `index.ts`), `name/sub` the path the export map gives `sub` (or `<name>/sub` with no map).
/// An unmapped package, or a subpath its map does not list, resolves to nothing (refused).
fn resolve_package(spec: &str, packages: &[Package]) -> Option<String> {
    let (name, sub) = match spec.split_once('/') {
        Some((name, sub)) => (name, Some(sub)),
        None => (spec, None),
    };
    let package = packages.iter().find(|p| p.name == name)?;
    let Some(sub) = sub else {
        return Some(name.to_string());
    };
    if sub.split('/').any(|piece| matches!(piece, "" | "." | "..")) {
        return None;
    }
    if package.exports.is_empty() {
        return Some(format!("{name}/{sub}"));
    }
    package
        .exports
        .iter()
        .filter(|(key, _)| sub == key || sub.starts_with(&format!("{key}/")))
        .max_by_key(|(key, _)| key.len())
        .map(|(key, target)| {
            let rest = &sub[key.len()..];
            let target = target.trim_matches('/');
            if target.is_empty() {
                format!("{name}{rest}")
            } else {
                format!("{name}/{target}{rest}")
            }
        })
}

/// ADLC B3 (#27): `resolve_specifier`, then, where that names no module of the call, TypeScript's
/// extensionless lookup among the modules of the call only (`known`), in its order: `<path>.ts`,
/// then `<path>/index.ts`. A path matching no compiled module stays as `resolve_specifier` gives
/// it, so the import is refused as before; nothing outside the call is ever probed.
pub fn resolve_module(
    importer: &str,
    spec: &str,
    packages: &[Package],
    known: &dyn Fn(&str) -> bool,
) -> Option<String> {
    // J105-MO1 (C02): a mapped package whose package.json has `exports`: the target the import
    // conditions select; a subpath it does not export resolves to nothing (refused).
    if !(spec.starts_with("./") || spec.starts_with("../") || spec.starts_with("node:"))
        && let Some(entry) =
            crate::cjs::package_entry(spec, packages, crate::cjs::IMPORT_CONDITIONS, false, known)
    {
        return entry.ok().flatten();
    }
    // J105-MA1 (Finding 0): a specifier that names a compiled JavaScript module as it is
    // (`./x.js`, `./x.mjs`) is that module, as Node resolves it; only otherwise is `./x.js` the
    // TypeScript convention's `x.ts`.
    if let Some(exact) = join_specifier(importer, spec, packages)
        && (exact.ends_with(".js") || exact.ends_with(".mjs"))
        && known(&exact)
    {
        return Some(exact);
    }
    let joined = resolve_specifier(importer, spec, packages)?;
    if known(&joined) || spec.starts_with("node:") || joined.ends_with(".ts") {
        return Some(joined);
    }
    let mut candidates = vec![format!("{joined}.ts"), format!("{joined}/index.ts")];
    // J105-MA1: a bare package name with no `index.ts` is its `index.js`, Node's default `main`.
    if !spec.starts_with('.') && !spec.contains('/') {
        candidates.push(format!("{joined}/index.js"));
    }
    candidates
        .into_iter()
        .find(|candidate| known(candidate))
        .or(Some(joined))
}

/// The relative module an import of compiled `target` names from the module `ctx` lowers:
/// `.<stem>` in the flat layout; ADLC B3 (#27) in the package layout, up from this module's
/// package to the one both share, then down to the target (`from ....utils.assertion import`,
/// `from . import` for this package's own `__init__`).
/// J105-MSX (MSR B1): note the import slot `(module, entry)` in `order` (`Lowerer::import_order`)
/// the first time it is imported.
pub(super) fn note_order(
    order: &mut Vec<(String, Option<String>)>,
    module: &str,
    entry: Option<&str>,
) {
    if !order
        .iter()
        .any(|(m, e)| m == module && e.as_deref() == entry)
    {
        order.push((module.to_string(), entry.map(str::to_string)));
    }
}

pub(super) fn module_ref(ctx: &ModuleCtx, target: &ModuleExports) -> String {
    let (Some(from), Some(to)) = (&ctx.package, &target.dotted) else {
        return format!(".{}", target.py_module);
    };
    let common = from.iter().zip(to).take_while(|(a, b)| a == b).count();
    format!(
        "{}{}",
        ".".repeat(1 + from.len() - common),
        to[common..].join(".")
    )
}

pub fn resolve_specifier(importer: &str, spec: &str, packages: &[Package]) -> Option<String> {
    let joined = join_specifier(importer, spec, packages)?;
    if spec.starts_with("node:") || !(spec.starts_with("./") || spec.starts_with("../")) {
        return Some(joined);
    }
    Some(match joined.strip_suffix(".js") {
        Some(stem) => format!("{stem}.ts"),
        None => joined,
    })
}

/// J105-MA1: the path `spec` names from `importer`, as written (no extension rewritten): a Node
/// builtin as itself, a bare specifier through the mapped packages, a relative one joined.
fn join_specifier(importer: &str, spec: &str, packages: &[Package]) -> Option<String> {
    // J87-3: a Node builtin (`node:fs`) is its own key in the adapter table.
    if spec.starts_with("node:") {
        return Some(spec.to_string());
    }
    if !(spec.starts_with("./") || spec.starts_with("../")) {
        return resolve_package(spec, packages);
    }
    let mut parts: Vec<&str> = importer.split('/').collect();
    parts.pop();
    for piece in spec.split('/') {
        match piece {
            "." | "" => {}
            ".." => {
                parts.pop()?;
            }
            other => parts.push(other),
        }
    }
    Some(parts.join("/"))
}

/// What a module offers the others of its call: its exports, the method names its EXPORTED
/// classes declare (they reach every module of the call), and the method names its other classes
/// declare (J89-5a: they dispatch in this module only, as an `ImportedClass` adapter's do).
/// ADLC B3 (#27): close every module's export table over its re-exports, as ECMAScript's
/// `GetExportedNames` does, among the compiled modules of the call: `export { a } from './m'`
/// exports what `m` exports as `a`, and `export * from './m'` every name `m` exports but
/// `default` and the names the module exports itself (declared, or named by a re-export). A name
/// two `export *` provide from different declaring modules is ambiguous, exported by neither (an
/// import of it is refused, as TypeScript refuses it). Types follow the same rules
/// (`type_names`). Repeated until nothing changes, so chains and cycles of `export *` settle.
/// A source that is not a compiled module of the call adds nothing (its lowering refuses it).
pub fn close_re_exports(
    modules: &mut HashMap<String, ModuleExports>,
    programs: &[(&str, &Program<'_>)],
    packages: &[Package],
) {
    // Per module: (source module, Some(named) | None for `export *`), in source order.
    type ReExport = (String, Option<Vec<(String, String)>>);
    let mut decls: Vec<(String, Vec<ReExport>)> = Vec::new();
    for (path, program) in programs {
        let mut list = Vec::new();
        let imported = imported_locals(program);
        for stmt in &program.body {
            let (spec, names) = match stmt {
                Statement::ExportFromDeclaration(e) if !e.export_kind.is_type() => (
                    e.source.value.as_str(),
                    Some(
                        e.specifiers
                            .iter()
                            .filter(|s| !s.export_kind.is_type())
                            .map(|s| (s.local.name().to_string(), s.exported.name().to_string()))
                            .collect::<Vec<_>>(),
                    ),
                ),
                Statement::ExportAllDeclaration(e)
                    if !e.export_kind.is_type() && e.exported.is_none() =>
                {
                    (e.source.value.as_str(), None)
                }
                // J105-MA1 (C02): `export { x }` of an imported `x` re-exports it, as
                // `export { x } from` its module would (ECMA-262 ResolveExport: an indirect
                // export).
                Statement::ExportNamedDeclaration(e) if !e.export_kind.is_type() => {
                    for s in e.specifiers.iter().filter(|s| !s.export_kind.is_type()) {
                        let Some((spec, name)) = imported.get(s.local.name().as_str()) else {
                            continue;
                        };
                        if let Some(target) =
                            resolve_module(path, spec, packages, &|m| modules.contains_key(m))
                            && modules.contains_key(&target)
                            && target != *path
                        {
                            list.push((
                                target,
                                Some(vec![(name.clone(), s.exported.name().to_string())]),
                            ));
                        }
                    }
                    continue;
                }
                _ => continue,
            };
            let Some(spec) = spec else { continue };
            if let Some(target) = resolve_module(path, spec, packages, &|m| modules.contains_key(m))
                && modules.contains_key(&target)
                && target != *path
            {
                list.push((target, names));
            }
        }
        decls.push((path.to_string(), list));
    }
    // The names each module declares and exports itself: never replaced by a re-export.
    let own: HashMap<String, HashSet<String>> = modules
        .iter()
        .map(|(path, m)| {
            let mut names: HashSet<String> = m.names.keys().cloned().collect();
            names.extend(m.type_names.iter().cloned());
            (path.clone(), names)
        })
        .collect();
    let mut ambiguous: HashMap<String, HashSet<String>> = HashMap::new();
    loop {
        let mut grew = false;
        for (path, list) in &decls {
            // Explicit re-exports first: `export *` never replaces one.
            let mut ordered: Vec<&ReExport> = list.iter().filter(|d| d.1.is_some()).collect();
            ordered.extend(list.iter().filter(|d| d.1.is_none()));
            for (source, named) in ordered {
                let from = modules[source].clone();
                let star = named.is_none();
                // (the name in `source`, the name this module exports it as)
                let values: Vec<(String, String)> = match named {
                    Some(names) => names.clone(),
                    None => from.names.keys().map(|k| (k.clone(), k.clone())).collect(),
                };
                let types: Vec<(String, String)> = match named {
                    Some(names) => names
                        .iter()
                        .filter(|(local, _)| from.type_names.contains(local))
                        .cloned()
                        .collect(),
                    None => from
                        .type_names
                        .iter()
                        .map(|k| (k.clone(), k.clone()))
                        .collect(),
                };
                let module = modules.get_mut(path).expect("a module of the call");
                for (local, name) in values {
                    if (star && local == "default") || own[path].contains(&name) {
                        continue;
                    }
                    let Some(entry) = from.names.get(&local).cloned() else {
                        continue;
                    };
                    let (origin, origin_name) = match from.re_exports.get(&local) {
                        Some((_, o, _)) => (
                            o.clone(),
                            from.re_names
                                .get(&local)
                                .map_or_else(|| local.clone(), |(_, at)| at.clone()),
                        ),
                        None => (source.clone(), local.clone()),
                    };
                    let names_here = (local.clone(), origin_name.clone());
                    // An explicit re-export settles a name `export *` left ambiguous.
                    let lost = star && ambiguous.get(path).is_some_and(|a| a.contains(&name));
                    let same = |module: &ModuleExports, seen: &String| {
                        *seen == origin
                            && module
                                .re_names
                                .get(&name)
                                .is_some_and(|(_, at)| *at == origin_name)
                    };
                    match module.re_exports.get(&name) {
                        _ if lost => {}
                        Some((_, seen, was_star)) if same(module, seen) && (star || !*was_star) => {
                        }
                        Some((_, _, true)) if !star => {
                            module.names.insert(name.clone(), entry);
                            module.generators.remove(&name);
                            module.asyncs.remove(&name);
                            if from.generators.contains(&local) {
                                module.generators.insert(name.clone());
                            }
                            if from.asyncs.contains(&local) {
                                module.asyncs.insert(name.clone());
                            }
                            module.re_names.insert(name.clone(), names_here);
                            module
                                .re_exports
                                .insert(name, (source.clone(), origin, false));
                            grew = true;
                        }
                        Some((_, _, true)) if star => {
                            // Two `export *` of different bindings: ambiguous, exported by neither.
                            module.re_exports.remove(&name);
                            module.re_names.remove(&name);
                            module.names.remove(&name);
                            ambiguous
                                .entry(path.clone())
                                .or_default()
                                .insert(name.clone());
                            grew = true;
                        }
                        Some(_) => {}
                        None => {
                            if !star && let Some(a) = ambiguous.get_mut(path) {
                                a.remove(&name);
                            }
                            module.names.insert(name.clone(), entry);
                            if from.generators.contains(&local) {
                                module.generators.insert(name.clone());
                            }
                            if from.asyncs.contains(&local) {
                                module.asyncs.insert(name.clone());
                            }
                            module.re_names.insert(name.clone(), names_here);
                            module
                                .re_exports
                                .insert(name, (source.clone(), origin, star));
                            grew = true;
                        }
                    }
                }
                for (local, name) in types {
                    if own[path].contains(&name) || module.type_names.contains(&name) {
                        continue;
                    }
                    module.type_names.insert(name.clone());
                    if let Some(fields) = from.type_fields.get(&local) {
                        module.type_fields.insert(name, fields.clone());
                    }
                    grew = true;
                }
            }
        }
        if !grew {
            break;
        }
    }
}

/// ADLC B3 (#27): the type aliases and interfaces `program` exports, declared exported or named
/// by a local `export { T }` / `export type { T }`. A value of the same name is not a type here.
pub fn exported_type_names(program: &Program<'_>) -> HashSet<String> {
    let mut declared = HashSet::new();
    let mut out = HashSet::new();
    for stmt in &program.body {
        let (decl, exported) = match stmt {
            Statement::ExportDeclaration(e) => (Some(&e.declaration), true),
            _ => (stmt.as_declaration(), false),
        };
        let name = match decl {
            Some(Declaration::TSTypeAliasDeclaration(a)) => a.id.name.as_str(),
            Some(Declaration::TSInterfaceDeclaration(i)) => i.id.name.as_str(),
            _ => continue,
        };
        declared.insert(name.to_string());
        if exported {
            out.insert(name.to_string());
        }
    }
    for stmt in &program.body {
        if let Statement::ExportNamedDeclaration(e) = stmt {
            for specifier in &e.specifiers {
                let local = specifier.local.name().to_string();
                if declared.contains(&local) && specifier.exported.name() == local.as_str() {
                    out.insert(local);
                }
            }
        }
    }
    out
}

pub type ModuleScan = (
    HashMap<String, (String, bool)>,
    HashSet<String>,
    HashSet<String>,
);

/// J105-MA1: `default_name` is the name the module exports as `default`; `default_public` when
/// `esm::desugar` made it (its Python name is then public, as an exported name's is, or
/// `default_py` for the `const` of `export default <expression>`).
pub fn scan_module(
    program: &Program<'_>,
    default_name: Option<&str>,
    default_public: bool,
    default_py: Option<&str>,
) -> ModuleScan {
    let mut exports = HashMap::new();
    let mut class_methods: Vec<(String, Vec<String>)> = Vec::new();
    let mut locals: HashMap<String, (String, bool)> = HashMap::new();
    for stmt in &program.body {
        let (decl, exported) = match stmt {
            Statement::ExportDeclaration(e) => (Some(&e.declaration), true),
            _ => (stmt.as_declaration(), false),
        };
        let Some(decl) = decl else { continue };
        let mut bind = |name: &str, entry: (String, bool)| {
            locals.insert(name.to_string(), entry.clone());
            if exported {
                exports.insert(name.to_string(), entry);
            }
        };
        // J105-MA1: the name `esm::desugar` exports as `default` is spelled as an exported one.
        let public = |name: &str| exported || (default_public && default_name == Some(name));
        match decl {
            Declaration::FunctionDeclaration(f) => {
                if let Some(id) = &f.id {
                    bind(
                        id.name.as_str(),
                        (
                            py_name(id.name.as_str(), true, !public(id.name.as_str())),
                            false,
                        ),
                    );
                }
            }
            Declaration::VariableDeclaration(v) => {
                // J89-2: a module-level `let` is a live binding another compiled module imports
                // as a snapshot (`from .m import X` copies the value once). J105-MA3: it is
                // offered as a `const` is; the copy is the live value when the module assigns it
                // nowhere after its declaration, and an import of one it assigns is refused after
                // the compile (`lib.rs`). J105-MOX (driver item 2): a `var` is offered as a `let`
                // is (Node exports it as a live binding, `undefined` until its declaration runs).
                // An ambient declaration is not offered.
                if v.declare {
                    continue;
                }
                for d in &v.declarations {
                    let mut ids = Vec::new();
                    pattern_idents(&d.id, &mut ids);
                    for id in ids {
                        let name = id.name.as_str();
                        let py = match default_py {
                            Some(py) if default_name == Some(name) => py.to_string(),
                            _ => py_name(name, true, !public(name)),
                        };
                        bind(name, (py, false));
                    }
                }
            }
            Declaration::ClassDeclaration(c) => {
                if let Some(id) = &c.id {
                    bind(
                        id.name.as_str(),
                        (
                            class_py_name(id.name.as_str(), public(id.name.as_str())),
                            true,
                        ),
                    );
                }
                let mut declared = Vec::new();
                for element in &c.body.body {
                    if let ClassElement::MethodDefinition(m) = element
                        && m.kind == MethodDefinitionKind::Method
                        && let Some(name) = property_key_name(&m.key)
                    {
                        declared.push(name);
                    }
                }
                // An anonymous class cannot be named by an export (and is refused when lowered).
                let name =
                    c.id.as_ref()
                        .map_or(String::new(), |id| id.name.to_string());
                class_methods.push((name, declared));
            }
            _ => {}
        }
    }
    // J105-MOX (driver item 2): a `var` a block, branch or loop at module level declares is a
    // module binding as well, which `export { w }` exports.
    for stmt in &program.body {
        if stmt.as_declaration().is_some() || matches!(stmt, Statement::ExportDeclaration(_)) {
            continue;
        }
        let mut vars = Vec::new();
        statement_vars(stmt, &mut vars);
        for id in vars {
            let name = id.name.as_str();
            locals
                .entry(name.to_string())
                .or_insert_with(|| (py_name(name, true, true), false));
        }
    }
    for stmt in &program.body {
        if let Statement::ExportNamedDeclaration(e) = stmt {
            for specifier in &e.specifiers {
                // J105-MA1 (C02): `export { a as b }` exports `a`'s entry as `b`.
                let name = specifier.local.name().to_string();
                if let Some(entry) = locals.get(&name) {
                    exports.insert(specifier.exported.name().to_string(), entry.clone());
                }
            }
        }
    }
    // ADLC B3 (#27): `export default <name>;`, `name` a class, function or `const` the module
    // declares: exported as `default` under that name's Python name. J105-MA1: or the name
    // `esm::desugar` gave the declaration or expression `export default` exports.
    let default_of = default_name.map(str::to_string);
    if let Some(entry) = default_of.as_ref().and_then(|name| locals.get(name)) {
        exports.insert("default".to_string(), entry.clone());
    }
    // J89-5a: a class no export names is reachable from another module only as a value a function
    // returned. There a call of one of its methods that a builtin shares (`row.get(t)`) is the
    // builtin's helper, which refuses an instance at run time (`_js_outside`), and a read of one as
    // a value is refused by `_js_object_get`: never a different answer. So its method names stay
    // in its own module, and the other modules' builtin calls are not dispatched for it.
    let mut methods = HashSet::new();
    let mut private = HashSet::new();
    for (name, declared) in class_methods {
        let exported = exports.get(&name).is_some_and(|(_, is_class)| *is_class)
            || (default_of.as_deref() == Some(name.as_str())
                && exports
                    .get("default")
                    .is_some_and(|(_, is_class)| *is_class));
        if exported {
            methods.extend(declared);
        } else {
            private.extend(declared);
        }
    }
    (exports, methods, private)
}

/// ADLC B3 (#27, owner ruling 2026-12-18): `program` is LOAD-PURE: evaluating it as a module does
/// nothing observable and cannot throw, so whether (and when) it is evaluated changes no answer.
/// Only declarations and module syntax: functions; classes with no decorator, no `extends`, no
/// static block, no computed key and no static field initialised by anything but a pure value;
/// `const` / `let` / `var` initialised by a pure value (a literal, a template with no
/// substitution, an arrow or function expression, an array or object literal of pure values with
/// no spread, computed key or shorthand, `-`/`+`/`!`/`void` of one, a type assertion of one);
/// types, interfaces and `declare`d names; imports and exports, `export default <name>`. A name
/// read at load (`const b = a`) is not pure: it can throw (a binding not yet initialised).
pub fn load_pure(program: &Program<'_>) -> bool {
    // `Number.MAX_SAFE_INTEGER` reads the builtin only where the module binds no `Number`.
    let bound = top_level_bindings(program);
    let b = Builtins {
        number: !bound.contains("Number"),
        math: !bound.contains("Math"),
    };
    program.body.iter().all(|stmt| match stmt {
        Statement::ImportDeclaration(_)
        | Statement::ExportAllDeclaration(_)
        | Statement::ExportFromDeclaration(_)
        | Statement::ExportNamedDeclaration(_)
        | Statement::EmptyStatement(_) => true,
        Statement::ExportDeclaration(e) => pure_declaration(&e.declaration, b),
        Statement::ExportDefaultDeclaration(e) => match &e.declaration {
            ExportDefaultDeclarationKind::Identifier(_) => true,
            ExportDefaultDeclarationKind::FunctionDeclaration(_) => true,
            ExportDefaultDeclarationKind::ClassDeclaration(c) => pure_class(c, b),
            ExportDefaultDeclarationKind::TSInterfaceDeclaration(_) => true,
            other => other.as_expression().is_some_and(|e| pure_value(e, b)),
        },
        _ => stmt
            .as_declaration()
            .is_some_and(|d| pure_declaration(d, b)),
    })
}

fn pure_declaration(decl: &Declaration<'_>, b: Builtins) -> bool {
    match decl {
        Declaration::FunctionDeclaration(_)
        | Declaration::TSTypeAliasDeclaration(_)
        | Declaration::TSInterfaceDeclaration(_) => true,
        Declaration::ClassDeclaration(c) => c.declare || pure_class(c, b),
        Declaration::VariableDeclaration(v) => {
            v.declare
                || (!matches!(
                    v.kind,
                    VariableDeclarationKind::Using | VariableDeclarationKind::AwaitUsing
                ) && v.declarations.iter().all(|d| {
                    matches!(d.id, BindingPattern::BindingIdentifier(_))
                        && d.init.as_ref().is_none_or(|e| pure_value(e, b))
                }))
        }
        Declaration::TSEnumDeclaration(e) => e.declare,
        Declaration::TSNamespaceDeclaration(n) => n.declare,
        Declaration::TSExternalModuleDeclaration(_) | Declaration::TSGlobalDeclaration(_) => true,
        Declaration::TSImportEqualsDeclaration(_) => false,
    }
}

/// J105-SY1 (row 1): a namespace TypeScript emits nothing for: each member a type, an
/// interface, an ambient (`declare`) declaration or such a namespace, exported or not.
pub(super) fn type_only_namespace(n: &TSNamespaceDeclaration<'_>) -> bool {
    fn type_only(decl: &Declaration<'_>) -> bool {
        match decl {
            Declaration::TSTypeAliasDeclaration(_) | Declaration::TSInterfaceDeclaration(_) => true,
            Declaration::TSNamespaceDeclaration(n) => n.declare || type_only_namespace(n),
            Declaration::VariableDeclaration(v) => v.declare,
            Declaration::ClassDeclaration(c) => c.declare,
            Declaration::FunctionDeclaration(f) => f.declare,
            Declaration::TSEnumDeclaration(e) => e.declare,
            _ => false,
        }
    }
    match &n.body {
        TSNamespaceDeclarationBody::TSNamespaceDeclaration(inner) => {
            inner.declare || type_only_namespace(inner)
        }
        TSNamespaceDeclarationBody::TSModuleBlock(block) => block.body.iter().all(|s| match s {
            Statement::ExportDeclaration(e) => type_only(&e.declaration),
            Statement::EmptyStatement(_) => true,
            other => other.as_declaration().is_some_and(type_only),
        }),
    }
}

fn pure_class(c: &Class<'_>, b: Builtins) -> bool {
    c.decorators.is_empty()
        && c.heritage.is_none()
        && c.body.body.iter().all(|element| match element {
            ClassElement::StaticBlock(_) => false,
            ClassElement::MethodDefinition(m) => m.decorators.is_empty() && !m.computed,
            ClassElement::PropertyDefinition(p) => {
                p.decorators.is_empty()
                    && !p.computed
                    && (!p.r#static || p.value.as_ref().is_none_or(|e| pure_value(e, b)))
            }
            ClassElement::AccessorProperty(p) => {
                p.decorators.is_empty()
                    && !p.computed
                    && (!p.r#static || p.value.as_ref().is_none_or(|e| pure_value(e, b)))
            }
            ClassElement::TSIndexSignature(_) => true,
        })
}

/// A constant (`Math.PI`) or a call (`Array.isArray()`) of the `pure-builtins` list.
pub(super) fn is_pure_builtin(name: &str) -> bool {
    dictionary::active().is_listed(dictionary::NamesKind::PureBuiltins, name)
}

pub(super) fn pure_value(e: &Expression<'_>, b: Builtins) -> bool {
    match e {
        Expression::BooleanLiteral(_)
        | Expression::NullLiteral(_)
        | Expression::NumericLiteral(_)
        | Expression::BigIntLiteral(_)
        | Expression::StringLiteral(_)
        | Expression::RegExpLiteral(_)
        | Expression::ArrowFunctionExpression(_)
        | Expression::FunctionExpression(_) => true,
        Expression::TemplateLiteral(t) => t.expressions.iter().all(|e| pure_value(e, b)),
        // A non-writable, non-configurable constant of a builtin the module does not shadow (the
        // subset assigns no global, so the read answers the same at any time and cannot throw).
        Expression::StaticMemberExpression(m) => match &m.object {
            Expression::Identifier(o) => {
                let unbound = match o.name.as_str() {
                    "Number" => b.number,
                    "Math" => b.math,
                    _ => false,
                };
                unbound && is_pure_builtin(&format!("{}.{}", o.name, m.property.name))
            }
            _ => false,
        },
        Expression::UnaryExpression(u) => {
            matches!(
                u.operator,
                UnaryOperator::UnaryNegation
                    | UnaryOperator::UnaryPlus
                    | UnaryOperator::LogicalNot
                    | UnaryOperator::Void
            ) && matches!(
                &u.argument,
                Expression::NumericLiteral(_)
                    | Expression::StringLiteral(_)
                    | Expression::BooleanLiteral(_)
                    | Expression::NullLiteral(_)
            )
        }
        Expression::ParenthesizedExpression(p) => pure_value(&p.expression, b),
        Expression::TSAsExpression(a) => pure_value(&a.expression, b),
        Expression::TSSatisfiesExpression(a) => pure_value(&a.expression, b),
        Expression::TSNonNullExpression(a) => pure_value(&a.expression, b),
        Expression::TSTypeAssertion(a) => pure_value(&a.expression, b),
        Expression::ArrayExpression(a) => a.elements.iter().all(|el| match el {
            ArrayExpressionElement::SpreadElement(_) => false,
            ArrayExpressionElement::Elision(_) => true,
            other => other.as_expression().is_some_and(|e| pure_value(e, b)),
        }),
        Expression::ObjectExpression(o) => o.properties.iter().all(|p| match p {
            ObjectPropertyKind::SpreadProperty(_) => false,
            ObjectPropertyKind::ObjectProperty(p) => {
                !p.computed && !p.shorthand && pure_value(&p.value, b)
            }
        }),
        _ => false,
    }
}

/// ADLC B3 (#27, owner ruling 2026-12-18): the modules of the call a barrel loads that no kept
/// module needs, proved safe to leave out. Roots are the modules no other module of the call
/// imports; a kept module keeps every module it imports a name from (each module the name passes
/// through as a re-export, to the one that declares it), and a root keeps everything its
/// `export *` re-exports (its whole surface is the product), as does a namespace a kept module
/// reads (`import * as ns`, `export * as ns`: J105-MOX, MOR B3). What a kept module that is not a
/// root reaches only through `export *` is SKIPPED when it and every module it imports,
/// transitively, are `load_pure` and resolve: Node evaluates it, but evaluating it observes
/// nothing, cannot throw, and no kept module reads a name of it. Anything else it reaches is
/// kept. A module no root reaches (a cycle of its own) is kept.
pub fn barrel_skips(
    modules: &HashMap<String, ModuleExports>,
    programs: &[(&str, &Program<'_>)],
    packages: &[Package],
) -> HashSet<String> {
    // Per module: (target or None when no compiled module, Some(names) | None for `export *`,
    // whether it reads the target's namespace: `import * as ns`, `export * as ns`).
    type Edge = (Option<String>, Option<Vec<String>>, bool);
    let known = |m: &str| modules.contains_key(m);
    let mut edges: HashMap<String, Vec<Edge>> = HashMap::new();
    let mut pure: HashMap<String, bool> = HashMap::new();
    for (path, program) in programs {
        let mut list = Vec::new();
        let mut resolves = true;
        for stmt in &program.body {
            // J105-MOX (MOR B3): a namespace (`import * as ns`, `export * as ns`) holds every name
            // the target exports, its `export *` names too: they are all kept.
            let ns =
                match stmt {
                    Statement::ImportDeclaration(i) => i.specifiers.iter().flatten().any(|s| {
                        matches!(s, ImportDeclarationSpecifier::ImportNamespaceSpecifier(_))
                    }),
                    Statement::ExportAllDeclaration(e) => e.exported.is_some(),
                    _ => false,
                };
            let (source, names): (&StringLiteral<'_>, Option<Vec<String>>) = match stmt {
                Statement::ImportDeclaration(i) => (
                    &i.source,
                    Some(
                        i.specifiers
                            .iter()
                            .flatten()
                            .filter_map(|s| match s {
                                ImportDeclarationSpecifier::ImportSpecifier(s) => {
                                    Some(s.imported.name().to_string())
                                }
                                ImportDeclarationSpecifier::ImportDefaultSpecifier(_) => {
                                    Some("default".to_string())
                                }
                                ImportDeclarationSpecifier::ImportNamespaceSpecifier(_) => None,
                            })
                            .collect(),
                    ),
                ),
                Statement::ExportFromDeclaration(e) => (
                    &e.source,
                    Some(
                        e.specifiers
                            .iter()
                            .map(|s| s.local.name().to_string())
                            .collect(),
                    ),
                ),
                Statement::ExportAllDeclaration(e) if e.exported.is_none() => (&e.source, None),
                Statement::ExportAllDeclaration(e) => (&e.source, Some(Vec::new())),
                _ => continue,
            };
            let target = source
                .value
                .as_str()
                .and_then(|spec| resolve_module(path, spec, packages, &known))
                .filter(|t| known(t) && t != path);
            // A name its module does not export is a link error in Node: never skipped.
            if let (Some(t), Some(names)) = (&target, &names)
                && !names
                    .iter()
                    .all(|n| modules[t].names.contains_key(n) || modules[t].type_names.contains(n))
            {
                resolves = false;
            }
            list.push((target, names, ns));
        }
        pure.insert(path.to_string(), resolves && load_pure(program));
        edges.insert(path.to_string(), list);
    }
    let imported: HashSet<&String> = edges
        .iter()
        .flat_map(|(path, list)| {
            list.iter()
                .filter_map(|(t, _, _)| t.as_ref())
                .filter(move |t| *t != path)
        })
        .collect();
    let mut kept: HashSet<String> = HashSet::new();
    let mut roots: HashSet<String> = HashSet::new();
    for (path, _) in programs {
        if !imported.contains(&path.to_string()) {
            roots.insert(path.to_string());
        }
    }
    // Every module a name imported from `target` passes through, to its declaring module.
    let chain = |target: &str, name: &str| -> Vec<String> {
        let mut out = vec![target.to_string()];
        let mut at = target.to_string();
        let mut name = name.to_string();
        while let Some(((via, _, _), (next, _))) = modules
            .get(&at)
            .and_then(|m| m.re_exports.get(&name).zip(m.re_names.get(&name)))
        {
            if out.contains(via) {
                break;
            }
            out.push(via.clone());
            at = via.clone();
            name = next.clone();
        }
        out
    };
    // Every module `target` exports through `export *`, transitively (a name that is a type, or
    // one a root re-exports, keeps them all).
    let stars = |target: &str| -> Vec<String> {
        let mut out = Vec::new();
        let mut stack = vec![target.to_string()];
        while let Some(at) = stack.pop() {
            if out.contains(&at) {
                continue;
            }
            for (t, names, _) in edges.get(&at).into_iter().flatten() {
                if let (Some(t), None) = (t, names) {
                    stack.push(t.clone());
                }
            }
            out.push(at);
        }
        out
    };
    let mut walked: HashSet<String> = HashSet::new();
    loop {
        // Close `kept` over name uses; each module's edges are walked once.
        let mut stack: Vec<String> = roots.iter().chain(kept.iter()).cloned().collect();
        while let Some(at) = stack.pop() {
            kept.insert(at.clone());
            if !walked.insert(at.clone()) {
                continue;
            }
            let root = roots.contains(&at);
            for (t, names, ns) in edges.get(&at).into_iter().flatten() {
                let Some(t) = t else { continue };
                if *ns {
                    stack.extend(stars(t));
                }
                match names {
                    None if root => stack.extend(stars(t)),
                    None => {}
                    Some(names) => {
                        stack.push(t.clone());
                        for n in names {
                            if modules[t].names.contains_key(n) {
                                stack.extend(chain(t, n));
                            } else {
                                stack.extend(stars(t));
                            }
                        }
                    }
                }
            }
        }
        // What the kept modules load: through any edge, transitively.
        let mut loaded: HashSet<String> = HashSet::new();
        let mut stack: Vec<String> = kept.iter().cloned().collect();
        while let Some(at) = stack.pop() {
            if !loaded.insert(at.clone()) {
                continue;
            }
            for (t, _, _) in edges.get(&at).into_iter().flatten() {
                if let Some(t) = t {
                    stack.push(t.clone());
                }
            }
        }
        // A module no root reaches is kept (and walked as a root).
        let unreached: Vec<String> = programs
            .iter()
            .map(|(p, _)| p.to_string())
            .filter(|p| !loaded.contains(p))
            .collect();
        if !unreached.is_empty() {
            roots.extend(unreached);
            continue;
        }
        // Skipped: loaded, not kept, and pure with everything it imports, transitively.
        let all_pure = |from: &str| -> bool {
            let mut seen: HashSet<String> = HashSet::new();
            let mut stack = vec![from.to_string()];
            while let Some(at) = stack.pop() {
                if !seen.insert(at.clone()) {
                    continue;
                }
                if !pure.get(&at).copied().unwrap_or(false) {
                    return false;
                }
                for (t, _, _) in edges.get(&at).into_iter().flatten() {
                    match t {
                        Some(t) => stack.push(t.clone()),
                        None => return false,
                    }
                }
            }
            true
        };
        let impure: Vec<String> = loaded
            .iter()
            .filter(|m| !kept.contains(*m) && !all_pure(m))
            .cloned()
            .collect();
        if impure.is_empty() {
            return loaded.into_iter().filter(|m| !kept.contains(m)).collect();
        }
        // Kept after all: walked like any kept module (its `export *` are not a root's).
        kept.extend(impure);
    }
}

/// ADLC B3 (#27): the name `export default <name>;` names, the one form of `export default` the
/// subset compiles (`Lowerer::export_default`). The module exports it as `default` only when the
/// name is a class, function or `const` it declares (`scan_module`).
pub fn default_export_name(program: &Program<'_>) -> Option<String> {
    program.body.iter().find_map(|stmt| match stmt {
        Statement::ExportDefaultDeclaration(e) => match &e.declaration {
            ExportDefaultDeclarationKind::Identifier(id) => Some(id.name.to_string()),
            _ => None,
        },
        _ => None,
    })
}

/// J105-MA1 (C02): the renamed exports of names the module declares at its top level
/// (`export { a as b }`): exported name -> declared name. An imported name is not one (it is a
/// re-export: `close_re_exports`).
pub fn export_aliases(program: &Program<'_>) -> BTreeMap<String, String> {
    let mut declared = top_level_bindings(program);
    for stmt in &program.body {
        if let Statement::ImportDeclaration(i) = stmt {
            for s in i.specifiers.iter().flatten() {
                declared.remove(s.local().name.as_str());
            }
        }
    }
    let mut out = BTreeMap::new();
    for stmt in &program.body {
        if let Statement::ExportNamedDeclaration(e) = stmt
            && !e.export_kind.is_type()
        {
            for s in &e.specifiers {
                let (local, exported) = (s.local.name(), s.exported.name());
                if !s.export_kind.is_type()
                    && local != exported
                    && declared.contains(local.as_str())
                {
                    out.insert(exported.to_string(), local.to_string());
                }
            }
        }
    }
    out
}

/// J105-MA1 (C02): the locals the imports of `program` bind, each with (its specifier, the name
/// it imports: `default` for a default import). Namespace imports are not listed.
fn imported_locals(program: &Program<'_>) -> HashMap<String, (String, String)> {
    let mut out = HashMap::new();
    for stmt in &program.body {
        let Statement::ImportDeclaration(i) = stmt else {
            continue;
        };
        if i.import_kind.is_type() {
            continue;
        }
        let (Some(spec), Some(specifiers)) = (i.source.value.as_str(), &i.specifiers) else {
            continue;
        };
        for s in specifiers {
            match s {
                ImportDeclarationSpecifier::ImportSpecifier(n) if !n.import_kind.is_type() => {
                    out.insert(
                        n.local.name.to_string(),
                        (spec.to_string(), n.imported.name().to_string()),
                    );
                }
                ImportDeclarationSpecifier::ImportDefaultSpecifier(d) => {
                    out.insert(
                        d.local.name.to_string(),
                        (spec.to_string(), "default".to_string()),
                    );
                }
                _ => {}
            }
        }
    }
    out
}

/// J103-U6 (B5): the Python name a value import binds, and its `from ... import` entry: `py` itself
/// when not renamed (`import { a }`), else `local` in Python spelling (a class keeps its own, as a
/// class declaration does), imported `py as <that>`.
fn renamed_py(imported: &str, local: &str, py: String, class: bool) -> (String, String) {
    if imported == local {
        return (py.clone(), py);
    }
    let alias = if class {
        class_py_name(local, true)
    } else {
        py_name(local, true, false)
    };
    if alias == py {
        return (py.clone(), py);
    }
    let entry = format!("{py} as {alias}");
    (alias, entry)
}
