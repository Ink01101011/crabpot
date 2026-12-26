//! the module: the program, its top level, module-level statements and their order (split out of `src/lower.rs` by J105-LS; no logic changed).

use super::*;

/// The lines that bind `entries` (`a`, `a as b`) of the Python module `module`. J105-LMF7: an entry with no
/// name before its ` as ` is the module object of a package itself (`module_object`): this module's own
/// package (`.`) or one above it (`..`), the `__init__` an `index.ts` compiles to. Python has no `from`
/// form for it (`from . import  as _jsm_` was a SyntaxError): `__import__` answers it, as the statement
/// `from . import __name__` calls it.
pub fn import_lines(module: &str, entries: &[impl AsRef<str>]) -> Vec<String> {
    let (packages, names): (Vec<&str>, Vec<&str>) = entries
        .iter()
        .map(AsRef::as_ref)
        .partition(|e| e.starts_with(" as "));
    let mut lines = Vec::new();
    if !names.is_empty() {
        lines.push(format!("from {module} import {}", names.join(", ")));
    }
    for alias in packages {
        lines.push(format!(
            "{} = __import__(\"\", globals(), None, [\"__name__\"], {})",
            alias.trim_start_matches(" as "),
            module.len()
        ));
    }
    lines
}

impl<'s> Lowerer<'s> {
    /// J105-MS1: the live binding `name` of the compiled module `path` (through any chain of
    /// re-exports) is, if it is one: (the module object's alias, imported here, and the
    /// attribute that holds the binding).
    pub(super) fn live_binding(&mut self, path: &str, name: &str) -> Option<(String, String)> {
        let (origin, exported) = origin_of(&self.ctx.modules, path, name);
        let m = self.ctx.modules.get(&origin)?.clone();
        if !m.live.contains(m.declared(&exported)) {
            return None;
        }
        let (attr, _) = m.names.get(&exported)?.clone();
        // J105-MSX: a binding re-exported by `path` is read from the module that declares it,
        // but Node loads `path` (and its side effects) where the import stands: so does this.
        if path != origin
            && let Some(via) = self.ctx.modules.get(path).cloned()
        {
            self.module_object(path, &via);
        }
        let alias = self.module_object(&origin, &m);
        Some((alias, attr))
    }

    /// J105-MS1: the module object of the compiled module `m` (at `path`), imported here as
    /// `from <package> import <leaf> as <alias>`. J105-MSX: the alias is `_jsm_<leaf>`, or
    /// `_jsm<n>_<leaf>` when another module of the same leaf has that one (`_js` names are no
    /// source name's spelling), so two modules never share an alias.
    pub(super) fn module_object(&mut self, path: &str, m: &ModuleExports) -> String {
        let target = module_ref(&self.ctx, m);
        let (package, leaf) = target
            .rsplit_once('.')
            .expect("a relative module reference");
        let package = if package.chars().all(|c| c == '.') {
            format!("{package}.")
        } else {
            package.to_string()
        };
        let alias = match self.module_aliases.get(&target) {
            Some(alias) => alias.clone(),
            None => {
                let taken: HashSet<&String> = self.module_aliases.values().collect();
                let mut alias = format!("_jsm_{leaf}");
                let mut n = 1;
                while taken.contains(&alias) {
                    alias = format!("_jsm{n}_{leaf}");
                    n += 1;
                }
                self.module_aliases.insert(target.clone(), alias.clone());
                alias
            }
        };
        let entry = format!("{leaf} as {alias}");
        // J105-MO1 (C02): in an ordered cycle, a module of the cycle is read through a pending
        // stand-in until its import binds it (`_JsPendingModule`).
        if self.ctx.ordered_cycle
            && self.ctx.cyclic_imports.contains(path)
            && !self.pending_objects.iter().any(|(a, _, _)| *a == alias)
        {
            let mut table: Vec<(String, String)> = m
                .names
                .values()
                .map(|(py, _)| py.clone())
                .collect::<BTreeSet<_>>()
                .into_iter()
                .filter_map(|py| m.cycle_name(&py).map(|n| (py, n)))
                .collect();
            table.sort();
            self.pending_objects
                .push((alias.clone(), target.clone(), table));
        }
        let into = if self.ctx.cyclic_imports.contains(path) && !self.ctx.ordered_cycle {
            self.cyclic_py.insert(alias.clone());
            &mut self.late_imports
        } else {
            note_order(&mut self.import_order, &package, Some(&entry));
            &mut self.imports
        };
        into.entry(package).or_default().insert(entry);
        alias
    }

    // ---------------------------------------------------------------- module

