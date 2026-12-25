//! scopes and bindings: renames, block twins, TDZ, hoisting and binding analysis (split out of `src/lower.rs` by J105-LS; no logic changed).

use super::*;

/// J105-NGX (NGR M1): the byte offsets in `code` (comments already blanked) where `name` stands as an
/// identifier token, except a member name after a single `.` (`...name` is a spread of it). Strings, templates
/// and regexes are read as code too (telling a regex from a division needs the parser): their text can only add
/// offsets, so the scan may refuse a binding it could keep, never keep one it must refuse.
pub(super) fn identifier_offsets(code: &str, name: &str) -> Vec<usize> {
    let bytes = code.as_bytes();
    let ident = |b: u8| b.is_ascii_alphanumeric() || b == b'_' || b == b'$' || b >= 0x80;
    let mut out = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        if ident(bytes[i]) {
            let start = i;
            while i < bytes.len() && ident(bytes[i]) {
                i += 1;
            }
            let member =
                start >= 1 && bytes[start - 1] == b'.' && !(start >= 2 && bytes[start - 2] == b'.');
            if &code[start..i] == name && !member {
                out.push(start);
            }
            continue;
        }
        i += 1;
    }
    out
}
impl<'s> Lowerer<'s> {
    pub(super) fn push_scope(&mut self, locals: HashSet<String>, owner: u32) {
        self.mask_renames(&locals, owner);
        self.scopes.push(locals);
        self.scope_vars
            .push(std::mem::take(&mut self.collected_vars));
        self.collect_var_names.clear();
        self.collect_defaults.clear();
        self.scope_owner.push(owner);
        let sites = std::mem::take(&mut self.decl_sites);
        self.scope_all_sites.push(sites.clone());
        self.scope_sites.push(
            sites
                .iter()
                .filter(|(_, sites)| sites.len() > 1)
                .map(|(name, sites)| (name.clone(), sites.clone()))
                .collect(),
        );
        self.twin_candidates.push(HashMap::new());
        self.rename_shadows();
        let renamed = self.rename_block_twins(&sites);
        self.scope_twins.push(renamed);
        self.rename_cells(&sites);
        self.scope_const.push(
            sites
                .into_iter()
                .filter(|(_, sites)| sites.iter().any(|site| site.konst))
                .collect(),
        );
        let tally = std::mem::take(&mut self.decl_tally);
        self.scope_redecl.push(
            tally
                .into_iter()
                .filter(|(_, (count, nested))| *count > 1 && *nested)
                .map(|(name, _)| name)
                .collect(),
        );
    }

    /// J105-MA2 (CP1's cause B, the `let` side): Python gives a function one local per name, JS
    /// one binding per block. A name declared more than once in a function, a `let` at least once,
    /// that a closure one shared local cannot answer reads (an earlier round said so,
    /// `Assume::twins`; until then it is a candidate, `twin_candidates`),
    /// gets one Python local per `{ ... }` block declaration outside every loop of the function
    /// (`_jsb<n>_<name>`: the `_js` prefix is the compiler's, so no source name is spelled so),
    /// in force while that block is lowered (`block`, `local_py`). Then no other declaration
    /// writes the local a closure over it reads. A declaration in a loop, a `for` head or directly
    /// in a `switch` body keeps the shared local and its rules (R2.9, J105-CP1). Returns, per name
    /// that got a local of its own, its declarations and whether the shared local is left to one
    /// declaration outside the function's loops (`check_block_capture`).
    fn rename_block_twins(
        &mut self,
        sites: &HashMap<String, Vec<DeclSite>>,
    ) -> HashMap<String, (Vec<DeclSite>, bool)> {
        let mut done = HashMap::new();
        let mut names: Vec<&String> = sites.keys().collect();
        names.sort();
        for name in names {
            let list = &sites[name];
            let own = |site: &&DeclSite| site.depth > 2 && site.block && !site.in_loop;
            if list.len() < 2 || list.iter().all(|site| site.konst) || !list.iter().any(|s| own(&s))
            {
                continue;
            }
            // Only a name a closure needs it for (an earlier round asked, `check_block_capture`):
            // every other twin keeps the shared local, and its output, as before.
            if !list.iter().any(|site| self.assume.twins.contains(&site.at)) {
                if let Some(candidates) = self.twin_candidates.last_mut() {
                    candidates.insert(name.clone(), list.iter().map(|site| site.at).collect());
                }
                continue;
            }
            let mut ordered: Vec<&DeclSite> = list.iter().filter(own).collect();
            ordered.sort_by_key(|site| site.at);
            for site in ordered {
                // A body lowered again (a typed and a guarded entry) keeps the names it got.
                if self.renamed_at.contains_key(&site.at) {
                    continue;
                }
                let py = format!("_jsb{}_{}", self.rename_count, py_name(name, false, false));
                self.rename_count += 1;
                self.claim(name, &py, Span::new(site.at, site.at));
                self.renamed_at.insert(site.at, py.clone());
                self.block_renames
                    .entry(site.start)
                    .or_default()
                    .push((name.clone(), py));
            }
            let alone = !list
                .iter()
                .any(|site| site.depth > 2 && !site.in_loop && !own(&site));
            done.insert(name.clone(), (list.clone(), alone));
        }
        done
    }

    /// J105-SC1: each shadowing declaration `declare_pattern` collected gets its own Python local,
    /// `_jsb<n>_<name>` (the `_js` prefix is the compiler's, so no source name is spelled so), in
    /// force over the block (or loop head) it is scoped to: then the binding it shadows keeps its
    /// own local (or its module name) everywhere else, and each closure reads the binding JS
    /// gives it. A body lowered again (a typed and a guarded entry) keeps the names it got.
    fn rename_shadows(&mut self) {
        for site in std::mem::take(&mut self.shadow_sites) {
            let py = match self.renamed_at.get(&site.at) {
                Some(py) => py.clone(),
                None => {
                    let py = format!(
                        "_jsb{}_{}",
                        self.rename_count,
                        py_name(&site.name, false, false)
                    );
                    self.rename_count += 1;
                    self.claim(&site.name, &py, Span::new(site.at, site.at));
                    self.renamed_at.insert(site.at, py.clone());
                    py
                }
            };
            self.shadow_py
                .insert(py.clone(), (site.decl_end, site.module));
            if site.cell {
                self.tdz_cells.insert(py.clone());
            }
            if let Some(clause) = site.clause {
                self.switch_clause.insert(py.clone(), clause);
            }
            let into = if site.block {
                &mut self.block_renames
            } else {
                &mut self.head_renames
            };
            let list = into.entry(site.start).or_default();
            if !list.iter().any(|(n, p)| *n == site.name && *p == py) {
                list.push((site.name, py));
            }
        }
    }

    /// J105-SCX (SCR M2): JS gives each iteration of a loop its own binding of a `let` declared
    /// in the loop body or a `for (let ...;;)` head. A function made in the iteration and the
    /// iteration's own code share it: a write either makes after the function is made is seen by
    /// the other (one Python local per name cannot: the function binds a copy). A declaration an
    /// earlier round found so (`Assume::cells`, `loop_binds`) gets a local of its own holding a
    /// one-item list, made afresh where the declaration runs (`var_decl`) and, for a head, copied
    /// before the update (`c_for_loop`); every reference reads and writes its item (`local_py`),
    /// and a function made in the loop binds the list (`loop_binds`).
    fn rename_cells(&mut self, sites: &HashMap<String, Vec<DeclSite>>) {
        let mut names: Vec<&String> = sites.keys().collect();
        names.sort();
        for name in names {
            for site in &sites[name] {
                if !self.assume.cells.contains(&site.at) || site.in_switch {
                    continue;
                }
                let py = match self.renamed_at.get(&site.at) {
                    Some(py) => py.clone(),
                    None => {
                        let py =
                            format!("_jsc{}_{}", self.rename_count, py_name(name, false, false));
                        self.rename_count += 1;
                        self.claim(name, &py, Span::new(site.at, site.at));
                        self.renamed_at.insert(site.at, py.clone());
                        let into = if site.block {
                            &mut self.block_renames
                        } else {
                            &mut self.head_renames
                        };
                        into.entry(site.start)
                            .or_default()
                            .push((name.clone(), py.clone()));
                        py
                    }
                };
                self.cell_py.insert(py);
            }
        }
    }

    /// J105-SCX (SCR M2): where the declaration `decl` of the loop, which a function made at
    /// `span` cannot bind as a copy, starts: the next round gives it a per-iteration cell
    /// (`rename_cells`). A `for-of` head binding other than a name, and a `for-in` one, keep their
    /// refusal (`head_cell_refused`).
    pub(super) fn ask_cell(&mut self, name: &str, end: u32) {
        let site = self.scope_all_sites.iter().rev().find_map(|s| {
            s.get(name)
                .and_then(|sites| sites.iter().find(|site| site.decl_end == end))
                .copied()
        });
        if let Some(site) = site
            && !site.in_switch
        {
            self.observed.cells.insert(site.at);
        }
    }

    /// J105-SC1: `renamed` comes in force (`block`, a loop head): each name is a local of the
    /// function being lowered while it is (a module-level name's entries are masked meanwhile).
    pub(super) fn enter_renames(&mut self, renamed: Vec<(String, String)>) -> RenameUndo {
        let mut undo = RenameUndo {
            depth: self.renames.len(),
            ..RenameUndo::default()
        };
        for (name, py) in &renamed {
            let Some((_, module)) = self.shadow_py.get(py).copied() else {
                continue;
            };
            if let Some(scope) = self.scopes.last_mut()
                && scope.insert(name.clone())
            {
                undo.inserted.push(name.clone());
            }
            if module {
                undo.masked.push(self.mask_module(name));
            }
        }
        self.renames.extend(renamed);
        undo
    }

    /// J105-GF7: `renames` is read by name (`local_base`), so an enclosing function's rename of a
    /// name the function being entered binds itself (a parameter, a local) must not reach it: it
    /// would give the parameter the enclosing declaration's dead zone or per-iteration cell. Each
    /// such name gets its own spelling in front, until `pop_scope`.
    fn mask_renames(&mut self, locals: &HashSet<String>, owner: u32) {
        self.rename_depths.push(self.renames.len());
        let mut names: Vec<&String> = locals
            .iter()
            .filter(|name| self.renames.iter().any(|(js, _)| js == *name))
            .collect();
        names.sort();
        for name in names {
            let py = self.claim_local(name, Span::new(owner, owner));
            self.renames.push((name.clone(), py));
        }
    }

