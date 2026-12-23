//! type facts glue: assumptions, narrowings, declared types, the facts of builtin answers (split out of `src/lower.rs` by J105-LS; no logic changed).

use super::*;

/// J91-3 (#341): what `x.push(...)`, `x.set(k, v)` or `x.add(v)` (`args` lowered) proves `x` holds
/// once it ran: `x` is what the method needs (a list, a Map), still `own` as far as this use goes,
/// holding the shallow facts of what was put in (a spread puts in anything). A Map's key drops `f64`
/// (`-0` is stored as `0`) and a Set keeps only `str` (a `str` item is itself; a number's tag may
/// not be). None: any other method.
pub(super) fn fill_fact(method: &str, args: &[Py], spread: bool) -> Option<Fact> {
    // An optimistic argument (`Py::top`) puts in "anything" for now: its `fact()` is `Fact::top`,
    // the identity of the meet, as every optimistic value is until a later round knows it.
    match method {
        "push" => {
            let elem = if spread || args.is_empty() {
                None
            } else {
                let mut facts = args.iter().map(|a| a.fact().shallow());
                let first = facts.next()?;
                Some(Box::new(facts.fold(first, |acc, f| acc.meet(&f))))
            };
            Some(Fact {
                list: true,
                own: true,
                elem,
                ..Fact::default()
            })
        }
        "set" => {
            let elem = match args {
                [k, v] if !spread => {
                    let key = if k.top {
                        Fact::top()
                    } else {
                        Fact {
                            f64: false,
                            ..k.fact().shallow()
                        }
                    };
                    Some(Box::new(Fact {
                        list: true,
                        tuple: Some(vec![key, v.fact().shallow()]),
                        ..Fact::default()
                    }))
                }
                _ => None,
            };
            Some(Fact {
                map: true,
                own: true,
                elem,
                ..Fact::default()
            })
        }
        "add" => {
            let elem = match args {
                [v] if !spread && v.top => Some(Box::new(Fact::top())),
                [v] if !spread && v.is_str => Some(Box::new(Fact::str_())),
                _ => None,
            };
            Some(Fact {
                own: true,
                elem,
                ..Fact::default()
            })
        }
        _ => None,
    }
}

/// J91-3 (#341): what a sealed binding of the `own` value `fact` keeps: its flags, `own`, and what
/// it holds, each element shallow (an element is a value other reads can reach and change; a Map's
/// entry is a fresh `[key, value]` pair per iteration, so the pair's length stays, each side
/// shallow).
pub(super) fn sealed_fact(fact: &Fact) -> Fact {
    let elem = fact.elem.as_deref().map(|e| {
        Box::new(match (&e.tuple, fact.map) {
            (Some(pair), true) if pair.len() == 2 && !e.top => Fact {
                tuple: Some(pair.iter().map(Fact::shallow).collect()),
                ..e.shallow()
            },
            _ => e.shallow(),
        })
    });
    Fact {
        own: true,
        elem,
        ..fact.shallow()
    }
}

/// J91-3 (#341): what a builtin method's answer is, read from what its receiver or argument holds:
/// `m.get(k)` of a Map whose entries are proven `[K, V]` pairs is a `V` or `undefined`; `s.match(re)`
/// of a `g` regex is `null` or a fresh list of `str`s (`_js_m_match`: every match's text through
/// `_js_from_units`, a `str`, or `None` when there is none). None: nothing beyond the method's `Ret`.
pub(super) fn contents_fact(method: &str, receiver: &Py, args: &[Fact]) -> Option<Fact> {
    match method {
        "get" if receiver.is_map && !receiver.top && args.len() == 1 => {
            let entry = receiver.elem.as_deref()?;
            if entry.top {
                // No entry was ever set: `get` answers `undefined`.
                return Some(Fact {
                    is_undef: true,
                    ..Fact::default()
                });
            }
            let value = entry.tuple.as_ref().filter(|t| t.len() == 2)?[1].shallow();
            Some(value.meet(&Fact {
                is_undef: true,
                ..Fact::default()
            }))
        }
        // J94-4P: `s.split(sep)` of a proven `str` by a proven `str` (no regex: a group may split
        // out `undefined`) is a fresh list of exact `str`s: `_js_m_split` answers `str.split` of
        // the `str` (or of its UTF-16 view), `list()` of it, or each part through
        // `_js_from_units`, each an exact `str`.
        "split"
            if receiver.is_str
                && !receiver.top
                && args.len() == 1
                && args[0].str_
                && !args[0].top =>
        {
            Some(Fact {
                list: true,
                own: true,
                elem: Some(Box::new(Fact::str_())),
                ..Fact::default()
            })
        }
        // J94-5P (G6-13): `xs.slice(a, b)` of a proven list is a fresh list of the receiver's own
        // elements (`_js_m_slice` answers `items[lo:hi]` of the list it was handed), so what the
        // receiver's elements are proven to be its elements are too; `.join(sep)` of it is then
        // `_js_list_join`, as of any proven list.
        "slice" if receiver.is_list && !receiver.top && args.len() <= 2 => Some(Fact {
            list: true,
            own: true,
            elem: receiver.elem.clone(),
            ..Fact::default()
        }),
        _ => None,
    }
}

/// J103-U3: what a callback's element parameter is bound to over `receiver`: optimistic under an
/// optimistic receiver (a round that has not proven it yet must not pin "nothing proven" on the
/// parameter: facts only shrink), what every element of a proven list is when that is proven
/// (`Fact::elem`, each element shallow), else nothing.
pub(super) fn element_param(receiver: &Py) -> Fact {
    if receiver.top {
        return Fact::top();
    }
    match &receiver.elem {
        Some(e) if receiver.is_list && !e.top => e.shallow(),
        _ => Fact::default(),
    }
}

/// J105-DX2: what a dictionary row's `returns` lets the lowering assume (`Ret`); `function` (VR)
/// has no fact yet.
/// J105-DTX (DTR M1, driver ruling 2026-12-22): what a row's site claims of its answer. A method
/// row of `Date.prototype` (`protos = ["Date"]`) claims its `returns` only for a Date: on any other
/// receiver its helper calls the receiver's own method and passes the answer through, as Node
/// does, and no receiver is proven a Date here, so the site claims no type.
pub(super) fn row_ret(row: &dictionary::Meaning) -> Ret {
    if matches!(row.protos.as_slice(), [p] if p == "Date") {
        Ret::Any
    } else {
        ret_of(row.returns)
    }
}

/// J105-NG2X (NG2R B1): what a method row's site claims, given its receiver. `.sort` answers the
/// array only for an array (a URLSearchParams' answers `undefined`), `.delete` a boolean only for a
/// Map or a Set (a URLSearchParams' answers `undefined`): on any other receiver the site claims no
/// type, as a `protos = ["Date"]` row's does (DTX).
pub(super) fn receiver_ret(method: &str, receiver: &Py, ret: Ret) -> Ret {
    match method {
        "sort" if !receiver.is_list => Ret::Any,
        "delete" if !(receiver.is_map || receiver.own) => Ret::Any,
        _ => ret,
    }
}

pub(super) fn ret_of(returns: Option<Returns>) -> Ret {
    match returns {
        Some(Returns::Boolean) => Ret::Bool,
        Some(Returns::String) => Ret::Str,
        Some(Returns::Number) => Ret::Num,
        Some(Returns::Array) => Ret::List,
        Some(Returns::Match) => Ret::Match,
        // J105-LM0a (R1): `undefined`, `bigint`, `proto` and `same` carry their facts where a row
        // writes the site (`rows.rs` `write`); the lowering's own code for a row sets its own.
        Some(
            Returns::Any
            | Returns::Function
            | Returns::Undefined
            | Returns::Bigint
            | Returns::Proto
            | Returns::Same,
        )
        | None => Ret::Any,
    }
}