    /// Lower a whole program to the module body (everything below `__all__`).
    pub fn program(&mut self, program: &Program<'_>) -> String {
        self.comments = program.comments.iter().map(|c| c.span).collect();
        self.solid_receivers = receiver_flow::solid_receivers(program, self.src);
        self.note_makes_symbols(); // J105-G1C (row 5, `reflect_values.rs`)
        // J87: the module's named types, and every name an `export { ... }` list exports.
        self.types = TypeDecls::read(program);
        let lexical = lexical_names(program);
        for stmt in &program.body {
            let decl = match stmt {
                Statement::ExportDeclaration(e) => Some(&e.declaration),
                _ => stmt.as_declaration(),
            };
            if let Some(Declaration::FunctionDeclaration(f)) = decl
                && f.body.is_some()
                && let Some(id) = &f.id
            {
                self.implemented.insert(id.name.to_string());
            }
            // J105-SY1 (row 1): the names an erased namespace binds, known before any body that
            // reads one is lowered.
            if let Some(Declaration::TSNamespaceDeclaration(n)) = decl
                && (n.declare || type_only_namespace(n))
            {
                self.ambient.insert(n.id.name.to_string());
            }
        }
        let mut listed: HashSet<String> = HashSet::new();
        for stmt in &program.body {
            if let Statement::ExportNamedDeclaration(e) = stmt {
                for specifier in &e.specifiers {
                    listed.insert(specifier.local.name().to_string());
                }
            }
        }
        self.listed = listed.clone();
        // J105-MS2 (C01): a CommonJS module's refusals (`cjs::rewrite`), its `module.exports` and
        // `exports` bindings (the dynamic form), and the imports its requires inside a
        // statement became.
        let cjs = self.ctx.esm.cjs.clone();
        if let Some(c) = &cjs {
            for (start, end, construct) in &c.refusals {
                self.refuse(Span::new(*start, *end), construct.clone());
            }
            if c.dynamic {
                let at = Span::new(0, 0);
                // `module$exports` is no Python name: `_js_module_exports` (the `_js` prefix is
                // refused in a source, so no source name is spelled so).
                self.claim("module$exports", MODULE_EXPORTS_PY, at);
                self.globals
                    .insert("module$exports".to_string(), MODULE_EXPORTS_PY.to_string());
                self.exports.push(MODULE_EXPORTS_PY.to_string());
                self.declare_global("exports", false, at);
                self.module_lets.insert("module$exports".to_string());
                self.module_lets.insert("exports".to_string());
            }
            for (at, local, spec) in &c.synthetic {
                self.inplace_import(
                    *at,
                    spec,
                    &[("default", local.as_str())],
                    Span::new(*at, *at),
                );
            }
        }
        // Pass 1: module-level names, so a function may call one declared below it.
        for stmt in &program.body {
            if let Statement::ImportDeclaration(i) = stmt {
                self.import(i);
                continue;
            }
            // J105-MSX (MSR B1): a re-export loads its module where it stands among the imports.
            let re_exported = match stmt {
                Statement::ExportFromDeclaration(e) if !e.export_kind.is_type() => {
                    e.source.value.as_str()
                }
                Statement::ExportAllDeclaration(e) if !e.export_kind.is_type() => {
                    e.source.value.as_str()
                }
                _ => None,
            };
            if let Some(path) = re_exported.and_then(|spec| self.resolve_compiled(spec))
                && !self.ctx.cyclic_imports.contains(&path)
                && let Some(module) = self.ctx.modules.get(&path)
            {
                let module = module_ref(&self.ctx, module);
                note_order(&mut self.import_order, &module, None);
            }
            let (decl, exported) = match stmt {
                Statement::ExportDeclaration(e) => (Some(&e.declaration), true),
                _ => (stmt.as_declaration(), false),
            };
            let Some(decl) = decl else { continue };
            match decl {
                Declaration::ClassDeclaration(c) => {
                    if let Some(id) = &c.id {
                        let default =
                            self.ctx.esm.default_name.as_deref() == Some(id.name.as_str());
                        let py = class_py_name(id.name.as_str(), exported || default);
                        self.claim(id.name.as_str(), &py, id.span);
                        if exported {
                            self.exports.push(py.clone());
                        }
                        self.globals.insert(id.name.to_string(), py.clone());
                        self.classes.insert(id.name.to_string(), py);
                    }
                }
                Declaration::FunctionDeclaration(f) => {
                    if let Some(id) = &f.id {
                        // J103-UM5: an exported kept function is bound to its private kept body;
                        // the public name is a sync wrapper (`public = "boundary"`) or absent.
                        if let (true, Some(&wrapper)) =
                            (f.r#async, self.ctx.kept_public.get(id.name.as_str()))
                        {
                            let name = id.name.as_str();
                            let public = py_name(name, true, false);
                            let kept = kept_py_name(&public);
                            self.claim(name, &kept, id.span);
                            if wrapper {
                                let owner = format!("{name} (its public sync name)");
                                self.claim(&owner, &public, id.span);
                                self.exports.push(public);
                            }
                            self.globals.insert(name.to_string(), kept);
                        } else {
                            self.declare_global(id.name.as_str(), exported, id.span);
                        }
                        let public = exported
                            || listed.contains(id.name.as_str())
                            || self.ctx.esm.default_name.as_deref() == Some(id.name.as_str());
                        self.add_sig(
                            id.name.as_str(),
                            public,
                            &f.params,
                            f.return_type.as_deref(),
                        );
                        self.note_readers(id.name.as_str(), &f.params, f.span); // J105-PT103
                        // J89-4a: a generator has one body, untyped (a guarded entry would have
                        // to `yield from` its typed twin), and its call answers a generator.
                        if f.generator
                            && let Some(sig) = self.sigs.get_mut(id.name.as_str())
                        {
                            sig.params.iter_mut().for_each(|p| *p = None);
                            // J105-AS2: an async generator's call answers an object used anywhere.
                            if !(f.r#async && self.ctx.promise_model) {
                                self.generator_fns.insert(id.name.to_string());
                            }
                        }
                        // J105-FM2b (FM1 spec 5.5): one that reads `arguments` has one body, untyped,
                        // whose `def` takes `*_js_args`.
                        if !f.r#async
                            && !f.generator
                            && own_arguments(&self.code_text(f.span))
                            && let Some(sig) = self.sigs.get_mut(id.name.as_str())
                        {
                            sig.params.iter_mut().for_each(|p| *p = None);
                            sig.required = 0;
                            sig.extra_ok = true;
                            sig.arguments = true;
                        }
                        // J105-FM3: one that names `this` has one body, untyped (its `def` takes
                        // `_js_this`), and is called through its value where a receiver is passed.
                        if names_this(&self.text_outside_local_classes(f))
                            && let Some(sig) = self.sigs.get_mut(id.name.as_str())
                        {
                            sig.params.iter_mut().for_each(|p| *p = None);
                            sig.this = true;
                        }
                        // J105-FM2b (FM1 spec 5.5): one that reads `arguments` has one body, untyped,
                        // whose `def` takes `*_js_args`.
                        if !f.r#async
                            && !f.generator
                            && own_arguments(&self.code_text(f.span))
                            && let Some(sig) = self.sigs.get_mut(id.name.as_str())
                        {
                            sig.params.iter_mut().for_each(|p| *p = None);
                            sig.required = 0;
                            sig.extra_ok = true;
                            sig.arguments = true;
                        }
                        // J105-FM3: one that names `this` has one body, untyped (its `def` takes
                        // `_js_this`), and is called through its value where a receiver is passed.
                        if names_this(&self.text_outside_local_classes(f))
                            && let Some(sig) = self.sigs.get_mut(id.name.as_str())
                        {
                            sig.params.iter_mut().for_each(|p| *p = None);
                            sig.this = true;
                        }
                        // J103-C1: an async function is a plain `def`; its calls are awaited.
                        if f.r#async {
                            self.async_fns.insert(id.name.to_string());
                        }
                        // J105-AS1: in package mode its body is a generator behind a function
                        // answering a promise: one body, untyped (a guarded entry would answer
                        // its typed twin's promise as a value).
                        if f.r#async
                            && self.ctx.promise_model
                            && let Some(sig) = self.sigs.get_mut(id.name.as_str())
                        {
                            sig.params.iter_mut().for_each(|p| *p = None);
                        }
                        // J103-UM1: a kept function is an `async def` with one body, untyped (a
                        // guarded entry would have to await its typed twin).
                        if f.r#async && self.ctx.kept_fns.contains(id.name.as_str()) {
                            self.kept_callees.insert(id.name.to_string());
                            if let Some(sig) = self.sigs.get_mut(id.name.as_str()) {
                                sig.params.iter_mut().for_each(|p| *p = None);
                            }
                        }
                    }
                }
                // J105-MA3: `declare const x: T` is ambient: it binds no runtime name here.
                Declaration::VariableDeclaration(v) if v.declare => {}
                Declaration::VariableDeclaration(v) => {
                    for d in &v.declarations {
                        // J105-MS2 (C01), J105-GY5: each name a pattern binds is a module binding.
                        if !matches!(d.id, BindingPattern::BindingIdentifier(_)) {
                            let mut ids = Vec::new();
                            pattern_idents(&d.id, &mut ids);
                            for id in ids {
                                let name = id.name.to_string();
                                if v.kind == VariableDeclarationKind::Var {
                                    if self.module_vars.contains(&name) {
                                        continue;
                                    }
                                    if lexical.contains(name.as_str()) {
                                        self.refuse(
                                            id.span,
                                            "var that redeclares a module-level name",
                                        );
                                    }
                                    self.module_vars.push(name.clone());
                                }
                                self.declare_global(&name, exported, id.span);
                                if v.kind == VariableDeclarationKind::Const {
                                    self.module_consts.insert(name);
                                } else {
                                    self.module_lets.insert(name);
                                }
                            }
                        }
                        if let BindingPattern::BindingIdentifier(id) = &d.id {
                            // J105-MS1: a `var` declared again binds the same module name.
                            if v.kind == VariableDeclarationKind::Var
                                && self.module_vars.contains(&id.name.to_string())
                            {
                                continue;
                            }
                            self.declare_global(id.name.as_str(), exported, id.span);
                            // J105-MA1: the `const` `export default` exports is public.
                            let public = exported
                                || listed.contains(id.name.as_str())
                                || self.ctx.esm.default_name.as_deref() == Some(id.name.as_str());
                            if v.kind == VariableDeclarationKind::Var {
                                // A module's function, class, `let` or `const` of the same name
                                // is a SyntaxError in an ES module (Node refuses to load it).
                                if lexical.contains(id.name.as_str()) {
                                    self.refuse(id.span, "var that redeclares a module-level name");
                                }
                                self.module_vars.push(id.name.to_string());
                            }
                            match &d.init {
                                // J105-MS1: a `let` or `var` bound to an arrow is a module
                                // binding like any other (a function may assign it); its value
                                // is the arrow, called as a value.
                                Some(Expression::ArrowFunctionExpression(_))
                                    if v.kind != VariableDeclarationKind::Const =>
                                {
                                    self.module_lets.insert(id.name.to_string());
                                }
                                Some(Expression::ArrowFunctionExpression(a)) => {
                                    self.add_sig(
                                        id.name.as_str(),
                                        public,
                                        &a.params,
                                        a.return_type.as_deref(),
                                    );
                                    if v.kind == VariableDeclarationKind::Const
                                        && is_entries_alias(a)
                                    {
                                        self.entries_aliases.insert(id.name.to_string());
                                    }
                                }
                                init => {
                                    // J105-G1B (row 1): `var arrayProto = Array.prototype`.
                                    self.note_array_proto_alias(
                                        id.name.as_str(),
                                        id.span.start,
                                        init.as_ref(),
                                    );
                                    if v.kind != VariableDeclarationKind::Const {
                                        self.module_lets.insert(id.name.to_string());
                                    }
                                    if v.kind == VariableDeclarationKind::Const {
                                        self.module_consts.insert(id.name.to_string());
                                        self.note_const_key(id.name.as_str(), init.as_ref()); // J105-LMF6
                                        self.note_regex_const(id.name.as_str(), init.as_ref()); // J105-PT98
                                        // J105-FM4: `const O = Object` at module level (checked
                                        // unshadowed where it is used, `builtin_named`).
                                        if let Some(Expression::Identifier(b)) =
                                            init.as_ref().map(strip)
                                            && b.name != id.name
                                        {
                                            self.module_builtin_inits
                                                .insert(id.name.to_string(), b.name.to_string());
                                        }
                                        if let Some(Expression::NumericLiteral(n)) = init
                                            && n.value >= 1.0
                                            && n.value.fract() == 0.0
                                            && n.value <= 1024.0
                                        {
                                            self.int_consts
                                                .insert(id.name.to_string(), n.value as u64);
                                        }
                                        if !public
                                            && matches!(init, Some(Expression::ArrayExpression(_)))
                                        {
                                            self.frozen.insert(id.name.to_string());
                                        }
                                        if !public
                                            && matches!(init, Some(Expression::ObjectExpression(_)))
                                        {
                                            self.frozen.insert(id.name.to_string());
                                            self.frozen_objects.insert(id.name.to_string());
                                        }
                                        if !public
                                            && let Some(Expression::ObjectExpression(o)) = init
                                            && plain_object(o)
                                        {
                                            self.plain_objects.insert(id.name.to_string());
                                        }
                                        if let Some(Expression::ObjectExpression(o)) = init
                                            && let Some(table) = fn_table(o)
                                        {
                                            self.fn_objects.insert(id.name.to_string(), table);
                                        }
                                        self.declare_annotation(id, d.type_annotation.as_deref());
                                    }
                                }
                            }
                        }
                    }
                }
                _ => {}
            }
        }