    pub(super) fn exit_renames(&mut self, undo: RenameUndo) {
        self.renames.truncate(undo.depth);
        for name in undo.inserted {
            if let Some(scope) = self.scopes.last_mut() {
                scope.remove(&name);
            }
        }
        for mask in undo.masked.into_iter().rev() {
            self.unmask_module(mask);
        }
    }

    /// J105-SC1: the module tables keyed by a module-level binding's source name, as sets.
    fn module_sets(&mut self) -> [&mut HashSet<String>; 18] {
        [
            &mut self.error_classes,
            &mut self.adapter_fns,
            &mut self.codepoint_fns,
            &mut self.hash_fns,
            &mut self.frozen_objects,
            &mut self.plain_objects,
            &mut self.str_fns,
            &mut self.bool_fns,
            &mut self.esm_namespaces,
            &mut self.module_consts,
            &mut self.entries_aliases,
            &mut self.module_lets,
            &mut self.frozen,
            &mut self.generator_fns,
            &mut self.async_fns,
            &mut self.kept_callees,
            &mut self.implemented,
            &mut self.live_reads,
        ]
    }

    /// J105-SC1: take `name`'s entries out of every module table (`ModuleMask`).
    fn mask_module(&mut self, name: &str) -> ModuleMask {
        let mut mask = ModuleMask {
            name: name.to_string(),
            ..ModuleMask::default()
        };
        for (i, set) in self.module_sets().into_iter().enumerate() {
            if set.remove(name) {
                mask.sets.push(i);
            }
        }
        mask.adapter_decl = self.adapter_decls.remove(name);
        mask.class = self.classes.remove(name);
        mask.sig = self.sigs.remove(name);
        mask.fn_object = self.fn_objects.remove(name);
        mask.int_const = self.int_consts.remove(name);
        mask.imported_ret = self.imported_rets.remove(name);
        mask.namespace = self.namespaces.remove(name);
        mask.kept_import = self.kept_imports.remove(name);
        mask.imported_from = self.imported_from.remove(name);
        mask.import_source = self.import_sources.remove(name);
        mask.global = self.globals.remove(name);
        mask
    }

    fn unmask_module(&mut self, mask: ModuleMask) {
        let name = mask.name;
        for (i, set) in self.module_sets().into_iter().enumerate() {
            if mask.sets.contains(&i) {
                set.insert(name.clone());
            }
        }
        if let Some(v) = mask.adapter_decl {
            self.adapter_decls.insert(name.clone(), v);
        }
        if let Some(v) = mask.class {
            self.classes.insert(name.clone(), v);
        }
        if let Some(v) = mask.sig {
            self.sigs.insert(name.clone(), v);
        }
        if let Some(v) = mask.fn_object {
            self.fn_objects.insert(name.clone(), v);
        }
        if let Some(v) = mask.int_const {
            self.int_consts.insert(name.clone(), v);
        }
        if let Some(v) = mask.imported_ret {
            self.imported_rets.insert(name.clone(), v);
        }
        if let Some(v) = mask.namespace {
            self.namespaces.insert(name.clone(), v);
        }
        if let Some(v) = mask.kept_import {
            self.kept_imports.insert(name.clone(), v);
        }
        if let Some(v) = mask.imported_from {
            self.imported_from.insert(name.clone(), v);
        }
        if let Some(v) = mask.import_source {
            self.import_sources.insert(name.clone(), v);
        }
        if let Some(v) = mask.global {
            self.globals.insert(name, v);
        }
    }

    /// J105-SC1: a read of a shadowing declaration's local before its declaration is done, made
    /// directly (not in a function made in between): always its TDZ, Node's ReferenceError.
    pub(super) fn shadow_tdz(&self, name: &str, at: usize, span: Span) -> bool {
        let py = self.local_base(name);
        let Some((decl_end, _)) = self.shadow_py.get(&py) else {
            return false;
        };
        span.start < *decl_end
            && !self.def_frames.iter().any(|f| at < f.scope)
            && !self
                .lambda_caps
                .iter()
                .zip(&self.lambda_start)
                .any(|((opened, _), start)| start.is_some() && at < *opened)
    }

    /// J105-SCX (SCR M3): `name` is a shadowing local declared directly in a `switch` body, and
    /// this reference, after its declaration, stands in another clause (which may run when the
    /// declaration's clause has not).
    pub(super) fn other_clause(&self, name: &str, span: Span) -> bool {
        let py = self.local_base(name);
        let Some((start, end)) = self.switch_clause.get(&py) else {
            return false;
        };
        let Some((decl_end, _)) = self.shadow_py.get(&py) else {
            return false;
        };
        span.start >= *decl_end && !(*start <= span.start && span.start < *end)
    }

    /// J105-MA2: the Python local a reference to `name` reads where it is being lowered: the
    /// block declaration's own (`rename_block_twins`), or the function's shared one.
    pub(super) fn local_py(&self, name: &str) -> String {
        let py = self.local_base(name);
        // J105-SCX (SCR M2): a loop declaration with a per-iteration cell is read and written
        // through it (`rename_cells`).
        if self.cell_py.contains(&py) {
            return format!("{py}[0]");
        }
        py
    }

    /// The Python local `name` is spelled with where it is being lowered (`local_py` reads a
    /// per-iteration cell's item through it).
    pub(super) fn local_base(&self, name: &str) -> String {
        match self.renames.iter().rev().find(|(js, _)| js == name) {
            Some((_, py)) => py.clone(),
            None => self.own_spelling(name),
        }
    }

    /// `name`'s Python spelling where no rename of a block declaration is in force.
    fn own_spelling(&self, name: &str) -> String {
        match self.local_alias.get(name) {
            Some(py) => py.clone(),
            None => py_name(name, false, false),
        }
    }

    /// J105-MA3: a fresh spelling for `name`, whose own (`py`) another source name claimed:
    /// `_jsa<n>_<py>`. The `_js` prefix is the compiler's (`py_name` spells every source name
    /// that starts with it `_jsv...`), and `n` counts aliases in claim order, so it is unique and
    /// the same on every lowering of the module.
    pub(super) fn fresh_alias(&mut self, name: &str, py: &str) -> String {
        let alias = format!("_jsa{}_{}", self.alias_count, py.trim_start_matches('_'));
        self.alias_count += 1;
        self.local_alias.insert(name.to_string(), alias.clone());
        alias
    }

    /// J105-MA3: `name` of the compiled module `path`, imported or re-exported here: when it is a
    /// module-level `let` of the module that declares it, note it (`let_imports`), so that an
    /// import of one its module assigns is refused after the compile (`lib.rs`).
    pub(super) fn note_let(&mut self, path: &str, name: &str, span: Span) {
        let (origin, exported) = origin_of(&self.ctx.modules, path, name);
        if let Some(m) = self.ctx.modules.get(&origin) {
            let declared = m.declared(&exported).to_string();
            if m.lets.contains(&declared) {
                self.let_imports.push((origin, declared, span));
            }
        }
    }

    /// J105-MA3: claim a local binding's spelling (`local_py`). When another source name already
    /// owns it (a module name `_boolean` and a local `_Boolean`, two locals `coll` and `Coll`, an
    /// import `Symbol` and a parameter `symbol`), the local gets its own spelling instead of a
    /// refusal: from now on every `local_py` of the name answers it, in every function of the
    /// module (the owners are the module's), so its declaration and every reference agree.
    pub(super) fn claim_local(&mut self, name: &str, span: Span) -> String {
        // J105-GF7: the binding declared is not the one an enclosing declaration's rename spells.
        let py = self.own_spelling(name);
        let py = match self.owners.get(&py_key(&py)) {
            Some(owner) if owner != name => self.fresh_alias(name, &py),
            _ => py,
        };
        self.claim(name, &py, span);
        py
    }

    /// ADLC B3 (#27): Python has function scope, JS block scope. A closure over a binding of a
    /// nested block would read a later redeclaration of the same name in the function (`{ let y; f
    /// = () => y }  let y = 2`), so such a closure is refused at compile time.
    ///
    /// J105-CP1: a thunk called at once (`open_thunk`) is no closure: it reads the binding that
    /// stands now, as a plain read does. A closure that reads (`read`) a block's `const`, made
    /// after its declaration and in its block, binds it as a keyword-only default (`y=y`), its own
    /// copy, which is what the `const` holds whenever JS calls it; a `switch` case's own `const` is
    /// excluded (a jump may enter the case past it).
    pub(super) fn check_block_capture(&mut self, name: &str, at: usize, span: Span, read: bool) {
        let mut starts: Vec<u32> = self
            .def_frames
            .iter()
            .filter(|f| at < f.scope)
            .map(|f| f.start)
            .collect();
        starts.extend(
            self.lambda_caps
                .iter()
                .zip(&self.lambda_start)
                .filter_map(|((opened, _), start)| start.filter(|_| at < *opened)),
        );
        if starts.is_empty() {
            return;
        }
        // J105-MAX (J105-MAR B2, M1): a closure made before the declaration it reads ends may run
        // in that declaration's TDZ (a ReferenceError in JS). When the name is declared again in
        // the function (in a block, a loop body or a `for` head), Python would read the other
        // declaration's value (a loop twin shares the local) or raise a NameError no JS `catch`
        // sees (a block twin with its own local): refused, as for a block twin (b04).
        let early = self
            .scope_sites
            .get(at)
            .and_then(|s| s.get(name))
            .and_then(|sites| DeclSite::resolve(sites, span.start))
            .filter(|site| starts.iter().any(|s| *s < site.decl_end))
            .copied();
        // J105-SCX (SCR M3): a shadowing local that starts as the TDZ mark is read through
        // `_js_tdz_read`, Node's ReferenceError while the mark is there (not in a loop, where a
        // closure binds the iteration's value when it is made).
        let py = self.local_base(name);
        if read
            && self.tdz_cells.contains(&py)
            && self
                .shadow_py
                .get(&py)
                .is_some_and(|(decl_end, _)| starts.iter().any(|s| s < decl_end))
            && early.map_or(self.loops.is_empty(), |site| !site.in_loop)
        {
            self.tdz_read = true;
            return;
        }
        if early.is_some() {
            self.refuse(
                span,
                "closure over a block-scoped binding whose name is declared again in this function",
            );
            return;
        }
        if !self.scope_redecl.get(at).is_some_and(|r| r.contains(name)) {
            return;
        }
        // J105-SC1: a shadowing declaration has a Python local of its own; the shared local,
        // once every other declaration of the name has its own, belongs to one declaration too.
        if let Some(sites) = self.scope_sites.get(at).and_then(|s| s.get(name))
            && let Some(site) = DeclSite::resolve(sites, span.start)
        {
            let own = |s: &DeclSite| {
                self.renamed_at
                    .get(&s.at)
                    .is_some_and(|py| self.shadow_py.contains_key(py))
            };
            if (own(site) || sites.iter().all(|o| o.at == site.at || own(o)))
                && starts.iter().all(|s| site.decl_end <= *s)
            {
                return;
            }
        }
        // J105-MA2: a block declaration with its own Python local (`rename_block_twins`) is read
        // by a closure as any local is, unless the closure is made before its declaration ends
        // (it might run in the TDZ, kept refused as J105-CP1 refuses it); the shared local, once
        // every twin outside a loop has its own, is too.
        if let Some((sites, alone)) = self.scope_twins.get(at).and_then(|t| t.get(name)) {
            let own = |site: &DeclSite| site.depth > 2 && site.block && !site.in_loop;
            match DeclSite::resolve(sites, span.start) {
                Some(site) if own(site) => {
                    if starts.iter().all(|s| site.decl_end <= *s) {
                        return;
                    }
                }
                Some(_) | None if *alone => return,
                _ => {}
            }
        }
        let site = self
            .scope_const
            .get(at)
            .and_then(|c| c.get(name))
            .and_then(|sites| DeclSite::resolve(sites, span.start).copied());
        let bindable = read
            && site.is_some_and(|site| {
                site.konst && !site.in_switch && starts.iter().all(|s| site.decl_end <= *s)
            });
        // J105-MA2: a name the block declarations of which may each get their own Python local
        // asks the next round for them (`rename_block_twins`); this round still refuses.
        if !bindable && let Some(ats) = self.twin_candidates.get(at).and_then(|c| c.get(name)) {
            self.observed.twins.extend(ats.iter().copied());
        }
        if !bindable {
            self.refuse(
                span,
                "closure over a block-scoped binding whose name is declared again in this function",
            );
            return;
        }
        let py = self.local_base(name);
        for frame in &mut self.def_frames {
            if at < frame.scope {
                frame.binds.insert(py.clone());
            }
        }
        for ((opened, caps), start) in self.lambda_caps.iter_mut().zip(&self.lambda_start) {
            if start.is_some() && at < *opened {
                caps.insert(py.clone());
            }
        }
    }