pub(super) fn returned(ret: Ret, code: String) -> Py {
    Py {
        is_bool: ret == Ret::Bool,
        is_str: ret == Ret::Str,
        is_num: ret == Ret::Num,
        is_double: ret == Ret::Num,
        is_list: ret == Ret::List,
        is_match: ret == Ret::Match,
        ..Py::atom(code)
    }
}
impl<'s> Lowerer<'s> {
    /// J87: one round of the fixpoint, under `assume` (`lib.rs` runs rounds until it is stable).
    pub fn with_assume(src: &'s str, ctx: ModuleCtx, assume: Assume) -> Self {
        Lowerer {
            src,
            proxy_text: src.contains("Proxy"),
            null_proto_text: [
                "Object.create(",
                "setPrototypeOf(",
                "__proto__: null",
                "__proto__:null",
            ]
            .iter()
            .any(|word| src.contains(word)),
            comments: Vec::new(),
            refusals: Vec::new(),
            regex_programs: Vec::new(),
            fn_sources: Vec::new(),
            globals: HashMap::new(),
            error_classes: HashSet::new(),
            adapter_fns: HashSet::new(),
            node_imports: HashMap::new(),
            adapter_decls: HashMap::new(),
            codepoint_fns: HashSet::new(),
            hash_fns: HashSet::new(),
            catch_params: Vec::new(),
            catch_depths: Vec::new(),
            exports: Vec::new(),
            scopes: Vec::new(),
            scope_redecl: Vec::new(),
            decl_tally: HashMap::new(),
            decl_sites: HashMap::new(),
            collect_ranges: Vec::new(),
            block_shadows: Vec::new(),
            program_end: false,
            block_renames: HashMap::new(),
            renamed_at: HashMap::new(),
            scope_twins: Vec::new(),
            twin_candidates: Vec::new(),
            renames: Vec::new(),
            self_names: Vec::new(),
            hoisted_fns: HashSet::new(),
            local_classes: HashSet::new(),
            local_class: None,
            annotated: HashSet::new(),
            local_statics: HashMap::new(),
            sync_slot: false,
            slot_sync: false,
            rename_count: 0,
            collect_decl_end: 0,
            scope_const: Vec::new(),
            scope_sites: Vec::new(),
            scope_all_sites: Vec::new(),
            collect_loops: 0,
            owners: HashMap::new(),
            local_alias: HashMap::new(),
            alias_count: 0,
            listed: HashSet::new(),
            tmp: 0,
            ctx,
            classes: HashMap::new(),
            imports: BTreeMap::new(),
            import_order: Vec::new(),
            cjs_after: Vec::new(),
            cjs_ns: BTreeMap::new(),
            module_aliases: HashMap::new(),
            late_imports: BTreeMap::new(),
            cyclic_py: HashSet::new(),
            cycle_eval_use: false,
            pending_objects: Vec::new(),
            class_ctx: None,
            ctor: None,
            ctor_answers: None,
            python_args_ctor: false,
            before_super: false,
            super_base: None,
            defs: Vec::new(),
            def_globals: Vec::new(),
            breaks: Breaks::default(),
            assume,
            observed: Observed::default(),
            twin_float_calls: BTreeSet::new(),
            scope_owner: Vec::new(),
            typed: false,
            rets: Vec::new(),
            sigs: HashMap::new(),
            module_consts: HashSet::new(),
            fn_objects: HashMap::new(),
            entries_aliases: HashSet::new(),
            builtin_aliases: HashMap::new(),
            module_builtin_inits: HashMap::new(),
            array_proto_aliases: HashSet::new(),
            array_proto_inits: HashSet::new(),
            proto_operand: false,
            module_lets: HashSet::new(),
            module_vars: Vec::new(),
            module_lexical_decls: Vec::new(),
            strict_spans: Vec::new(),
            cur_item: 0,
            top_statements: 0,
            inplace_at: None,
            inplace_imports: BTreeMap::new(),
            live_exports: Vec::new(),
            live_reads: HashSet::new(),
            in_top_statement: false,
            top_statement_rets: 0,
            host_params: HashSet::new(),
            collected_vars: Vec::new(),
            collect_var_names: HashSet::new(),
            collect_module_stmt: false,
            scope_vars: Vec::new(),
            module_decls: Vec::new(),
            module_builtin_decls: Vec::new(),
            global_writes: Vec::new(),
            let_writes: BTreeSet::new(),
            reflect_sites: Vec::new(),
            reflect_binds: crate::reflect::Binds::default(),
            object_names: HashSet::new(),
            object_asks: HashSet::new(),
            viewless: Vec::new(),
            let_imports: Vec::new(),
            frozen: HashSet::new(),
            types: TypeDecls::default(),
            declared: HashMap::new(),
            declared_sync: HashMap::new(),
            decl_tys: HashMap::new(),
            imported_from: HashMap::new(),
            import_sources: HashMap::new(),
            ns_lines: HashMap::new(),
            py_binding: HashMap::new(),
            implemented: HashSet::new(),
            statement_call: false,
            rows: rows::RowState::default(),
            spread_list: false,
            exit_wrap: false,
            exit_now: false,
            exit_typed: false,
            exit_typed_now: false,
            exit_walrus: false,
            exit_walrus_args: false,
            exit_args: None,
            reduce_cb: None,
            spread_call: false,
            in_generator: false,
            yields: 0,
            try_depth: 0,
            imported_methods: HashSet::new(),
            generator_fns: HashSet::new(),
            ambient: HashSet::new(),
            static_this: None,
            static_super: None,
            instance_super: None,
            static_method_super: None,
            static_lines: Vec::new(),
            class_statics: HashMap::new(),
            class_static_methods: HashMap::new(),
            privates: Vec::new(),
            generator_call_ok: false,
            async_fns: HashSet::new(),
            async_locals: HashSet::new(),
            awaited_call: None,
            cur_class: None,
            in_kept_method: false,
            kept_callees: HashSet::new(),
            kept_imports: HashMap::new(),
            next_mode: AsyncMode::Erased,
            async_fn: None,
            async_concurrent: false,
            cur_fn: None,
            promise_slots: HashSet::new(),
            promise_locals: HashSet::new(),
            unconsumed: Vec::new(),
            kept_locals: HashSet::new(),
            live_lists: Vec::new(),
            live_of: HashMap::new(),
            live_count: 0,
            callback_locals: HashMap::new(),
            registers: false,
            callback_slots: HashSet::new(),
            wrong_slots: HashSet::new(),
            host_async: false,
            host_arrows: HashSet::new(),
            kept_args: HashSet::new(),
            kept_escape: HashSet::new(),
            async_read_ok: HashSet::new(),
            frozen_objects: HashSet::new(),
            plain_objects: HashSet::new(),
            str_spread: None,
            consts: HashSet::new(),
            narrow: Vec::new(),
            peek_read: false,
            seal: None,
            imported_rets: HashMap::new(),
            str_fns: HashSet::new(),
            code_points: HashSet::new(),
            bool_fns: HashSet::new(),
            namespaces: HashMap::new(),
            esm_namespaces: HashSet::new(),
            pre: Vec::new(),
            cur_indent: 0,
            in_callback: 0,
            chain_lambdas: 0,
            arguments_fn: false,
            arguments_value: false,
            arguments_mapped: None,
            class_name_ctx: None,

            callback_sort: false,
            next_arguments: None,
            this_frames: Vec::new(),
            new_target_frames: Vec::new(),
            new_target_read: false,
            callback_this: None,
            async_ret_depth: None,
            pm_async: None,
            pm_yields: 0,
            pm_agen: None,
            pm_used: false,
            kw_members: Vec::new(),
            tla_used: false,
            tla_active: false,
            tla_sites: Vec::new(),
            cur_top_start: 0,
            next_pm_async: false,
            next_pm_agen: false,
            timer_args: HashSet::new(),
            next_pm_handler: false,
            pm_throw_depth: None,
            next_this_fn: false,
            next_ctor: None,
            length_ok: false,
            typed_arrays: HashSet::new(),
            fresh_arrays: HashSet::new(),
            fast: None,
            fast_init_done: false,
            fast_carry_failed: false,
            fast_outer: Vec::new(),
            int_consts: HashMap::new(),
            in_fallback: 0,
            no_walrus: 0,
            hot_comp: 0,
            chain_subst: Vec::new(),
            genexp_scopes: Vec::new(),
            lambda_caps: Vec::new(),
            lambda_start: Vec::new(),
            loops: Vec::new(),
            def_frames: Vec::new(),
            hot_tmp: 0,
            for_of_raw: HashMap::new(),
            stmt_spans: Vec::new(),
            module_init: false,
            name_facts: HashMap::new(),
            fact_seq: 0,
            dict_split_general: None,
            dict_split_names: Vec::new(),
            dict_split_hits: 0,
            ret_facts: Vec::new(),
            sealed_sort: false,
            sort_elem: None,
            pattern_ids: Vec::new(),
            shadow_sites: Vec::new(),
            collect_catches: Vec::new(),
            collect_outer: HashSet::new(),
            collect_fn: None,
            tdz_cells: HashSet::new(),
            tdz_read: false,
            cell_py: HashSet::new(),
            switch_clause: HashMap::new(),
            collect_clause: None,
            head_renames: HashMap::new(),
            shadow_py: HashMap::new(),
        }
    }