        // J105-MS1: a `var` in a module-level statement (`for (var i ...)`, a block's) is the
        // module's, as one at the top is.
        for stmt in &program.body {
            if module_statement(stmt) {
                let mut found = Vec::new();
                statement_vars(stmt, &mut found);
                for id in found {
                    let name = id.name.to_string();
                    if self.module_vars.contains(&name) {
                        continue;
                    }
                    if lexical.contains(name.as_str()) {
                        self.refuse(id.span, "var that redeclares a module-level name");
                    }
                    self.declare_global(&name, false, id.span);
                    self.module_lets.insert(name.clone());
                    self.module_vars.push(name);
                }
            }
        }
        self.allocate_typed_names();
        self.run_times = dead_zone::RunTimes::of(program, self.src, self.ctx.ordered_cycle);

        let mut items: Vec<Vec<String>> = Vec::new();
        let mut fn_items: Vec<bool> = Vec::new();
        // J105-ASX: the items of the module's async evaluation (top-level `await`, package mode).
        let mut tail_items: Vec<bool> = Vec::new();
        let tla_from = self.assume.tla_from.filter(|_| self.ctx.promise_model);
        for stmt in &program.body {
            let mut out = Vec::new();
            self.cur_item = items.len();
            self.cur_top_start = stmt.span().start;
            self.tla_active = tla_from.is_some_and(|at| stmt.span().start >= at);
            let saved_pm = if self.tla_active {
                // Its module-level `await`s are `yield`s of the evaluation's generator.
                self.pm_async.replace((0, self.lambda_caps.len()))
            } else {
                self.pm_async
            };
            self.top_level(stmt, &mut out);
            self.pm_async = saved_pm;
            if !out.is_empty() {
                items.push(out);
                fn_items.push(is_function_declaration(stmt));
                tail_items.push(self.tla_active);
            }
        }
        self.tla_active = false;
        // J105-MO1 (C02): in an ordered cycle, `__getattr__` (`_js_cycle_getattr`) serves the
        // live re-exports too: only their table is written, first after the imports.
        let ordered = self.ctx.ordered_cycle && cjs.is_none();
        // Each entry names its module by its relative reference (`.x`), looked up among the
        // loaded modules at the read: an indirect binding reads its module whoever loaded it, and
        // a module not loaded yet has not initialized it.
        let mut live_pairs: Vec<String> = Vec::new();
        if ordered && !self.live_exports.is_empty() {
            let mut live = std::mem::take(&mut self.live_exports);
            live.sort();
            live.dedup();
            for (py, alias, attr) in &live {
                let target = self
                    .module_aliases
                    .iter()
                    .find(|(_, a)| *a == alias)
                    .map(|(t, _)| t.clone())
                    .expect("a live re-export's module object has an alias");
                live_pairs.push(format!(
                    "{}: ({}, {})",
                    py_str(py),
                    py_str(&target),
                    py_str(attr)
                ));
            }
        }
        // J105-MS1: the live bindings this module re-exports, read from their module objects.
        if !self.live_exports.is_empty() {
            let mut live = std::mem::take(&mut self.live_exports);
            live.sort();
            live.dedup();
            let pairs: Vec<String> = live
                .iter()
                .map(|(py, alias, attr)| format!("{}: ({alias}, {})", py_str(py), py_str(attr)))
                .collect();
            items.push(vec![
                format!("_JS_LIVE = {{{}}}", pairs.join(", ")),
                String::new(),
                String::new(),
                "def __getattr__(name):".to_string(),
                "    if name in _JS_LIVE:".to_string(),
                "        module, attr = _JS_LIVE[name]".to_string(),
                "        return getattr(module, attr)".to_string(),
                "    raise AttributeError(f\"module {__name__!r} has no attribute {name!r}\")"
                    .to_string(),
            ]);
            fn_items.push(false);
            tail_items.push(false);
        }
        // J105-MO1 (C02): module-time code that reaches, through the functions it calls, a name
        // imported in a cycle: Python would run it before the cycle binds the name (a NameError
        // Node does not raise, or not as Node's ReferenceError): the cycle is ordered as Node's
        // (`lib.rs` lowers it again).
        if !self.ctx.ordered_cycle && !self.cyclic_py.is_empty() {
            let parts: Vec<ItemParts> = items.iter().map(|item| item_parts(item)).collect();
            let mut bodies: HashMap<&str, &str> = HashMap::new();
            for part in &parts {
                for (name, body) in &part.bodies {
                    bodies.entry(name.as_str()).or_insert(body.as_str());
                }
            }
            let reaches = parts.iter().enumerate().any(|(k, part)| {
                let own = if fn_items[k] {
                    item_binds(&items[k])
                } else {
                    Vec::new()
                };
                module_needs(part, &bodies, &own)
                    .iter()
                    .any(|n| self.cyclic_py.contains(n))
            });
            if reaches {
                self.cycle_eval_use = true;
            }
        }
        let mut tdz = self.tdz_names(&items, &fn_items);
        // J105-LMF4, J105-LMX1: a `const` or class read where it may not be bound yet.
        for src in &self.early_reads {
            let py = &self.globals[src];
            if !tdz.iter().any(|(p, _)| p == py) {
                tdz.push((py.clone(), src.clone()));
            }
        }
        // J105-MO1 (C02): an ordered cycle's functions are bound before its imports (Node binds
        // them when it links the module), so they are written first, in source order.
        let mut fn_part: Vec<Vec<String>> = Vec::new();
        let mut items = if ordered {
            let mut rest = Vec::new();
            for (item, is_fn) in items.into_iter().zip(&fn_items) {
                if *is_fn {
                    fn_part.push(item);
                } else {
                    rest.push(item);
                }
            }
            rest
        } else if self.tla_used {
            // J105-ASX: every function declaration is bound before the module runs (JS hoists
            // it), so one the evaluation declares stays a module `def`; the rest of the
            // evaluation's items run in order inside its generator (`tla_block`).
            let mut head = Vec::new();
            let mut head_fns = Vec::new();
            let mut tail = Vec::new();
            for ((item, is_fn), in_tail) in items.into_iter().zip(&fn_items).zip(&tail_items) {
                if *in_tail && !*is_fn {
                    tail.push(item);
                } else {
                    head.push(item);
                    head_fns.push(*is_fn);
                }
            }
            let mut head = hoist_function_items(head, &head_fns);
            head.push(self.tla_block(tail));
            head
        } else {
            hoist_function_items(items, &fn_items)
        };
        if !tdz.is_empty() {
            let pairs: Vec<String> = tdz
                .iter()
                .map(|(py, src)| format!("{}: {}", py_str(py), py_str(src)))
                .collect();
            items.insert(0, vec![format!("_JS_TDZ_NAMES = {{{}}}", pairs.join(", "))]);
        }
        // J105-PT104: the callees that may hold no function (`checked_callee`), for a compiled `catch`.
        if !self.called_names.is_empty() {
            let pairs: Vec<String> = (self.called_names.iter())
                .map(|(py, name)| format!("{}: {}", py_str(py), py_str(name)))
                .collect();
            items.insert(0, vec![format!("_JS_CALLED = {{{}}}", pairs.join(", "))]);
        }
        // J105-MS2 (C01): a CommonJS module's `module.exports` and `exports` are one fresh object
        // from its start (Node's module wrapper), before anything it requires can read them.
        if cjs.as_ref().is_some_and(|c| c.dynamic) {
            let me = self.globals["module$exports"].clone();
            let ex = self.globals["exports"].clone();
            // J105-G1A (row 3): promoted when a reflective write meets it (`reflect.rs`).
            let fresh = if self
                .ctx
                .reflect
                .promotes(&self.ctx.path, crate::reflect::EXPORTS_OBJECT)
            {
                "_JsObj({})"
            } else {
                "{}"
            };
            items.insert(0, vec![format!("{me} = {fresh}"), format!("{ex} = {me}")]);
            items.push(vec![format!("{ESM_DEFAULT_PY} = {me}")]);
            self.exports.push(ESM_DEFAULT_PY.to_string());
        }
        // J105-MS1: every module `var` is `undefined` from the module's start (JS hoists it).
        if !self.module_vars.is_empty() {
            let hoisted: Vec<String> = self
                .module_vars
                .iter()
                .map(|name| format!("{} = _JS_UNDEFINED", self.globals[name]))
                .collect();
            items.insert(0, hoisted);
        }
        // J105-MA1 (C02): the declaration or expression `export default` exports, under the
        // name `esm::desugar` gave it.
        if let Some(name) = self.ctx.esm.default_name.clone()
            && let Some(py) = self.globals.get(&name).cloned()
            && !self.exports.contains(&py)
        {
            self.exports.push(py);
        }

