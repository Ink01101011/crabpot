//! control flow: blocks, labels, jumps, try, for-of, for-in, switch (split out of `src/lower.rs` by J105-LS; no logic changed).

use super::*;

impl<'s> Lowerer<'s> {
    // ---------------------------------------------------------------- statements

    pub(super) fn block(&mut self, stmts: &[Statement<'_>], indent: usize, out: &mut Vec<String>) {
        // J105-MA2: the block declarations with their own Python local, in force inside. A block
        // is known by where its first statement starts (`collect_block`), which a lowering that
        // drops a trailing `break` (`case_body`) keeps.
        let renamed = stmts
            .first()
            .and_then(|first| self.block_renames.get(&first.span().start))
            .cloned()
            .unwrap_or_default();
        let undo = self.open_block(renamed, indent, out);
        let (early, top) = (self.enter_early_block(stmts), out.len());
        let hoisted = self.enter_hoisted_reads(stmts);
        // J105-FM2 (FM1 spec 8.1): the body's function declarations, before its first statement
        // (callable before their line, reading the enclosing bindings live through the closure).
        for s in stmts {
            if let Statement::FunctionDeclaration(f) = s
                && self.hoisted_fns.contains(&f.span.start)
            {
                self.nested_fn_decl(f, indent, out);
            }
        }
        self.open_blocks.push(own_arrays::OpenBlock::of(stmts));
        self.block_scoped(stmts, indent, out);
        self.open_blocks.pop();
        if let Some(reads) = hoisted {
            self.leave_hoisted_reads(stmts, reads);
        }
        if early {
            let marks = self.leave_early_block(indent);
            out.splice(top..top, marks);
        }
        self.exit_renames(undo);
    }

    /// The bindings of a block come in force: its renames, and, once, the function's `var`s.
    pub(super) fn open_block(
        &mut self,
        renamed: Vec<(String, String)>,
        indent: usize,
        out: &mut Vec<String>,
    ) -> RenameUndo {
        // J105-MS1: a function's `var`s are `undefined` from its body's start (JS hoists them).
        let vars = self.scope_vars.last_mut().map(std::mem::take);
        for (_, py) in &renamed {
            if self.tdz_cells.contains(py) {
                out.push(format!("{}{py} = _JS_TDZ_MARK", pad(indent)));
            }
        }
        let undo = self.enter_renames(renamed);
        // J105-SCX (SCR m2): after the body's renames, so a `var` of a module-level name is
        // its own local.
        for name in vars.unwrap_or_default() {
            let py = self.local_py(&name);
            self.bind(&name, Fact::default());
            out.push(format!("{}{py} = _JS_UNDEFINED", pad(indent)));
        }
        undo
    }

    fn block_scoped(&mut self, stmts: &[Statement<'_>], indent: usize, out: &mut Vec<String>) {
        // J103-UX (F3, UM2 residual 3): a block of a kept body that holds a promise in a `const`
        // keeps the promises not yet observed in a list (`_js_liveN`; an observation takes its
        // promise out, `_js_seen`), and a throw that leaves the block runs `_js_unobserved`, which
        // refuses when one is pending or rejected: Node would report its rejection as unhandled
        // and exit, Python would never see it.
        if self.in_kept() && self.block_holds_promise(stmts) {
            let list = format!("_js_live{}", self.live_count);
            self.live_count += 1;
            out.push(format!("{}{list} = []", pad(indent)));
            out.push(format!("{}try:", pad(indent)));
            self.live_lists.push(list.clone());
            self.block_body(stmts, indent + 1, out);
            self.live_lists.pop();
            out.push(format!("{}except Exception:", pad(indent)));
            out.push(format!("{}_js_unobserved({list})", pad(indent + 1)));
            out.push(format!("{}raise", pad(indent + 1)));
            return;
        }
        self.block_body(stmts, indent, out);
    }

    fn block_body(&mut self, stmts: &[Statement<'_>], indent: usize, out: &mut Vec<String>) {
        let mark = self.narrow.len();
        for (at, s) in stmts.iter().enumerate() {
            // J103-U2: `if (typeof x !== 'number') <leaves>` and the rest of the block: the rest
            // split on the exact type of `x` (`split_number`).
            if let Statement::IfStatement(i) = s
                && i.alternate.is_none()
                && at + 1 < stmts.len()
                && self.breaks.last() != Some(&BreakTarget::Switch)
                && leaves(&i.consequent)
                && let Some((key, x, false)) = self.number_guard(&i.test)
                && stmts_size(&stmts[at + 1..]) <= SPLIT_MAX_STATEMENTS
            {
                let start = out.len();
                let saved_pre = std::mem::take(&mut self.pre);
                let saved_indent = std::mem::replace(&mut self.cur_indent, indent);
                self.condition(&i.test);
                self.split_number(key, &x, Region::Rest(&stmts[at + 1..]), None, indent, out);
                out.push(format!("{}else:", pad(indent)));
                let depth = self.narrow.len();
                self.narrow_on(&i.test, true);
                self.body(&i.consequent, indent + 1, out);
                self.narrow.truncate(depth);
                self.cur_indent = saved_indent;
                let pre = std::mem::replace(&mut self.pre, saved_pre);
                if !pre.is_empty() {
                    out.splice(start..start, pre);
                }
                break;
            }
            // J103-U3: `if (T) <leaves>` and the rest of the block, `T` an `object_guard` on `x`
            // false for a `dict`: the rest under `x: dict`, then `elif T: <leaves>`, then the rest
            // as before.
            if let Statement::IfStatement(i) = s
                && i.alternate.is_none()
                && at + 1 < stmts.len()
                && self.breaks.last() != Some(&BreakTarget::Switch)
                && leaves(&i.consequent)
                && let Some((key, _, false)) = self.object_guard(&i.test, i.span.start)
                && stmts_size(&stmts[at + 1..]) <= SPLIT_MAX_STATEMENTS
            {
                let start = out.len();
                let saved_pre = std::mem::take(&mut self.pre);
                let saved_indent = std::mem::replace(&mut self.cur_indent, indent);
                let x = match &key {
                    Key::Var { name, .. } => self.local_py(name),
                    Key::Ret { .. } => unreachable!("object_guard answers a binding"),
                };
                let depth = self.narrow.len();
                let (lines, gained) = self.dict_copy(&x, |me, lines| {
                    lines.push(format!("{}if type({x}) is dict:", pad(indent)));
                    me.narrow_on(&i.test, false);
                    me.narrow.push((key.clone(), Fact::dict()));
                    me.lower_region(&Region::Rest(&stmts[at + 1..]), indent + 1, lines);
                    me.narrow.truncate(depth);
                });
                if !gained {
                    // Nothing read as a `dict`: the block as before.
                    self.cur_indent = saved_indent;
                    self.pre = saved_pre;
                    self.stmt(s, indent, out);
                    if exits(&i.consequent) {
                        self.narrow_on(&i.test, false);
                    }
                    continue;
                }
                out.extend(lines);
                let test = self.condition(&i.test);
                out.push(format!("{}elif {test}:", pad(indent)));
                self.narrow_on(&i.test, true);
                self.body(&i.consequent, indent + 1, out);
                self.narrow.truncate(depth);
                out.push(format!("{}else:", pad(indent)));
                self.narrow_on(&i.test, false);
                self.lower_region(&Region::Rest(&stmts[at + 1..]), indent + 1, out);
                self.narrow.truncate(depth);
                self.cur_indent = saved_indent;
                let pre = std::mem::replace(&mut self.pre, saved_pre);
                if !pre.is_empty() {
                    out.splice(start..start, pre);
                }
                break;
            }
            self.stmt(s, indent, out);
            // J87: after `if (<test>) <exits>`, the rest of the block runs only when the test
            // was false.
            if let Statement::IfStatement(i) = s
                && i.alternate.is_none()
                && exits(&i.consequent)
            {
                self.narrow_on(&i.test, false);
            }
        }
        self.narrow.truncate(mark);
    }

    /// An expression statement. ADLC B3 (#27): a comma expression is one statement per operand,
    /// in order (each operand's value is discarded as the statement discards it).
    pub(super) fn expr_statement(
        &mut self,
        e: &Expression<'_>,
        indent: usize,
        out: &mut Vec<String>,
    ) {
        let p = pad(indent);
        self.note_late(strip_parens(e));
        if let Expression::SequenceExpression(seq) = strip_parens(e) {
            for operand in &seq.expressions {
                let saved_pre = std::mem::take(&mut self.pre);
                let start = out.len();
                self.expr_statement(operand, indent, out);
                let pre = std::mem::replace(&mut self.pre, saved_pre);
                if !pre.is_empty() {
                    out.splice(start..start, pre);
                }
            }
            return;
        }
        // J105-EX1: `({ a } = o);` (parenthesized, as an object pattern must be) and `(i++);` are
        // statements as their unparenthesized forms are.
        let e = match strip_parens(e) {
            inner @ (Expression::AssignmentExpression(_) | Expression::UpdateExpression(_)) => {
                inner
            }
            _ => e,
        };
        match e {
            Expression::AssignmentExpression(a) => self.assignment(a, indent, out),
            // GY1: `yield* xs;`: Python's `yield from`.
            Expression::YieldExpression(y) if self.in_generator && y.delegate => {
                if let Some(code) = self.yield_all(y, false) {
                    out.push(format!("{p}yield from {code}"));
                }
            }
            // J89-4a: `yield <value>;` in a module generator: Python's `yield`, whose value
            // (what a `next(v)` would send) is discarded as the statement discards it. GY1: inside
            // a `try` too: `return()` is thrown in there (`_js_gen_return`).
            Expression::YieldExpression(y) if self.in_generator => {
                if self.leaves_gen_finally(None) {
                    self.refuse(y.span, GEN_FINALLY_REFUSAL);
                    return;
                }
                let Some(arg) = &y.argument else {
                    self.yields += 1;
                    out.push(format!("{p}yield _JS_UNDEFINED"));
                    return;
                };
                self.exit_wrap = true;
                let value = self.expr(arg);
                // J105-FX3: a yielded value reaches the consumer (a Python caller's loop) as it
                // stands, as a returned one does: int-when-exact the same way.
                let value = self.ret_out(arg, value, false);
                self.yields += 1;
                out.push(format!("{p}yield {}", value.code));
            }
            // ADLC B3 (#27): `i++;` / `++i;` / `i--;` / `--i;`, its value unused: as a C-style
            // `for` update (J89-2), `i` a local name.
            Expression::UpdateExpression(u) => self.update_stmt(u, indent, out),
            other => {
                self.statement_call = matches!(other, Expression::CallExpression(_));
                // J90-PF: the call's statement form first; else `expr`'s own (`hot`).
                let since = self.fact_seq;
                let value = self.expr_inner(other);
                self.statement_call = false;
                // J105-LMF2: the item of a `push` whose template tests the array first.
                if let Some((name, item)) = self.item_first.take() {
                    out.push(format!("{p}{name} = {item}"));
                }
                let push = self.push_of(other);
                match self.hot_stmt(&value.code, &p, since, push) {
                    Some(lines) => out.extend(lines),
                    None => {
                        let value = self.hot(value, since);
                        // ADLC B3 (#27): a push's frozen-write guard stands on its own line.
                        match value.code.strip_prefix("_JS_FROZEN and _js_frozen_write(") {
                            Some(rest) if let Some((guard, call)) = rest.split_once("); ") => {
                                out.push(format!("{p}_JS_FROZEN and _js_frozen_write({guard})"));
                                out.push(format!("{p}{call}"));
                            }
                            _ => out.push(format!("{p}{}", value.code)),
                        }
                    }
                }
            }
        }
    }

    /// J105-CF1 (C10): `L: S`. A loop or a `switch` carries its labels (`Breaks::next_labels`,
    /// taken by `stmt` / `switch`), so `break L` and `continue L` reach it (`jump`). Any other
    /// statement that a `break L` leaves sits in a loop of its own, `while True:` / `S` /
    /// `break`, whose `break` is `break L`; with no `break L`, it is the statement alone.
    pub(super) fn labelled(
        &mut self,
        l: &LabeledStatement<'_>,
        indent: usize,
        out: &mut Vec<String>,
    ) {
        let mut labels = vec![l.label.name.to_string()];
        let mut body = &l.body;
        while let Statement::LabeledStatement(inner) = body {
            labels.push(inner.label.name.to_string());
            body = &inner.body;
        }
        if matches!(
            body,
            Statement::WhileStatement(_)
                | Statement::DoWhileStatement(_)
                | Statement::ForStatement(_)
                | Statement::ForOfStatement(_)
                | Statement::ForInStatement(_)
                | Statement::SwitchStatement(_)
        ) {
            self.breaks.next_labels = labels;
            self.stmt(body, indent, out);
            self.breaks.next_labels.clear();
            return;
        }
        if breaks_of(body, &labels, false) == 0 {
            self.stmt(body, indent, out);
            return;
        }
        let p = pad(indent);
        out.push(format!("{p}while True:"));
        self.breaks.push_frame(BreakTarget::Block, labels, true);
        self.body(body, indent + 1, out);
        self.breaks.pop();
        out.push(format!("{p}    break"));
    }

    /// J105-CF1 (C10): `break` / `continue` (`label`: `break L` / `continue L`). The target is the
    /// innermost loop or `switch` (`continue`: loop), or the statement labelled `L`. A target that
    /// is the innermost Python loop takes Python's own `break` / `continue`; one with Python loops
    /// nested inside it (loops of the body, a `switch` or labelled block lowered as a loop) sets a
    /// flag of its own and breaks the innermost, and the flag is tested after each of those loops
    /// (`jump_checks`). A target that is no Python loop (a `switch` lowered as an if-chain, whose
    /// only `break`s are the trailing ones it drops) refuses the jump.
    pub(super) fn jump(
        &mut self,
        label: Option<&str>,
        cont: bool,
        span: Span,
        indent: usize,
        out: &mut Vec<String>,
    ) {
        let frames = &self.breaks.frames;
        let target = match label {
            Some(l) => frames.iter().rposition(|f| f.labels.iter().any(|x| x == l)),
            None if cont => frames.iter().rposition(|f| f.kind == BreakTarget::Loop),
            None => frames.iter().rposition(|f| f.kind != BreakTarget::Block),
        };
        let unsupported = match (label.is_some(), cont) {
            (true, true) => "labelled continue",
            (true, false) => "labelled break",
            (false, true) => "continue",
            (false, false) => "break",
        };
        let Some(at) = target else {
            self.refuse(span, unsupported);
            return;
        };
        if cont && frames[at].kind != BreakTarget::Loop {
            self.refuse(span, unsupported);
            return;
        }
        if !frames[at].py_loop {
            let why = if frames[at].kind == BreakTarget::Switch {
                "break that does not end its switch case"
            } else {
                unsupported
            };
            self.refuse(span, why);
            return;
        }
        let crossed: Vec<usize> = (at + 1..frames.len())
            .filter(|&i| frames[i].py_loop)
            .collect();
        self.unobserved_before(span);
        if self.in_generator && self.leaves_gen_finally(Some(at)) {
            self.refuse(span, GEN_FINALLY_REFUSAL);
            return;
        }
        let p = pad(indent);
        if crossed.is_empty() {
            out.push(format!("{p}{}", if cont { "continue" } else { "break" }));
            return;
        }
        let owned = self.breaks.frames[at]
            .owned
            .iter()
            .find(|(_, c)| *c == cont)
            .map(|(flag, _)| flag.clone());
        let flag = match owned {
            Some(flag) => flag,
            None => {
                let flag = format!("_js_jump{}", self.tmp);
                self.tmp += 1;
                self.breaks.frames[at].owned.push((flag.clone(), cont));
                flag
            }
        };
        let id = self.breaks.frames[at].id;
        for i in crossed {
            let frame = &mut self.breaks.frames[i];
            if !frame.crossed.iter().any(|(f, _, _)| *f == flag) {
                frame.crossed.push((flag.clone(), id, cont));
            }
        }
        out.push(format!("{p}{flag} = True"));
        out.push(format!("{p}break"));
    }

    /// J105-CF1: after a statement, for the frames it pushed and popped (`Breaks::finished` past
    /// `mark`): each flag of a jump to one of them set to `False` before the statement (`start`),
    /// and after it, for each jump that left one of its Python loops, the flag tested: the target's
    /// `continue` (the flag cleared) when the target is now the innermost Python loop, else a
    /// `break` (of the target, or of the next loop the jump still leaves).
    pub(super) fn jump_checks(
        &mut self,
        mark: usize,
        start: usize,
        indent: usize,
        out: &mut Vec<String>,
    ) {
        if self.breaks.finished.len() <= mark {
            return;
        }
        let mine = self.breaks.finished.split_off(mark);
        let p = pad(indent);
        let innermost = self
            .breaks
            .frames
            .iter()
            .rev()
            .find(|f| f.py_loop)
            .map(|f| f.id);
        let mut inits: Vec<String> = Vec::new();
        let mut tested: HashSet<String> = HashSet::new();
        for frame in &mine {
            for (flag, _) in &frame.owned {
                if !inits.contains(flag) {
                    inits.push(flag.clone());
                }
            }
            for (flag, target, cont) in &frame.crossed {
                if !tested.insert(flag.clone()) {
                    continue;
                }
                out.push(format!("{p}if {flag}:"));
                if *cont && innermost == Some(*target) {
                    out.push(format!("{p}    {flag} = False"));
                    out.push(format!("{p}    continue"));
                } else {
                    out.push(format!("{p}    break"));
                }
            }
        }
        let inits = inits.into_iter().map(|flag| format!("{p}{flag} = False"));
        out.splice(start..start, inits);
    }

    /// ADLC B3 (#27), R2.17: `do S while (c)`. The body runs once before the test, so with no
    /// `continue` in it the test closes the body: `while True:` / `S` / `if not (c): break`. JS's
    /// `continue` jumps to the test, which a Python `continue` would skip, so a body with one
    /// moves the test to the top of every iteration but the first (as a `for` update does, see
    /// `c_for_loop`): `first = True` / `while True:` / `if first: first = False` /
    /// `elif not (c): break` / `S`. A body binding is per iteration (loop closures,
    /// `loop_decls`); the test cannot read one (block scope), and a function in the test is refused.
    pub(super) fn do_while(
        &mut self,
        w: &DoWhileStatement<'_>,
        indent: usize,
        out: &mut Vec<String>,
    ) {
        let (p, inner, deep) = (pad(indent), pad(indent + 1), pad(indent + 2));
        let mut body = Vec::new();
        self.breaks.push(BreakTarget::Loop);
        self.body(&w.body, indent + 1, &mut body);
        self.breaks.pop();
        let test = self.condition(&w.test);
        if !self.pre.is_empty() {
            self.refuse(
                w.test.span(),
                "do-while test that needs statements before it",
            );
            return;
        }
        if !continues_out(&w.body) && !continues_to(&w.body, &self.breaks.labels) {
            out.push(format!("{p}while True:"));
            out.extend(body);
            out.push(format!("{inner}if not ({test}):"));
            out.push(format!("{deep}break"));
            return;
        }
        let first = format!("_js_first{}", self.tmp);
        self.tmp += 1;
        out.push(format!("{p}{first} = True"));
        out.push(format!("{p}while True:"));
        out.push(format!("{inner}if {first}:"));
        out.push(format!("{deep}{first} = False"));
        out.push(format!("{inner}elif not ({test}):"));
        out.push(format!("{deep}break"));
        out.extend(body);
    }

    /// J87-3: `try { ... } catch (e?) { ... }`. Python's `except` sees every exception; only what a
    /// JS `catch` could see is caught (`_js_catch`: a JS Error, an adapter's OSError, the runtime's
    /// JS-worded TypeError), anything else (a subset refusal) propagates. The handler runs after
    /// the `try` statement, outside the `except`, so nothing it raises is chained to what was
    /// caught: a JS throw carries no implicit cause. J105-PT97: a host exception its row declares
    /// (`raises`) is caught too, and what the handler throws over one keeps it as Python's
    /// `__context__` (`_js_over`).
    pub(super) fn try_stmt(&mut self, t: &TryStatement<'_>, indent: usize, out: &mut Vec<String>) {
        self.try_depth += 1;
        self.try_stmt_inner(t, indent, out);
        self.try_depth -= 1;
    }

    fn try_stmt_inner(&mut self, t: &TryStatement<'_>, indent: usize, out: &mut Vec<String>) {
        // J88-2: `finally` is Python's own: the try (and its catch) inside `try:`, the finalizer
        // under `finally:`. Both run it on a normal end, a return, a break and a throw, and a
        // `return` inside the finalizer replaces the completion in both.
        if let Some(finalizer) = &t.finalizer {
            let p = pad(indent);
            out.push(format!("{p}try:"));
            let start = out.len();
            let yields = self.yields;
            if t.handler.is_some() {
                self.try_catch(t, indent + 1, out);
            } else {
                self.block(&t.block.body, indent + 1, out);
            }
            if out.len() == start {
                out.push(format!("{p}    pass"));
            }
            // J105-AS1 (async-model.md 3.2): in a package-mode async body (a generator) a body
            // dropped while suspended runs its `finally` when Python collects it; JS never does.
            // GY1: nor of a generator, whose loops close it in so many words (`_js_gen_walk`).
            let yields = self.in_generator && self.yields > yields;
            self.gen_notes.closes |= yields;
            if yields {
                let frame = (self.rets.len(), self.breaks.frames.len());
                self.gen_finally.push(frame);
            }
            let guard =
                (yields || self.pm_async.is_some_and(|(d, _)| d == self.rets.len())).then(|| {
                    self.tmp += 1;
                    format!("_js_fin{}", self.tmp)
                });
            if let Some(flag) = &guard {
                let at = start - 1;
                out.insert(at, format!("{p}{flag} = True"));
                out.push(format!("{p}except GeneratorExit:"));
                out.push(format!("{p}    {flag} = False"));
                out.push(format!("{p}    raise"));
            }
            out.push(format!("{p}finally:"));
            let start = out.len();
            match &guard {
                Some(flag) => {
                    out.push(format!("{p}    if {flag}:"));
                    let inner = out.len();
                    self.block(&finalizer.body, indent + 2, out);
                    if out.len() == inner {
                        out.push(format!("{p}        pass"));
                    }
                }
                None => self.block(&finalizer.body, indent + 1, out),
            }
            if yields {
                self.gen_finally.pop();
            }
            if out.len() == start {
                out.push(format!("{p}    pass"));
            }
            return;
        }
        self.try_catch(t, indent, out);
    }

    fn try_catch(&mut self, t: &TryStatement<'_>, indent: usize, out: &mut Vec<String>) {
        let p = pad(indent);
        let Some(handler) = &t.handler else {
            self.refuse(t.span, "try without catch");
            return;
        };
        let n = self.tmp;
        self.tmp += 1;
        let caught = format!("_js_caught{n}");
        let error = format!("_js_error{n}");
        out.push(format!("{p}{caught} = None"));
        out.push(format!("{p}try:"));
        let start = out.len();
        self.block(&t.block.body, indent + 1, out);
        if out.len() == start {
            out.push(format!("{p}    pass"));
        }
        out.push(format!("{p}except Exception as {error}:"));
        out.push(format!("{p}    {caught} = _js_catch({error})"));
        out.push(format!("{p}if {caught} is not None:"));
        let depth = self.catch_params.len();
        let mut hidden = Vec::new();
        if let Some(param) = &handler.param {
            match &param.pattern {
                BindingPattern::BindingIdentifier(id) => {
                    // J105-SC1: a binding of the handler's block: the one it shadows (a local, a
                    // module-level name) is hidden there, so the name reads only what was caught.
                    if self.is_local(id.name.as_str()) {
                        hidden.push(self.hide_name(id.name.as_str()));
                    }
                    self.catch_params
                        .push((id.name.to_string(), caught.clone()));
                    self.catch_depths
                        .push((self.renames.len(), self.scopes.len()));
                    self.note_catch(id.name.as_str(), handler.span);
                }
                // J105-GY5: each name of a pattern is a binding of the handler's block, as a lone name is.
                other => {
                    let mut ids = Vec::new();
                    pattern_idents(other, &mut ids);
                    for id in ids {
                        if self.is_local(id.name.as_str()) {
                            hidden.push(self.hide_name(id.name.as_str()));
                        }
                        let py = format!("_js_e{}", self.tmp);
                        self.tmp += 1;
                        self.catch_params.push((id.name.to_string(), py));
                        self.catch_depths
                            .push((self.renames.len(), self.scopes.len()));
                        self.note_catch(id.name.as_str(), handler.span);
                    }
                    let source = match other {
                        BindingPattern::ArrayPattern(_) => {
                            PatternSource::Nested(&caught, Nest::Kind)
                        }
                        _ => PatternSource::ForOf(&caught, ".catch"),
                    };
                    self.held_pattern(other, source, Hold::No, indent + 1, out);
                }
            }
        }
        let start = out.len();
        // J105-PT97: only a program that declares host exceptions.
        let declares = self.ctx.adapters.any_raises();
        if declares {
            self.handlers.push((caught, self.rets.len()));
        }
        self.block(&handler.body.body, indent + 1, out);
        if declares {
            self.handlers.pop();
        }
        if out.len() == start {
            out.push(format!("{p}    pass"));
        }
        self.catch_params.truncate(depth);
        self.catch_depths.truncate(depth);
        for hidden in hidden.into_iter().rev() {
            self.unhide_name(hidden);
        }
    }

    /// J105-PT97: the lines that tell the runtime what the host functions and classes this module imports
    /// are declared to raise.
    pub fn host_raises(&self) -> Vec<String> {
        let entries = self.imports.get(&self.ctx.adapter_module);
        entries
            .into_iter()
            .flatten()
            .filter_map(|entry| {
                let (name, bound) = entry.split_once(" as ").unwrap_or((entry, entry));
                let raises = self.ctx.adapters.raises(name);
                let raises: Vec<String> = raises.into_iter().map(py_str).collect();
                (!raises.is_empty())
                    .then(|| format!("_JS_HOST_RAISES[id({bound})] = ({},)", raises.join(", ")))
            })
            .collect()
    }

    /// J105-SC1: the innermost `catch` binding of `name` a reference here reaches: none when a
    /// declaration of the name inside the handler (its own local, in `renames`) is in force, or
    /// a function made inside the handler binds the name itself (a scope opened since).
    pub(super) fn catch_param(&self, name: &str) -> Option<usize> {
        let index = self.catch_params.iter().rposition(|(n, _)| n == name)?;
        let (renames, scopes) = self.catch_depths.get(index).copied().unwrap_or((0, 0));
        if self
            .renames
            .iter()
            .rposition(|(n, _)| n == name)
            .is_some_and(|at| at >= renames)
            || self.scopes[scopes.min(self.scopes.len())..]
                .iter()
                .any(|scope| scope.contains(name))
        {
            return None;
        }
        Some(index)
    }

    pub(super) fn for_of(&mut self, f: &ForOfStatement<'_>, indent: usize, out: &mut Vec<String>) {
        let p = pad(indent);
        let named = matches!(&f.left, ForStatementLeft::VariableDeclaration(v)
            if matches!(v.declarations[0].id, BindingPattern::BindingIdentifier(_)));
        if !named && self.head_cell_refused(f.span) {
            return;
        }
        if f.r#await {
            let depth = self.rets.len();
            if matches!(self.async_fn, Some((AsyncMode::Kept, at, _, _)) if at == depth) {
                self.for_await(f, indent, out);
            } else if self.pm_async.is_some_and(|(d, _)| d == depth) {
                if self.tla_active && self.module_level_await() {
                    // J105-ASX: a top-level `for await` (where Node's warning points if the
                    // evaluation never settles inside it).
                    let k = self.tla_site(f.span);
                    out.push(format!("{p}_JS_TLA.at({k}, None)"));
                    self.tla_used = true;
                }
                self.pm_for_await(f, indent, out);
            } else if self.ctx.promise_model && self.module_level_await() {
                self.top_level_await_refusal(f.span);
            } else {
                let construct = self.keep_hint("for await");
                self.refuse(f.span, construct);
            }
            return;
        }
        let ForStatementLeft::VariableDeclaration(v) = &f.left else {
            // J105-CF1 (C10): a name declared outside the loop; a member stays refused.
            match &f.left {
                // J105-GY5: a pattern: each item held, then taken apart as a nested pattern of an
                // assignment is (V8 words it so).
                ForStatementLeft::ArrayAssignmentTarget(_)
                | ForStatementLeft::ObjectAssignmentTarget(_) => {
                    let (item, indent) = self.for_of_item(f, indent, out);
                    self.destructure_item(f.left.to_assignment_target(), &item, indent + 1, out);
                    self.breaks.push(BreakTarget::Loop);
                    self.body(&f.body, indent + 1, out);
                    self.breaks.pop();
                }
                ForStatementLeft::AssignmentTargetIdentifier(id) => {
                    self.for_of_into(f, id.name.as_str(), id.span, indent, out);
                }
                other => {
                    self.refuse(other.span(), "for-of over an existing binding");
                }
            }
            return;
        };
        // J105-CF1: a `var` head is the function's (or the module's) one binding.
        if v.kind == VariableDeclarationKind::Var
            && let [d] = v.declarations.as_slice()
            && d.init.is_none()
            && let BindingPattern::BindingIdentifier(id) = &d.id
        {
            self.for_of_into(f, id.name.as_str(), id.span, indent, out);
            return;
        }
        // J105-GY5: a `var` pattern: the one binding of each name, as a declared pattern takes the item apart.
        if v.kind == VariableDeclarationKind::Var
            && let [d] = v.declarations.as_slice()
            && d.init.is_none()
        {
            let (item, indent) = self.for_of_item(f, indent, out);
            self.note_var_writes(&d.id);
            let source = match &d.id {
                BindingPattern::ArrayPattern(_) => PatternSource::Nested(&item, Nest::ForOf),
                _ => PatternSource::ForOf(&item, ".for"),
            };
            self.held_pattern(&d.id, source, Hold::Var, indent + 1, out);
            self.breaks.push(BreakTarget::Loop);
            self.body(&f.body, indent + 1, out);
            self.breaks.pop();
            return;
        }
        if v.kind == VariableDeclarationKind::Var || v.declarations.len() != 1 {
            self.refuse(v.span, "for-of declaration");
            return;
        }
        // J87: a frozen module array is read here without escaping: each element is destructured
        // at once, so nothing can hold (and mutate) it.
        let frozen = match (strip_parens(&f.right), &v.declarations[0].id) {
            (Expression::Identifier(id), BindingPattern::ArrayPattern(_))
                if self.frozen.contains(id.name.as_str()) && !self.is_scoped(id.name.as_str()) =>
            {
                Some(id)
            }
            _ => None,
        };
        let right = match frozen {
            Some(id) => self.global_read(id.name.as_str(), id.span, false),
            None => {
                self.iterates(&f.right);
                self.generator_call_ok = matches!(strip(&f.right), Expression::CallExpression(_));
                // J91-3 (#341): a for-of reads its iterable in place (`Seal::Use`).
                self.seal_next(&f.right, Seal::Use);
                let value = self.expr(&f.right);
                self.generator_call_ok = false;
                value
            }
        };
        let (indent, right) = self.closing_walk(&f.right, right, indent, out);
        let p = pad(indent);
        // J87: what each element is: a string iterates by code point (each a `str`).
        let element = if right.top {
            Fact::top()
        } else if right.is_str {
            Fact::str_()
        } else {
            right.elem.as_deref().cloned().unwrap_or_default()
        };
        // J91-3 (#341): a for-of `const` is never reassigned in the body, so a guard may narrow
        // it there, as any `const` (`narrowable`); each pass binds it anew before the body runs.
        if v.kind == VariableDeclarationKind::Const {
            let mut names = Vec::new();
            match &v.declarations[0].id {
                BindingPattern::BindingIdentifier(id) => names.push(id.name.to_string()),
                BindingPattern::ArrayPattern(a) => {
                    for item in a.elements.iter().flatten() {
                        if let BindingPattern::BindingIdentifier(id) = item {
                            names.push(id.name.to_string());
                        }
                    }
                }
                _ => {}
            }
            for name in names {
                if let Some(key) = self.var_key(&name) {
                    self.consts.insert(key);
                }
            }
        }
        match &v.declarations[0].id {
            BindingPattern::BindingIdentifier(id) => {
                let name = self.local_py(id.name.as_str());
                self.bind(id.name.as_str(), element.clone());
                if let Some(row) = self.host_items(&f.right) {
                    self.declare_host(id, row);
                }
                // J94-3P: each element of a proven `str` is one code point (a `str` of length 1).
                if right.is_str
                    && !right.top
                    && v.kind == VariableDeclarationKind::Const
                    && let Some(binding) = self.binding_at(id.name.as_str(), id.span.start)
                {
                    self.code_points.insert(binding);
                }
                // J105-CFX2 (ruling 2): a value not proven to iterate through `_js_for_of`.
                let iterable = for_of_iterable(&f.right, &right, true);
                let iterable = self.usual_walk(&right, iterable);
                // J105-SCX (SCR M2): a head binding with a per-iteration cell gets a fresh one
                // holding each element.
                let cell = name.strip_suffix("[0]").map(str::to_string);
                let name = match &cell {
                    Some(_) => {
                        let item = format!("_js_item{}", self.tmp);
                        self.tmp += 1;
                        item
                    }
                    None => name,
                };
                let line = format!("{p}for {name} in {iterable}:");
                self.note_for_of_raw(&line, format!("{p}for {name} in {}:", right.code));
                out.push(line);
                if let Some(base) = cell {
                    out.push(format!("{}{base} = [{name}]", pad(indent + 1)));
                }
            }
            // J105-SCX (SCR m6, c13): `for (const [k, v = 0] of xs)` (a default, a nested pattern
            // or a rest): each item in a temporary, destructured at the top of the body through
            // its iterator, as a nested array pattern is (`array_pattern_decl`).
            BindingPattern::ArrayPattern(a)
                if a.rest.is_some()
                    || a.elements
                        .iter()
                        .flatten()
                        .any(|e| !matches!(e, BindingPattern::BindingIdentifier(_))) =>
            {
                let item = format!("_js_item{}", self.tmp);
                self.tmp += 1;
                let iterable = for_of_iterable(&f.right, &right, true);
                let line = format!("{p}for {item} in {iterable}:");
                self.note_for_of_raw(&line, format!("{p}for {item} in {}:", right.code));
                out.push(line);
                let saved_pre = std::mem::take(&mut self.pre);
                let saved_indent = std::mem::replace(&mut self.cur_indent, indent + 1);
                let start = out.len();
                let saved_ids = std::mem::take(&mut self.pattern_ids);
                binding_ids(&v.declarations[0].id, &mut self.pattern_ids);
                self.array_pattern_decl(
                    a,
                    PatternSource::Nested(&item, Nest::ForOf),
                    a.span,
                    indent + 1,
                    out,
                );
                self.pattern_ids = saved_ids;
                self.cur_indent = saved_indent;
                let pre = std::mem::replace(&mut self.pre, saved_pre);
                out.splice(start..start, pre);
            }
            BindingPattern::ArrayPattern(a) => {
                let mut names = Vec::new();
                for element in &a.elements {
                    match element {
                        Some(BindingPattern::BindingIdentifier(id)) => {
                            names.push(self.local_py(id.name.as_str()))
                        }
                        // J89-4a: a hole (`[, p]`) binds nothing (each named element is read by
                        // its index, as before).
                        None => names.push("_js_hole".to_string()),
                        _ => {
                            self.refuse(a.span, "destructuring pattern");
                            return;
                        }
                    }
                }
                if a.rest.is_some() {
                    self.refuse(a.span, "destructuring rest element");
                    return;
                }
                let exact = element
                    .tuple
                    .as_ref()
                    .filter(|tuple| tuple.len() == names.len());
                for (i, item) in a.elements.iter().enumerate() {
                    if let Some(BindingPattern::BindingIdentifier(id)) = item {
                        let fact = if element.top {
                            Fact::top()
                        } else {
                            exact
                                .and_then(|tuple| tuple.get(i).cloned())
                                .unwrap_or_default()
                        };
                        self.bind(id.name.as_str(), fact);
                    }
                }
                if names.len() == 2 && is_entries_call(&f.right) {
                    // `.entries()` yields `[index, item]` pairs, so a plain unpack is exact.
                    out.push(format!(
                        "{p}for {}, {} in {}:",
                        names[0], names[1], right.code
                    ));
                } else if exact.is_some() && !right.is_map {
                    // J87: every element is a fresh array of exactly this many items. (J91-3: a
                    // Map's entries are, but `_js_rows` walks a Map without making them.)
                    out.push(format!("{p}for {} in {}:", for_target(&names), right.code));
                } else if right.is_list && !right.top {
                    // J91-2 (#341): a proven list, iterated by Python's own list iterator (as
                    // `_js_rows` iterates it), each item unpacked in the loop: a list of exactly
                    // the pattern's length is its items (what `_js_rows` yields for it), anything
                    // else is `_js_row`, `_js_rows`' answer for that one item. No generator.
                    let wanted: Vec<String> = names
                        .iter()
                        .enumerate()
                        .filter(|(_, name)| *name != "_js_hole")
                        .map(|(i, _)| i.to_string())
                        .collect();
                    self.hot_tmp += 1;
                    let item = format!("_js_r{}", self.hot_tmp);
                    out.push(format!("{p}for {item} in {}:", right.code));
                    out.push(format!(
                        "{p}    {} = {item} if type({item}) is list and len({item}) == {} else _js_row({item}, {}, ({}{}))",
                        for_target(&names),
                        names.len(),
                        names.len(),
                        wanted.join(", "),
                        if wanted.len() == 1 { "," } else { "" }
                    ));
                } else {
                    // J90-P: each item through `_js_rows`, which slices a list long enough at
                    // once and reads anything else as the general lowering did (`_js_get` of
                    // each named index, in order).
                    let wanted: Vec<String> = names
                        .iter()
                        .enumerate()
                        .filter(|(_, name)| *name != "_js_hole")
                        .map(|(i, _)| i.to_string())
                        .collect();
                    // J105-CFX2 (ruling 2): `_js_rows` walks what `_js_for_of` hands back.
                    let rows = |iterable: &str| {
                        format!(
                            "{p}for {} in _js_rows({iterable}, {}, ({}{})):",
                            for_target(&names),
                            names.len(),
                            wanted.join(", "),
                            if wanted.len() == 1 { "," } else { "" }
                        )
                    };
                    let line = rows(&for_of_iterable(&f.right, &right, true));
                    self.note_for_of_raw(&line, rows(&right.code));
                    out.push(line);
                }
            }
            // J105-MA2 (C09): `for (const { a, b: c = d, ...r } of xs)`: each item in a
            // temporary, unpacked at the top of the body as a parameter's object pattern is
            // (`undefined` / `null` throws V8's TypeError worded with the value).
            BindingPattern::ObjectPattern(o) => {
                let item = format!("_js_item{}", self.tmp);
                self.tmp += 1;
                // J105-CFX2 (ruling 2): a value not proven to iterate through `_js_for_of`.
                let iterable = for_of_iterable(&f.right, &right, true);
                let line = format!("{p}for {item} in {iterable}:");
                self.note_for_of_raw(&line, format!("{p}for {item} in {}:", right.code));
                out.push(line);
                let saved_pre = std::mem::take(&mut self.pre);
                let saved_indent = std::mem::replace(&mut self.cur_indent, indent + 1);
                let start = out.len();
                self.object_pattern_decl(
                    o,
                    PatternSource::ForOf(&item, ".for"),
                    o.span,
                    indent + 1,
                    out,
                );
                self.cur_indent = saved_indent;
                let pre = std::mem::replace(&mut self.pre, saved_pre);
                out.splice(start..start, pre);
            }
            other => {
                self.refuse(other.span(), "destructuring pattern");
                return;
            }
        }
        self.breaks.push(BreakTarget::Loop);
        self.body(&f.body, indent + 1, out);
        self.breaks.pop();
    }

    /// GY1: in a unit where a generator yields inside `try ... finally` (`ModuleCtx::gen_closes`), a loop
    /// over a value not proven an array, a string or a Map stands in `with _js_gen_walk(...) as <walk>:`,
    /// which closes a generator the loop leaves early. Answers the loop's indent and what it walks.
    fn closing_walk(
        &mut self,
        source: &Expression<'_>,
        right: Py,
        indent: usize,
        out: &mut Vec<String>,
    ) -> (usize, Py) {
        // J105-PT94: a host's `walk` needs no close.
        if right.walks
            || !self.ctx.gen_closes
            || (right.is_list || right.is_str || right.is_map) && !right.top
        {
            return (indent, right);
        }
        let walk = format!("{WALK}{}", self.tmp);
        self.tmp += 1;
        let items = for_of_iterable(source, &right, false);
        out.push(format!(
            "{}with _js_gen_walk({items}) as {walk}:",
            pad(indent)
        ));
        let right = Py {
            code: walk,
            ..right
        };
        (indent + 1, right)
    }

    /// GY1: a jump to the frame `target`, or a `return` or a `yield` (`None`), leaves or suspends a
    /// `finally` whose `try` yields: what `return()` does then has no Python twin.
    pub(super) fn leaves_gen_finally(&self, target: Option<usize>) -> bool {
        let here = |(depth, frames): &(usize, usize)| {
            *depth == self.rets.len() && target.is_none_or(|at| at < *frames)
        };
        self.gen_finally.iter().any(here)
    }

    /// GY1: what Python's `yield from` takes for `yield* e` (`used`: its value is read). V8 words an operand
    /// that does not iterate by its kind when it is a name or a literal, else as the expression.
    pub(super) fn yield_all(&mut self, y: &YieldExpression<'_>, used: bool) -> Option<String> {
        if self.leaves_gen_finally(None) {
            self.refuse(y.span, GEN_FINALLY_REFUSAL);
            return None;
        }
        let Some(arg) = &y.argument else {
            self.refuse(y.span, "yield* without an operand");
            return None;
        };
        self.generator_call_ok = matches!(strip(arg), Expression::CallExpression(_));
        if !used && let Expression::CallExpression(c) = strip(arg) {
            self.yielded = Some(c.span);
        }
        let value = self.expr(arg);
        self.generator_call_ok = false;
        self.yields += 1;
        if (value.is_list || value.is_str || value.is_map) && !value.top {
            return Some(value.code);
        }
        let text = match strip(arg) {
            Expression::Identifier(_)
            | Expression::ThisExpression(_)
            | Expression::ObjectExpression(_)
            | Expression::NumericLiteral(_)
            | Expression::NullLiteral(_) => "",
            e if !used
                && (e.is_member_expression()
                    || matches!(
                        e,
                        Expression::CallExpression(_) | Expression::NewExpression(_)
                    )) =>
            {
                ", \"yield* (intermediate value)\""
            }
            _ => ", None",
        };
        Some(format!("_js_gen_all({}{text})", value.code))
    }

    /// J105-GY5: `for _js_itemN in <iterable>:` and its item, for a head that is an assignment's pattern.
    /// Answers the item and the loop's indent.
    fn for_of_item(
        &mut self,
        f: &ForOfStatement<'_>,
        indent: usize,
        out: &mut Vec<String>,
    ) -> (String, usize) {
        self.iterates(&f.right);
        self.generator_call_ok = matches!(strip(&f.right), Expression::CallExpression(_));
        self.seal_next(&f.right, Seal::Use);
        let right = self.expr(&f.right);
        self.generator_call_ok = false;
        let (indent, right) = self.closing_walk(&f.right, right, indent, out);
        let item = format!("_js_item{}", self.tmp);
        self.tmp += 1;
        let iterable = for_of_iterable(&f.right, &right, false);
        out.push(format!("{}for {item} in {iterable}:", pad(indent)));
        (item, indent)
    }

    /// J105-CFX2: remember a wrapped for-of line's raw twin (`for_of_raw`), when they differ.
    fn note_for_of_raw(&mut self, line: &str, raw: String) {
        if line != raw {
            self.for_of_raw.insert(line.to_string(), raw);
        }
    }

    /// J105-CF1 (C10): `for (x of xs)`, `x` a name declared outside the loop (a `let`, a `var`, a
    /// parameter, a module `let` a function writes) or a `var` head: Python's `for x in xs:` writes
    /// that one binding each turn, so after the loop it holds the last item (the item of a
    /// `break`), or what it held before when the loop ran no turn, and every closure over it sees
    /// the one binding. An iterable not proven an array, a string or a Map goes through
    /// `_js_for_of`, V8's TypeError for what does not iterate (a plain object's keys are not its
    /// items).
    fn for_of_into(
        &mut self,
        f: &ForOfStatement<'_>,
        name: &str,
        span: Span,
        indent: usize,
        out: &mut Vec<String>,
    ) {
        self.iterates(&f.right);
        self.generator_call_ok = matches!(strip(&f.right), Expression::CallExpression(_));
        self.seal_next(&f.right, Seal::Use);
        let right = self.expr(&f.right);
        self.generator_call_ok = false;
        let (indent, right) = self.closing_walk(&f.right, right, indent, out);
        let p = pad(indent);
        let element = if right.top {
            Fact::top()
        } else if right.is_str {
            Fact::str_()
        } else {
            right.elem.as_deref().cloned().unwrap_or_default()
        };
        let iterable = for_of_iterable(&f.right, &right, false);
        let target = self.local_target(name, span);
        self.bind(name, element);
        out.push(format!("{p}for {} in {iterable}:", target.code));
        self.breaks.push(BreakTarget::Loop);
        self.body(&f.body, indent + 1, out);
        self.breaks.pop();
    }

    /// J105-CF1 (C10): `for (k in o)` -> `for k in _js_for_in(o):`, the keys JS visits, in its
    /// order (`_js_for_in`), each a string. A `const` or `let` head binds per iteration as a
    /// for-of head does (`loop_decls`); a `var` head, a name declared outside (a `let`, a `var`, a
    /// parameter) is the one binding every iteration writes: after the loop it holds the last key
    /// visited, or what it held before when no key was. Any other head is refused.
    pub(super) fn for_in(&mut self, f: &ForInStatement<'_>, indent: usize, out: &mut Vec<String>) {
        let p = pad(indent);
        if self.head_cell_refused(f.span) {
            return;
        }
        let head = match &f.left {
            ForStatementLeft::VariableDeclaration(v)
                if v.declarations.len() == 1 && v.declarations[0].init.is_none() =>
            {
                match &v.declarations[0].id {
                    BindingPattern::BindingIdentifier(id) => Some((
                        id.name.as_str(),
                        id.span,
                        v.kind == VariableDeclarationKind::Var,
                    )),
                    _ => None,
                }
            }
            ForStatementLeft::AssignmentTargetIdentifier(id) => {
                Some((id.name.as_str(), id.span, true))
            }
            _ => None,
        };
        let Some((name, span, existing)) = head else {
            self.refuse(f.left.span(), "for-in");
            return;
        };
        let right = self.expr(&f.right);
        let target = if existing {
            let target = self.local_target(name, span);
            self.bind(name, Fact::str_());
            target.code
        } else {
            let py = self.local_py(name);
            self.bind(name, Fact::str_());
            if let ForStatementLeft::VariableDeclaration(v) = &f.left
                && v.kind == VariableDeclarationKind::Const
                && let Some(key) = self.var_key(name)
            {
                self.consts.insert(key);
            }
            py
        };
        out.push(format!("{p}for {target} in _js_for_in({}):", right.code));
        self.breaks.push(BreakTarget::Loop);
        self.body(&f.body, indent + 1, out);
        self.breaks.pop();
    }

    // ---------------------------------------------------------------- J86: switch

    /// `switch` as an if-chain over `===` on the discriminant, evaluated once. Every case group must
    /// end its body (return, throw, or a trailing `break`, which is dropped); a case that falls
    /// into the next one other than by being empty is refused, and so is a `default` that is not
    /// last.
    pub(super) fn switch(
        &mut self,
        sw: &SwitchStatement<'_>,
        indent: usize,
        out: &mut Vec<String>,
    ) {
        let p = pad(indent);
        // J105-CF1: the labels of a labelled `switch` (`L: switch ...`, `break L`).
        let labels = std::mem::take(&mut self.breaks.next_labels);
        let discriminant = self.expr(&sw.discriminant);
        // J105-CFX (CFR B1): JS reads the discriminant once. A pure atom (a binding read) may
        // stand in for that one read only when nothing can write the binding between the case
        // tests: it is a literal, a binding nothing assigns, or every case test is inert (a
        // literal or a binding read). Otherwise a case test that calls a function writing it
        // would change what later tests compare against (r01, r03, r42).
        let once = is_literal(strip(&sw.discriminant))
            || self.narrowable(&sw.discriminant).is_some()
            || sw
                .cases
                .iter()
                .filter_map(|case| case.test.as_ref())
                .all(inert_case_test);
        let subject = if discriminant.pure && discriminant.prec == ATOM && once {
            discriminant
        } else {
            let tmp = format!("_js_switch{}", self.tmp);
            self.tmp += 1;
            out.push(format!("{p}{tmp} = {}", discriminant.code));
            Py {
                pure: true,
                is_bool: discriminant.is_bool,
                is_num: discriminant.is_num,
                is_double: discriminant.is_double,
                is_str: discriminant.is_str,
                ..Py::atom(tmp)
            }
        };
        // ADLC B3 (#27), R2.15: a `let`/`const` written directly under a case (no braces) is bound
        // for the whole switch body, uninitialized (a ReferenceError to read) until its case runs;
        // Python would raise `UnboundLocalError`. One that another clause mentions is refused; one
        // only its own clause mentions cannot be observed, so it lowers as a plain local.
        for (at, case) in sw.cases.iter().enumerate() {
            for stmt in &case.consequent {
                let Statement::VariableDeclaration(v) = stmt else {
                    continue;
                };
                if v.kind == VariableDeclarationKind::Var {
                    continue;
                }
                let mut names = Vec::new();
                for d in &v.declarations {
                    binding_names(&d.id, &mut names);
                }
                // J105-SCX (SCR M3): a shadowing declaration's local starts as the TDZ mark, and
                // the other clauses read it through `_js_tdz_read` (`other_clause`).
                names.retain(|name| !self.switch_clause.contains_key(&self.local_base(name)));
                // J105-GY3: a member or a key of the name (`x.kind`, `{ kind: 1 }`) mentions no binding.
                let mut others = sw
                    .cases
                    .iter()
                    .enumerate()
                    .filter(|(other, _)| *other != at);
                let shared = others.any(|(_, c)| !self.places(c.span, names.iter()).is_empty());
                if shared {
                    self.refuse(v.span, "declaration shared by the clauses of a switch");
                    return;
                }
            }
        }
        // J105-CF1 (C10): a switch the if-chain cannot lower (a clause that falls through, a
        // `default` before another clause, a `break` that does not end its clause, a `break L`
        // of its label) is lowered by `switch_general`.
        if !switch_is_chain(sw, &labels) {
            self.switch_general(sw, subject, labels, indent, out);
            return;
        }
        let mut pending: Vec<&Expression<'_>> = Vec::new();
        let mut first = true;
        let count = sw.cases.len();
        for (index, case) in sw.cases.iter().enumerate() {
            let Some(test) = &case.test else {
                if index + 1 != count || !pending.is_empty() {
                    self.refuse(
                        case.span,
                        "default that is not the last, separate switch case",
                    );
                    return;
                }
                if first {
                    // A switch with only a default: its body runs unconditionally.
                    self.case_body(&case.consequent, case.span, true, indent, out);
                } else {
                    out.push(format!("{p}else:"));
                    self.case_body(&case.consequent, case.span, true, indent + 1, out);
                }
                return;
            };
            pending.push(test);
            if case.consequent.is_empty() {
                if index + 1 == count {
                    self.refuse(case.span, "empty last switch case");
                }
                continue;
            }
            let mut tests = Vec::new();
            for test in std::mem::take(&mut pending) {
                let value = self.expr(test);
                tests.push(
                    self.strict_eq_py(subject.clone(), value, test, false)
                        .at(OR + 1),
                );
            }
            let keyword = if first { "if" } else { "elif" };
            first = false;
            out.push(format!("{p}{keyword} {}:", tests.join(" or ")));
            self.case_body(
                &case.consequent,
                case.span,
                index + 1 == count,
                indent + 1,
                out,
            );
        }
    }

    /// J105-CF1 (C10): a `switch` as JS runs it. The case tests are evaluated in source order (the
    /// `default` skipped) until one is strictly equal to the discriminant, and pick the clause
    /// that runs first (`_js_caseN`; a run of empty clauses picks the clause they fall into);
    /// none: the `default`'s, or past the last clause. Every non-empty clause `k` then runs when
    /// `_js_caseN <= k`, so control falls from one clause into the next, as JS's does:
    ///
    /// ```text
    /// if <s === a>: _js_caseN = 0
    /// elif <s === b or s === c>: _js_caseN = 2
    /// else: _js_caseN = <default's clause>
    /// if _js_caseN <= 0: <clause 0>
    /// if _js_caseN <= 2: <clause 2>
    /// ```
    ///
    /// A `break` that ends a clause (its last statement, or the last of its only block) sets
    /// `_js_caseN` past the last clause. Any other `break` of the switch (inside an `if`, a
    /// `try`, a block, or `break L` of its label) needs a loop to leave: the clauses then sit in
    /// `while True:` ... `break`, a Python loop whose `break` is the switch's (`jump`, which
    /// makes a `continue` of an enclosing loop leave it by a flag).
    fn switch_general(
        &mut self,
        sw: &SwitchStatement<'_>,
        subject: Py,
        labels: Vec<String>,
        indent: usize,
        out: &mut Vec<String>,
    ) {
        let p = pad(indent);
        let count = sw.cases.len();
        // The clause each clause's match runs first: itself, or the next non-empty one.
        let mut runs = vec![count; count];
        let mut next = count;
        for (index, case) in sw.cases.iter().enumerate().rev() {
            if !case.consequent.is_empty() {
                next = index;
            }
            runs[index] = next;
        }
        // The `break`s of the switch that end their clause (dropped), and whether any other one
        // needs the loop.
        let tails: Vec<bool> = sw
            .cases
            .iter()
            .map(|case| tail_break(&case.consequent).is_some())
            .collect();
        let looped = sw.cases.iter().zip(&tails).any(|(case, &tail)| {
            let all: usize = case
                .consequent
                .iter()
                .map(|s| breaks_of(s, &labels, true))
                .sum();
            all > usize::from(tail)
        });
        let index = format!("_js_case{}", self.tmp);
        self.tmp += 1;
        let fallback = sw
            .cases
            .iter()
            .position(|case| case.test.is_none())
            .map_or(count, |at| runs[at]);
        let mut first = true;
        let mut group: Vec<&Expression<'_>> = Vec::new();
        let tests: Vec<(usize, &Expression<'_>)> = sw
            .cases
            .iter()
            .enumerate()
            .filter_map(|(at, case)| case.test.as_ref().map(|t| (runs[at], t)))
            .collect();
        for (at, &(run, test)) in tests.iter().enumerate() {
            group.push(test);
            if tests.get(at + 1).is_some_and(|&(r, _)| r == run) {
                continue;
            }
            let mut parts = Vec::new();
            for test in std::mem::take(&mut group) {
                let value = self.expr(test);
                parts.push(
                    self.strict_eq_py(subject.clone(), value, test, false)
                        .at(OR + 1),
                );
            }
            let keyword = if first { "if" } else { "elif" };
            first = false;
            out.push(format!("{p}{keyword} {}:", parts.join(" or ")));
            out.push(format!("{p}    {index} = {run}"));
        }
        if first {
            out.push(format!("{p}{index} = {fallback}"));
        } else {
            out.push(format!("{p}else:"));
            out.push(format!("{p}    {index} = {fallback}"));
        }
        let inner = if looped {
            out.push(format!("{p}while True:"));
            indent + 1
        } else {
            indent
        };
        let last = sw
            .cases
            .iter()
            .rposition(|case| !case.consequent.is_empty());
        self.breaks.push_frame(BreakTarget::Switch, labels, looped);
        for (at, case) in sw.cases.iter().enumerate() {
            if case.consequent.is_empty() {
                continue;
            }
            out.push(format!("{}if {index} <= {at}:", pad(inner)));
            let start = out.len();
            match tail_break(&case.consequent).filter(|_| !looped) {
                Some(body) => {
                    match body {
                        TailBreak::Statements(statements) => {
                            for s in statements {
                                self.stmt(s, inner + 1, out);
                            }
                        }
                        TailBreak::Block(statements) => self.block(statements, inner + 1, out),
                    }
                    if Some(at) != last {
                        out.push(format!("{}{index} = {count}", pad(inner + 1)));
                    }
                }
                None => {
                    for s in &case.consequent {
                        self.stmt(s, inner + 1, out);
                    }
                }
            }
            if out.len() == start {
                out.push(format!("{}pass", pad(inner + 1)));
            }
        }
        self.breaks.pop();
        if looped {
            out.push(format!("{}break", pad(inner)));
        }
    }

    /// One case's body. ADLC B3 (#27), R2.15: it ends in an unlabelled `break` (dropped) or an
    /// exit; or is one block statement whose own statements do (lowered in the block's scope, the
    /// trailing `break` dropped); or is the `last` clause, which running off the end leaves the
    /// switch as `break` does. A non-last clause that falls through stays refused.
    fn case_body(
        &mut self,
        body: &[Statement<'_>],
        span: Span,
        last: bool,
        indent: usize,
        out: &mut Vec<String>,
    ) {
        let statements = match body.last() {
            Some(Statement::BreakStatement(b)) if b.label.is_none() => &body[..body.len() - 1],
            // An unlabelled `continue` leaves the case for the enclosing loop's next turn.
            Some(Statement::ContinueStatement(c)) if c.label.is_none() => body,
            Some(Statement::BlockStatement(b)) if body.len() == 1 && block_leaves_case(&b.body) => {
                self.breaks.push(BreakTarget::Switch);
                let start = out.len();
                let inner = match b.body.last() {
                    Some(Statement::BreakStatement(_)) => &b.body[..b.body.len() - 1],
                    _ => &b.body[..],
                };
                self.block(inner, indent, out);
                if out.len() == start {
                    out.push(format!("{}pass", pad(indent)));
                }
                self.breaks.pop();
                return;
            }
            _ if last || ends_in_exit(body) => body,
            _ => {
                self.refuse(span, "switch case that falls through");
                return;
            }
        };
        self.breaks.push(BreakTarget::Switch);
        let start = out.len();
        for s in statements {
            self.stmt(s, indent, out);
        }
        if out.len() == start {
            out.push(format!("{}pass", pad(indent)));
        }
        self.breaks.pop();
    }
}

/// J103-U2: `s` never falls through: it exits (`exits`), or ends in an unlabelled `continue` or
/// `break` (the caller is not directly in a `switch` case).
fn leaves(s: &Statement<'_>) -> bool {
    match s {
        Statement::ContinueStatement(c) => c.label.is_none(),
        Statement::BreakStatement(b) => b.label.is_none(),
        Statement::BlockStatement(b) => b.body.last().is_some_and(leaves),
        other => exits(other),
    }
}

/// J105-CF1: a clause's statements without the unlabelled `break` that ends it: the clause's
/// last statement, or the last statement of the clause's only statement, a block.
enum TailBreak<'b, 'a> {
    Statements(&'b [Statement<'a>]),
    Block(&'b [Statement<'a>]),
}

fn tail_break<'b, 'a>(body: &'b [Statement<'a>]) -> Option<TailBreak<'b, 'a>> {
    match body {
        [rest @ .., Statement::BreakStatement(b)] if b.label.is_none() => {
            Some(TailBreak::Statements(rest))
        }
        [Statement::BlockStatement(block)] => match &block.body[..] {
            [rest @ .., Statement::BreakStatement(b)] if b.label.is_none() => {
                // The block's own statements, scoped as the block (`block`); an empty rest has no
                // first statement to key the block by, and no declaration either.
                Some(if rest.is_empty() {
                    TailBreak::Statements(rest)
                } else {
                    TailBreak::Block(&block.body[..block.body.len() - 1])
                })
            }
            _ => None,
        },
        _ => None,
    }
}

/// J105-CF1: how many `break`s in `s` leave the statement `s` is (part of) the body of: an
/// unlabelled one not inside a nested loop or `switch` (when `unlabelled`), a `break L` with `L`
/// one of `labels` at any depth. A function body is not entered (no jump leaves one).
fn breaks_of(s: &Statement<'_>, labels: &[String], unlabelled: bool) -> usize {
    let all = |stmts: &[Statement<'_>], unlabelled: bool| -> usize {
        stmts.iter().map(|s| breaks_of(s, labels, unlabelled)).sum()
    };
    match s {
        Statement::BreakStatement(b) => match &b.label {
            Some(l) => usize::from(labels.iter().any(|x| x == l.name.as_str())),
            None => usize::from(unlabelled),
        },
        Statement::BlockStatement(b) => all(&b.body, unlabelled),
        Statement::IfStatement(i) => {
            breaks_of(&i.consequent, labels, unlabelled)
                + i.alternate
                    .as_ref()
                    .map_or(0, |a| breaks_of(a, labels, unlabelled))
        }
        Statement::LabeledStatement(l) => breaks_of(&l.body, labels, unlabelled),
        Statement::TryStatement(t) => {
            all(&t.block.body, unlabelled)
                + t.handler
                    .as_ref()
                    .map_or(0, |h| all(&h.body.body, unlabelled))
                + t.finalizer.as_ref().map_or(0, |f| all(&f.body, unlabelled))
        }
        Statement::WhileStatement(w) => breaks_of(&w.body, labels, false),
        Statement::DoWhileStatement(w) => breaks_of(&w.body, labels, false),
        Statement::ForStatement(f) => breaks_of(&f.body, labels, false),
        Statement::ForOfStatement(f) => breaks_of(&f.body, labels, false),
        Statement::ForInStatement(f) => breaks_of(&f.body, labels, false),
        Statement::SwitchStatement(sw) => sw
            .cases
            .iter()
            .map(|case| all(&case.consequent, false))
            .sum(),
        _ => 0,
    }
}

/// GY1: the names `closing_walk` binds.
const WALK: &str = "_js_walk";

/// GY1: `leaves_gen_finally`.
pub(super) const GEN_FINALLY_REFUSAL: &str =
    "yield, return or jump inside the finally of a try that yields";

/// J105-CF1 (C10), J105-CFX2: what a for-of iterates. A value proven an array, a string or a Map
/// is itself; anything else goes through `_js_for_of`, which hands back the value when it iterates
/// and throws V8's TypeError when not (`xs is not iterable`; a call `f is not a function or its
/// return value is not iterable`; a literal operand V8 prints as its value), so a plain object's
/// keys are never its items and Python's own `'int' object is not iterable` never shows.
/// `fast` (a declaration head, J105-CFX2): an operand that is a bare Python name tests its exact
/// type against `_JS_FOR_OF_TYPES` (an array, a string, a Map, a Set, a generator, a live
/// iterator) inline first, so such a loop pays no call (the hot-loop cost of ruling 2 stays
/// within 5%); any other value, and any other operand, goes through `_js_for_of`.
/// J105-AS2: the operand of `for await` / `yield*` as V8 prints it in its TypeError (a Python
/// string literal, or `None` for a form the subset does not model) and whether it is a call.
pub(super) fn iter_operand_text(source: &Expression<'_>) -> (String, &'static str) {
    // V8 words a call `f(...)` here (`f(...) is not a function or its return value is not async
    // iterable`), where its sync for-of words it `f`.
    if let Expression::CallExpression(c) = strip(source) {
        let text = callee_text(&c.callee)
            .filter(|t| !t.contains("(...)"))
            .map_or("None".to_string(), |t| py_str(&format!("{t}(...)")));
        return (text, "True");
    }
    let (text, call) = match strip(source) {
        Expression::CallExpression(c) => (callee_text(&c.callee), "True"),
        other => (literal_text(other).or_else(|| callee_text(other)), "False"),
    };
    let text = text
        .filter(|t| !t.contains("(...)"))
        .map_or("None".to_string(), |t| py_str(&t));
    (text, call)
}

fn for_of_iterable(source: &Expression<'_>, right: &Py, fast: bool) -> String {
    if (right.is_list || right.is_str || right.is_map) && !right.top
        || right.walks
        || right.code.starts_with(WALK)
    {
        return right.code.clone();
    }
    let (text, call) = match strip(source) {
        Expression::CallExpression(c) => (callee_text(&c.callee), "True"),
        // J105-CFX (CFR m2): V8 prints a literal operand as its value.
        other => (literal_text(other).or_else(|| callee_text(other)), "False"),
    };
    let text = text
        .filter(|t| !t.contains("(...)"))
        .map_or("None".to_string(), |t| py_str(&t));
    let wrapped = format!("_js_for_of({}, {text}, {call})", right.code);
    let bare = !right.code.is_empty()
        && right
            .code
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_')
        && !right.code.as_bytes()[0].is_ascii_digit();
    if fast && bare {
        format!(
            "({0} if type({0}) in _JS_FOR_OF_TYPES else {wrapped})",
            right.code
        )
    } else {
        wrapped
    }
}

/// J105-CFX (CFR r32): V8's text for a declaration's array-pattern initializer that does not
/// iterate, when V8 names it: a bare name (`n`), or a call of one (`mk()`: `true`, worded as a
/// call). A type assertion is no part of the JS V8 runs; parentheses, a member or anything else
/// V8 words by the value's kind (`None`).
fn bare_name_text(e: &Expression<'_>) -> Option<(String, bool)> {
    let bare = |e: &Expression<'_>| match e {
        Expression::Identifier(id) => Some(id.name.to_string()),
        _ => None,
    };
    match strip_ts(e) {
        Expression::Identifier(id) => Some((id.name.to_string(), false)),
        Expression::CallExpression(c) if !c.optional => Some((bare(strip_ts(&c.callee))?, true)),
        _ => None,
    }
}