    /// J87: the assumptions the next round runs under; equal to this round's at the fixpoint.
    pub fn next_assume(&self) -> Assume {
        self.observed.next(&self.assume)
    }

    /// J87: the assumptions this round ran under.
    pub fn assumed(&self) -> &Assume {
        &self.assume
    }

    /// J91-3 (#341): what a call from another module of each exported function proves of its
    /// answer, under the settled assumptions: a call by the exported name runs the guarded entry
    /// (an exported typed function is always wrapped), so what both bodies' returns proved, met;
    /// an untyped function's one body. A function whose returns no round saw proves nothing here
    /// (`Observed::next` keeps such a return optimistic; across modules it is not taken), nor does
    /// any name in `rebound` (hand-written Python rebinds it, so the call may not run this body).
    pub fn export_rets(&self, rebound: &[&str]) -> HashMap<String, Fact> {
        let mut out = HashMap::new();
        for (name, sig) in &self.sigs {
            if !sig.exported
                || rebound.contains(&name.as_str())
                || self.generator_fns.contains(name)
            {
                continue;
            }
            let get = |typed: bool| {
                self.assume.facts.get(&Key::Ret {
                    name: name.clone(),
                    typed,
                })
            };
            let fact = if sig.typed() {
                match (get(true), get(false)) {
                    (Some(a), Some(b)) => a.meet(b),
                    _ => continue,
                }
            } else {
                match get(false) {
                    Some(f) => f.clone(),
                    None => continue,
                }
            };
            if !fact.top && !fact.is_unknown() {
                out.insert(name.clone(), fact);
            }
        }
        out
    }

    /// J105-FX3: `name` is bound to `value`, which may be an integral float the number model
    /// would spell as an int (`s = s + 0.5`, `t = _js_add(a, b)`: `maybe_float_out` would wrap
    /// it, or it is a proven float): its reads where a Python caller reads it as it stands are
    /// int-when-exact (`Assume::maybe_float`, `f64_out`).
    pub(super) fn note_float(&mut self, name: &str, e: &Expression<'_>, value: &Py) {
        if value.top {
            return;
        }
        let copy = matches!(strip(e), Expression::Identifier(id)
            if self.var_key(id.name.as_str()).is_some_and(|k| self.assume.maybe_float.contains(&k)));
        let raw = (value.is_f64 && value.code.parse::<f64>().is_err())
            || maybe_float_out(value.clone()).code != value.code
            || copy && may_float(value);
        if raw && std::env::var("FX3_DEBUG").is_ok() {
            eprintln!(
                "NOTE {name} <- {} num={} int={} f64={} dbl={}",
                value.code, value.is_num, value.is_int, value.is_f64, value.is_double
            );
        }
        if raw && let Some(key) = self.var_key(name) {
            self.observed.maybe_float.insert(key);
        }
    }

    /// J87: the facts of a local or module `const` applied to its lowered read.
    pub(super) fn with_binding_facts(&mut self, name: &str, py: Py) -> Py {
        let read = match self.var_key(name) {
            Some(key) => {
                let fact = self.lookup(&key);
                if let Some((_, narrowed)) = self.narrow.iter().rev().find(|(k, _)| *k == key) {
                    let narrowed = narrowed.clone();
                    py.with_fact(Some(&narrowed))
                } else {
                    py.with_fact(fact.as_ref())
                }
            }
            None => py,
        };
        // J91-1: what this read proves, for a guarded expansion of the expression it is in.
        self.fact_seq += 1;
        self.name_facts
            .insert(read.code.clone(), (read.fact(), self.fact_seq));
        read
    }

    /// J91-1 (#341): what is proven of the operand `code` of a guarded expansion: the fact of a
    /// read of that name made after `since` (while lowering the expression the expansion
    /// rewrites), never an optimistic one. Anything else proves nothing.
    pub(super) fn proven(&self, code: &str, since: u64) -> Fact {
        match self.name_facts.get(code) {
            Some((fact, seq)) if *seq > since && !fact.top && is_name(code) => fact.clone(),
            _ => Fact::default(),
        }
    }

    /// J87: a `const` binding (local or module) named by `e`, which a guard may narrow.
    pub(super) fn narrowable(&self, e: &Expression<'_>) -> Option<Key> {
        let Expression::Identifier(id) = strip_parens(e) else {
            return None;
        };
        let key = self.var_key(id.name.as_str())?;
        self.narrowable_key(&key).then_some(key)
    }

    /// J87 / J103-U3: `narrowable`'s test of the binding's key.
    pub(super) fn narrowable_key(&self, key: &Key) -> bool {
        let module = matches!(key, Key::Var { owner: MODULE, .. });
        // J91-3 (#341): and nothing assigns the binding anywhere. A `const` and a `let` of one
        // name in two blocks of a function are one Python binding (one key), so the `const`'s key
        // in `consts` let a guard narrow the `let` past an assignment to it (Node `undefined`,
        // Python a TypeError: tests/j93.rs, `narrowed`). Syntactic (`Assume::assign_spans`).
        let assigned = self
            .assume
            .assign_spans
            .get(key)
            .is_some_and(|spans| !spans.is_empty());
        (module || self.consts.contains(key) || self.assume.stable.contains(key)) && !assigned
    }

    /// J87: the current fact of a binding (a narrowing in force, else this round's assumption).
    pub(super) fn current(&mut self, key: &Key) -> Option<Fact> {
        match self.narrow.iter().rev().find(|(k, _)| k == key) {
            Some((_, f)) => Some(f.clone()),
            None => self.lookup(key),
        }
    }