        self.block_shadow_reads(program.span);
        // J105-NGX (merge of main 8eccb66, G6): only a module that reads `process.argv` or names `process.exitCode`
        // is a program entry; any other module (a package's, which may read `process.env`) keeps no trailer, and an
        // exitCode set where the entry names neither is the loud package-mode refusal.
        let code = self.code_text(program.span);
        self.program_end = identifier_offsets(&code, "process").into_iter().any(|at| {
            let rest = code[at + "process".len()..].trim_start();
            rest.strip_prefix('.').is_some_and(|rest| {
                let rest = rest.trim_start();
                ["exitCode", "argv"].iter().any(|member| {
                    rest.strip_prefix(member).is_some_and(|tail| {
                        !tail.starts_with(|c: char| c.is_alphanumeric() || c == '_' || c == '$')
                    })
                })
            })
        });
        // J105-MO1 (C02): an ordered cycle's prelude: its `var`s, TDZ table and functions, then
        // `__getattr__` (Node's ReferenceError for an export read before it is initialized, and
        // the live re-exports), then the imports (`IMPORTS_MARK`), then the rest of the body.
        if ordered {
            let mut head: Vec<Vec<String>> = Vec::new();
            let mut first = 0;
            if !self.module_vars.is_empty() {
                first += 1;
            }
            if !tdz.is_empty() {
                first += 1;
            }
            head.extend(items.drain(..first));
            let mut pending = self.pending_objects.clone();
            pending.sort();
            for (alias, target, table) in &pending {
                let pairs: Vec<String> = table
                    .iter()
                    .map(|(py, n)| format!("{}: {}", py_str(py), py_str(n)))
                    .collect();
                head.push(vec![format!(
                    "{alias} = _JsPendingModule(__package__, {}, {{{}}})",
                    py_str(target),
                    pairs.join(", ")
                )]);
            }
            head.extend(fn_part);
            let me = self
                .ctx
                .modules
                .get(&self.ctx.path)
                .cloned()
                .unwrap_or_default();
            let mut table: Vec<(String, String)> = me
                .names
                .values()
                .map(|(py, _)| py.clone())
                .collect::<BTreeSet<_>>()
                .into_iter()
                .filter_map(|py| me.cycle_name(&py).map(|n| (py, n)))
                .collect();
            table.sort();
            let pairs: Vec<String> = table
                .iter()
                .map(|(py, n)| format!("{}: {}", py_str(py), py_str(n)))
                .collect();
            head.push(vec![format!(
                "__getattr__ = _js_cycle_getattr(globals(), {{{}}}, {{{}}})",
                pairs.join(", "),
                live_pairs.join(", ")
            )]);
            let mut rest = Vec::new();
            rest.append(&mut items);
            let mut body = String::new();
            for (i, (source, flags, expanded)) in self.regex_programs.iter().enumerate() {
                body.push_str(&regex_properties::program_line(
                    i,
                    source,
                    flags,
                    expanded.as_deref(),
                ));
            }
            if !self.regex_programs.is_empty() {
                body.push_str("\n\n");
            }
            let blocks: Vec<String> = head.iter().map(|l| l.join("\n") + "\n").collect();
            body.push_str(&blocks.join("\n\n"));
            body.push_str("\n\n");
            body.push_str(IMPORTS_MARK);
            items = rest;
            body.push_str("\n\n");
            let blocks: Vec<String> = items.iter().map(|lines| lines.join("\n") + "\n").collect();
            body.push_str(&blocks.join("\n\n"));
            return body;
        }
        let mut body = String::new();
        for (i, (source, flags, expanded)) in self.regex_programs.iter().enumerate() {
            body.push_str(&regex_properties::program_line(
                i,
                source,
                flags,
                expanded.as_deref(),
            ));
        }
        if !self.regex_programs.is_empty() {
            body.push_str("\n\n");
        }
        let blocks: Vec<String> = items.iter().map(|lines| lines.join("\n") + "\n").collect();
        body.push_str(&blocks.join("\n\n"));
        // J105-SCX (SCR M2): a walrus cannot bind a cell's item; `_js_cell_put` stores and
        // answers the value (the `_jsc` / `_jsb` spellings are the compiler's own).
        let mut cells: Vec<&String> = self.cell_py.iter().collect();
        cells.sort();
        for py in cells {
            body = body.replace(&format!("({py}[0] := "), &format!("_js_cell_put({py}, "));
        }
        // J105-AS1 (async-model.md 4.4): a compiled program's entry runs the JS loop to its end
        // after its body, as Node does; an imported module does not drain at import. J105-AS2:
        // the trailer is written last, after a cycle's late imports (`lib.rs`, `program_trailer`).
        body
    }

    /// J90-2: refuse a module-level initializer whose Python reads a name imported in a cycle:
    /// it runs while the module is executed, and the cycle may not have bound that name yet.
    /// ADLC B3 (#27): a module-level initializer, any arrow used as a value inside it (an object
    /// literal's member, `{ f: (x: number) => ... }`) a module-level `def` written before it.
    fn module_init_expr(&mut self, init: &Expression<'_>, out: &mut Vec<String>) -> Py {
        let saved_pre = std::mem::take(&mut self.pre);
        let saved_indent = std::mem::replace(&mut self.cur_indent, 0);
        let saved_init = std::mem::replace(&mut self.module_init, true);
        let value = self.expr(init);
        self.module_init = saved_init;
        self.cur_indent = saved_indent;
        let pre = std::mem::replace(&mut self.pre, saved_pre);
        out.extend(pre);
        value
    }

    fn module_eval_use(&mut self, code: &str, span: Span) {
        let mut hit: Vec<&String> = self
            .cyclic_py
            .iter()
            .filter(|py| uses_ident(code, py))
            .collect();
        hit.sort();
        if let Some(py) = hit.first() {
            self.cycle_eval_use = true;
            let construct = format!("module-level use of {py}, imported in an import cycle");
            self.refuse(span, construct);
        }
    }

    /// J105-MS1: a module-level `let` bound by line `line` of the current item.
    fn note_decl(&mut self, name: &str, line: usize, span: Span) {
        self.module_decls
            .push((name.to_string(), self.cur_item, line, span));
    }

    /// J105-MSX (MSR B3): a module-level `const` or class `name` bound as `py` by line `line` of
    /// the current item, when `py` spells a Python builtin (`module_builtin_decls`).
    fn note_builtin_decl(&mut self, name: &str, py: &str, line: usize, span: Span) {
        self.module_lexical_decls
            .push((name.to_string(), py.to_string()));
        if is_py_builtin(py) {
            self.module_builtin_decls.push((
                name.to_string(),
                py.to_string(),
                self.cur_item,
                line,
                span,
            ));
        }
    }

    /// J105-MOX (Q-MOR-1 (A)): the runtime helper of a property write or `delete` at `at`: in
    /// sloppy code its `_sloppy` twin, which ignores a write that fails (a frozen object, a
    /// primitive, a getter-only accessor, ...) where strict code throws Node's TypeError, and
    /// answers `false` for a `delete` that fails.
    pub(crate) fn write_helper(&self, strict: &'static str, at: u32) -> &'static str {
        if !self.sloppy_at(at) {
            return strict;
        }
        match strict {
            "_js_put" => "_js_put_sloppy",
            "_js_set" => "_js_set_sloppy",
            "_js_prop_update" => "_js_prop_update_sloppy",
            "_js_update_at" => "_js_update_at_sloppy",
            "_js_delete" => "_js_delete_sloppy",
            other => other,
        }
    }

    /// J105-MS2 (C01): `const { a, b: c } = x` at module level, `x` a name (a require's fresh
    /// `_rqN`, bound to the module's `module.exports`; a class): `x` read once, V8's TypeError on
    /// `null` / `undefined`, then each property read in order as `x.a` is, bound to its `const`.
    /// Rest elements, defaults, computed or nested patterns stay refused.
    fn module_object_pattern(
        &mut self,
        o: &ObjectPattern<'_>,
        d: &VariableDeclarator<'_>,
        out: &mut Vec<String>,
    ) {
        let Some(Expression::Identifier(src)) = d.init.as_ref().map(|e| e.without_parentheses())
        else {
            self.refuse(d.span, "destructuring declaration");
            return;
        };
        if o.rest.is_some() || o.properties.is_empty() {
            self.refuse(d.span, "destructuring declaration");
            return;
        }
        let mut pairs = Vec::new();
        for p in &o.properties {
            match (property_key_name(&p.key), p.computed, &p.value) {
                (Some(key), false, BindingPattern::BindingIdentifier(id)) => {
                    pairs.push((key, id, p.span));
                }
                _ => {
                    self.refuse(p.span, "nested, computed or defaulted destructuring");
                    return;
                }
            }
        }
        // J105-OC4: the global `Math` is no value of the subset and never nullish: only its members are read.
        if !(src.name == "Math" && self.names_global("Math")) {
            let object = self.expr(d.init.as_ref().expect("checked"));
            // The text V8 words the TypeError with: the name as written, `require(...)` for a
            // require (`_rqN` stands where the call stands in the source).
            let written = self.src.get(src.span.start as usize..).unwrap_or_default();
            let text = if src.name.starts_with("_rq") && written.starts_with("require(") {
                py_str("require(...)")
            } else {
                py_str(src.name.as_str())
            };
            out.push(format!(
                "_js_destructure_guard({}, {text}, {})",
                object.code,
                py_str(&pairs[0].0)
            ));
        }
        for (key, id, span) in pairs {
            // `x.key`, parsed where the property stands so that its spans are the source's.
            let text = format!("{}{}.{key}", " ".repeat(span.start as usize), src.name);
            let allocator = Allocator::default();
            let Ok(read) = Parser::new(&allocator, &text, SourceType::mjs()).parse_expression()
            else {
                self.refuse(span, "nested, computed or defaulted destructuring");
                continue;
            };
            let value = self.module_init_expr(&read, out);
            self.module_eval_use(&value.code, span);
            let name = self.globals[id.name.as_str()].clone();
            out.push(format!("{name} = {}", value.code));
        }
    }

    /// J105-GY5: any other pattern at module level, lowered as a function's is, into the module's names.
    fn module_pattern(
        &mut self,
        d: &VariableDeclarator<'_>,
        kind: VariableDeclarationKind,
        out: &mut Vec<String>,
    ) {
        let hold = match kind {
            VariableDeclarationKind::Var => Hold::Var,
            _ => Hold::Module,
        };
        let from = out.len();
        let saved_init = std::mem::replace(&mut self.module_init, true);
        let source = PatternSource::Init(d.init.as_ref());
        self.held_pattern(&d.id, source, hold, 0, out);
        self.module_init = saved_init;
        self.module_eval_use(&out[from..].join("\n"), d.span);
        if hold == Hold::Var {
            return;
        }
        let mut ids = Vec::new();
        pattern_idents(&d.id, &mut ids);
        for id in ids {
            let name = id.name.as_str();
            let py = self.globals[name].clone();
            let bind = format!("{py} = ");
            let at = out[from..]
                .iter()
                .position(|l| l.trim_start().starts_with(&bind));
            let Some(line) = at.map(|at| from + at) else {
                continue;
            };
            if kind == VariableDeclarationKind::Const {
                self.note_builtin_decl(name, &py, line, d.span);
            } else {
                self.note_decl(name, line, d.span);
            }
        }
    }

    fn declare_global(&mut self, name: &str, exported: bool, span: Span) {
        // J105-MA1: the name `esm::desugar` exports as `default` (`scan_module` spells it so).
        let default = self.ctx.esm.default_name.as_deref() == Some(name);
        let mut py = match &self.ctx.esm.default_py {
            Some(py) if default => py.clone(),
            _ => py_name(name, true, !(exported || default)),
        };
        // J105-MA3: a private module name no export names (`function v4` and `function _v4`,
        // both `_v4`) whose spelling an earlier one claimed gets its own (`fresh_alias`); every
        // reference reads it from `globals`. An exported one stays refused: another module
        // imports it by its spelling.
        if !(exported || default || self.listed.contains(name))
            && self
                .owners
                .get(&py_key(&py))
                .is_some_and(|owner| owner != name)
        {
            py = self.fresh_alias(name, &py);
            self.local_alias.remove(name);
        }
        self.claim(name, &py, span);
        if exported {
            self.exports.push(py.clone());
        }
        self.globals.insert(name.to_string(), py);
    }

    fn top_level(&mut self, stmt: &Statement<'_>, out: &mut Vec<String>) {
        // J105-MS2 (C01): the imports a CommonJS module's requires became, where they stand.
        if let Some(modules) = self.inplace_imports.remove(&stmt.span().start) {
            for (module, entries) in modules {
                let entries: Vec<String> = entries.into_iter().collect();
                out.extend(import_lines(&module, &entries));
            }
        }
        let cjs_statement = self.ctx.esm.cjs.as_ref().is_some_and(|c| c.dynamic)
            && matches!(stmt, Statement::ExpressionStatement(_));
        match stmt {
            Statement::ExportDeclaration(e) => self.top_declaration(&e.declaration, out),
            Statement::ExportNamedDeclaration(e) => {
                if !e.export_kind.is_type() {
                    self.export_list(e);
                }
            }
            Statement::ExportFromDeclaration(e) => {
                if !e.export_kind.is_type() {
                    self.re_export(e);
                }
            }
            // ADLC B3 (#27): `export * from './m'` (`export type *` exports types only).
            Statement::ExportAllDeclaration(e) => {
                if !e.export_kind.is_type() {
                    self.export_star(e, out);
                }
            }
            Statement::ExportDefaultDeclaration(e) => self.export_default(e),
            // Resolved in pass 1 (`import`), through a compiled module or the adapter seam.
            // J105-MA1: a namespace object is built where its import stands.
            Statement::ImportDeclaration(i) => {
                if let Some(lines) = self.ns_lines.remove(&i.span.start) {
                    out.extend(lines);
                }
            }
            Statement::EmptyStatement(_) => {}
            _ if cjs_statement || module_statement(stmt) => self.module_statement(stmt, out),
            _ => match stmt.as_declaration() {
                Some(decl) => self.top_declaration(decl, out),
                None => {
                    self.refuse(stmt.span(), statement_kind(stmt));
                }
            },
        }
    }

    /// J105-MS1 (C03): a statement at module level (`if`, a loop, `try`, `switch`, a block,
    /// `throw`, an expression) runs where it stands, in source order with the module's other
    /// items. It is the body of a `def _js_top<n>():` called at once: its block-scoped bindings
    /// are that function's locals (closures over them as in any function), and a module `let` or
    /// `var` it assigns is declared `global` there. A module-level read of an import in a cycle is
    /// refused as a module initializer's is.
    fn module_statement(&mut self, stmt: &Statement<'_>, out: &mut Vec<String>) {
        let name = format!("_js_top{}", self.top_statements);
        self.top_statements += 1;
        self.unconsumed.clear();
        let stmts = std::slice::from_ref(stmt);
        let mut locals = HashSet::new();
        let mut stack = vec![locals.clone()];
        self.collect_module_stmt = true;
        self.collect_block(stmts, &mut stack, &mut locals);
        self.collect_module_stmt = false;
        let saved_generator = std::mem::replace(&mut self.in_generator, false);
        let saved_yields = std::mem::replace(&mut self.yields, 0);
        let saved_try = std::mem::replace(&mut self.try_depth, 0);
        self.push_scope(locals, stmt.span().start);
        self.rets.push(None);
        self.global_writes.push(BTreeSet::new());
        let at = out.len();
        out.push(format!("def {name}():"));
        let def_at = out.len();
        self.in_top_statement = true;
        let saved_top_rets = std::mem::replace(&mut self.top_statement_rets, self.rets.len());
        // J105-ASX: in the module's async evaluation its `await`s are `yield`s; a body that
        // yields is a generator the evaluation delegates to (`yield from`).
        let saved_pm = if self.tla_active {
            self.pm_async
                .replace((self.rets.len(), self.lambda_caps.len()))
        } else {
            self.pm_async
        };
        let saved_pm_yields = std::mem::replace(&mut self.pm_yields, 0);
        self.block(stmts, 1, out);
        let yields = self.tla_active && self.pm_yields > 0;
        self.pm_async = saved_pm;
        self.pm_yields = saved_pm_yields + usize::from(yields);
        self.top_statement_rets = saved_top_rets;
        self.in_top_statement = false;
        if out.len() == def_at {
            out.push("    pass".to_string());
        }
        let writes = self.global_writes.pop().unwrap_or_default();
        self.let_writes.extend(writes.iter().cloned());
        if !writes.is_empty() {
            let names: Vec<String> = writes.iter().map(|n| self.globals[n].clone()).collect();
            out.insert(def_at, format!("    global {}", names.join(", ")));
        }
        self.rets.pop();
        self.pop_scope();
        self.in_generator = saved_generator;
        self.yields = saved_yields;
        self.try_depth = saved_try;
        let body = out[at..].join("\n");
        self.module_eval_use(&body, stmt.span());
        if yields {
            out.push(format!("yield from {name}()"));
        } else {
            out.push(format!("{name}()"));
        }
    }

    fn top_declaration(&mut self, decl: &Declaration<'_>, out: &mut Vec<String>) {
        match decl {
            Declaration::TSTypeAliasDeclaration(_) | Declaration::TSInterfaceDeclaration(_) => {}
            Declaration::FunctionDeclaration(f) => {
                let Some(id) = &f.id else {
                    self.refuse(f.span, "anonymous function");
                    return;
                };
                match &f.body {
                    Some(_) => self.module_function(id.name.as_str(), FnSource::Decl(f), out),
                    // ADLC B3 (#27): an overload signature is a type: erased when the module
                    // implements the function (TypeScript puts the implementation last).
                    None if !f.declare && self.implemented.contains(id.name.as_str()) => {}
                    None => {
                        self.refuse(f.span, "function overload signature");
                    }
                }
            }
            // J105-MA3: an ambient `declare const|let|var` (TypeScript only: Node strips it, so it
            // binds nothing at run time) emits nothing; a value read of its name is refused where
            // it is read, as any name the module does not bind.
            Declaration::VariableDeclaration(v) if v.declare => {}
            Declaration::VariableDeclaration(v) => {
                // J89-2: a module-level `let` is a Python module global. Every function reads it
                // at call time (as JS reads the live binding); a function that assigns it declares
                // it `global` (`local_target`). It holds no facts: anything may be assigned to it.
                // J105-MS1: `let x;` binds `undefined` where it stands; a `var` was bound to
                // `undefined` before the module's first statement (`module_vars`), so `var x;`
                // emits nothing and `var x = v` is an assignment. A `let` or `var` bound to an
                // arrow holds the arrow as a value (a module function may assign another).
                if v.kind != VariableDeclarationKind::Const {
                    let var = v.kind == VariableDeclarationKind::Var;
                    if !var && v.kind != VariableDeclarationKind::Let {
                        self.refuse(v.span, "module-level using declaration");
                        return;
                    }
                    for d in &v.declarations {
                        let BindingPattern::BindingIdentifier(id) = &d.id else {
                            self.module_pattern(d, v.kind, out);
                            continue;
                        };
                        let name = self.globals[id.name.as_str()].clone();
                        let Some(init) = &d.init else {
                            if !var {
                                self.note_decl(id.name.as_str(), out.len(), d.span);
                                out.push(format!("{name} = _JS_UNDEFINED"));
                            }
                            continue;
                        };
                        let value = self.module_init_expr(init, out);
                        self.module_eval_use(&value.code, d.span);
                        if !var {
                            self.note_decl(id.name.as_str(), out.len(), d.span);
                        }
                        out.push(format!("{name} = {}", value.code));
                    }
                    return;
                }
                for d in &v.declarations {
                    let id = match &d.id {
                        BindingPattern::BindingIdentifier(id) => id,
                        // J105-MS2 (C01): `const { a, b: c } = x` (a require's `_rqN`, a class).
                        BindingPattern::ObjectPattern(o) if flat_pattern(o, d) => {
                            self.module_object_pattern(o, d, out);
                            continue;
                        }
                        _ => {
                            self.module_pattern(d, v.kind, out);
                            continue;
                        }
                    };
                    let name = self.globals[id.name.as_str()].clone();
                    match &d.init {
                        Some(Expression::ArrowFunctionExpression(a)) => {
                            self.note_builtin_decl(id.name.as_str(), &name, out.len(), d.span);
                            self.module_function(id.name.as_str(), FnSource::Arrow(a), out);
                        }
                        Some(init) => {
                            // J105-MS2 (C01): `const x = exports.k = v` in a CommonJS module:
                            // `x` is bound to `v`, then `exports.k` is set to it (JS's order).
                            let put = match init.without_parentheses() {
                                Expression::AssignmentExpression(a)
                                    if a.operator == AssignmentOperator::Assign
                                        && self.ctx.esm.cjs.as_ref().is_some_and(|c| c.dynamic) =>
                                {
                                    match &a.left {
                                        AssignmentTarget::StaticMemberExpression(m)
                                            if matches!(&m.object, Expression::Identifier(o)
                                                if o.name == "exports" || o.name == "module$exports") =>
                                        {
                                            Some((m, &a.right))
                                        }
                                        _ => None,
                                    }
                                }
                                _ => None,
                            };
                            let init = put.map_or(init, |(_, right)| right);
                            let value = self.module_init_expr(init, out);
                            self.module_eval_use(&value.code, d.span);
                            self.note_builtin_decl(id.name.as_str(), &name, out.len(), d.span);
                            out.push(format!("{name} = {}", value.code));
                            if let Some((m, _)) = put {
                                let object = self.expr(&m.object);
                                let helper = self.write_helper("_js_put", m.span.start);
                                out.push(format!(
                                    "{helper}({}, {}, {name})",
                                    object.code,
                                    py_str(m.property.name.as_str())
                                ));
                            }
                            // J87: a frozen array keeps what its elements are; any other const
                            // keeps the flags of its value (the binding never changes).
                            let source = id.name.as_str();
                            let frozen = self.frozen.contains(source)
                                && !self.assume.escaped.contains(source);
                            let fact = value.fact();
                            let fact = if frozen {
                                // J91-3: a module constant is never `own` (every call shares it).
                                Fact {
                                    tuple: None,
                                    own: false,
                                    ..fact
                                }
                            } else {
                                fact.shallow()
                            };
                            self.observed.observe(
                                Key::Var {
                                    typed: false,
                                    owner: MODULE,
                                    name: source.to_string(),
                                    ver: 0,
                                },
                                fact,
                            );
                        }
                        None => {
                            self.refuse(d.span, "const without initializer");
                        }
                    }
                }
            }
            Declaration::ClassDeclaration(c) => {
                let start = out.len();
                self.class_decl(c, None, out);
                // J105-MSX (MSR B3): the line that binds it is its `class` statement.
                if let Some(id) = &c.id
                    && let Some(py) = self.classes.get(id.name.as_str()).cloned()
                {
                    let line = out[start..]
                        .iter()
                        .position(|l| l.starts_with(&format!("class {py}")))
                        .map_or(start, |at| start + at);
                    self.note_builtin_decl(id.name.as_str(), &py, line, c.span);
                }
            }
            Declaration::TSEnumDeclaration(e) => {
                self.refuse(e.span, "enum");
            }
            // J105-SY1 (row 1): a `declare namespace` is ambient (TypeScript emits nothing for
            // it), as is a namespace every member of which is a type: erased. A name that only
            // an ambient namespace binds reads as Node's ReferenceError (`ambient`).
            Declaration::TSNamespaceDeclaration(n) if n.declare || type_only_namespace(n) => {
                self.ambient.insert(n.id.name.to_string());
            }
            other => {
                self.refuse(other.span(), "declaration");
            }
        }
    }
}