/// J105-SCX (SCR m1): how V8 names an array pattern's initializer that does not iterate:
/// a bare name or a call of one (`bare_name_text`), a literal (`literal_text`) or an object
/// literal (`v8_render`) as its source; anything else, a parenthesized one included, by the
/// value's kind (`None`).
pub(super) fn pattern_init_text(init: &Expression<'_>) -> Option<(String, bool)> {
    if let Some(found) = bare_name_text(init) {
        return Some(found);
    }
    match strip_ts(init) {
        Expression::ParenthesizedExpression(_) => None,
        Expression::ObjectExpression(_) => v8_render(init).map(|t| (t, false)),
        _ => literal_text(init).map(|t| (t, false)),
    }
}

/// J105-CFX (CFR B1): a `switch` case test that runs no code of the program, so it cannot write
/// the discriminant's binding: a literal, a binding read, or `-` / `+` / `!` / `typeof` / `void`
/// of one. A member read is not one (a getter runs code).
fn inert_case_test(e: &Expression<'_>) -> bool {
    match strip(e) {
        Expression::Identifier(_) => true,
        Expression::UnaryExpression(u) => {
            matches!(
                u.operator,
                UnaryOperator::UnaryNegation
                    | UnaryOperator::UnaryPlus
                    | UnaryOperator::LogicalNot
                    | UnaryOperator::Typeof
                    | UnaryOperator::Void
            ) && inert_case_test(&u.argument)
        }
        other => is_literal(other),
    }
}