    /// J87: what `test` being `when` proves about `const` bindings, each as the fact it narrows
    /// the binding to there (SUBSET.md, Types: narrowing).
    fn narrowings(&mut self, test: &Expression<'_>, when: bool) -> Vec<(Key, Fact)> {
        use BinaryOperator as Op;
        match strip_parens(test) {
            Expression::LogicalExpression(l) => match (l.operator, when) {
                // Both hold (the right one tested where the left one holds).
                (LogicalOperator::And, true) | (LogicalOperator::Or, false) => {
                    // A length the left proves holds past the right only if the right cannot
                    // change it either (J90-P2, `length_ok`).
                    let length_ok = self.length_ok;
                    self.length_ok = length_ok && self.pure_test(&l.right);
                    let mut out = self.narrowings(&l.left, when);
                    self.length_ok = length_ok;
                    let depth = self.narrow.len();
                    self.narrow.extend(out.iter().cloned());
                    let right = self.narrowings(&l.right, when);
                    self.narrow.truncate(depth);
                    out.extend(right);
                    out
                }
                // One of the two holds: what both sides prove of the same binding.
                (LogicalOperator::Or, true) | (LogicalOperator::And, false) => {
                    let left = self.narrowings(&l.left, when);
                    let right = self.narrowings(&l.right, when);
                    left.into_iter()
                        .filter_map(|(key, a)| {
                            right
                                .iter()
                                .find(|(k, _)| *k == key)
                                .map(|(_, b)| (key.clone(), a.meet_core_pub(b)))
                        })
                        .collect()
                }
                _ => Vec::new(),
            },
            Expression::UnaryExpression(u) if u.operator == UnaryOperator::LogicalNot => {
                // `!x` false: x is truthy, so neither null nor undefined.
                if !when && let Some(key) = self.narrowable(&u.argument) {
                    return self
                        .defined_narrowing(key, true, true)
                        .into_iter()
                        .collect();
                }
                self.narrowings(&u.argument, !when)
            }
            // J90-P: `Array.isArray(x)` true: x is a list.
            Expression::CallExpression(c)
                if when
                    && !c.optional
                    && c.arguments.len() == 1
                    && matches!(strip(&c.callee), Expression::StaticMemberExpression(m)
                        if !m.optional && m.property.name == "isArray"
                            && matches!(strip(&m.object), Expression::Identifier(o) if o.name == "Array"))
                    && !self.is_local("Array") =>
            {
                match c.arguments[0]
                    .as_expression()
                    .and_then(|x| self.narrowable(x))
                {
                    Some(key) => vec![(key, Fact::list())],
                    None => Vec::new(),
                }
            }
            // J103-U3: `Number.isFinite(x)` true: `x` is a number Number.isFinite is true of
            // (`types::Fact::finite`), on top of what it already is. Nothing when the binding is
            // still optimistic (the next round narrows it).
            Expression::CallExpression(c)
                if when
                    && !c.optional
                    && c.arguments.len() == 1
                    && matches!(strip(&c.callee), Expression::StaticMemberExpression(m)
                        if !m.optional && m.property.name == "isFinite"
                            && matches!(strip(&m.object), Expression::Identifier(o) if o.name == "Number"))
                    && !self.is_local("Number") =>
            {
                let Some(key) = c.arguments[0]
                    .as_expression()
                    .and_then(|x| self.narrowable(x))
                else {
                    return Vec::new();
                };
                match self.current(&key) {
                    Some(f) if !f.top => vec![(key, Fact { finite: true, ..f })],
                    _ => Vec::new(),
                }
            }
            Expression::Identifier(_) if when => match self.narrowable(test) {
                Some(key) => self
                    .defined_narrowing(key, true, true)
                    .into_iter()
                    .collect(),
                None => Vec::new(),
            },
            Expression::BinaryExpression(b) => {
                let (eq, strict) = match b.operator {
                    Op::StrictEquality => (true, true),
                    Op::StrictInequality => (false, true),
                    Op::Equality => (true, false),
                    Op::Inequality => (false, false),
                    _ => return Vec::new(),
                };
                // The test is true exactly when the two sides are equal (`eq`) or unequal.
                let equal = eq == when;
                // J90-P2: `x.length === N` true, `x` an array: exactly N elements, while nothing
                // can change its length (`length_ok`: the rest of an `&&` that `pure_test` holds).
                if strict && equal && self.length_ok {
                    for (side, other) in [(&b.left, &b.right), (&b.right, &b.left)] {
                        let (Expression::StaticMemberExpression(m), Expression::NumericLiteral(n)) =
                            (strip_parens(side), strip_parens(other))
                        else {
                            continue;
                        };
                        if m.optional
                            || m.property.name != "length"
                            || n.value.fract() != 0.0
                            || !(0.0..=16.0).contains(&n.value)
                        {
                            continue;
                        }
                        let Some(key) = self.narrowable(&m.object) else {
                            continue;
                        };
                        let Some(mut fact) = self.current(&key).filter(|f| f.list && !f.top) else {
                            continue;
                        };
                        fact.tuple = Some(vec![Fact::default(); n.value as usize]);
                        return vec![(key, fact)];
                    }
                }
                // `x === null` / `x == undefined` ...: rules out what it names when unequal.
                for (side, other) in [(&b.left, &b.right), (&b.right, &b.left)] {
                    if !is_nullish_literal(other) {
                        continue;
                    }
                    if matches!(strip_parens(other), Expression::Identifier(_))
                        && self.is_local("undefined")
                    {
                        return Vec::new();
                    }
                    let Some(key) = self.narrowable(side) else {
                        return Vec::new();
                    };
                    if equal {
                        return Vec::new();
                    }
                    let null_lit = matches!(strip_parens(other), Expression::NullLiteral(_));
                    let (no_null, no_undef) = if strict {
                        (null_lit, !null_lit)
                    } else {
                        (true, true)
                    };
                    return self
                        .defined_narrowing(key, no_null, no_undef)
                        .into_iter()
                        .collect();
                }
                if !strict || !equal {
                    return Vec::new();
                }
                // `x === 'lit'` / `typeof x === 'string'` true: what x must then be.
                for (side, other) in [(&b.left, &b.right), (&b.right, &b.left)] {
                    // (Not a number literal: `===` compares numbers as doubles, so an int past
                    // 2^53 can equal one and is not what `num` promises.)
                    let literal = match strip_parens(other) {
                        Expression::StringLiteral(_) => Some(Fact::str_()),
                        _ => None,
                    };
                    if let (Some(fact), Some(key)) = (literal.clone(), self.narrowable(side)) {
                        return vec![(key, fact)];
                    }
                    if let (Expression::UnaryExpression(u), Expression::StringLiteral(s)) =
                        (strip_parens(side), strip_parens(other))
                        && u.operator == UnaryOperator::Typeof
                        && let Some(key) = self.narrowable(&u.argument)
                    {
                        let fact = match s.value.as_str() {
                            Some("string") => Fact::str_(),
                            Some("boolean") => Fact::bool_(),
                            // J103-U2: `_js_typeof` says `bigint` of an instance of `_JsBigInt`
                            // (a subclass too), never of anything else.
                            Some("bigint") => Fact::bigint(),
                            _ => continue,
                        };
                        return vec![(key, fact)];
                    }
                }
                Vec::new()
            }
            _ => Vec::new(),
        }
    }