/// What one module exports (source name -> (Python name, is a class)) and the method names its
/// classes declare, read off the AST before anything is lowered, so another module can import it.
/// J89-4a: the names of a module's top-level generator functions (`function*`), exported or not.
/// J105-MA3: the source names of a module's module-level `let` declarations (`ModuleExports::lets`).
pub fn module_lets(program: &Program<'_>) -> HashSet<String> {
    let mut out = HashSet::new();
    for stmt in &program.body {
        let decl = match stmt {
            Statement::ExportDeclaration(e) => Some(&e.declaration),
            _ => stmt.as_declaration(),
        };
        if let Some(Declaration::VariableDeclaration(v)) = decl
            && v.kind != VariableDeclarationKind::Const
            && !v.declare
        {
            for d in &v.declarations {
                let mut ids = Vec::new();
                pattern_idents(&d.id, &mut ids);
                out.extend(ids.iter().map(|id| id.name.to_string()));
            }
        } else if decl.is_none() {
            // J105-MOX (driver item 2): a `var` a block, branch or loop at module level declares
            // (`scan_module`).
            let mut vars = Vec::new();
            statement_vars(stmt, &mut vars);
            out.extend(vars.into_iter().map(|id| id.name.to_string()));
        }
    }
    out
}

/// J105-MS1: the names a module's function, class, `let` and `const` declarations bind (a `var`
/// of one of them is a SyntaxError in an ES module).
fn lexical_names(program: &Program<'_>) -> HashSet<String> {
    let mut out = HashSet::new();
    for stmt in &program.body {
        let decl = match stmt {
            Statement::ExportDeclaration(e) => Some(&e.declaration),
            _ => stmt.as_declaration(),
        };
        match decl {
            Some(Declaration::VariableDeclaration(v))
                if v.kind != VariableDeclarationKind::Var && !v.declare =>
            {
                for d in &v.declarations {
                    let mut ids = Vec::new();
                    pattern_idents(&d.id, &mut ids);
                    out.extend(ids.iter().map(|id| id.name.to_string()));
                }
            }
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
            _ => {}
        }
    }
    out
}