/// J105-CF1: whether `switch` (J86, ADLC B3 R2.15) lowers `sw` as an if-chain: every clause
/// ends (`return`, `throw`, `continue`, a trailing `break` it drops, or the last clause running
/// off its end) or is empty and groups with the next; a `default`, if any, is the last clause and
/// not grouped; no other `break` leaves the switch (`labels`: none names it).
fn switch_is_chain(sw: &SwitchStatement<'_>, labels: &[String]) -> bool {
    let count = sw.cases.len();
    let mut pending = false;
    for (index, case) in sw.cases.iter().enumerate() {
        let last = index + 1 == count;
        if case.test.is_none() && (!last || pending) {
            return false;
        }
        let body = &case.consequent[..];
        if body.is_empty() {
            if last {
                return false;
            }
            pending = true;
            continue;
        }
        pending = false;
        let kept: &[Statement<'_>] = match body.last() {
            Some(Statement::BreakStatement(b)) if b.label.is_none() => &body[..body.len() - 1],
            Some(Statement::ContinueStatement(c)) if c.label.is_none() => body,
            Some(Statement::BlockStatement(b)) if body.len() == 1 && block_leaves_case(&b.body) => {
                match b.body.last() {
                    Some(Statement::BreakStatement(_)) => &b.body[..b.body.len() - 1],
                    _ => &b.body[..],
                }
            }
            _ if last || ends_in_exit(body) => body,
            _ => return false,
        };
        if kept.iter().any(|s| breaks_of(s, labels, true) > 0) {
            return false;
        }
    }
    true
}