    /// J87: a binding with the nullish values ruled out (by the test, or because it never holds
    /// the other one) is what its fact says it is when defined.
    fn defined_narrowing(
        &mut self,
        key: Key,
        no_null: bool,
        no_undef: bool,
    ) -> Option<(Key, Fact)> {
        let base = self.current(&key)?;
        let ruled = (no_null || base.never_null()) && (no_undef || base.never_undef());
        let defined = base.defined().filter(|_| ruled)?;
        Some((key, defined))
    }

    /// J87: narrow where `test` is known to be `when`. The binding's own fact already holds only
    /// what it may keep (`bind`, held consts), so a narrowing keeps all of what it proves.
    pub(super) fn narrow_on(&mut self, test: &Expression<'_>, when: bool) {
        for (key, fact) in self.narrowings(test, when) {
            self.narrow.push((key, fact));
        }
    }

    /// J87: record a binding's annotated data fields (SUBSET.md, *A data field read as data*).
    pub(super) fn declare_annotation(
        &mut self,
        id: &BindingIdentifier<'_>,
        annotation: Option<&TSTypeAnnotation<'_>>,
    ) {
        let Some(annotation) = annotation else { return };
        // J103-C1: a Promise is never held (`await` is erased, so Python has none to hold); a
        // binding of a function type answering one is called only as the operand of `await`.
        if types::is_promise(&annotation.type_annotation) {
            // J105-AS1: in package mode a promise is a value (`_JsPromise`) like any other.
            if !self.ctx.promise_model {
                self.refuse(annotation.span, PROMISE_TYPED_REFUSAL);
            }
            return;
        }
        let promise_fns = &self.ctx.promise_fns;
        if types::returns_promise(&annotation.type_annotation, &|n| promise_fns.contains(n)) {
            self.async_locals.insert(self.decl_key(id));
        }
        self.check_inline_async(&annotation.type_annotation, annotation.span);
        let key = self.decl_key(id);
        // J105-G1A (row 2): a binding TypeScript types (`receiver_unproven`).
        if !matches!(
            annotation.type_annotation,
            TSType::TSAnyKeyword(_) | TSType::TSUnknownKeyword(_)
        ) {
            self.annotated.insert(key.clone());
        }
        if let Some(props) = self.types.annotation_sync_fns(&annotation.type_annotation) {
            self.declared_sync.insert(key.clone(), props);
        }
        // J103-U5: what the annotation declares, for the read and async checks.
        let decl = self.decl_of_type(&annotation.type_annotation);
        if !decl.is_empty() {
            self.decl_tys.insert(key.clone(), decl);
        }
        let Some(fields) = self.types.annotation_fields(&annotation.type_annotation) else {
            return;
        };
        self.declared.insert(key, fields);
    }

    /// J105-LM7b: the declaration `id` makes, as `declared_key` finds it from a reference.
    pub(super) fn decl_key(&self, id: &BindingIdentifier<'_>) -> DeclKey {
        let name = id.name.as_str();
        let owner = match self.scopes.iter().rposition(|s| s.contains(name)) {
            Some(i) => self.scope_owner[i],
            None => MODULE,
        };
        (owner, name.to_string(), self.site_at(name, id.span.start))
    }

    /// `id` is bound by a declaration annotated Promise-callable (`async_locals`).
    pub(super) fn is_async_local(&self, id: &IdentifierReference<'_>) -> bool {
        self.reference_key(id)
            .is_some_and(|key| self.async_locals.contains(&key))
    }

    /// The local binding `id` reaches is in `set`.
    pub(super) fn holds(&self, set: &HashSet<Binding>, id: &IdentifierReference<'_>) -> bool {
        let name = id.name.as_str();
        !set.is_empty()
            && self.is_scoped(name)
            && self
                .binding_at(name, id.span.start)
                .is_some_and(|b| set.contains(&b))
    }

    /// J87: the receiver's declared type proves `name` is a data field, not a method.
    pub(super) fn declared_data(&self, object: &Expression<'_>, name: &str) -> bool {
        self.declared_key(object)
            .and_then(|key| self.declared.get(&key))
            .is_some_and(|fields| fields.contains(name))
    }

    /// J103-U5 (row 1): `index` / `input` of a binding proven what `exec` answers (`Fact::match_`:
    /// `None` or a `_JsMatchArray`) is data: `_js_get` reads the match array's own attribute, and
    /// `null` throws the TypeError JS throws. No other name of a match array is.
    pub(super) fn match_data(&mut self, object: &Expression<'_>, name: &str) -> bool {
        if !matches!(name, "index" | "input") {
            return false;
        }
        // A fact is of the value: `m!` and a cast are the same value.
        let Expression::Identifier(id) = strip(object) else {
            return false;
        };
        let Some(key) = self.var_key(id.name.as_str()) else {
            return false;
        };
        self.current(&key).is_some_and(|f| f.match_ && !f.top)
    }

    /// J103-U5: what the annotation `t` declares, in this module.
    fn decl_of_type(&self, t: &TSType<'_>) -> DeclTy {
        let empty = BTreeMap::new();
        let classes = self
            .ctx
            .modules
            .get(&self.ctx.path)
            .map_or(&empty, |m| &m.class_keys);
        types::decl_ty(t, &self.types, classes, &self.ctx.class_infos)
    }

    /// J103-U5: record `decl` as what the binding `name` declares (nothing when it declares
    /// nothing).
    pub(super) fn declare_decl(&mut self, id: &BindingIdentifier<'_>, decl: DeclTy) {
        if decl.is_empty() {
            return;
        }
        let key = self.decl_key(id);
        self.decl_tys.insert(key, decl);
    }

    /// J103-U5: what TypeScript DECLARES the value of `e` to be, where the compiler can read it:
    /// a binding's annotation (or its initializer's declared type), `new C(...)` of a class, a call
    /// of a module-level function (this module's, or one imported from a compiled module) with a
    /// declared return type, `a ?? b` / `a || b` (what both declare), `e!`. A cast (`as`) declares
    /// nothing: it is no proof.
    pub(super) fn decl_of(&self, e: &Expression<'_>) -> DeclTy {
        match e {
            Expression::ParenthesizedExpression(p) => self.decl_of(&p.expression),
            Expression::TSNonNullExpression(x) => self.decl_of(&x.expression),
            Expression::Identifier(_) => self
                .declared_key(e)
                .and_then(|key| self.decl_tys.get(&key).cloned())
                .unwrap_or_default(),
            Expression::NewExpression(n) => match strip_parens(&n.callee) {
                Expression::Identifier(c) if !self.is_scoped(c.name.as_str()) => {
                    let key = self
                        .ctx
                        .modules
                        .get(&self.ctx.path)
                        .and_then(|m| m.class_keys.get(c.name.as_str()));
                    match key {
                        Some(key) => DeclTy {
                            fields: Some(
                                self.ctx
                                    .class_infos
                                    .get(key)
                                    .map(|i| i.fields.clone())
                                    .unwrap_or_default(),
                            ),
                            classes: Some(BTreeSet::from([key.clone()])),
                            ..DeclTy::default()
                        },
                        None => DeclTy::default(),
                    }
                }
                _ => DeclTy::default(),
            },
            Expression::CallExpression(c) if !c.optional => match strip_parens(&c.callee) {
                Expression::Identifier(f) if !self.is_scoped(f.name.as_str()) => {
                    let name = f.name.as_str();
                    let found = match self.imported_from.get(name) {
                        Some((module, exported)) => self
                            .ctx
                            .modules
                            .get(module)
                            .filter(|m| {
                                m.names.contains_key(exported)
                                    || m.default_of.as_deref() == Some(exported.as_str())
                            })
                            .and_then(|m| m.fn_decls.get(exported)),
                        // J103-UX2 (e5): an adapter function's declared return type.
                        None if self.adapter_decls.contains_key(name) => {
                            self.adapter_decls.get(name)
                        }
                        None => self
                            .ctx
                            .modules
                            .get(&self.ctx.path)
                            .and_then(|m| m.fn_decls.get(name)),
                    };
                    found.cloned().unwrap_or_default()
                }
                _ => DeclTy::default(),
            },
            Expression::LogicalExpression(l)
                if matches!(l.operator, LogicalOperator::Coalesce | LogicalOperator::Or) =>
            {
                DeclTy::either(&self.decl_of(&l.left), &self.decl_of(&l.right))
            }
            _ => DeclTy::default(),
        }
    }