/// The names `program` binds at its top level: declarations and imports.
pub(super) fn top_level_bindings(program: &Program<'_>) -> HashSet<String> {
    let mut out = HashSet::new();
    for stmt in &program.body {
        if let Statement::ImportDeclaration(i) = stmt {
            for s in i.specifiers.iter().flatten() {
                out.insert(s.local().name.to_string());
            }
            continue;
        }
        let decl = match stmt {
            Statement::ExportDeclaration(e) => Some(&e.declaration),
            _ => stmt.as_declaration(),
        };
        match decl {
            Some(Declaration::VariableDeclaration(v)) => {
                for d in &v.declarations {
                    for id in d.id.get_binding_identifiers() {
                        out.insert(id.name.to_string());
                    }
                }
            }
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
            Some(Declaration::TSEnumDeclaration(e)) => {
                out.insert(e.id.name.to_string());
            }
            _ => {}
        }
    }
    out
}

/// J90-2: `name` appears in `code` as a whole Python identifier (as `lib.rs`'s `uses`).
/// J105-MA2 (#52): a module statement that declares a function (`function f`, `export function f`).
fn is_function_declaration(stmt: &Statement<'_>) -> bool {
    let decl = match stmt {
        Statement::ExportDeclaration(e) => Some(&e.declaration),
        _ => stmt.as_declaration(),
    };
    matches!(decl, Some(Declaration::FunctionDeclaration(_)))
}