    pub(super) fn pop_scope(&mut self) {
        self.scopes.pop();
        if let Some(depth) = self.rename_depths.pop() {
            self.renames.truncate(depth);
        }
        self.scope_vars.pop();
        self.scope_twins.pop();
        self.twin_candidates.pop();
        self.scope_redecl.pop();
        self.scope_owner.pop();
        self.scope_const.pop();
        self.scope_sites.pop();
        self.scope_all_sites.pop();
    }

    /// J93-PF (#316 G5): a lambda's body is lowered next; `lambda_binds` closes it.
    ///
    /// mypyc 2.4.1 miscompiles a lambda that reads a variable a generator expression binds: inside
    /// `any(_js_and(done(u), lambda: reviewed(u)) for u in units)`, the compiled lambda raises
    /// `UnboundLocalError: local variable "u"` (every builtin that takes a generator, `any`, `all`,
    /// `sum`, `next`, `tuple`, `sorted`, `"".join`, ..., in the J93-PF probe; a list, set or dict
    /// comprehension and a `for` statement compile correctly). Such a lambda takes each of those
    /// variables as a trailing default, `lambda u=u: reviewed(u)`, so its body reads its own
    /// parameter, which mypyc compiles correctly. JS and Python answer the same: the lambda is
    /// called before its element is done (`lib.rs`, the `B023` note), so the value bound when it is
    /// made is the value the closure would read; its call is unchanged (a thunk is called with no
    /// argument, a callback's default follows its `*_`, so no argument a helper passes reaches it).
    /// The lines `pre` gained since `mark` (the `def`s an expression hoisted), moved to `indent`.
    pub(super) fn take_pre(&mut self, mark: usize, indent: usize) -> Vec<String> {
        let lines = self.pre.split_off(mark.min(self.pre.len()));
        let extra = pad(indent.saturating_sub(self.cur_indent));
        lines.into_iter().map(|l| format!("{extra}{l}")).collect()
    }

    pub(super) fn open_lambda(&mut self, start: u32) {
        self.lambda_caps.push((self.scopes.len(), BTreeSet::new()));
        self.lambda_start.push(Some(start));
    }

    /// J105-CP1: a lambda `_js_and` / `_js_or` / `_js_coalesce` calls at once, if at all, while
    /// the expression is evaluated: a name it reads is read where it stands, as a plain read is
    /// (`check_block_capture`).
    pub(super) fn open_thunk(&mut self) {
        self.lambda_caps.push((self.scopes.len(), BTreeSet::new()));
        self.lambda_start.push(None);
    }

    /// J93-PF: the defaults the lambda `open_lambda` opened binds: `["u=u"]`, or none.
    pub(super) fn lambda_binds(&mut self) -> Vec<String> {
        let (_, caps) = self
            .lambda_caps
            .pop()
            .expect("open_lambda before lambda_binds");
        self.lambda_start.pop();
        caps.into_iter().map(|py| format!("{py}={py}")).collect()
    }

    /// J87: the key a binding's facts are kept under, if it is a local or a module value `const`.
    pub(super) fn var_key(&self, name: &str) -> Option<Key> {
        if let Some(i) = self.scopes.iter().rposition(|s| s.contains(name)) {
            // J89-3: a binding the proven copy of a counted loop declares is its own key there.
            // J90-P3: or the enclosing copy that declares it, when copies nest.
            let ver = if i + 1 == self.scopes.len() {
                self.fast
                    .iter()
                    .chain(self.fast_outer.iter().rev())
                    .find(|fast| fast.declared.contains(name))
                    .map_or(0, |fast| fast.span)
            } else {
                0
            };
            // J105-SC1: a shadowing declaration's facts are its own (keyed by its local).
            let py = self.local_base(name);
            let name = if self.shadow_py.contains_key(&py) {
                py
            } else {
                name.to_string()
            };
            return Some(Key::Var {
                typed: self.typed,
                owner: self.scope_owner[i],
                name,
                ver,
            });
        }
        if self.module_consts.contains(name) {
            return Some(Key::Var {
                typed: false,
                owner: MODULE,
                name: name.to_string(),
                ver: 0,
            });
        }
        None
    }

    /// J105-LM5e: `var_key`, or the key `Assume::closure_writes` keeps a module-level `let` under.
    pub(super) fn write_key(&self, name: &str) -> Option<Key> {
        self.var_key(name).or_else(|| {
            self.module_lets.contains(name).then(|| Key::Var {
                typed: false,
                owner: MODULE,
                name: name.to_string(),
                ver: 0,
            })
        })
    }

    /// J105-LM7b: the binding a reference to `name` at `pos` reaches: `var_key`'s key and where the
    /// name of its declaration starts (0: a parameter, a `var` or a module-level name). Two sibling
    /// declarations of one name in a function share a `Key`, whose facts are the meet of both; a fact
    /// only one declaration proves and nothing meets (an entry that is only ever inserted) is kept
    /// under this.
    pub(super) fn binding_at(&self, name: &str, pos: u32) -> Option<Binding> {
        let key = self.var_key(name)?;
        Some((key, self.site_at(name, pos)))
    }

    /// Where the name of the `let` / `const` / class declaration a reference to `name` at `pos`
    /// reaches starts, or 0 (`binding_at`).
    pub(super) fn site_at(&self, name: &str, pos: u32) -> u32 {
        self.scopes
            .iter()
            .rposition(|s| s.contains(name))
            .and_then(|i| self.scope_all_sites.get(i)?.get(name))
            .and_then(|sites| DeclSite::resolve(sites, pos))
            .map_or(0, |site| site.at)
    }

    /// J87: what this round assumes for `key` (None: nothing yet, so anything), noting the read.
    pub(super) fn lookup(&mut self, key: &Key) -> Option<Fact> {
        self.observed.read.insert(key.clone());
        self.assume.facts.get(key).cloned()
    }

    /// J87: `name` is bound to `value` (a declaration, an assignment, a loop or parameter binding).
    /// A binding keeps the flags only: its array may be mutated after this point.
    pub(super) fn bind(&mut self, name: &str, fact: Fact) {
        if let Some(key) = self.var_key(name) {
            self.observed.observe(key, fact.shallow());
        }
    }

    /// J87: a parameter or declared local bound to `fact` (one binding per execution).
    pub(super) fn bind_decl(&mut self, name: &str, fact: Fact) {
        if let Some(key) = self.var_key(name) {
            self.observed.declared.insert(key);
        }
        self.bind(name, fact);
    }

    /// J87: the Python name of the UTF-16 view of `name`, when that binding's view is hoisted
    /// (`types::Assume::hoist`): computed once beside the binding and indexed inline.
    pub(super) fn units_of(&mut self, object: &Expression<'_>, proven_str: bool) -> Option<String> {
        if !proven_str {
            return None;
        }
        let Expression::Identifier(id) = strip_parens(object) else {
            return None;
        };
        if !self.is_scoped(id.name.as_str()) {
            return None;
        }
        let binding = self.binding_at(id.name.as_str(), id.span.start)?;
        if self.viewless.contains(&binding) {
            return None;
        }
        self.observed.unit_reads.insert(binding.0.clone());
        self.assume
            .hoist
            .contains(&binding)
            .then(|| units_name(&self.local_base(id.name.as_str())))
    }

    /// J87: `_jsu_<name> = _js_code_units(<name>)` after a binding whose view is hoisted.
    pub(super) fn hoist_line(
        &mut self,
        id: &BindingIdentifier<'_>,
        indent: usize,
        out: &mut Vec<String>,
    ) {
        let name = id.name.as_str();
        let Some(binding) = self.binding_at(name, id.span.start) else {
            return;
        };
        let hoisted = self.assume.hoist.contains(&binding);
        self.observed.views.insert(binding);
        if hoisted {
            out.push(format!(
                "{}{} = _js_code_units({})",
                pad(indent),
                units_name(&self.local_base(name)),
                self.local_py(name)
            ));
        }
    }