    /// J103-U5 (row 3): the receiver's declared type (`decl_of`) makes `name` a data member: a
    /// data property of the interface or object type, or a data field of the class. The read
    /// lowers to `_js_get`, which still refuses at run time a method of the value's actual type.
    pub(super) fn decl_field(&self, object: &Expression<'_>, name: &str) -> bool {
        if matches!(strip_parens(object), Expression::ThisExpression(_)) {
            return false;
        }
        self.decl_of(object)
            .fields
            .is_some_and(|fields| fields.contains(name))
    }

    /// J103-U5 (row 2): `o["k"]` on a receiver declared a string-keyed record (`Record<string,
    /// T>`, string index signatures only) or proven a plain object (`Fact::dict_`, J103-U3): a
    /// data read, `_js_get(o, "k")`. TypeScript lets no string, array, `Map` or class instance
    /// stand for a string-keyed record, and `_js_get` refuses at run time a method of whatever
    /// does (a builtin prototype's, or a class's through `_js_object_get`). Never a name a plain
    /// object inherits (`Object.prototype`'s) or a function's (`apply`, `bind`, `call`).
    pub(super) fn record_read(&mut self, object: &Expression<'_>, name: &str) -> bool {
        if is_object_proto_name(name) || matches!(name, "apply" | "bind" | "call") {
            return false;
        }
        if matches!(strip_parens(object), Expression::ThisExpression(_)) {
            return false;
        }
        if self.decl_of(object).record {
            return true;
        }
        let Expression::Identifier(id) = strip_parens(object) else {
            return false;
        };
        let Some(key) = self.var_key(id.name.as_str()) else {
            return false;
        };
        self.current(&key).is_some_and(|f| f.dict_ && !f.top)
    }

    /// The declaration of a receiver that is a binding.
    pub(super) fn declared_key(&self, object: &Expression<'_>) -> Option<DeclKey> {
        let Expression::Identifier(id) = strip_parens(object) else {
            return None;
        };
        self.reference_key(id)
    }

    fn reference_key(&self, id: &IdentifierReference<'_>) -> Option<DeclKey> {
        let owner = match self
            .scopes
            .iter()
            .rposition(|s| s.contains(id.name.as_str()))
        {
            Some(i) => self.scope_owner[i],
            None if self.globals.contains_key(id.name.as_str()) => MODULE,
            None => return None,
        };
        let name = id.name.as_str();
        Some((owner, name.to_string(), self.site_at(name, id.span.start)))
    }

    /// J87: lower `e`, a read whose value cannot escape when `e` is a local: the object of a
    /// literal index, the operand of a nullish or truthiness test.
    pub(super) fn peek(&mut self, e: &Expression<'_>) -> Py {
        if let Expression::Identifier(id) = strip_parens(e)
            && self.is_scoped(id.name.as_str())
        {
            self.peek_read = true;
        }
        let value = self.expr(e);
        self.peek_read = false;
        value
    }

    /// J91-3 (#341): the next identifier lowered, `e` itself when it names a local, is read in a
    /// sealed use of this kind. Anything but a local name is not marked (its reads are its own).
    pub(super) fn seal_next(&mut self, e: &Expression<'_>, kind: Seal) {
        if let Expression::Identifier(id) = strip(e)
            && self.is_scoped(id.name.as_str())
        {
            self.seal = Some(kind);
        }
    }

    /// J91-3 (#341): note a read of the local `name` (`seal`: the sealed use it is, if any): the
    /// nested functions it is read from (`Assume::captured`), and, unless the read is a sealed use,
    /// that its value escapes (`Assume::unsealed`).
    pub(super) fn seal_read(&mut self, name: &str, seal: Option<Seal>) {
        let Some(i) = self.scopes.iter().rposition(|s| s.contains(name)) else {
            return;
        };
        let Some(key) = self.var_key(name) else {
            return;
        };
        let declared_in = self.scope_owner[i];
        let here = self.scope_owner.last().copied();
        if here != Some(declared_in) {
            let nested: BTreeSet<u32> = self.scope_owner[i + 1..]
                .iter()
                .copied()
                .filter(|o| *o != declared_in)
                .collect();
            self.observed
                .captured
                .entry(key.clone())
                .or_default()
                .extend(nested);
        }
        let sealed = match seal {
            Some(Seal::Use) => true,
            Some(Seal::Return) => here == Some(declared_in) && self.returnable(&key),
            Some(Seal::Call) => here == Some(declared_in),
            None => false,
        };
        if !sealed {
            self.observed.unsealed.insert(key);
        }
    }

    /// J91-3 (#341): every nested function that reads `key` is a sealed closure (`const f = (...)
    /// => ...` whose every read is a direct call from the body that declares it), so none can run
    /// once that body has returned: a `return` of the value hands the caller the only reference.
    fn returnable(&self, key: &Key) -> bool {
        self.assume.captured.get(key).is_none_or(|owners| {
            owners.iter().all(|owner| {
                self.assume
                    .closures
                    .get(owner)
                    .is_some_and(|f| !self.assume.unsealed.contains(f))
            })
        })
    }

    /// J91-3 (#341): `x.push(...)`, `x.set(k, v)` or `x.add(v)` on the local `const` `x`: what it
    /// now holds, met into its binding's fact (a meet only weakens it, so a call on anything
    /// else costs nothing but facts).
    pub(super) fn fill(&mut self, object: &Expression<'_>, fact: Fact) {
        if let Expression::Identifier(id) = strip(object)
            && self.is_scoped(id.name.as_str())
            && let Some(key) = self.var_key(id.name.as_str())
            && self.consts.contains(&key)
        {
            self.observed.observe(key, fact);
        }
    }

    /// J94-4P: `e` names the `const` of a for-of over a proven `str` (`code_points`): one code
    /// point, a Python `str` of length 1. Type-only wrappers (`ch as K`, `ch!`) are looked through:
    /// they write no code.
    pub(super) fn is_code_point(&self, e: &Expression<'_>) -> bool {
        matches!(strip(e), Expression::Identifier(id)
            if self.binding_at(id.name.as_str(), id.span.start).is_some_and(|b| self.code_points.contains(&b)))
    }

    /// J103-U3: `dict_read`, counting a read of a name the current `split_dict` copy proves.
    pub(super) fn dict_read(&mut self, object: &Py, key: &str) -> Option<Py> {
        let read = dict_read(object, key)?;
        if self.dict_split_names.contains(&object.code) {
            self.dict_split_hits += 1;
        }
        Some(read)
    }