/// J105-MA2 (#52): the module-level names an item's lines bind (`def f(`, `async def f(`, `f = `,
/// `f: T = `, all at column 0).
pub(super) fn tla_binds(lines: &[String]) -> Vec<String> {
    let ident = |c: char| c.is_ascii_alphanumeric() || c == '_';
    let mut names: Vec<String> = Vec::new();
    let add = |name: &str, names: &mut Vec<String>| {
        if !name.is_empty()
            && !name.starts_with(|c: char| c.is_ascii_digit())
            && !names.iter().any(|n| n == name)
        {
            names.push(name.to_string());
        }
    };
    let mut in_try = false;
    for line in lines {
        // A walrus binds the evaluation's scope wherever it stands outside a nested `def`; one
        // inside a nested `def` binds that function's own (declaring it global here is harmless).
        let mut rest = line.as_str();
        while let Some(at) = rest.find(" := ") {
            let name: String = rest[..at]
                .chars()
                .rev()
                .take_while(|&c| ident(c))
                .collect::<Vec<_>>()
                .into_iter()
                .rev()
                .collect();
            add(&name, &mut names);
            rest = &rest[at + 4..];
        }
        if line.starts_with(' ') || line.starts_with('#') || line.starts_with('@') {
            // J105-GY5: an array pattern binds its names inside its own `try:`.
            if in_try && let Some((name, _)) = line.trim_start().split_once(" = ") {
                add(if name.chars().all(ident) { name } else { "" }, &mut names);
            }
            continue;
        }
        in_try = line == "try:";
        for head in ["async def ", "def ", "class "] {
            if let Some(rest) = line.strip_prefix(head) {
                let name: String = rest.chars().take_while(|&c| ident(c)).collect();
                add(&name, &mut names);
            }
        }
        if let Some(rest) = line.strip_prefix("from ")
            && let Some((_, imported)) = rest.split_once(" import ")
        {
            for part in imported.trim_matches(|c| c == '(' || c == ')').split(',') {
                let part = part.trim();
                let name = part.rsplit(" as ").next().unwrap_or(part);
                add(name.split_whitespace().next().unwrap_or(""), &mut names);
            }
            continue;
        }
        // `a = ...`, `a: T = ...`, `a, b = ...`, `a = b = ...`
        let mut targets = line.as_str();
        while let Some(eq) = targets.find(" = ") {
            let lhs = &targets[..eq];
            if lhs.contains('(') || lhs.contains('[') || lhs.contains('.') || lhs.contains('"') {
                break;
            }
            let lhs = lhs.split(':').next().unwrap_or(lhs);
            for name in lhs.split(',') {
                let name = name.trim();
                if name.chars().all(ident) {
                    add(name, &mut names);
                }
            }
            targets = &targets[eq + 3..];
        }
    }
    names
}

pub(super) fn item_binds(lines: &[String]) -> Vec<String> {
    let ident = |c: char| c.is_ascii_alphanumeric() || c == '_';
    let mut names = Vec::new();
    let mut seen = HashSet::new();
    for line in lines {
        let rest = line
            .strip_prefix("async def ")
            .or_else(|| line.strip_prefix("def "));
        let name: String = match rest {
            Some(rest) => rest.chars().take_while(|&c| ident(c)).collect(),
            None => {
                let name: String = line.chars().take_while(|&c| ident(c)).collect();
                let tail = &line[name.len()..];
                if tail.starts_with(" = ") || tail.starts_with(": ") {
                    name
                } else {
                    String::new()
                }
            }
        };
        if !name.is_empty() && seen.insert(name.clone()) {
            names.push(name);
        }
    }
    names
}

/// J105-MA2 (#52): JS binds every function declaration of a module before any statement runs, so
/// a statement may read a function declared below it. A Python `def` binds where it stands, so
/// the item of a function that some item runs at module time (`module_needs`) moves up, just
/// before the first such item (its `def` evaluates nothing of the module but its header). Every
/// other item keeps its place, so a module that runs no function early is emitted as before.
fn hoist_function_items(items: Vec<Vec<String>>, fn_items: &[bool]) -> Vec<Vec<String>> {
    let parts: Vec<ItemParts> = items.iter().map(|item| item_parts(item)).collect();
    let mut bodies: HashMap<&str, &str> = HashMap::new();
    for part in &parts {
        for (name, body) in &part.bodies {
            bodies.entry(name.as_str()).or_insert(body.as_str());
        }
    }
    let binds: Vec<Vec<String>> = items.iter().map(|item| item_binds(item)).collect();
    // A function item names itself (its `def`, `f__typed = f`): defining is no call.
    let needs: Vec<BTreeSet<String>> = parts
        .iter()
        .zip(&binds)
        .zip(fn_items)
        .map(|((p, own), &is_fn)| module_needs(p, &bodies, if is_fn { own } else { &[] }))
        .collect();
    // The items that need each function item's names.
    let mut users: HashMap<&str, Vec<usize>> = HashMap::new();
    for (own, _) in binds.iter().zip(fn_items).filter(|(_, is_fn)| **is_fn) {
        users.extend(own.iter().map(|n| (n.as_str(), Vec::new())));
    }
    for (k, names) in needs.iter().enumerate() {
        for name in names {
            if let Some(found) = users.get_mut(name.as_str()) {
                found.push(k);
            }
        }
    }
    // Where each item stands: a function item at the first place an item standing before it
    // needs it, until nothing moves.
    let mut at: Vec<usize> = (0..items.len()).collect();
    loop {
        let mut moved = false;
        for j in 0..items.len() {
            if !fn_items[j] {
                continue;
            }
            let first = (binds[j].iter().flat_map(|n| &users[n.as_str()]))
                .filter(|&&k| k != j && at[k] < at[j])
                .map(|&k| at[k])
                .min();
            if let Some(place) = first {
                at[j] = place;
                moved = true;
            }
        }
        if !moved {
            break;
        }
    }
    if at.iter().enumerate().all(|(j, &place)| place == j) {
        return items;
    }
    // Stable: by place, a moved function before the item at its place, in source order.
    let mut order: Vec<usize> = (0..items.len()).collect();
    order.sort_by_key(|&j| (at[j], usize::from(at[j] == j), j));
    let mut items: Vec<Option<Vec<String>>> = items.into_iter().map(Some).collect();
    order
        .into_iter()
        .map(|j| items[j].take().expect("each item once"))
        .collect()
}