/// A block that is a whole case body: it ends in an unlabelled `break` or in an exit.
fn block_leaves_case(stmts: &[Statement<'_>]) -> bool {
    matches!(stmts.last(), Some(Statement::BreakStatement(b)) if b.label.is_none())
        || matches!(stmts.last(), Some(Statement::ContinueStatement(c)) if c.label.is_none())
        || ends_in_exit(stmts)
}

pub(super) fn ends_in_exit(stmts: &[Statement<'_>]) -> bool {
    stmts.last().is_some_and(exits)
}

pub(super) fn exits(s: &Statement<'_>) -> bool {
    match s {
        Statement::ReturnStatement(_) | Statement::ThrowStatement(_) => true,
        Statement::BlockStatement(b) => ends_in_exit(&b.body),
        // J87-3: both the block and the handler exit (a `finally` is refused).
        Statement::TryStatement(t) => {
            t.finalizer.is_none()
                && ends_in_exit(&t.block.body)
                && t.handler
                    .as_ref()
                    .is_some_and(|h| ends_in_exit(&h.body.body))
        }
        Statement::IfStatement(i) => {
            exits(&i.consequent) && i.alternate.as_ref().is_some_and(exits)
        }
        _ => false,
    }
}

/// J87-3: a `continue` in `s` that continues the loop `s` is the body of (not one inside a nested
/// loop, whose own `continue` it is). J105-CF1: an unlabelled one; a `continue L` continues the
/// loop `L` names (`continues_to`).
pub(super) fn continues_out(s: &Statement<'_>) -> bool {
    match s {
        Statement::ContinueStatement(c) => c.label.is_none(),
        Statement::BlockStatement(b) => b.body.iter().any(continues_out),
        Statement::IfStatement(i) => {
            continues_out(&i.consequent) || i.alternate.as_ref().is_some_and(continues_out)
        }
        Statement::LabeledStatement(l) => continues_out(&l.body),
        Statement::SwitchStatement(sw) => sw
            .cases
            .iter()
            .any(|case| case.consequent.iter().any(continues_out)),
        Statement::TryStatement(t) => {
            t.block.body.iter().any(continues_out)
                || t.handler
                    .as_ref()
                    .is_some_and(|h| h.body.body.iter().any(continues_out))
                || t.finalizer
                    .as_ref()
                    .is_some_and(|f| f.body.iter().any(continues_out))
        }
        _ => false,
    }
}

/// J105-CF1: a `continue L` in `s`, `L` one of `labels` (the labels of the loop `s` is the body
/// of), at any depth: nested loops included, function bodies not.
pub(super) fn continues_to(s: &Statement<'_>, labels: &[String]) -> bool {
    if labels.is_empty() {
        return false;
    }
    let any = |stmts: &[Statement<'_>]| stmts.iter().any(|s| continues_to(s, labels));
    match s {
        Statement::ContinueStatement(c) => c
            .label
            .as_ref()
            .is_some_and(|l| labels.iter().any(|x| x == l.name.as_str())),
        Statement::BlockStatement(b) => any(&b.body),
        Statement::IfStatement(i) => {
            continues_to(&i.consequent, labels)
                || i.alternate
                    .as_ref()
                    .is_some_and(|a| continues_to(a, labels))
        }
        Statement::LabeledStatement(l) => continues_to(&l.body, labels),
        Statement::TryStatement(t) => {
            any(&t.block.body)
                || t.handler.as_ref().is_some_and(|h| any(&h.body.body))
                || t.finalizer.as_ref().is_some_and(|f| any(&f.body))
        }
        Statement::WhileStatement(w) => continues_to(&w.body, labels),
        Statement::DoWhileStatement(w) => continues_to(&w.body, labels),
        Statement::ForStatement(f) => continues_to(&f.body, labels),
        Statement::ForOfStatement(f) => continues_to(&f.body, labels),
        Statement::ForInStatement(f) => continues_to(&f.body, labels),
        Statement::SwitchStatement(sw) => sw.cases.iter().any(|case| any(&case.consequent)),
        _ => false,
    }
}

/// J105-LM7c: a for-of head's array pattern as a Python unpacking target: `a, b`, `a,` (one name
/// alone would bind the whole item) and `[]` (a pattern of nothing, which Python spells no other
/// way in a `for` head).
pub(super) fn for_target(names: &[String]) -> String {
    match names {
        [] => "[]".to_string(),
        [one] => format!("{one},"),
        many => many.join(", "),
    }
}