    /// J103-U3: lower `f` as a `split_dict` copy proving `x` a `dict`: its lines, and whether it
    /// read `x` (or an alias) as one at least once. A copy that does not gains nothing and is
    /// dropped by the caller (its refusals with it: the general copy records the same ones).
    pub(super) fn dict_copy(
        &mut self,
        x: &str,
        f: impl FnOnce(&mut Self, &mut Vec<String>),
    ) -> (Vec<String>, bool) {
        let names = std::mem::replace(&mut self.dict_split_names, vec![x.to_string()]);
        let hits = std::mem::replace(&mut self.dict_split_hits, 0);
        let refusals = self.refusals.len();
        let mut lines = Vec::new();
        f(self, &mut lines);
        let gained = self.dict_split_hits > 0;
        if !gained {
            self.refusals.truncate(refusals);
        }
        self.dict_split_names = names;
        self.dict_split_hits = hits;
        (lines, gained)
    }

    /// J103-U3: the arguments of `BigInt(...)` are exactly `Math.trunc(y)`, `y` a name whose read
    /// is proven a finite float (and not optimistic): `y`'s Python code.
    pub(super) fn finite_float_trunc(&mut self, args: &[Argument<'_>]) -> Option<String> {
        let [arg] = args else { return None };
        let Expression::CallExpression(t) = strip(arg.as_expression()?) else {
            return None;
        };
        let Expression::StaticMemberExpression(m) = strip(&t.callee) else {
            return None;
        };
        if t.optional
            || m.optional
            || m.property.name != "trunc"
            || !matches!(strip(&m.object), Expression::Identifier(o) if o.name == "Math")
            || self.is_local("Math")
        {
            return None;
        }
        let [inner] = t.arguments.as_slice() else {
            return None;
        };
        let inner = inner.as_expression()?;
        if !matches!(strip(inner), Expression::Identifier(_)) {
            return None;
        }
        let y = self.expr(inner);
        (y.is_f64 && y.is_num && y.is_double && y.is_finite && !y.top && is_name(&y.code))
            .then_some(y.code)
    }

    /// J103-U3 (J103-D9 design (c)): a test that contains `typeof x === 'object'` (or `!==`) and is
    /// otherwise made only of `typeof x` against a string, `x` against `null` / `undefined`,
    /// `Array.isArray(x)`, `!`, `&&` and `||`, all of one local binding `x` nothing assigns: its
    /// key, its Python name, and the value the whole test has when `type(x) is dict` (every part
    /// is then decided: `typeof` says `object`, `x` is neither nullish nor an array). Not when `x`
    /// is already proven a `dict`, nor for the statement `split_dict` is lowering generally.
    pub(super) fn object_guard(
        &mut self,
        test: &Expression<'_>,
        span: u32,
    ) -> Option<(Key, String, bool)> {
        if self.dict_split_general == Some(span) {
            return None;
        }
        let name = typeof_object_name(test)?;
        if !self.is_scoped(&name) || self.catch_params.iter().any(|(n, _)| *n == name) {
            return None;
        }
        if self.is_local("Array") || self.is_local("undefined") {
            return None;
        }
        let when = dict_decides(test, &name)?;
        let Expression::Identifier(_) = find_typeof_arg(test)? else {
            return None;
        };
        let key = self.narrowable(find_typeof_arg(test)?)?;
        if self.current(&key).is_some_and(|f| !f.top && f.dict_) {
            return None;
        }
        Some((key, self.local_py(&name), when))
    }

    /// J103-U3: the branch a `dict` takes through `if (<object_guard>) ...`, under `x: dict`.
    pub(super) fn dict_branch(
        &mut self,
        key: &Key,
        test: &Expression<'_>,
        when: bool,
        body: &Statement<'_>,
        indent: usize,
        out: &mut Vec<String>,
    ) {
        let x = match key {
            Key::Var { name, .. } => self.local_py(name),
            Key::Ret { .. } => unreachable!("object_guard answers a binding"),
        };
        out.push(format!("{}if type({x}) is dict:", pad(indent)));
        let mark = self.narrow.len();
        self.narrow_on(test, when);
        self.narrow.push((key.clone(), Fact::dict()));
        self.body(body, indent + 1, out);
        self.narrow.truncate(mark);
    }

    /// J103-U2: `typeof x === 'number'` / `!==` (either side), `x` a local binding nothing assigns
    /// (`narrowable`) and not already proven a safe int or a float: its key, its Python name, and
    /// whether the test is true for a number.
    pub(super) fn number_guard(&mut self, test: &Expression<'_>) -> Option<(Key, String, bool)> {
        let Expression::BinaryExpression(b) = strip_parens(test) else {
            return None;
        };
        let positive = match b.operator {
            BinaryOperator::StrictEquality => true,
            BinaryOperator::StrictInequality => false,
            _ => return None,
        };
        for (side, other) in [(&b.left, &b.right), (&b.right, &b.left)] {
            let (Expression::UnaryExpression(u), Expression::StringLiteral(s)) =
                (strip_parens(side), strip_parens(other))
            else {
                continue;
            };
            if u.operator != UnaryOperator::Typeof || s.value.as_str() != Some("number") {
                continue;
            }
            let Expression::Identifier(id) = strip_parens(&u.argument) else {
                return None;
            };
            let name = id.name.as_str();
            if !self.is_scoped(name) || self.catch_params.iter().any(|(n, _)| n == name) {
                return None;
            }
            let key = self.narrowable(&u.argument)?;
            if self
                .current(&key)
                .is_some_and(|f| !f.top && (f.int_ || f.f64))
            {
                return None;
            }
            return Some((key, self.local_py(name), positive));
        }
        None
    }

    /// J103-U2 (J103-D9 design (a)): what runs when `x` is a number, three times, each under what
    /// its test proves of `x`:
    ///
    /// ```text
    /// if type(x) is int and -2**53 <= x <= 2**53:   N   (x: int_, a safe int)
    /// elif type(x) is float:                       N   (x: f64)
    /// elif _js_is_number(x):                       N   (as before: an int past 2**53, a subclass)
    /// ```
    ///
    /// Each test implies `_js_is_number(x)`, and a bool fails `type(x) is int`, so exactly the
    /// values the guard admitted run `N`, and each copy only under facts its test checked. The
    /// caller emits the rest (`else:` ...). A refusal in the first two copies is one the third
    /// records too. `narrow`: the guard itself, narrowed true over each copy (as the general
    /// lowering does for a consequent).
    pub(super) fn split_number(
        &mut self,
        key: Key,
        x: &str,
        region: Region<'_, '_>,
        narrow: Option<&Expression<'_>>,
        indent: usize,
        out: &mut Vec<String>,
    ) {
        let p = pad(indent);
        let refusals = self.refusals.len();
        let tests = [
            (
                format!("if type({x}) is int and -9007199254740992 <= {x} <= 9007199254740992:"),
                Some(Fact::int()),
            ),
            (format!("elif type({x}) is float:"), Some(Fact::f64())),
        ];
        for (test, fact) in tests {
            out.push(format!("{p}{test}"));
            let mark = self.narrow.len();
            if let Some(t) = narrow {
                self.narrow_on(t, true);
            }
            if let Some(fact) = fact {
                self.narrow.push((key.clone(), fact));
            }
            self.lower_region(&region, indent + 1, out);
            self.narrow.truncate(mark);
        }
        self.refusals.truncate(refusals);
        out.push(format!("{p}elif _js_is_number({x}):"));
        let mark = self.narrow.len();
        if let Some(t) = narrow {
            self.narrow_on(t, true);
        }
        self.lower_region(&region, indent + 1, out);
        self.narrow.truncate(mark);
    }

    /// J103-U2: a region `split_number` copies: a statement (a branch), or the rest of a block.
    pub(super) fn lower_region(
        &mut self,
        region: &Region<'_, '_>,
        indent: usize,
        out: &mut Vec<String>,
    ) {
        match region {
            Region::Body(s) => self.body(s, indent, out),
            Region::Rest(stmts) => {
                let start = out.len();
                self.block(stmts, indent, out);
                if out.len() == start {
                    out.push(format!("{}pass", pad(indent)));
                }
            }
        }
    }
}

/// The statement list cannot run off its end: its last statement returns or throws (through
/// blocks, and an `if` whose both arms exit).
/// J103-U3: the name `x` of the first `typeof x` compared with the string `'object'` in `test`
/// (through `!`, `&&`, `||` and parentheses), if any.
fn typeof_object_name(test: &Expression<'_>) -> Option<String> {
    match strip_parens(test) {
        Expression::LogicalExpression(l) => {
            typeof_object_name(&l.left).or_else(|| typeof_object_name(&l.right))
        }
        Expression::UnaryExpression(u) if u.operator == UnaryOperator::LogicalNot => {
            typeof_object_name(&u.argument)
        }
        Expression::BinaryExpression(b)
            if matches!(
                b.operator,
                BinaryOperator::StrictEquality | BinaryOperator::StrictInequality
            ) =>
        {
            for (side, other) in [(&b.left, &b.right), (&b.right, &b.left)] {
                if let (Expression::UnaryExpression(u), Expression::StringLiteral(lit)) =
                    (strip_parens(side), strip_parens(other))
                    && u.operator == UnaryOperator::Typeof
                    && lit.value.as_str() == Some("object")
                    && let Expression::Identifier(id) = strip_parens(&u.argument)
                {
                    return Some(id.name.to_string());
                }
            }
            None
        }
        _ => None,
    }
}

/// J103-U3: the `typeof x` operand `typeof_object_name` found (the identifier expression).
fn find_typeof_arg<'b, 'a>(test: &'b Expression<'a>) -> Option<&'b Expression<'a>> {
    match strip_parens(test) {
        Expression::LogicalExpression(l) => {
            find_typeof_arg(&l.left).or_else(|| find_typeof_arg(&l.right))
        }
        Expression::UnaryExpression(u) if u.operator == UnaryOperator::LogicalNot => {
            find_typeof_arg(&u.argument)
        }
        Expression::BinaryExpression(b)
            if matches!(
                b.operator,
                BinaryOperator::StrictEquality | BinaryOperator::StrictInequality
            ) =>
        {
            for (side, other) in [(&b.left, &b.right), (&b.right, &b.left)] {
                if let (Expression::UnaryExpression(u), Expression::StringLiteral(lit)) =
                    (strip_parens(side), strip_parens(other))
                    && u.operator == UnaryOperator::Typeof
                    && lit.value.as_str() == Some("object")
                    && matches!(strip_parens(&u.argument), Expression::Identifier(_))
                {
                    return Some(&u.argument);
                }
            }
            None
        }
        _ => None,
    }
}

/// J103-U3: the value `test` has when `x` (the source name) is a Python `dict`, if every part of
/// it is decided then: `typeof x` against a string (`_js_typeof` of a `dict` is `object`), `x`
/// against `null` / `undefined` (`===`, `!==`, `==`, `!=`: a `dict` is neither), `Array.isArray(x)`
/// (false), and `!`, `&&`, `||` of decided parts. Anything else (another name, a call, a member)
/// is undecided, and so is the whole test.
fn dict_decides(test: &Expression<'_>, x: &str) -> Option<bool> {
    let is_x =
        |e: &Expression<'_>| matches!(strip_parens(e), Expression::Identifier(id) if id.name == x);
    match strip_parens(test) {
        Expression::LogicalExpression(l) => {
            let (a, b) = (dict_decides(&l.left, x)?, dict_decides(&l.right, x)?);
            match l.operator {
                LogicalOperator::And => Some(a && b),
                LogicalOperator::Or => Some(a || b),
                _ => None,
            }
        }
        Expression::UnaryExpression(u) if u.operator == UnaryOperator::LogicalNot => {
            dict_decides(&u.argument, x).map(|v| !v)
        }
        Expression::BinaryExpression(b) => {
            let (equal, strict) = match b.operator {
                BinaryOperator::StrictEquality => (true, true),
                BinaryOperator::StrictInequality => (false, true),
                BinaryOperator::Equality => (true, false),
                BinaryOperator::Inequality => (false, false),
                _ => return None,
            };
            for (side, other) in [(&b.left, &b.right), (&b.right, &b.left)] {
                if strict
                    && let (Expression::UnaryExpression(u), Expression::StringLiteral(lit)) =
                        (strip_parens(side), strip_parens(other))
                    && u.operator == UnaryOperator::Typeof
                    && is_x(&u.argument)
                {
                    let object = lit.value.as_str()? == "object";
                    return Some(object == equal);
                }
                if is_x(side)
                    && matches!(strip_parens(other), Expression::NullLiteral(_))
                        | matches!(strip_parens(other), Expression::Identifier(id) if id.name == "undefined")
                {
                    // A `dict` is neither `null` nor `undefined`: equal is false.
                    return Some(!equal);
                }
            }
            None
        }
        Expression::CallExpression(c)
            if !c.optional
                && c.arguments.len() == 1
                && matches!(strip_parens(&c.callee), Expression::StaticMemberExpression(m)
                    if !m.optional && m.property.name == "isArray"
                        && matches!(strip_parens(&m.object), Expression::Identifier(o) if o.name == "Array"))
                && c.arguments[0].as_expression().is_some_and(is_x) =>
        {
            Some(false)
        }
        _ => None,
    }
}

/// J103-U2: the largest region (statements, nested ones counted) `split_number` copies; a larger
/// one keeps the general lowering alone (the code-size guard).
pub(super) const SPLIT_MAX_STATEMENTS: usize = 40;

/// J103-U2: a region `Lowerer::split_number` copies.
pub(super) enum Region<'s, 'a> {
    Body(&'s Statement<'a>),
    Rest(&'s [Statement<'a>]),
}