    /// J105-MOX (MOR M1, M2): in an ordered cycle (`ModuleCtx::ordered_cycle`) every function
    /// declaration is bound in the prelude, above the imports mark, and a cycle partner may run
    /// any of them (an export, or a value it was given) while the cycle evaluates: before this
    /// module's `let`, `const` and class bindings run, and before the imports at the mark bind
    /// their names (an import of a module outside the cycle too). Each such name a function may
    /// read, through every function it calls, is in the module's `_JS_TDZ_NAMES` table: Python's
    /// `NameError` there is Node's catchable `ReferenceError`, the JS name the importer's. A
    /// write is checked where it stands (`tdz_put`).
    fn ordered_tdz_names(&self, items: &[Vec<String>], fn_items: &[bool]) -> Vec<(String, String)> {
        if !self.ctx.ordered_cycle {
            return Vec::new();
        }
        let parts: Vec<ItemParts> = items.iter().map(|item| item_parts(item)).collect();
        let mut bodies: HashMap<&str, &str> = HashMap::new();
        for part in &parts {
            for (name, body) in &part.bodies {
                bodies.entry(name.as_str()).or_insert(body.as_str());
            }
        }
        let mut reach: BTreeSet<String> = BTreeSet::new();
        let mut todo: Vec<String> = Vec::new();
        for (k, item) in items.iter().enumerate() {
            if fn_items[k] {
                for name in item_binds(item) {
                    if let Some(body) = bodies.get(name.as_str()) {
                        todo.extend(identifiers(body));
                    }
                    // A default parameter's value runs at each call, in the body (`def f(v=_JS_UNDEFINED)`).
                }
            }
        }
        while let Some(name) = todo.pop() {
            if reach.insert(name.clone())
                && let Some(body) = bodies.get(name.as_str())
            {
                todo.extend(identifiers(body));
            }
        }
        let vars: HashSet<&str> = self.module_vars.iter().map(String::as_str).collect();
        let mut out: Vec<(String, String)> = Vec::new();
        let mut add = |py: &str, src: &str| {
            if reach.contains(py) && !out.iter().any(|(p, _)| p == py) {
                out.push((py.to_string(), src.to_string()));
            }
        };
        // The module's own `let` (not `var`: bound to `undefined` in the prelude), `const` and
        // class bindings.
        let mut lets: Vec<&String> = self
            .module_lets
            .iter()
            .filter(|n| !vars.contains(n.as_str()) && *n != "module$exports" && *n != "exports")
            .collect();
        lets.sort();
        for src in lets {
            if let Some(py) = self.globals.get(src.as_str()) {
                add(py, src);
            }
        }
        for (src, py) in &self.module_lexical_decls {
            if !is_py_builtin(py) {
                add(py, src);
            }
        }
        // The names the imports at the mark bind (a cycle partner's and any other module's).
        let mut imported: Vec<&String> = self
            .imports
            .values()
            .chain(self.late_imports.values())
            .flatten()
            .collect();
        imported.sort();
        imported.dedup();
        for py in imported {
            if let Some((src, _)) = self.globals.iter().filter(|(_, p)| *p == py).min() {
                add(py, src);
            }
        }
        out
    }

    /// J105-MOX (MOR M1): a write of the module-level `let` `name` from a function in an ordered
    /// cycle: a partner may run the function before the declaration does, where JS throws its
    /// ReferenceError after evaluating the value (PutValue) and Python would bind it silently.
    /// J105-MOX (owner ruling Q-MOR-1 (A)): whether the code at `at` runs in sloppy mode: a
    /// CommonJS module without `'use strict'` (`CjsInfo::sloppy`), outside every class body.
    pub(crate) fn sloppy_at(&self, at: u32) -> bool {
        self.ctx.esm.cjs.as_ref().is_some_and(|c| c.sloppy)
            && !self.strict_spans.iter().any(|&(s, e)| s <= at && at < e)
    }

    pub(super) fn tdz_put(
        &mut self,
        id: &IdentifierReference<'_>,
        right: &Expression<'_>,
        value: String,
    ) -> String {
        let name = id.name.as_str();
        // J105-LMX2: a local, written by a function that may run before its declaration.
        if let Some(check) = self.early_check(name, id.span.start) {
            return format!("[{value}, {check}][0]");
        }
        // A right side that always reads the binding itself raises there first (Node's TDZ
        // ReferenceError at the read, `_JS_TDZ_NAMES`): no check of the write (`count = count + 1`).
        let guarded = !reads_always(right, name)
            && self.ctx.ordered_cycle
            && (!self.def_globals.is_empty() || !self.global_writes.is_empty())
            && !self.is_scoped(name)
            && self.module_lets.contains(name)
            && !self.module_vars.iter().any(|v| v == name)
            && name != "module$exports"
            && name != "exports";
        if !guarded {
            return value;
        }
        let py = &self.globals[name];
        format!(
            "_js_tdz_put(globals(), {}, {}, {value})",
            py_str(py),
            py_str(name)
        )
    }

    /// J105-MS1: the module-level `let` bindings that module-time code may reach before
    /// their declaration runs (in their temporal dead zone): what an item standing before the
    /// declaration (or the declaration's own initializer) may read at module time, through every
    /// function it calls (`module_needs`, as J105-MA2 hoists by). A read of one there raises
    /// Python's `NameError` (the name is unbound), which `_js_catch` turns into Node's
    /// `ReferenceError` by the module's `_JS_TDZ_NAMES` table. A write there would bind it
    /// silently (JS throws): a binding some reachable function assigns (`global`) is refused.
    pub(super) fn tdz_names(
        &mut self,
        items: &[Vec<String>],
        fn_items: &[bool],
    ) -> Vec<(String, String)> {
        let mut out = self.ordered_tdz_names(items, fn_items);
        if self.module_decls.is_empty() && self.module_builtin_decls.is_empty() {
            return out;
        }
        let parts: Vec<ItemParts> = items.iter().map(|item| item_parts(item)).collect();
        let mut bodies: HashMap<&str, &str> = HashMap::new();
        for part in &parts {
            for (name, body) in &part.bodies {
                bodies.entry(name.as_str()).or_insert(body.as_str());
            }
        }
        let writes = |body: &str, py: &str| {
            body.lines().any(|l| {
                l.trim_start()
                    .strip_prefix("global ")
                    .is_some_and(|names| names.split(", ").any(|n| n == py))
            })
        };
        let mut needs: Vec<Option<BTreeSet<String>>> = vec![None; items.len()];
        let decls = std::mem::take(&mut self.module_decls);
        // J105-MSX (MSR B3): a `let` (in the table), then each `const` or class whose Python name
        // is a builtin (`Some`: only checked, not in the table).
        let builtin_decls = std::mem::take(&mut self.module_builtin_decls);
        let all = decls
            .iter()
            .map(|(src, at, line, span)| (src, None, at, line, span))
            .chain(
                builtin_decls
                    .iter()
                    .map(|(src, py, at, line, span)| (src, Some(py), at, line, span)),
            );
        for (src, builtin_py, at, line, span) in all {
            let py = match builtin_py {
                Some(py) => py.clone(),
                None => self.globals[src.as_str()].clone(),
            };
            let mut reached: BTreeSet<String> = BTreeSet::new();
            for k in 0..*at {
                let own = if fn_items[k] {
                    item_binds(&items[k])
                } else {
                    Vec::new()
                };
                let n = needs[k].get_or_insert_with(|| module_needs(&parts[k], &bodies, &own));
                reached.extend(n.iter().cloned());
            }
            // Its own item, up to the line that binds it, that line read from its value on.
            let mut head: Vec<String> = items[*at][..*line].to_vec();
            let bind = &items[*at][*line];
            // J105-FX1 row 7: a class line (`class ｌｅｎ(_JsObject):`) reads its bases, not its
            // own name; read whole, the name counted as a read before the declaration.
            head.push(
                bind.strip_prefix(&format!("{py} = "))
                    .or_else(|| bind.strip_prefix(&format!("class {py}")))
                    .unwrap_or(bind)
                    .to_string(),
            );
            reached.extend(module_needs(&item_parts(&head), &bodies, &[]));
            if !reached.contains(&py) {
                continue;
            }
            // J105-MSX (MSR B3): Python finds the builtin of that name, never a `NameError`.
            if is_py_builtin(&py) {
                let construct = format!(
                    "module-level binding {src} read before its declaration runs, whose Python name {py} is a Python builtin (the read would find the builtin, not Node's ReferenceError)"
                );
                self.refuse(*span, construct);
                continue;
            }
            if builtin_py.is_some() {
                continue;
            }
            let written = parts.iter().any(|p| writes(&p.now, &py))
                || reached
                    .iter()
                    .filter_map(|n| bodies.get(n.as_str()))
                    .any(|b| writes(b, &py));
            if written {
                let construct = format!(
                    "module-level binding {src} that a function may assign before its declaration runs"
                );
                self.refuse(*span, construct);
            }
            if !out.iter().any(|(p, _)| *p == py) {
                out.push((py, src.clone()));
            }
        }
        self.module_decls = decls;
        self.module_builtin_decls = builtin_decls;
        out
    }

    // ---------------------------------------------------------------- binding analysis