pub(super) fn item_parts(lines: &[String]) -> ItemParts {
    let ident = |c: char| c.is_ascii_alphanumeric() || c == '_';
    let def_name = |line: &str| -> Option<String> {
        let rest = line
            .trim_start()
            .strip_prefix("async def ")
            .or_else(|| line.trim_start().strip_prefix("def "))?;
        Some(rest.chars().take_while(|&c| ident(c)).collect())
    };
    let mut parts = ItemParts::default();
    let mut i = 0;
    while i < lines.len() {
        let line = &lines[i];
        let indent = |l: &str| l.len() - l.trim_start().len();
        let block_end = |from: usize, depth: usize| {
            let mut k = from + 1;
            while k < lines.len() && (lines[k].trim().is_empty() || indent(&lines[k]) > depth) {
                k += 1;
            }
            k
        };
        if let Some(name) = def_name(line).filter(|_| indent(line) == 0) {
            let end = block_end(i, 0);
            // Of the header, only the defaults run now (a parameter's name is no read).
            parts.now.push_str(&header_defaults(line));
            parts.now.push('\n');
            parts.bodies.push((name, lines[i + 1..end].join("\n")));
            i = end;
        } else if let Some(rest) = line.strip_prefix("class ") {
            let name: String = rest.chars().take_while(|&c| ident(c)).collect();
            let end = block_end(i, 0);
            parts.now.push_str(&rest[name.len()..]);
            parts.now.push('\n');
            let mut methods = String::new();
            let mut k = i + 1;
            while k < end {
                if def_name(&lines[k]).is_some() && indent(&lines[k]) == 4 {
                    let stop = block_end(k, 4);
                    parts.now.push_str(&header_defaults(&lines[k]));
                    parts.now.push('\n');
                    methods.push_str(&lines[k + 1..stop].join("\n"));
                    methods.push('\n');
                    k = stop;
                } else {
                    parts.now.push_str(&lines[k]);
                    parts.now.push('\n');
                    k += 1;
                }
            }
            parts.bodies.push((name, methods));
            i = end;
        } else {
            parts.now.push_str(line);
            parts.now.push('\n');
            i += 1;
        }
    }
    // A class item's own module-level `def`s are its methods' bodies (`_js_method_C_m`, bound in
    // the class body by name): they run when the class's methods do, not when they are named.
    let classes: Vec<&str> = (lines.iter())
        .filter_map(|l| l.strip_prefix("class "))
        .collect();
    if let Some(at) = parts
        .bodies
        .iter()
        .position(|(name, _)| classes.iter().any(|class| class.starts_with(name.as_str())))
    {
        let (class, mut methods) = parts.bodies.remove(at);
        for (_, body) in parts.bodies.drain(..) {
            methods.push('\n');
            methods.push_str(&body);
        }
        parts.bodies.push((class, methods));
    }
    parts
}

/// J105-MA2 (#52): every name an item may read at module time: what its module-time lines name,
/// and, through each function or class they name, what that one's calls may read in turn.
pub(super) fn module_needs(
    parts: &ItemParts,
    bodies: &HashMap<&str, &str>,
    own: &[String],
) -> BTreeSet<String> {
    let mut needs: BTreeSet<String> = own.iter().cloned().collect();
    let mut todo: Vec<String> = identifiers(&parts.now);
    let local: HashMap<&str, &str> = parts
        .bodies
        .iter()
        .map(|(n, b)| (n.as_str(), b.as_str()))
        .collect();
    while let Some(name) = todo.pop() {
        if !needs.insert(name.clone()) {
            continue;
        }
        if own.contains(&name) {
            continue;
        }
        if let Some(body) = local
            .get(name.as_str())
            .or_else(|| bodies.get(name.as_str()))
        {
            todo.extend(identifiers(body));
        }
    }
    for name in own {
        needs.remove(name);
    }
    needs
}

/// J105-MA2 (#52): the default values of a `def` header (what Python runs when it binds it).
fn header_defaults(line: &str) -> String {
    let params = line.split_once('(').map_or("", |(_, tail)| tail);
    params
        .split(',')
        .filter_map(|p| p.split_once('=').map(|(_, value)| value))
        .collect::<Vec<_>>()
        .join(" ")
}

/// J105-MS1: a module-level statement `Lowerer::module_statement` runs where it stands. A
/// CommonJS export (`module.exports = ...`, `exports.x = ...`) keeps its refusal (C01, job MS2).
fn module_statement(s: &Statement<'_>) -> bool {
    match s {
        Statement::ExpressionStatement(e) => {
            fn commonjs(mut m: &Expression<'_>) -> bool {
                loop {
                    match m {
                        Expression::StaticMemberExpression(x) => m = &x.object,
                        Expression::ComputedMemberExpression(x) => m = &x.object,
                        Expression::Identifier(id) => {
                            return matches!(id.name.as_str(), "module" | "exports");
                        }
                        _ => return false,
                    }
                }
            }
            !matches!(&e.expression, Expression::AssignmentExpression(a)
                if a.left.as_member_expression().is_some_and(|m| commonjs(m.object())))
        }
        Statement::IfStatement(_)
        | Statement::WhileStatement(_)
        | Statement::DoWhileStatement(_)
        | Statement::ForStatement(_)
        | Statement::ForOfStatement(_)
        | Statement::ForInStatement(_)
        | Statement::LabeledStatement(_)
        | Statement::TryStatement(_)
        | Statement::SwitchStatement(_)
        | Statement::BlockStatement(_)
        | Statement::ThrowStatement(_) => true,
        _ => false,
    }
}

pub(super) fn statement_kind(s: &Statement<'_>) -> &'static str {
    match s {
        Statement::ClassDeclaration(_) => "class",
        Statement::LabeledStatement(_) => "labelled statement",
        Statement::ThrowStatement(_) => "throw",
        Statement::TryStatement(_) => "try",
        Statement::SwitchStatement(_) => "switch",
        Statement::DoWhileStatement(_) => "do-while",
        Statement::ForStatement(_) => "C-style for loop",
        Statement::ForInStatement(_) => "for-in",
        Statement::WithStatement(_) => "with",
        Statement::DebuggerStatement(_) => "debugger",
        Statement::TSEnumDeclaration(_) => "enum",
        Statement::ExportDefaultDeclaration(_) => "export default",
        Statement::ExportAllDeclaration(_) => "export *",
        Statement::ExpressionStatement(_) => "top-level statement",
        Statement::IfStatement(_) | Statement::WhileStatement(_) | Statement::ForOfStatement(_) => {
            "top-level statement"
        }
        _ => "statement",
    }
}

/// J105-FM3: whether a CommonJS source assigns `exports` or `module.exports` (rewritten
/// `module$exports`) itself, so that neither is still the object the module's `this` is.
pub(super) fn cjs_exports_rebound(text: &str) -> bool {
    let bytes = text.as_bytes();
    let word = |c: u8| c.is_ascii_alphanumeric() || c == b'_' || c == b'$' || c >= 0x80;
    // The name ends a word that is not a member of anything (`x.exports`), or is `module`'s.
    let open = |at: usize| at == 0 || !(word(bytes[at - 1]) || bytes[at - 1] == b'.');
    let mut from = 0;
    while let Some(at) = text[from..].find("exports") {
        let start = from + at;
        let end = start + "exports".len();
        from = end;
        if end < bytes.len() && word(bytes[end]) {
            continue;
        }
        let head = &text[..start];
        let target = open(start)
            || ["module.", "module$"]
                .iter()
                .any(|m| head.ends_with(m) && open(start - m.len()));
        let rest = text[end..].trim_start();
        if target && rest.starts_with('=') && !rest.starts_with("==") && !rest.starts_with("=>") {
            return true;
        }
    }
    false
}

/// J105-GY5: `{ a, b: c } = name`, what `module_object_pattern` writes.
fn flat_pattern(o: &ObjectPattern<'_>, d: &VariableDeclarator<'_>) -> bool {
    let named = d.init.as_ref().map(|e| e.without_parentheses());
    matches!(named, Some(Expression::Identifier(_)))
        && o.rest.is_none()
        && !o.properties.is_empty()
        && o.properties.iter().all(|p| {
            !p.computed
                && property_key_name(&p.key).is_some()
                && matches!(p.value, BindingPattern::BindingIdentifier(_))
        })
}