/// J103-U2: how many statements `s` is, nested ones counted (a function body inside an expression
/// is not walked).
pub(super) fn stmt_size(s: &Statement<'_>) -> usize {
    1 + match s {
        Statement::BlockStatement(b) => stmts_size(&b.body),
        Statement::IfStatement(i) => {
            stmt_size(&i.consequent) + i.alternate.as_ref().map_or(0, stmt_size)
        }
        Statement::ForStatement(f) => stmt_size(&f.body),
        Statement::ForOfStatement(f) => stmt_size(&f.body),
        Statement::ForInStatement(f) => stmt_size(&f.body),
        Statement::WhileStatement(w) => stmt_size(&w.body),
        Statement::DoWhileStatement(w) => stmt_size(&w.body),
        Statement::LabeledStatement(l) => stmt_size(&l.body),
        Statement::TryStatement(t) => {
            stmts_size(&t.block.body)
                + t.handler.as_ref().map_or(0, |h| stmts_size(&h.body.body))
                + t.finalizer.as_ref().map_or(0, |f| stmts_size(&f.body))
        }
        Statement::SwitchStatement(sw) => sw.cases.iter().map(|c| stmts_size(&c.consequent)).sum(),
        _ => 0,
    }
}

pub(super) fn stmts_size(stmts: &[Statement<'_>]) -> usize {
    stmts.iter().map(stmt_size).sum()
}