    pub(super) fn collect_block(
        &mut self,
        stmts: &[Statement<'_>],
        stack: &mut Vec<HashSet<String>>,
        all: &mut HashSet<String>,
    ) {
        let range = match (stmts.first(), stmts.last()) {
            (Some(first), Some(last)) => (first.span().start, last.span().end, false, true),
            _ => (0, 0, false, true),
        };
        self.collect_ranges.push(range);
        stack.push(HashSet::new());
        for s in stmts {
            self.collect_stmt(s, stack, all);
        }
        stack.pop();
        self.collect_ranges.pop();
    }

    fn collect_nested(
        &mut self,
        s: &Statement<'_>,
        stack: &mut Vec<HashSet<String>>,
        all: &mut HashSet<String>,
    ) {
        match s {
            Statement::BlockStatement(b) => self.collect_block(&b.body, stack, all),
            other => self.collect_block(std::slice::from_ref(other), stack, all),
        }
    }

    /// A for-of or for-in statement: its head's declaration in the loop's own block scope (J105-CF1:
    /// a `var` head is the function's binding, `declare_var`), then its body.
    fn collect_for_head(
        &mut self,
        left: &ForStatementLeft<'_>,
        span: Span,
        body: &Statement<'_>,
        stack: &mut Vec<HashSet<String>>,
        all: &mut HashSet<String>,
    ) {
        self.collect_loops += 1;
        self.collect_ranges
            .push((span.start, span.end, false, false));
        stack.push(HashSet::new());
        if let ForStatementLeft::VariableDeclaration(v) = left {
            if v.kind == VariableDeclarationKind::Var {
                for d in &v.declarations {
                    self.declare_var(&d.id, stack, all);
                }
            } else {
                self.collect_decl_end = v.span.end;
                self.collect_value = (v.span.end, body.span().start);
                for d in &v.declarations {
                    self.declare_pattern(
                        &d.id,
                        v.kind == VariableDeclarationKind::Const,
                        stack,
                        all,
                    );
                }
                self.collect_value = (0, 0);
            }
        }
        self.collect_nested(body, stack, all);
        stack.pop();
        self.collect_ranges.pop();
        self.collect_loops -= 1;
    }

    fn collect_stmt(
        &mut self,
        s: &Statement<'_>,
        stack: &mut Vec<HashSet<String>>,
        all: &mut HashSet<String>,
    ) {
        match s {
            Statement::VariableDeclaration(v) if v.kind == VariableDeclarationKind::Var => {
                for d in &v.declarations {
                    self.declare_var(&d.id, stack, all);
                }
            }
            Statement::VariableDeclaration(v) => {
                self.collect_decl_end = v.span.end;
                if !self.collect_module_stmt
                    && stack.len() >= 2
                    && let Some((_, c)) = local_class_binding(v)
                {
                    self.local_classes.insert(c.span.start);
                    self.note_local_class_methods(c);
                }
                for d in &v.declarations {
                    self.collect_value = value_range(d);
                    self.declare_pattern(
                        &d.id,
                        v.kind == VariableDeclarationKind::Const,
                        stack,
                        all,
                    );
                }
                self.collect_value = (0, 0);
            }
            Statement::BlockStatement(b) => self.collect_block(&b.body, stack, all),
            Statement::IfStatement(i) => {
                self.collect_nested(&i.consequent, stack, all);
                if let Some(alt) = &i.alternate {
                    self.collect_nested(alt, stack, all);
                }
            }
            Statement::WhileStatement(w) => {
                self.collect_loops += 1;
                self.collect_nested(&w.body, stack, all);
                self.collect_loops -= 1;
            }
            Statement::DoWhileStatement(w) => {
                self.collect_loops += 1;
                self.collect_nested(&w.body, stack, all);
                self.collect_loops -= 1;
            }
            Statement::ForStatement(f) => {
                self.collect_loops += 1;
                self.collect_ranges
                    .push((f.span.start, f.span.end, false, false));
                stack.push(HashSet::new());
                if let Some(ForStatementInit::VariableDeclaration(v)) = &f.init
                    && v.kind == VariableDeclarationKind::Var
                {
                    for d in &v.declarations {
                        self.declare_var(&d.id, stack, all);
                    }
                } else if let Some(ForStatementInit::VariableDeclaration(v)) = &f.init {
                    self.collect_decl_end = v.span.end;
                    for d in &v.declarations {
                        self.collect_value = value_range(d);
                        self.declare_pattern(
                            &d.id,
                            v.kind == VariableDeclarationKind::Const,
                            stack,
                            all,
                        );
                    }
                    self.collect_value = (0, 0);
                }
                self.collect_nested(&f.body, stack, all);
                stack.pop();
                self.collect_ranges.pop();
                self.collect_loops -= 1;
            }
            Statement::TryStatement(t) => {
                self.collect_block(&t.block.body, stack, all);
                if let Some(handler) = &t.handler {
                    if let Some(param) = &handler.param
                        && let BindingPattern::BindingIdentifier(id) = &param.pattern
                        && is_mapped_global(id.name.as_str())
                    {
                        self.collect_ranges.push((
                            handler.span.start,
                            handler.span.end,
                            false,
                            true,
                        ));
                        self.refuse_block_shadow(id.name.as_str(), id.span, false);
                        self.collect_ranges.pop();
                    }
                    // J105-SC1: the catch binding is a binding of the handler's scope, so a
                    // declaration of its name in a block inside shadows it (`rename_shadows`).
                    let depth = self.collect_catches.len();
                    if let Some(param) = &handler.param
                        && let BindingPattern::BindingIdentifier(id) = &param.pattern
                    {
                        self.collect_catches.push(id.name.to_string());
                    }
                    self.collect_block(&handler.body.body, stack, all);
                    self.collect_catches.truncate(depth);
                }
                if let Some(finalizer) = &t.finalizer {
                    self.collect_block(&finalizer.body, stack, all);
                }
            }
            // A switch body is one block scope, whatever case a declaration sits under.
            Statement::SwitchStatement(sw) => {
                self.collect_ranges
                    .push((sw.span.start, sw.span.end, true, false));
                stack.push(HashSet::new());
                for case in &sw.cases {
                    let saved = self
                        .collect_clause
                        .replace((case.span.start, case.span.end));
                    for s in &case.consequent {
                        self.collect_stmt(s, stack, all);
                    }
                    self.collect_clause = saved;
                }
                stack.pop();
                self.collect_ranges.pop();
            }
            Statement::LabeledStatement(l) => self.collect_nested(&l.body, stack, all),
            // J105-G1A (row 1): a class declared in a function body is a block-scoped binding of
            // it, as a `const` is (`local_class`).
            Statement::ClassDeclaration(c)
                if !self.collect_module_stmt && stack.len() >= 2 && !c.declare =>
            {
                if let Some(id) = &c.id {
                    self.local_classes.insert(c.span.start);
                    self.note_local_class_methods(c);
                    self.collect_decl_end = c.span.end;
                    self.collect_value = (0, 0);
                    self.declare_ident(id, true, stack, all);
                }
            }
            // J105-FM2 (FM1 spec 8.1): a function declaration at the top level of a function
            // body is a binding of the body, made before its first statement (`block`).
            Statement::FunctionDeclaration(f)
                if stack.len() == 2
                    && self.collect_loops == 0
                    && self.collect_ranges.len() == 1
                    && (nested_fn_ok(f)
                        || (self.ctx.promise_model
                            && f.r#async
                            && f.id.is_some()
                            && f.body.is_some()))
                    && nested_receiver_ok(&self.code_text(f.span)) =>
            {
                if let Some(id) = &f.id {
                    let name = id.name.to_string();
                    if stack.iter().any(|block| block.contains(&name))
                        || self.globals.contains_key(&name)
                        || self.esm_namespaces.contains(&name)
                        || is_mapped_global(&name)
                    {
                        return;
                    }
                    if self.default_reads(&name) {
                        // J105-G1F: made before the body's first statement, as a `var` is.
                        let start = self.collect_ranges.first().map_or(0, |r| r.0);
                        self.shadow_sites.push(ShadowSite {
                            name: name.clone(),
                            at: id.span.start,
                            start,
                            block: true,
                            decl_end: start,
                            module: false,
                            cell: false,
                            clause: None,
                        });
                        self.hoisted_fns.insert(f.span.start);
                        stack.last_mut().expect("a block is open").insert(name);
                        return;
                    }
                    self.claim_local(&name, id.span);
                    self.hoisted_fns.insert(f.span.start);
                    stack
                        .last_mut()
                        .expect("a block is open")
                        .insert(name.clone());
                    all.insert(name);
                }
            }
            Statement::ForOfStatement(f) => {
                self.collect_for_head(&f.left, f.span, &f.body, stack, all)
            }
            // J105-CF1: a for-in head binds as a for-of head does.
            Statement::ForInStatement(f) => {
                self.collect_for_head(&f.left, f.span, &f.body, stack, all)
            }
            _ => {}
        }
    }

    /// J105-MS1: a `var` is one binding of the whole function (Python's own local scoping): a
    /// local of the function's own level, declared once however often it is redeclared, bound to
    /// `undefined` at the body's start (`block`). In a module-level statement it is the module's
    /// `var` (`program` declared it). A `var` of a name a parameter or a block-scoped declaration
    /// of the function also binds is refused (one Python local cannot be both).
    fn declare_var(
        &mut self,
        pattern: &BindingPattern<'_>,
        stack: &mut [HashSet<String>],
        all: &mut HashSet<String>,
    ) {
        let BindingPattern::BindingIdentifier(id) = pattern else {
            self.refuse(pattern.span(), "destructuring var declaration");
            return;
        };
        let name = id.name.to_string();
        if self.collect_module_stmt || self.collect_var_names.contains(&name) {
            return;
        }
        if stack.iter().any(|block| block.contains(&name)) || self.decl_tally.contains_key(&name) {
            self.refuse(
                id.span,
                "var of a name a parameter or a block declaration binds",
            );
            return;
        }
        if is_mapped_global(&name) && self.refuse_block_shadow(&name, id.span, true) {
            return;
        }
        let module = self.globals.contains_key(&name) || self.esm_namespaces.contains(&name);
        // J105-G1F: or of a name a parameter default reads, which is not the body's.
        if module || self.default_reads(&name) {
            // J105-SCX (SCR m2): a function's `var` of a module-level name is its own local over
            // the whole body (hoisted: `undefined` from the body's start, no dead zone), the
            // module's entries masked meanwhile (`rename_shadows`, `enter_renames`).
            let body = self.collect_ranges.first().copied();
            match body {
                Some((start, _, false, true)) if !self.collect_module_stmt => {
                    self.shadow_sites.push(ShadowSite {
                        name: name.clone(),
                        at: id.span.start,
                        start,
                        block: true,
                        decl_end: start,
                        module,
                        cell: false,
                        clause: None,
                    });
                    self.collect_var_names.insert(name.clone());
                    self.collected_vars.push(name);
                }
                _ => {
                    self.refuse(id.span, "local binding that shadows a module-level name");
                }
            }
            return;
        }
        self.claim_local(&name, id.span);
        if let Some(level) = stack.get_mut(1) {
            level.insert(name.clone());
        }
        all.insert(name.clone());
        self.collect_var_names.insert(name.clone());
        self.collected_vars.push(name);
    }

    /// ADLC B3 (#27), F1: a block-scoped binding named like a mapped global (`is_mapped_global`).
    /// J105-NGX (NGR M1): a kept block binding of an `scoped-globals` name is refused if the Python
    /// function it is a local of (the body, nested functions included) names the global outside the scopes of
    /// its bindings of that name: one Python local per name per function, so that read would answer the
    /// binding instead of the global. Another function's read of the global is unaffected.
    pub(super) fn block_shadow_reads(&mut self, whole: Span) {
        if self.block_shadows.is_empty() {
            return;
        }
        let code = self.code_text(whole);
        let shadows = std::mem::take(&mut self.block_shadows);
        let mut seen = HashSet::new();
        for (name, _, function, decl) in &shadows {
            if !seen.insert((name.clone(), decl.start)) {
                continue;
            }
            let scopes: Vec<(u32, u32)> = shadows
                .iter()
                .filter(|(other, _, f, _)| other == name && f == function)
                .map(|(_, scope, _, _)| *scope)
                .collect();
            let outside = identifier_offsets(&code, name).into_iter().any(|at| {
                let at = whole.start + at as u32;
                function.0 <= at
                    && at < function.1
                    && !scopes.iter().any(|(start, end)| *start <= at && at < *end)
            });
            if outside {
                self.refuse(
                    *decl,
                    format!(
                        "local binding that shadows a global the module also reads (`{name}`): one Python local per name per function"
                    ),
                );
            }
        }
    }

    fn refuse_block_shadow(&mut self, name: &str, span: Span, var: bool) -> bool {
        // J105-NGX (NGR M1): a binding of a global J105-NG1 mapped is ordinary scoping, as it was before NG1: it
        // is kept, and refused only if the module also names the global outside every such binding's scope.
        if is_ng1_scoped_global(name) {
            // A `var` is the function's binding: its scope is the function's body (the first range).
            let range = if var {
                self.collect_ranges.first()
            } else {
                self.collect_ranges.last()
            };
            let scope = range.map_or((span.start, span.end), |r| (r.0, r.1));
            let function = self.collect_ranges.first().map_or(scope, |r| (r.0, r.1));
            self.block_shadows
                .push((name.to_string(), scope, function, span));
            return false;
        }
        self.refuse(
            span,
            format!(
                "block-scoped binding `{name}` shadows a global the compiler maps to a runtime helper (declare it at the function's own level or rename it)"
            ),
        );
        true
    }

    /// J105-SCX (SCR B1): `name`, declared at `at` in a block from `start` (the function body's
    /// level included) of a function made inside another, is a binding the enclosing function
    /// has too, and the function reads `name` outside this declaration's reach (before it is
    /// done, or outside its block): as Python makes a name assigned in a `def` local to the whole
    /// `def`, it is a shadowing declaration (`rename_shadows`) so those reads keep the enclosing
    /// binding, and a read in its dead zone is Node's ReferenceError (`shadow_tdz`).
    fn enclosing_shadow(&self, name: &str, at: Span, start: u32) -> bool {
        let Some(span) = self.collect_fn else {
            return false;
        };
        if !self.collect_outer.contains(name) {
            return false;
        }
        let (_, end, _, _) = self
            .collect_ranges
            .last()
            .copied()
            .unwrap_or((start, span.end, false, false));
        let decl_end = self.collect_decl_end.max(at.end);
        let text = &self.src[span.start as usize..span.end as usize];
        ident_refs(text, name).into_iter().any(|offset| {
            let pos = span.start + offset as u32;
            pos != at.start && (pos < decl_end || pos >= end)
        })
    }

    pub(super) fn declare_pattern(
        &mut self,
        pattern: &BindingPattern<'_>,
        konst: bool,
        stack: &mut [HashSet<String>],
        all: &mut HashSet<String>,
    ) {
        match pattern {
            BindingPattern::BindingIdentifier(id) => self.declare_ident(id, konst, stack, all),
            BindingPattern::ArrayPattern(a) => {
                for element in a.elements.iter().flatten() {
                    self.declare_pattern(element, konst, stack, all);
                }
                // J105-SC1: `...rest` is a binding of the pattern.
                if let Some(rest) = &a.rest {
                    self.declare_pattern(&rest.argument, konst, stack, all);
                }
            }
            BindingPattern::ObjectPattern(o) => {
                for property in &o.properties {
                    self.declare_pattern(&property.value, konst, stack, all);
                }
                // ADLC B3 (#27), R2.12: `...rest` is a binding of the pattern.
                if let Some(rest) = &o.rest {
                    self.declare_pattern(&rest.argument, konst, stack, all);
                }
            }
            // ADLC B3 (#27): `{ k = d }` declares `k` (a default anywhere else is refused where the
            // declaration is lowered).
            BindingPattern::AssignmentPattern(a) => {
                self.declare_pattern(&a.left, konst, stack, all)
            }
        }
    }

    /// One name `declare_pattern` declares (J105-G1A: a function-local class's name too).
    fn declare_ident(
        &mut self,
        id: &BindingIdentifier<'_>,
        konst: bool,
        stack: &mut [HashSet<String>],
        all: &mut HashSet<String>,
    ) {
        let name = id.name.to_string();
        // ADLC B3 (#27), F1: the parameters and the body's own level are `stack[..2]`.
        if stack.len() > 2
            && is_mapped_global(&name)
            && self.refuse_block_shadow(&name, id.span, false)
        {
            return;
        }
        let (start, _, in_switch, block) =
            self.collect_ranges
                .last()
                .copied()
                .unwrap_or((0, u32::MAX, false, false));
        let own = stack.iter().any(|b| b.contains(&name)) || self.collect_catches.contains(&name);
        // J105-SCX (SCR B1): over an enclosing function's binding; like a module-level
        // name's, the local is in scope only over its block (`enter_renames`).
        // J105-G1F: so is one a parameter default reads: it reads the enclosing binding.
        let enclosing =
            !own && (self.default_reads(&name) || self.enclosing_shadow(&name, id.span, start));
        let outer = own || enclosing;
        let module =
            !outer && (self.globals.contains_key(&name) || self.esm_namespaces.contains(&name));
        // J105-SC1: a binding of its own (`rename_shadows`), except in module-level code
        // (J105-SCX, SCR M3: a `switch` body's too, its clauses' reads checked).
        if outer || module {
            if self.collect_module_stmt || stack.len() < 2 {
                let what = if outer {
                    "shadowed binding"
                } else {
                    "local binding that shadows a module-level name"
                };
                self.refuse(id.span, what);
                return;
            }
            let before = self
                .src
                .get(start as usize..id.span.start as usize)
                .unwrap_or("");
            let cell = in_switch
                || (before.contains("=>") || before.contains("function"))
                    && reads_ident(before, &name);
            self.shadow_sites.push(ShadowSite {
                name: name.clone(),
                at: id.span.start,
                start,
                block,
                decl_end: self.collect_decl_end,
                module,
                cell,
                clause: in_switch.then_some(self.collect_clause).flatten(),
            });
        } else {
            self.claim_local(&name, id.span);
        }
        let tally = self.decl_tally.entry(name.clone()).or_default();
        tally.0 += 1;
        tally.1 |= stack.len() > 2 && self.collect_loops == 0;
        let (start, end, in_switch, block) =
            self.collect_ranges
                .last()
                .copied()
                .unwrap_or((0, u32::MAX, false, false));
        self.decl_sites
            .entry(name.clone())
            .or_default()
            .push(DeclSite {
                start,
                end,
                depth: stack.len(),
                konst,
                decl_end: self.collect_decl_end,
                in_switch,
                block,
                in_loop: self.collect_loops > 0,
                at: id.span.start,
                value: self.collect_value,
            });
        stack
            .last_mut()
            .expect("a block is open")
            .insert(name.clone());
        // J105-SC1: a local of a module-level name is in scope only over its block
        // (`enter_renames`); elsewhere in the function the name is the module's.
        if !module && !enclosing {
            all.insert(name);
        }
    }

    pub(super) fn resolve(&mut self, name: &str, span: Span) -> Py {
        // J105-FM2b (FM1 spec 5.5): `arguments` is read only in the five forms
        // (`arguments_form`), never as a value of its own.
        if name == "arguments" && !self.is_scoped(name) && !self.globals.contains_key(name) {
            // J105-PM1 (object model 6.8): any other use is the arguments object itself, an
            // unmapped array-like built from the function's `*_js_args`.
            if self.arguments_fn {
                // J105-G1X (G1R B2): the object is made when the call starts; a mapped one would
                // follow a later parameter write, which it would not.
                if self.arguments_mapped.is_some() {
                    return self.refuse(
                        span,
                        "the arguments object of a sloppy function that assigns a parameter (mapped arguments)",
                    );
                }
                self.arguments_value = true;
                return Py::atom("_js_argobj");
            }
            return self.refuse(span, "arguments read as a value");
        }
        let peeked = std::mem::take(&mut self.peek_read);
        let seal = self.seal.take();
        // J87-3: what a `catch` binding holds may be a Python exception (an adapter's OSError),
        // whose properties JS would read differently; only rethrowing it is accepted.
        // J88-2: read as a value, it is what was caught; the runtime answers only what JS would
        // read of it (`_js_get`: an fs error's `code`, a JS Error's own properties) and refuses
        // the rest.
        // J105-FM2 (FM1 spec 8.3): a named function expression's own name, read in its body.
        if let Some(py) = self.self_name(name) {
            if self.catch_params.iter().any(|(n, _)| n == name) {
                return self.refuse(span, "function expression");
            }
            return Py {
                pure: true,
                ..Py::atom(py)
            };
        }
        if let Some(index) = self.catch_param(name) {
            for frame in &mut self.def_frames {
                if index < frame.catches {
                    frame.catch_read = true;
                }
            }
            self.kept_loop |= self.kept_open.is_some();
            return Py::atom(self.catch_params[index].1.clone());
        }
        if let Some(at) = self.scope_of(name, span.start) {
            for frame in &mut self.def_frames {
                if at < frame.scope {
                    frame.reads.insert(name.to_string());
                }
            }
            if self.kept_open.is_some_and(|open| at < open)
                && (self.scope_all_sites.get(at))
                    .and_then(|sites| sites.get(name))
                    .is_some_and(|sites| sites.iter().any(|site| site.in_loop))
            {
                self.kept_loop = true;
                self.kept_names.insert(name.to_string());
            }
            // J105-SC1: a shadowing binding read in its TDZ. J105-LMX1: any other.
            if self.shadow_tdz(name, at, span)
                || self.dead_local(name, at, span.start)
                || self.dead_param(name, at, span.start)
            {
                return Py::atom(format!("_js_tdz({})", py_str(name)));
            }
            // J105-SCX (SCR M3): a read in another clause of the `switch` whose body declares it.
            if self.other_clause(name, span) {
                let py = self.local_py(name);
                return Py::atom(format!("_js_tdz_read({py}, {})", py_str(name)));
            }
            self.tdz_read = false;
            self.check_block_capture(name, at, span, true);
            if std::mem::take(&mut self.tdz_read) || self.early_read(name, at, span.start) {
                let py = self.local_py(name);
                return Py::atom(format!("_js_tdz_read({py}, {})", py_str(name)));
            }
            // J93-PF: a generator expression's variable read inside a lambda made in it.
            if self.genexp_scopes.contains(&at) {
                let py = self.local_py(name);
                for (opened, caps) in &mut self.lambda_caps {
                    if *opened > at {
                        caps.insert(py.clone());
                    }
                }
            }
            self.seal_read(name, seal);
            // J89-3: a Float64Array is only indexed, written by index and measured; any other
            // read would hand its list of floats to code that takes it for a plain array.
            if self
                .binding_at(name, span.start)
                .is_some_and(|b| self.typed_arrays.contains(&b))
            {
                return self.refuse(
                    span,
                    "a Float64Array used as a value (only t[i], t[i] = v and t.length are accepted)",
                );
            }
            // J87: a `const` read anywhere its value can escape keeps no array contents.
            if !peeked
                && let Some(key) = self.var_key(name)
                && self.consts.contains(&key)
            {
                self.observed.escaped_locals.insert(key);
            }
            let read = Py {
                pure: true,
                ..Py::atom(self.local_py(name))
            };
            return self.with_binding_facts(name, read);
        }
        if let Some((module, export)) = self.node_imports.get(name).cloned() {
            return self.node_import_value(&module, &export, span);
        }
        if self.globals.contains_key(name) {
            self.note_early_read(name, span.start);
            return self.global_read(name, span, true);
        }
        // J86: `undefined` and the two non-finite number globals. J105-LM1 (M02): their rows.
        if let Some(py) = self.constant_global(name, span) {
            return py;
        }
        // J105-SY1 (row 1): a name only an ambient (`declare`) namespace binds: nothing exists at
        // run time, so the read is Node's ReferenceError.
        if self.ambient.contains(name) && !self.classes.contains_key(name) {
            return Py::atom(format!("_js_not_defined({})", py_str(name)));
        }
        // J105-MO1 (C01): `module`, `exports` or `require` read in an ES module, which has none:
        // Node's ReferenceError, thrown where the read stands.
        if self.free_cjs_global(name, span.start) {
            return Py::atom(format!("_js_not_defined({})", py_str(name)));
        }
        // J105-MOX (MOR m2): a require the resolver refuses with Node's reason says so.
        if name == "require"
            && let Some(why) = self
                .ctx
                .esm
                .cjs
                .as_ref()
                .and_then(|c| c.unresolved.get(&span.start))
        {
            let construct = format!("global require ({why})");
            return self.refuse(span, construct);
        }
        // J105-AS2 (async-model.md 4): in package mode the timers and `queueMicrotask` are the
        // loop's (`_async`); a compile with a host file keeps refusing them (G6).
        if self.ctx.promise_model
            && let Some(py) = pm_timer_global(name)
        {
            self.pm_used = true;
            return Py::atom(py);
        }
        // J105-NGX (M1, after SC's scoping): a read of an NG1 global outside the block that binds its name is the
        // one refusal `block_shadow_reads` makes at the end of the module (C09, the cause); no second line here.
        if is_ng1_scoped_global(name) && self.block_shadows.iter().any(|shadow| shadow.0 == name) {
            return Py::atom(name);
        }
        let construct = format!("global {name}");
        self.refuse(span, construct)
    }

    /// J105-SCX (MOR f13, f02): the innermost function scope whose binding of `name` a
    /// reference at `pos` reaches. A name the function binds only by block declarations (none of
    /// them shadowing one, which keeps the other binding in reach) is out of its reach outside
    /// those blocks: there it is an enclosing function's, the module's or an undeclared global.
    pub(super) fn scope_of(&self, name: &str, pos: u32) -> Option<usize> {
        (0..self.scopes.len())
            .rev()
            .find(|&at| self.scopes[at].contains(name) && !self.out_of_reach(name, at, pos))
    }

    fn out_of_reach(&self, name: &str, at: usize, pos: u32) -> bool {
        let Some(sites) = self.scope_all_sites.get(at).and_then(|s| s.get(name)) else {
            return false;
        };
        if self
            .scope_vars
            .get(at)
            .is_some_and(|v| v.iter().any(|n| n == name))
        {
            return false;
        }
        let shadow = |site: &DeclSite| {
            self.renamed_at
                .get(&site.at)
                .is_some_and(|py| self.shadow_py.contains_key(py))
        };
        !sites.is_empty()
            && sites.iter().all(|site| site.depth > 2 && !shadow(site))
            && DeclSite::resolve(sites, pos).is_none()
    }

    pub(super) fn is_scoped(&self, name: &str) -> bool {
        self.scopes.iter().any(|scope| scope.contains(name))
    }

    pub(super) fn is_local(&self, name: &str) -> bool {
        self.scopes.iter().any(|scope| scope.contains(name)) || self.globals.contains_key(name)
    }

    /// J105-FM2b (FM1 spec 8.1, probe p48): a hoisted function declaration `f` used (named) by a
    /// statement of its body before a `const` / `let` / `class` of the body it names is declared:
    /// JS reads that binding in its temporal dead zone if the call runs then (a catchable
    /// `ReferenceError`), Python an unbound free variable (a `NameError` no `catch` sees), so it is
    /// refused where it is first named. The scan is by text (a property of the same name counts):
    /// a refusal, never a different answer.
    pub(super) fn tdz_hazard(&mut self, stmts: &[Statement<'_>], f: &Function<'_>) {
        let Some(id) = &f.id else {
            return;
        };
        let text = self.code_text(f.span);
        // J105-PM2: a mention inside another hoisted declaration of the body is a use only once
        // that declaration is used, so the names that stand for `f` are `f` and every hoisted
        // declaration that names one of them (`function Inner() { ... Outer ... }`).
        let mut names = vec![id.name.to_string()];
        loop {
            let before = names.len();
            for s in stmts {
                if let Statement::FunctionDeclaration(g) = s
                    && g.span != f.span
                    && self.hoisted_fns.contains(&g.span.start)
                    && let Some(gid) = &g.id
                    && !names.iter().any(|n| n == gid.name.as_str())
                {
                    let gtext = self.code_text(g.span);
                    if names.iter().any(|n| word_count(&gtext, n) > 0) {
                        names.push(gid.name.to_string());
                    }
                }
            }
            if names.len() == before {
                break;
            }
        }
        let mut first_use = None;
        for (i, s) in stmts.iter().enumerate() {
            if matches!(s, Statement::FunctionDeclaration(g) if g.span == f.span) {
                continue;
            }
            if matches!(s, Statement::FunctionDeclaration(g) if self.hoisted_fns.contains(&g.span.start))
            {
                continue;
            }
            // `F.prototype = v` / `F.k = v` writes a property of the function and calls nothing.
            if let Statement::ExpressionStatement(e) = s
                && let Expression::AssignmentExpression(a) = &e.expression
                && let AssignmentTarget::StaticMemberExpression(m) = &a.left
                && matches!(strip(&m.object), Expression::Identifier(o) if names.iter().any(|n| n == o.name.as_str()))
            {
                let rtext = self.code_text(a.right.span());
                if !names.iter().any(|n| word_count(&rtext, n) > 0) {
                    continue;
                }
            }
            let stext = self.code_text(s.span());
            if first_use.is_none() && names.iter().any(|n| word_count(&stext, n) > 0) {
                first_use = Some((i, s.span()));
            }
            let Some((at, span)) = first_use else {
                continue;
            };
            let late: Vec<String> = match s {
                Statement::VariableDeclaration(v)
                    if i >= at && v.kind != VariableDeclarationKind::Var =>
                {
                    let mut names = Vec::new();
                    for d in &v.declarations {
                        binding_names(&d.id, &mut names);
                    }
                    names
                }
                Statement::ClassDeclaration(c) if i >= at => {
                    c.id.iter().map(|c| c.name.to_string()).collect()
                }
                _ => Vec::new(),
            };
            if let Some(name) = late.iter().find(|n| word_count(&text, n) > 0) {
                let construct = format!(
                    "function declaration used before a binding it reads is initialized ({name})"
                );
                self.refuse(span, construct);
                return;
            }
        }
    }

    /// J105-SC1: take `name` out of every scope that binds it and, if it is a module-level name,
    /// out of the module tables (`mask_module`), with the renames in force for it, until
    /// `unhide_name`.
    pub(super) fn hide_name(&mut self, name: &str) -> Hidden {
        let scopes: Vec<usize> = self
            .scopes
            .iter_mut()
            .enumerate()
            .filter_map(|(i, scope)| scope.remove(name).then_some(i))
            .collect();
        let mask = self
            .globals
            .contains_key(name)
            .then(|| self.mask_module(name));
        let renames: Vec<(usize, (String, String))> = self
            .renames
            .iter()
            .enumerate()
            .filter(|(_, (n, _))| n == name)
            .map(|(i, entry)| (i, entry.clone()))
            .collect();
        self.renames.retain(|(n, _)| n != name);
        Hidden {
            name: name.to_string(),
            scopes,
            mask,
            renames,
        }
    }

    pub(super) fn unhide_name(&mut self, hidden: Hidden) {
        if let Some(mask) = hidden.mask {
            self.unmask_module(mask);
        }
        for i in hidden.scopes {
            self.scopes[i].insert(hidden.name.clone());
        }
        // In ascending order of index: each goes back where it stood, as the entries pushed while
        // it was hidden are gone (their blocks have ended).
        for (i, entry) in hidden.renames {
            let at = i.min(self.renames.len());
            self.renames.insert(at, entry);
        }
    }
}

// -------------------------------------------------------------------- helpers

/// J87: the Python name of the hoisted UTF-16 view of local `name` (its Python spelling, J105-MA2:
/// a block twin's own local has its own view). `_jsu_` is neither a runtime name, which all
/// start `_js_`, `_Js` or `_JS_`, nor a source one, which may not start `_js`.
/// J105-MA2: where each name a binding pattern declares starts, and the name.
pub(super) fn binding_ids(p: &BindingPattern<'_>, out: &mut Vec<(u32, String)>) {
    match p {
        BindingPattern::BindingIdentifier(id) => out.push((id.span.start, id.name.to_string())),
        BindingPattern::ArrayPattern(a) => {
            for element in a.elements.iter().flatten() {
                binding_ids(element, out);
            }
            if let Some(rest) = &a.rest {
                binding_ids(&rest.argument, out);
            }
        }
        BindingPattern::ObjectPattern(o) => {
            for property in &o.properties {
                binding_ids(&property.value, out);
            }
            if let Some(rest) = &o.rest {
                binding_ids(&rest.argument, out);
            }
        }
        BindingPattern::AssignmentPattern(a) => binding_ids(&a.left, out),
    }
}

fn units_name(name: &str) -> String {
    format!("_jsu_{name}")
}

/// ADLC B3 (#27), R2.9: every name `let` / `const` (or a `catch` parameter) declares inside the
/// loop statement `s`, nested blocks and loops included, function bodies not (they are their own).
/// J105-MA2 (CPR F1): one entry per declaration, with the block it is scoped to, so a read or a
/// write is checked against the declaration it reaches in JS (`LoopDecl::resolve`).
pub(super) fn loop_decls(s: &Statement<'_>, out: &mut HashMap<String, Vec<LoopDecl>>) {
    let span = s.span();
    loop_decls_in(s, (span.start, span.end), 0, out);
}

fn loop_decls_in(
    s: &Statement<'_>,
    scope: (u32, u32),
    depth: usize,
    out: &mut HashMap<String, Vec<LoopDecl>>,
) {
    fn pattern(p: &BindingPattern<'_>, decl: &LoopDecl, out: &mut HashMap<String, Vec<LoopDecl>>) {
        match p {
            BindingPattern::BindingIdentifier(id) => {
                out.entry(id.name.to_string())
                    .or_default()
                    .push(decl.clone());
            }
            BindingPattern::ArrayPattern(a) => {
                for element in a.elements.iter().flatten() {
                    pattern(element, decl, out);
                }
                if let Some(rest) = &a.rest {
                    pattern(&rest.argument, decl, out);
                }
            }
            BindingPattern::ObjectPattern(o) => {
                for property in &o.properties {
                    pattern(&property.value, decl, out);
                }
                if let Some(rest) = &o.rest {
                    pattern(&rest.argument, decl, out);
                }
            }
            BindingPattern::AssignmentPattern(a) => pattern(&a.left, decl, out),
        }
    }
    let declaration = |v: &VariableDeclaration<'_>,
                       head: bool,
                       scope: (u32, u32),
                       depth: usize,
                       out: &mut HashMap<String, Vec<LoopDecl>>| {
        // J105-MS1: a `var` is the function's one binding, shared by every iteration (as the
        // Python local is): no per-iteration binding a closure must copy.
        if v.kind == VariableDeclarationKind::Var {
            return;
        }
        let decl = LoopDecl {
            is_const: v.kind == VariableDeclarationKind::Const,
            end: v.span.end,
            head,
            start: scope.0,
            scope_end: scope.1,
            depth,
        };
        for d in &v.declarations {
            pattern(&d.id, &decl, out);
        }
    };
    let span_of = |span: Span| (span.start, span.end);
    match s {
        Statement::VariableDeclaration(v) => declaration(v, false, scope, depth, out),
        // J105-G1X (G1R B1): a class declaration binds its name as a block's `const` does, one
        // binding per iteration (a closure of the loop that names the class binds it).
        Statement::ClassDeclaration(c) => {
            if let Some(id) = &c.id {
                let decl = LoopDecl {
                    is_const: true,
                    end: c.span.end,
                    head: false,
                    start: scope.0,
                    scope_end: scope.1,
                    depth,
                };
                out.entry(id.name.to_string()).or_default().push(decl);
            }
        }
        Statement::BlockStatement(b) => {
            for s in &b.body {
                loop_decls_in(s, span_of(b.span), depth + 1, out);
            }
        }
        Statement::IfStatement(i) => {
            loop_decls_in(&i.consequent, scope, depth, out);
            if let Some(alt) = &i.alternate {
                loop_decls_in(alt, scope, depth, out);
            }
        }
        Statement::WhileStatement(w) => loop_decls_in(&w.body, scope, depth, out),
        Statement::DoWhileStatement(w) => loop_decls_in(&w.body, scope, depth, out),
        Statement::ForStatement(f) => {
            if let Some(ForStatementInit::VariableDeclaration(v)) = &f.init {
                declaration(v, true, span_of(f.span), depth + 1, out);
            }
            loop_decls_in(&f.body, span_of(f.span), depth + 1, out);
        }
        Statement::ForOfStatement(f) => {
            if let ForStatementLeft::VariableDeclaration(v) = &f.left {
                declaration(v, false, span_of(f.span), depth + 1, out);
            }
            loop_decls_in(&f.body, span_of(f.span), depth + 1, out);
        }
        // J105-CF1: a for-in head declares as a for-of head does.
        Statement::ForInStatement(f) => {
            if let ForStatementLeft::VariableDeclaration(v) = &f.left {
                declaration(v, false, span_of(f.span), depth + 1, out);
            }
            loop_decls_in(&f.body, span_of(f.span), depth + 1, out);
        }
        Statement::TryStatement(t) => {
            for s in &t.block.body {
                loop_decls_in(s, span_of(t.block.span), depth + 1, out);
            }
            if let Some(handler) = &t.handler {
                if let Some(param) = &handler.param {
                    let decl = LoopDecl {
                        is_const: false,
                        end: handler.body.span.start,
                        head: false,
                        start: handler.span.start,
                        scope_end: handler.span.end,
                        depth: depth + 1,
                    };
                    pattern(&param.pattern, &decl, out);
                }
                for s in &handler.body.body {
                    loop_decls_in(s, span_of(handler.body.span), depth + 2, out);
                }
            }
            if let Some(finalizer) = &t.finalizer {
                for s in &finalizer.body {
                    loop_decls_in(s, span_of(finalizer.span), depth + 1, out);
                }
            }
        }
        Statement::SwitchStatement(sw) => {
            for case in &sw.cases {
                for s in &case.consequent {
                    loop_decls_in(s, span_of(sw.span), depth + 1, out);
                }
            }
        }
        Statement::LabeledStatement(l) => loop_decls_in(&l.body, scope, depth, out),
        _ => {}
    }
}

/// J105-MS1: the names the `var` declarations of `s` bind outside any function in it (a C-style
/// `for` head's, a block's, a branch's, a loop body's, a `try`'s, a `switch` case's).
pub(super) fn statement_vars<'b, 'a>(
    s: &'b Statement<'a>,
    out: &mut Vec<&'b BindingIdentifier<'a>>,
) {
    let decl = |v: &'b VariableDeclaration<'a>, out: &mut Vec<&'b BindingIdentifier<'a>>| {
        if v.kind == VariableDeclarationKind::Var {
            for d in &v.declarations {
                if let BindingPattern::BindingIdentifier(id) = &d.id {
                    out.push(id);
                }
            }
        }
    };
    match s {
        Statement::VariableDeclaration(v) => decl(v, out),
        Statement::BlockStatement(b) => b.body.iter().for_each(|s| statement_vars(s, out)),
        Statement::IfStatement(i) => {
            statement_vars(&i.consequent, out);
            if let Some(alt) = &i.alternate {
                statement_vars(alt, out);
            }
        }
        Statement::WhileStatement(w) => statement_vars(&w.body, out),
        Statement::DoWhileStatement(w) => statement_vars(&w.body, out),
        Statement::ForStatement(f) => {
            if let Some(ForStatementInit::VariableDeclaration(v)) = &f.init {
                decl(v, out);
            }
            statement_vars(&f.body, out);
        }
        // J105-CF1: a `var` head of a for-of or a for-in is the function's binding too.
        Statement::ForOfStatement(f) => {
            if let ForStatementLeft::VariableDeclaration(v) = &f.left {
                decl(v, out);
            }
            statement_vars(&f.body, out);
        }
        Statement::ForInStatement(f) => {
            if let ForStatementLeft::VariableDeclaration(v) = &f.left {
                decl(v, out);
            }
            statement_vars(&f.body, out);
        }
        Statement::TryStatement(t) => {
            t.block.body.iter().for_each(|s| statement_vars(s, out));
            if let Some(h) = &t.handler {
                h.body.body.iter().for_each(|s| statement_vars(s, out));
            }
            if let Some(fin) = &t.finalizer {
                fin.body.iter().for_each(|s| statement_vars(s, out));
            }
        }
        Statement::SwitchStatement(sw) => {
            for case in &sw.cases {
                case.consequent.iter().for_each(|s| statement_vars(s, out));
            }
        }
        Statement::LabeledStatement(l) => statement_vars(&l.body, out),
        _ => {}
    }
}

/// ADLC B3 (#27), R2.13: every name a binding pattern binds.
/// The source range of a declarator's value (`DeclSite::value`).
fn value_range(d: &VariableDeclarator<'_>) -> (u32, u32) {
    d.init
        .as_ref()
        .map_or((0, 0), |init| (init.span().start, init.span().end))
}

pub(super) fn binding_names(pattern: &BindingPattern<'_>, out: &mut Vec<String>) {
    match pattern {
        BindingPattern::BindingIdentifier(id) => out.push(id.name.to_string()),
        BindingPattern::AssignmentPattern(a) => binding_names(&a.left, out),
        BindingPattern::ArrayPattern(a) => {
            for element in a.elements.iter().flatten() {
                binding_names(element, out);
            }
            if let Some(rest) = &a.rest {
                binding_names(&rest.argument, out);
            }
        }
        BindingPattern::ObjectPattern(o) => {
            for property in &o.properties {
                binding_names(&property.value, out);
            }
            if let Some(rest) = &o.rest {
                binding_names(&rest.argument, out);
            }
        }
    }
}

/// J105-SCX (SCR M4): the Python target a write to `name` in its dead zone takes: reading or
/// storing it raises Node's ReferenceError (`_JsTdzRef`).
pub(super) fn tdz_target(name: &str) -> String {
    format!("_JS_TDZ[{}]", py_str(name))
}

/// J105-MOX (MOR M1): whether evaluating `e` always reads the binding `name` (outside any function
/// it holds, whatever the values: a branch of `?:`, the right of `&&` / `||` / `??` and an optional
/// chain's tail are not always evaluated).
fn reads_always(e: &Expression<'_>, name: &str) -> bool {
    match strip(e) {
        Expression::Identifier(id) => id.name == name,
        Expression::BinaryExpression(b) => {
            reads_always(&b.left, name) || reads_always(&b.right, name)
        }
        Expression::LogicalExpression(l) => reads_always(&l.left, name),
        Expression::ConditionalExpression(c) => reads_always(&c.test, name),
        Expression::UnaryExpression(u) => {
            u.operator != UnaryOperator::Typeof && reads_always(&u.argument, name)
        }
        Expression::StaticMemberExpression(m) => !m.optional && reads_always(&m.object, name),
        Expression::ComputedMemberExpression(m) => {
            !m.optional && (reads_always(&m.object, name) || reads_always(&m.expression, name))
        }
        Expression::CallExpression(c) => {
            !c.optional
                && !has_optional(&c.callee)
                && (reads_always(&c.callee, name)
                    || c.arguments
                        .iter()
                        .any(|a| a.as_expression().is_some_and(|a| reads_always(a, name))))
        }
        Expression::TemplateLiteral(t) => t.expressions.iter().any(|x| reads_always(x, name)),
        _ => false,
    }
}
