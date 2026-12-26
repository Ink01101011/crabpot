//! C-style loops and their fast-loop analysis (split out of `src/lower.rs` by J105-LS; no logic changed).

use super::*;

mod ints;

/// J89-3: what `fast_loop_plan` found in a counted loop's body.
#[derive(Default)]
struct LoopScan {
    var: String,
    assigned: HashSet<String>,
    declared: HashSet<String>,
    typed: HashSet<String>,
    plain: HashSet<String>,
    numeric: BTreeSet<String>,
    pushed: HashSet<String>,
    filled: HashSet<String>,
    /// J90-P: plain arrays whose `.length` the body reads (source names).
    measured: HashSet<String>,
    /// J90-P3: the variables of counted loops nested in the body.
    loop_vars: HashSet<String>,
    /// J90-P3: per plain array read at `i + c`, the largest `c` (0 for `x[i]`).
    offsets: HashMap<String, u64>,
    /// J90-P3: plain arrays some read of which is an operand of arithmetic or a comparison
    /// (directly, or through a `const` the body declares from it): their elements are checked
    /// numbers. The others are only bounds-checked and read as they are.
    numeric_arrays: HashSet<String>,
    /// J90-P3: a `const` the body declares from `x[i + c]`, by name: the array `x`.
    from_read: HashMap<String, String>,
    /// J90-P3: the expression `scan_expr` is about to walk is a SINK, where a value is only
    /// stored or tested and no code can run on it: an array literal's element, `push`'s argument,
    /// an `if` test, a `const` initializer. Anywhere else, reading an element (or a `const` read
    /// from one) makes its array `numeric_arrays`.
    sink: bool,
    /// J105-LMX2: a function of the host is called.
    host: bool,
}

/// J89-3: a counted loop `fast_loop` versions: the bound's Python code, and the guard's parts.
struct LoopPlan {
    var: String,
    bound: String,
    bound_name: Option<String>,
    typed: BTreeSet<String>,
    plain: BTreeSet<String>,
    filled: BTreeSet<String>,
    /// J90-P: plain arrays whose `.length` the body reads, checked lists before the loop.
    measured: BTreeSet<String>,
    /// J90-P3: the stride (`i += S`), 1 for `i += 1` / `i++`.
    step: u64,
    /// J90-P3: per plain array, the largest offset `c` of a read `x[i + c]`.
    offsets: BTreeMap<String, u64>,
    /// J90-P3: plain arrays read only as values (never an operand): bounds-checked, not
    /// `_js_doubles`-checked, and each read proves nothing about its element.
    pass: BTreeSet<String>,
    speculated: Vec<String>,
    carried: Vec<String>,
    declared: HashSet<String>,
}

/// J105-SC1: a capture of a `for (let ...;;)` head binding (name, declaration end, the function's
/// span, the ranges of the loops between the head's loop and the function).
pub(super) type HeadCapture = (String, u32, Span, Vec<(u32, u32)>);
impl<'s> Lowerer<'s> {
    /// J87-3: `for (let i = a; test; i -= 1) body` -> `i = a` / `while test:` / body / update. The
    /// init must be a `let` declaration (or absent), the update an assignment (or absent). A
    /// `continue` that would leave the body is refused: in JS it runs the update, and a Python
    /// `continue` would skip it. Closures in the body are refused as in any loop.
    pub(super) fn c_for(&mut self, f: &ForStatement<'_>, indent: usize, out: &mut Vec<String>) {
        // J105-PT4: a counted loop of whole numbers over bytes or code units.
        if self.head_cells(f).is_empty()
            && let Some(plan) = self.int_loop_plan(f)
        {
            self.int_loop(f, plan, indent, out);
            return;
        }
        // J89-3: a counted loop over arrays it indexes by its variable gets a proven copy.
        if self.head_cells(f).is_empty()
            && let Some(plan) = self.fast_loop_plan(f)
        {
            let Some(ForStatementInit::VariableDeclaration(v)) = &f.init else {
                unreachable!("fast_loop_plan matched a let init")
            };
            self.var_decl(v, indent, out);
            self.fast_loop(f, plan, indent, out);
            return;
        }
        self.c_for_loop(f, indent, out);
    }

    /// J105-SCX (SCR M2): a `for-in` head, or a `for-of` head other than a name, whose binding
    /// would have a per-iteration cell: refused, as before cells (its function binds a copy).
    pub(super) fn head_cell_refused(&mut self, span: Span) -> bool {
        let cells = self
            .head_renames
            .get(&span.start)
            .is_some_and(|r| r.iter().any(|(_, py)| self.cell_py.contains(py)));
        if cells {
            self.refuse_loop_def(
                span,
                "it reads or writes a binding of this loop head that a later write changes",
            );
        }
        cells
    }

    /// J105-SCX (SCR M2): the per-iteration cells of `f`'s head bindings (`rename_cells`).
    fn head_cells(&self, f: &ForStatement<'_>) -> Vec<String> {
        self.head_renames
            .get(&f.span.start)
            .into_iter()
            .flatten()
            .filter(|(_, py)| self.cell_py.contains(py))
            .map(|(_, py)| py.clone())
            .collect()
    }

    /// `c_for` after its init: the loop itself.
    fn c_for_loop(&mut self, f: &ForStatement<'_>, indent: usize, out: &mut Vec<String>) {
        let p = pad(indent);
        if f.init.is_none() && f.test.is_none() && f.update.is_none() {
            out.push(format!("{p}while True:"));
            self.breaks.push(BreakTarget::Loop);
            self.body(&f.body, indent + 1, out);
            self.breaks.pop();
            return;
        }
        match &f.init {
            None => {}
            Some(ForStatementInit::VariableDeclaration(_)) if self.fast_init_done => {
                self.fast_init_done = false;
            }
            Some(ForStatementInit::VariableDeclaration(v))
                if matches!(
                    v.kind,
                    VariableDeclarationKind::Let
                        | VariableDeclarationKind::Const
                        | VariableDeclarationKind::Var
                ) =>
            {
                // A `const` head is one binding for all iterations, and nothing writes it.
                self.var_decl(v, indent, out);
            }
            // J105-MS1: an expression init (`for (i = n; ...)`) runs once before the loop, as
            // the statement it is.
            Some(other) if other.as_expression().is_some() => {
                let init = other.as_expression().expect("checked");
                self.expr_statement(init, indent, out);
            }
            Some(other) => {
                self.refuse(
                    other.span(),
                    "C-style for loop init other than a let declaration",
                );
                return;
            }
        }
        // J89-2: `i++` / `++i` / `i--` / `--i` as the update (its value unused): `i` becomes
        // ToNumeric(i) + 1 (- 1), never a string concatenation (`_js_inc`).
        enum Update<'b, 'a> {
            Inc(&'b UpdateExpression<'a>),
            Assign(&'b AssignmentExpression<'a>),
        }
        // ADLC B3 (#27): `i++, j--`: each operand an update or assignment, run in order.
        let mut updates = Vec::new();
        match &f.update {
            None => {}
            Some(e) => {
                let operands: Vec<&Expression<'_>> = match strip_parens(e) {
                    Expression::SequenceExpression(seq) => seq.expressions.iter().collect(),
                    other => vec![other],
                };
                for operand in operands {
                    match strip_parens(operand) {
                        Expression::UpdateExpression(u) => updates.push(Update::Inc(u)),
                        Expression::AssignmentExpression(a) => updates.push(Update::Assign(a)),
                        other => {
                            self.refuse(
                                other.span(),
                                "C-style for loop update other than an assignment",
                            );
                            return;
                        }
                    }
                }
            }
        };
        let test = match &f.test {
            Some(test) => self.condition(test),
            None => "True".to_string(),
        };
        // J91-1 (#341): a counted loop's variable is an index in its body (`counter`), and its
        // update is Python's int `+` of the stride.
        // J105-SCX (SCR M2): the next iteration's cell of a head binding, a copy of this one's,
        // made before the update (JS's CreatePerIterationEnvironment).
        let copies: Vec<String> = self
            .head_cells(f)
            .into_iter()
            .map(|py| format!("{py} = [{py}[0]]"))
            .collect();
        let counter = if copies.is_empty() {
            self.counter(f)
        } else {
            None
        };
        let narrowed = self.narrow.len();
        if let Some((key, _, _, _)) = &counter {
            self.narrow.push((key.clone(), Fact::idx()));
        }
        if !continues_out(&f.body) && !continues_to(&f.body, &self.breaks.labels) {
            out.push(format!("{p}while {test}:"));
            self.breaks.push(BreakTarget::Loop);
            self.body(&f.body, indent + 1, out);
            self.breaks.pop();
            self.narrow.truncate(narrowed);
            for copy in &copies {
                out.push(format!("{}{copy}", pad(indent + 1)));
            }
            match &counter {
                Some((_, name, step, span)) => {
                    self.counter_step(name, *step, *span, indent + 1, out)
                }
                None => {
                    for u in &updates {
                        match u {
                            Update::Inc(u) => self.update_stmt(u, indent + 1, out),
                            Update::Assign(a) => self.assignment(a, indent + 1, out),
                        }
                    }
                }
            }
            return;
        }
        // J89-4a: a `continue` that leaves the body runs the update and then the test, as JS's
        // `for` does. The update moves to the top of every iteration but the first, so a Python
        // `continue` reaches it: `first = True` / `while True:` / `if first: first = False` /
        // `else: <update>` / `if not (<test>): break` / the body.
        let first = format!("_js_first{}", self.tmp);
        self.tmp += 1;
        let (inner, deep) = (pad(indent + 1), pad(indent + 2));
        let mut body = Vec::new();
        self.breaks.push(BreakTarget::Loop);
        self.body(&f.body, indent + 1, &mut body);
        self.breaks.pop();
        self.narrow.truncate(narrowed);
        let mut step: Vec<String> = copies.iter().map(|c| format!("{deep}{c}")).collect();
        match &counter {
            Some((_, name, stride, span)) => {
                self.counter_step(name, *stride, *span, indent + 2, &mut step)
            }
            None => {
                for u in &updates {
                    match u {
                        Update::Inc(u) => self.update_stmt(u, indent + 2, &mut step),
                        Update::Assign(a) => self.assignment(a, indent + 2, &mut step),
                    }
                }
            }
        }
        if step.is_empty() {
            step.push(format!("{deep}pass"));
        }
        out.push(format!("{p}{first} = True"));
        out.push(format!("{p}while True:"));
        out.push(format!("{inner}if {first}:"));
        out.push(format!("{deep}{first} = False"));
        out.push(format!("{inner}else:"));
        out.extend(step);
        if test != "True" {
            out.push(format!("{inner}if not ({test}):"));
            out.push(format!("{deep}break"));
        }
        out.extend(body);
    }

    /// J91-1 (#341): `for (let i = L; i < B; i += S)` (or `i = i + S`, `i++`, `++i`) is a COUNTED
    /// loop when `L` is a whole literal in `[0, IDX_MAX]`, `S` a whole literal in `[1, 2**20]`, `B`
    /// an expression `idx_bound` proves an index wherever the test reads it, and the update is the
    /// only assignment to `i` inside the statement (`Assume::assign_spans`; the `let` is scoped to
    /// the statement, so the body, its closures and the test assign it nowhere). Then in the body `0 <= i < B <= IDX_MAX`: `i` starts at `L >= 0`,
    /// only the update moves it, upward, and the body runs only where the test just held. `i` is an
    /// int throughout (an int literal, then an int plus an int), and the update's `i + S` is at most
    /// `IDX_MAX - 1 + 2**20 < 2**53`, so Python's int `+` is the double sum JS computes. The key,
    /// source name, stride and the update target's span start.
    fn counter(&mut self, f: &ForStatement<'_>) -> Option<(Key, String, u64, u32)> {
        let Some(ForStatementInit::VariableDeclaration(v)) = &f.init else {
            return None;
        };
        if v.kind != VariableDeclarationKind::Let || v.declarations.len() != 1 {
            return None;
        }
        let d = &v.declarations[0];
        let BindingPattern::BindingIdentifier(id) = &d.id else {
            return None;
        };
        let name = id.name.as_str();
        let whole = |e: &Expression<'_>, lo: f64, hi: f64| {
            matches!(strip(e), Expression::NumericLiteral(n)
                if n.value.fract() == 0.0 && n.value >= lo && n.value <= hi)
        };
        if !d
            .init
            .as_ref()
            .is_some_and(|e| whole(e, 0.0, crate::types::IDX_MAX as f64))
        {
            return None;
        }
        let Some(Expression::BinaryExpression(test)) = f.test.as_ref().map(strip) else {
            return None;
        };
        if test.operator != BinaryOperator::LessThan
            || !matches!(strip(&test.left), Expression::Identifier(l) if l.name == name)
            || !self.idx_bound(&test.right)
        {
            return None;
        }
        let is_var =
            |e: &Expression<'_>| matches!(strip(e), Expression::Identifier(x) if x.name == name);
        let stride = |e: &Expression<'_>| -> Option<u64> {
            whole(e, 1.0, (1u64 << 20) as f64).then(|| match strip(e) {
                Expression::NumericLiteral(n) => n.value as u64,
                _ => unreachable!("whole matched a literal"),
            })
        };
        let (step, span) = match f.update.as_ref()? {
            Expression::UpdateExpression(u) if u.operator == UpdateOperator::Increment => {
                match &u.argument {
                    SimpleAssignmentTarget::AssignmentTargetIdentifier(x) if x.name == name => {
                        (1, x.span.start)
                    }
                    _ => return None,
                }
            }
            Expression::AssignmentExpression(a) => {
                let AssignmentTarget::AssignmentTargetIdentifier(x) = &a.left else {
                    return None;
                };
                if x.name != name {
                    return None;
                }
                // J105-LM5e: another row of `+` is written by the update as it stands.
                if !rows::native_step() {
                    return None;
                }
                let step = match a.operator {
                    AssignmentOperator::Addition => stride(&a.right)?,
                    AssignmentOperator::Assign => match strip(&a.right) {
                        Expression::BinaryExpression(b)
                            if b.operator == BinaryOperator::Addition && is_var(&b.left) =>
                        {
                            stride(&b.right)?
                        }
                        _ => return None,
                    },
                    _ => return None,
                };
                (step, x.span.start)
            }
            _ => return None,
        };
        // The `let` of a `for` is visible only inside the statement, so an assignment to this
        // binding lies inside its span; one there to another binding of the name (a nested `let i`
        // shares the function's key) only makes the test fail, which is safe.
        let key = self.var_key(name)?;
        let (lo, hi) = (f.span.start, f.span.end);
        let only = self.assume.assign_spans.get(&key).is_some_and(|spans| {
            let inside: Vec<u32> = spans.range(lo..hi).copied().collect();
            inside == [span]
        });
        only.then(|| (key, name.to_string(), step, span))
    }

    /// J91-1: a counted loop's bound is an index wherever the test reads it: a whole literal in
    /// `[0, IDX_MAX]`, a name (local or module `const`) proven one, or `.length` of a name proven a
    /// list or a `str` (`len_idx`). A binding's fact holds at every read, the test's included.
    fn idx_bound(&mut self, e: &Expression<'_>) -> bool {
        let fact_of = |me: &mut Self, name: &str| -> Option<Fact> {
            let key = me.var_key(name)?;
            me.current(&key).filter(|f| !f.top)
        };
        match strip(e) {
            Expression::NumericLiteral(n) => {
                n.value.fract() == 0.0 && n.value >= 0.0 && n.value <= crate::types::IDX_MAX as f64
            }
            Expression::Identifier(id) => fact_of(self, id.name.as_str()).is_some_and(|f| f.idx),
            Expression::StaticMemberExpression(m) if m.property.name == "length" => {
                match strip(&m.object) {
                    Expression::Identifier(id) if self.typed_array(&m.object).is_none() => {
                        fact_of(self, id.name.as_str()).is_some_and(|f| f.list || f.str_)
                    }
                    _ => false,
                }
            }
            _ => false,
        }
    }

    /// J91-1: a counted loop's update, `i = i + S` (Python's int `+`; `counter` proves it exact),
    /// recorded as the assignment it is (`local_target`) of a safe int.
    fn counter_step(
        &mut self,
        name: &str,
        step: u64,
        span: u32,
        indent: usize,
        out: &mut Vec<String>,
    ) {
        let target = self.local_target(name, Span::new(span, span));
        self.bind(name, Fact::int());
        out.push(format!(
            "{}{} = {} + {step}",
            pad(indent),
            target.code,
            target.code
        ));
    }

    /// The head of a counted loop, `for (let i = a; i < b; i += S)` (or `i = i + S`, `i++`, `++i`): `i`, the test and
    /// `S` (`fast_loop_plan`, `int_loop_plan`).
    fn counted_head<'b, 'a>(
        &self,
        f: &'b ForStatement<'a>,
    ) -> Option<(String, &'b BinaryExpression<'a>, u64)> {
        let Some(ForStatementInit::VariableDeclaration(v)) = &f.init else {
            return None;
        };
        if v.kind != VariableDeclarationKind::Let || v.declarations.len() != 1 {
            return None;
        }
        let d = &v.declarations[0];
        let BindingPattern::BindingIdentifier(id) = &d.id else {
            return None;
        };
        d.init.as_ref()?;
        let var = id.name.to_string();
        // The test: `i < b`.
        let Some(Expression::BinaryExpression(test)) = f.test.as_ref().map(strip) else {
            return None;
        };
        if test.operator != BinaryOperator::LessThan
            || !matches!(strip(&test.left), Expression::Identifier(l) if l.name == var.as_str())
        {
            return None;
        }
        // The update: `i += 1`, `i = i + 1`, `i++`, `++i`; J90-P3: or a stride `i += S` /
        // `i = i + S`, `S` a positive whole-number literal or a module `const` bound to one.
        let stride = |e: &Expression<'_>| self.int_literal(e).filter(|s| *s >= 1);
        let is_var = |e: &Expression<'_>| matches!(strip(e), Expression::Identifier(x) if x.name == var.as_str());
        let step = match f.update.as_ref() {
            Some(Expression::UpdateExpression(u))
                if u.operator == UpdateOperator::Increment
                    && matches!(&u.argument, SimpleAssignmentTarget::AssignmentTargetIdentifier(x) if x.name == var.as_str()) =>
            {
                Some(1)
            }
            Some(Expression::AssignmentExpression(a))
                if rows::native_step()
                    && matches!(&a.left, AssignmentTarget::AssignmentTargetIdentifier(x) if x.name == var.as_str()) =>
            {
                match a.operator {
                    AssignmentOperator::Addition => stride(&a.right),
                    AssignmentOperator::Assign => match strip(&a.right) {
                        Expression::BinaryExpression(b)
                            if b.operator == BinaryOperator::Addition && is_var(&b.left) =>
                        {
                            stride(&b.right)
                        }
                        _ => None,
                    },
                    _ => None,
                }
            }
            _ => None,
        };
        Some((var, test, step?))
    }

    /// J89-3: `for (let i = a; i < b; i += 1) body` (or `i++` / `++i`) whose body can be proven
    /// to index arrays only in range and read only numbers from them, given a check made once
    /// before the loop: `i` is an int with `0 <= i`, `b` an int no larger than the length of every
    /// array the body indexes by `i`, each plain array so read holds proven numbers over `[i, b)`
    /// (`_js_doubles`), and each `const` or parameter the body uses as an operand of arithmetic or a
    /// comparison is a proven number. Nothing in the body may change any of that: it assigns
    /// neither `i`, nor `b`, nor those arrays, writes only Float64Array elements at `i` and locals,
    /// pushes only onto fresh local arrays, and calls only adapters and `Math` functions (so no
    /// compiled or caller code runs while it loops); no closure, no other member read, no nested
    /// loop. `None`: the loop is lowered once, as before.
    fn fast_loop_plan(&mut self, f: &ForStatement<'_>) -> Option<LoopPlan> {
        if self.in_fallback > 0 {
            return None;
        }
        let (var, test, step) = self.counted_head(f)?;
        let mut scan = LoopScan {
            var: var.clone(),
            ..LoopScan::default()
        };
        if !self.scan_stmt(&f.body, &mut scan) || scan.assigned.contains(&var) {
            return None;
        }
        // The bound: a name the body does not assign, a literal, or a Float64Array's length.
        let (bound, bound_name) = match strip(&test.right) {
            Expression::Identifier(b) => {
                let name = b.name.to_string();
                if name == var
                    || scan.assigned.contains(&name)
                    || scan.declared.contains(&name)
                    || !(self.is_scoped(&name) || self.module_consts.contains(&name))
                    || self.typed_array(&test.right).is_some()
                {
                    return None;
                }
                let py = if self.is_scoped(&name) {
                    self.local_py(&name)
                } else {
                    self.globals.get(&name)?.clone()
                };
                (py, Some(self.local_py(&name)))
            }
            Expression::NumericLiteral(n) if n.value >= 0.0 && n.value.fract() == 0.0 => {
                (py_number(n.value)?, None)
            }
            Expression::StaticMemberExpression(m) if m.property.name == "length" => {
                let name = self.typed_array(&m.object)?;
                (format!("len({})", self.local_py(&name)), None)
            }
            _ => return None,
        };
        for x in &scan.plain {
            if scan.assigned.contains(x)
                || scan.declared.contains(x)
                || scan.pushed.contains(x)
                || scan.filled.contains(x)
                || !self.is_scoped(x)
            {
                return None;
            }
        }
        for x in &scan.filled {
            if scan.assigned.contains(x) || scan.declared.contains(x) || scan.pushed.contains(x) {
                return None;
            }
        }
        // J90-P: an array whose `.length` the body reads keeps that length through the loop: the
        // body neither assigns it nor pushes onto it nor stores past its end, and calls no code
        // that could (adapters and `Math` only).
        for x in &scan.measured {
            if *x == var
                || scan.assigned.contains(x)
                || scan.declared.contains(x)
                || scan.pushed.contains(x)
                || scan.filled.contains(x)
                || !self.is_scoped(x)
            {
                return None;
            }
        }
        // Each operand name the body neither declares nor assigns is checked a number before the
        // loop, unless it is one already.
        let mut speculated = Vec::new();
        let mut carried = Vec::new();
        for name in &scan.numeric {
            if *name == var || scan.declared.contains(name) || !self.is_scoped(name) {
                continue;
            }
            if scan.assigned.contains(name) {
                carried.push(name.clone());
                continue;
            }
            let key = self.var_key(name)?;
            let proven = self.current(&key).is_some_and(|f| f.num && !f.top);
            if !proven {
                speculated.push(name.clone());
            }
        }
        if scan.typed.is_empty()
            && scan.plain.is_empty()
            && scan.filled.is_empty()
            && speculated.is_empty()
        {
            return None;
        }
        // J90-P3: an array read only as a value is bounds-checked alone (its elements may be
        // anything: each read proves nothing about its element).
        let (plain, pass): (BTreeSet<String>, BTreeSet<String>) = scan
            .plain
            .into_iter()
            .partition(|x| scan.numeric_arrays.contains(x));
        Some(LoopPlan {
            var,
            bound,
            bound_name,
            typed: scan.typed.into_iter().collect(),
            plain,
            filled: scan.filled.into_iter().collect(),
            measured: scan.measured.into_iter().collect(),
            step,
            offsets: scan.offsets.into_iter().collect(),
            pass,
            speculated,
            carried,
            declared: scan.declared,
        })
    }

    /// J89-3: the counted loop `plan` describes, twice: under its guard, as a Python `for` over a
    /// `range` whose body reads and writes the arrays directly (the proven copy, lowered under the
    /// facts the guard checked); otherwise the general loop `c_for_loop` lowers, unchanged. The
    /// init is already emitted.
    fn fast_loop(
        &mut self,
        f: &ForStatement<'_>,
        plan: LoopPlan,
        indent: usize,
        out: &mut Vec<String>,
    ) {
        let start = out.len();
        let refusals = self.refusals.len();
        if plan.carried.is_empty() || !self.fast_copy(f, &plan, true, indent, out) {
            out.truncate(start);
            self.refusals.truncate(refusals);
            self.fast_copy(f, &plan, false, indent, out);
        }
        // J105-LMF1: a refusal in the copy is kept (each site prints once, `lib.rs`): a `refuse` row guarded by a
        // type may hold under the copy's facts only.
        out.push(format!("{}else:", pad(indent)));
        self.fast_init_done = true;
        self.in_fallback += 1;
        self.c_for_loop(f, indent + 1, out);
        self.in_fallback -= 1;
        self.fast_init_done = false;
    }

    /// J89-3: the guard and the proven copy of `fast_loop`. With `carry`, the outer `let`s the body
    /// assigns are checked numbers before the loop too and read as numbers inside it; false when an
    /// assignment in the copy then gives one a value not proven a number (the caller lowers the
    /// copy again without them).
    fn fast_copy(
        &mut self,
        f: &ForStatement<'_>,
        plan: &LoopPlan,
        carry: bool,
        indent: usize,
        out: &mut Vec<String>,
    ) -> bool {
        let p = pad(indent);
        let i = self.local_py(&plan.var);
        let b = plan.bound.clone();
        let mut guard = vec![format!("type({i}) is int"), format!("0 <= {i}")];
        if plan.bound_name.is_some() {
            guard.push(format!("type({b}) is int"));
        }
        for t in &plan.typed {
            guard.push(format!("{b} <= len({})", self.local_py(t)));
        }
        // J90-P3: the last index a read `x[i + c]` reaches is `last + c`, `last` the largest
        // value `range(i, b, step)` takes (none when `b <= i`).
        let step = plan.step;
        let in_range = |x: &str, c: u64| -> String {
            if step == 1 {
                if c == 0 {
                    format!("{b} <= len({x})")
                } else {
                    format!("{b} + {c} <= len({x})")
                }
            } else {
                let plus = if c == 0 {
                    String::new()
                } else {
                    format!(" + {c}")
                };
                format!("({b} <= {i} or {i} + ({b} - 1 - {i}) // {step} * {step}{plus} < len({x}))")
            }
        };
        for x in &plan.plain {
            let c = plan.offsets.get(x).copied().unwrap_or(0);
            let x = self.local_py(x);
            guard.push(format!("type({x}) is list"));
            guard.push(in_range(&x, c));
            if step == 1 && c == 0 {
                guard.push(format!("_js_doubles({x}, {i}, {b})"));
            } else if step == 1 {
                guard.push(format!("_js_doubles({x}, {i}, {b} + {c})"));
            } else {
                guard.push(format!("_js_doubles({x}, {i}, len({x}))"));
            }
        }
        for x in &plan.pass {
            let c = plan.offsets.get(x).copied().unwrap_or(0);
            let x = self.local_py(x);
            guard.push(format!("type({x}) is list"));
            guard.push(in_range(&x, c));
        }
        for x in &plan.filled {
            let x = self.local_py(x);
            guard.push(format!("type({x}) is list"));
            guard.push(format!("{b} <= len({x})"));
        }
        for x in plan
            .measured
            .iter()
            .filter(|x| !plan.plain.contains(*x) && !plan.filled.contains(*x))
        {
            guard.push(format!("type({}) is list", self.local_py(x)));
        }
        let carried: Vec<String> = if carry {
            plan.carried.clone()
        } else {
            Vec::new()
        };
        for v in plan.speculated.iter().chain(&carried) {
            guard.push(format!("_js_is_double({})", self.local_py(v)));
        }
        out.push(format!("{p}if {}:", guard.join(" and ")));
        // The loop starts at the value the init gave `i` (a Python `range` reads it once).
        let stride = if step == 1 {
            String::new()
        } else {
            format!(", {step}")
        };
        out.push(format!(
            "{}for {i} in range({i}, {b}{stride}):  # noqa: B020",
            pad(indent + 1)
        ));
        let saved = self.fast.replace(FastLoop {
            span: f.span.start,
            declared: plan.declared.clone(),
            var: plan.var.clone(),
            typed: plan.typed.iter().cloned().collect(),
            plain: plan.plain.iter().cloned().collect(),
            pass: plan.pass.iter().cloned().collect(),
            filled: plan.filled.iter().cloned().collect(),
            carried: carried.iter().cloned().collect(),
        });
        if let Some(outer) = saved.clone() {
            self.fast_outer.push(outer);
        }
        let depth = self.narrow.len();
        let mut narrowed = vec![plan.var.clone()];
        narrowed.extend(plan.speculated.iter().cloned());
        narrowed.extend(carried.iter().cloned());
        for name in &narrowed {
            if let Some(key) = self.var_key(name) {
                self.narrow.push((key, Fact::num()));
            }
        }
        // J90-P: each array whose `.length` the body reads is a list there (the guard checked it,
        // and the body cannot rebind it), so `.length` is `len(...)`.
        for name in &plan.measured {
            if let Some(key) = self.var_key(name) {
                self.narrow.push((key, Fact::list()));
            }
        }
        let failed = std::mem::replace(&mut self.fast_carry_failed, false);
        self.breaks.push(BreakTarget::Loop);
        self.body(&f.body, indent + 2, out);
        self.breaks.pop();
        // J90-P3: a nested copy that assigns a carried `let` a value not proven a number does not
        // flag it here, but the nested loop's general loop (lowered in this copy too) does.
        let ok = !std::mem::replace(&mut self.fast_carry_failed, failed);
        self.narrow.truncate(depth);
        if saved.is_some() {
            self.fast_outer.pop();
        }
        self.fast = saved;
        ok
    }

    /// J89-3: in the proven copy of a counted loop, `name` (assigned `value`) is a carried `let`:
    /// the copy holds only if `value` is a proven number.
    pub(super) fn check_carried(&mut self, name: &str, value: &Py) {
        if self.fast.as_ref().is_some_and(|f| f.carried.contains(name))
            && !(value.is_num && value.is_double)
        {
            self.fast_carry_failed = true;
        }
    }

    /// J89-3: `fast_loop_plan`'s walk of a statement of the loop body; false for anything outside
    /// what a proven copy may hold.
    fn scan_stmt(&self, s: &Statement<'_>, sc: &mut LoopScan) -> bool {
        match s {
            Statement::BlockStatement(b) => b.body.iter().all(|s| self.scan_stmt(s, sc)),
            Statement::EmptyStatement(_) => true,
            Statement::BreakStatement(b) => b.label.is_none(),
            Statement::ReturnStatement(r) => r
                .argument
                .as_ref()
                .is_none_or(|e| self.scan_expr(e, sc, false)),
            // J90-P3: `throw new Error('...')`: it leaves the loop and runs no compiled code.
            Statement::ThrowStatement(t) => match strip(&t.argument) {
                Expression::NewExpression(n) => {
                    matches!(strip(&n.callee), Expression::Identifier(id) if id.name == "Error" && !self.is_local("Error"))
                        && n.arguments.iter().all(|a| {
                            matches!(
                                a.as_expression().map(strip),
                                Some(Expression::StringLiteral(_))
                            )
                        })
                }
                _ => false,
            },
            // J90-P3: a counted loop nested in the body (`for (let k = a; k < b; k += S)`): its
            // variable and every binding it declares are the body's, and its own reads by `k` are
            // reads by a local (`scan_expr`); it gets its own proven copy when it is lowered.
            Statement::ForStatement(f) => {
                let Some(ForStatementInit::VariableDeclaration(v)) = &f.init else {
                    return false;
                };
                if v.kind != VariableDeclarationKind::Let || v.declarations.len() != 1 {
                    return false;
                }
                let d = &v.declarations[0];
                let BindingPattern::BindingIdentifier(id) = &d.id else {
                    return false;
                };
                if id.name.as_str() == sc.var || f.test.is_none() {
                    return false;
                }
                sc.declared.insert(id.name.to_string());
                sc.assigned.insert(id.name.to_string());
                sc.loop_vars.insert(id.name.to_string());
                let init_ok = d.init.as_ref().is_some_and(|e| self.scan_expr(e, sc, true));
                let update_ok = match f.update.as_ref() {
                    Some(Expression::AssignmentExpression(a)) => {
                        matches!(&a.left, AssignmentTarget::AssignmentTargetIdentifier(x) if x.name == id.name)
                            && self.scan_assign(a, sc)
                    }
                    Some(Expression::UpdateExpression(u)) => {
                        matches!(&u.argument, SimpleAssignmentTarget::AssignmentTargetIdentifier(x) if x.name == id.name)
                    }
                    _ => false,
                };
                init_ok
                    && update_ok
                    && f.test
                        .as_ref()
                        .is_some_and(|t| self.scan_expr(t, sc, false))
                    && self.scan_stmt(&f.body, sc)
            }
            Statement::IfStatement(i) => {
                // J90-P3: a bare name tested is a sink (`_js_truthy` runs no code).
                sc.sink = matches!(strip(&i.test), Expression::Identifier(_));
                self.scan_expr(&i.test, sc, false)
                    && self.scan_stmt(&i.consequent, sc)
                    && i.alternate.as_ref().is_none_or(|a| self.scan_stmt(a, sc))
            }
            Statement::VariableDeclaration(v) => {
                matches!(
                    v.kind,
                    VariableDeclarationKind::Let | VariableDeclarationKind::Const
                ) && v.declarations.iter().all(|d| {
                    let BindingPattern::BindingIdentifier(id) = &d.id else {
                        return false;
                    };
                    if id.name.as_str() == sc.var {
                        return false;
                    }
                    sc.declared.insert(id.name.to_string());
                    // J90-P3: a `const` read from `x[i + c]`: a later operand use of it is an
                    // operand use of `x`'s element.
                    if v.kind == VariableDeclarationKind::Const
                        && let Some(Expression::ComputedMemberExpression(m)) =
                            d.init.as_ref().map(strip)
                        && let Expression::Identifier(object) = strip(&m.object)
                        && self.index_offset(&m.expression, &sc.var).is_some()
                    {
                        sc.from_read
                            .insert(id.name.to_string(), object.name.to_string());
                        sc.sink = true;
                    }
                    d.init.as_ref().is_none_or(|e| self.scan_expr(e, sc, false))
                })
            }
            Statement::ExpressionStatement(x) => match strip(&x.expression) {
                Expression::AssignmentExpression(a) => self.scan_assign(a, sc),
                Expression::UpdateExpression(u) => match &u.argument {
                    SimpleAssignmentTarget::AssignmentTargetIdentifier(id) => {
                        sc.assigned.insert(id.name.to_string());
                        true
                    }
                    _ => false,
                },
                Expression::CallExpression(c) => self.scan_call(c, sc),
                _ => false,
            },
            _ => false,
        }
    }

    /// J105-LMX2: the value `e` in the proven copy of a loop calls a function of the host, the only code `scan_expr`
    /// lets a value run.
    pub(super) fn calls_host(&self, e: &Expression<'_>) -> bool {
        let mut scan = LoopScan {
            var: self
                .fast
                .as_ref()
                .map(|f| f.var.clone())
                .unwrap_or_default(),
            ..LoopScan::default()
        };
        !self.scan_expr(e, &mut scan, false) || scan.host
    }

    fn scan_assign(&self, a: &AssignmentExpression<'_>, sc: &mut LoopScan) -> bool {
        let numeric = a.operator != AssignmentOperator::Assign;
        match &a.left {
            AssignmentTarget::AssignmentTargetIdentifier(id) => {
                if !matches!(
                    a.operator,
                    AssignmentOperator::Assign
                        | AssignmentOperator::Addition
                        | AssignmentOperator::Subtraction
                        | AssignmentOperator::Multiplication
                ) {
                    return false;
                }
                sc.assigned.insert(id.name.to_string());
                self.scan_expr(&a.right, sc, numeric)
            }
            AssignmentTarget::ComputedMemberExpression(m) => {
                let at_var = matches!(strip(&m.expression), Expression::Identifier(x) if x.name == sc.var.as_str());
                if a.operator != AssignmentOperator::Assign || !at_var {
                    return false;
                }
                if let Some(name) = self.typed_array(&m.object) {
                    sc.typed.insert(name);
                    return self.scan_expr(&a.right, sc, true);
                }
                // A fresh local array's element at `i`, in range: a plain store.
                let Expression::Identifier(object) = strip(&m.object) else {
                    return false;
                };
                let name = object.name.as_str();
                if !self.is_scoped(name)
                    || !self
                        .binding_at(name, object.span.start)
                        .is_some_and(|b| self.fresh_arrays.contains(&b))
                {
                    return false;
                }
                sc.filled.insert(name.to_string());
                self.scan_expr(&a.right, sc, false)
            }
            _ => false,
        }
    }

    fn scan_call(&self, c: &CallExpression<'_>, sc: &mut LoopScan) -> bool {
        if c.optional {
            return false;
        }
        let args_ok = |this: &Self, sc: &mut LoopScan, numeric: bool| {
            c.arguments.iter().all(|a| match a.as_expression() {
                Some(e) => this.scan_expr(e, sc, numeric),
                None => false,
            })
        };
        match strip(&c.callee) {
            Expression::Identifier(id)
                if self.adapter_fns.contains(id.name.as_str())
                    && !self.is_scoped(id.name.as_str()) =>
            {
                sc.host = true;
                args_ok(self, sc, false)
            }
            Expression::StaticMemberExpression(m) => {
                let Expression::Identifier(object) = strip(&m.object) else {
                    return false;
                };
                let name = object.name.as_str();
                if name == "Math" && !self.is_local("Math") {
                    let pure = [
                        "max", "min", "abs", "floor", "ceil", "trunc", "round", "sign", "sqrt",
                    ];
                    return pure.contains(&m.property.name.as_str()) && args_ok(self, sc, true);
                }
                if m.property.name == "push"
                    && c.arguments.len() == 1
                    && self.is_scoped(name)
                    && self
                        .binding_at(name, object.span.start)
                        .is_some_and(|b| self.fresh_arrays.contains(&b))
                {
                    sc.pushed.insert(name.to_string());
                    // J90-P3: the pushed value is a sink.
                    return c.arguments[0].as_expression().is_some_and(|e| {
                        sc.sink = true;
                        self.scan_expr(e, sc, false)
                    });
                }
                false
            }
            _ => false,
        }
    }

    /// `numeric`: `e` is an operand of arithmetic or a comparison (or a value stored into a
    /// Float64Array), so a name there is checked a number before the loop.
    fn scan_expr(&self, e: &Expression<'_>, sc: &mut LoopScan, numeric: bool) -> bool {
        use BinaryOperator as Op;
        let sink = std::mem::replace(&mut sc.sink, false);
        match e {
            Expression::NumericLiteral(_)
            | Expression::BooleanLiteral(_)
            | Expression::NullLiteral(_)
            | Expression::StringLiteral(_) => true,
            Expression::Identifier(id) => {
                let name = id.name.as_str();
                if self.typed_array(e).is_some() {
                    return false;
                }
                if numeric {
                    sc.numeric.insert(name.to_string());
                }
                if !sink && let Some(array) = sc.from_read.get(name) {
                    sc.numeric_arrays.insert(array.clone());
                }
                true
            }
            // J90-P3: an array literal's elements, each a sink (stored as it is).
            Expression::ArrayExpression(a) => a.elements.iter().all(|el| match el {
                ArrayExpressionElement::SpreadElement(_) | ArrayExpressionElement::Elision(_) => {
                    false
                }
                other => other.as_expression().is_some_and(|x| {
                    sc.sink = true;
                    self.scan_expr(x, sc, false)
                }),
            }),
            Expression::ParenthesizedExpression(x) => {
                sc.sink = sink;
                self.scan_expr(&x.expression, sc, numeric)
            }
            Expression::TSNonNullExpression(x) => {
                sc.sink = sink;
                self.scan_expr(&x.expression, sc, numeric)
            }
            Expression::TSAsExpression(x) => {
                sc.sink = sink;
                self.scan_expr(&x.expression, sc, numeric)
            }
            Expression::TSSatisfiesExpression(x) => {
                sc.sink = sink;
                self.scan_expr(&x.expression, sc, numeric)
            }
            Expression::BinaryExpression(b) => {
                let numeric_op = matches!(
                    b.operator,
                    Op::Addition
                        | Op::Subtraction
                        | Op::Multiplication
                        | Op::Division
                        | Op::Remainder
                        | Op::LessThan
                        | Op::LessEqualThan
                        | Op::GreaterThan
                        | Op::GreaterEqualThan
                );
                let eq = matches!(b.operator, Op::StrictEquality | Op::StrictInequality);
                (numeric_op || eq)
                    && self.scan_expr(&b.left, sc, numeric_op)
                    && self.scan_expr(&b.right, sc, numeric_op)
            }
            Expression::LogicalExpression(l) => {
                self.scan_expr(&l.left, sc, false) && self.scan_expr(&l.right, sc, false)
            }
            Expression::UnaryExpression(u) => match u.operator {
                UnaryOperator::LogicalNot => self.scan_expr(&u.argument, sc, false),
                UnaryOperator::UnaryNegation => self.scan_expr(&u.argument, sc, true),
                _ => false,
            },
            Expression::ConditionalExpression(c) => {
                self.scan_expr(&c.test, sc, false)
                    && self.scan_expr(&c.consequent, sc, numeric)
                    && self.scan_expr(&c.alternate, sc, numeric)
            }
            Expression::ComputedMemberExpression(m) => {
                if m.optional {
                    return false;
                }
                let at_var = matches!(strip(&m.expression), Expression::Identifier(x) if x.name == sc.var.as_str());
                if let Some(name) = self.typed_array(&m.object) {
                    if at_var {
                        sc.typed.insert(name);
                        return true;
                    }
                    return self.scan_expr(&m.expression, sc, false);
                }
                let Expression::Identifier(object) = strip(&m.object) else {
                    return false;
                };
                let name = object.name.to_string();
                // J90-P3: `x[i + c]`, a constant offset past the loop variable.
                if let Some(c) = self.index_offset(&m.expression, &sc.var) {
                    let at = sc.offsets.entry(name.clone()).or_insert(0);
                    *at = (*at).max(c);
                    if !sink {
                        sc.numeric_arrays.insert(name.clone());
                    }
                    sc.plain.insert(name);
                    return true;
                }
                // J90-P3: `x[k]`, `k` a binding the body declares (a nested loop's variable): a
                // read the general lowering makes, of an array checked a list before the loop.
                let _ = at_var;
                match strip(&m.expression) {
                    Expression::Identifier(k) if sc.loop_vars.contains(k.name.as_str()) => {
                        sc.measured.insert(name);
                        self.scan_expr(&m.expression, sc, true)
                    }
                    _ => false,
                }
            }
            Expression::StaticMemberExpression(m) => {
                if m.optional || m.property.name != "length" {
                    return false;
                }
                if self.typed_array(&m.object).is_some() {
                    return true;
                }
                // J90-P: `.length` of a plain array named by a binding, checked a list before the
                // loop (`fast_copy`).
                let Expression::Identifier(object) = strip(&m.object) else {
                    return false;
                };
                sc.measured.insert(object.name.to_string());
                true
            }
            Expression::CallExpression(c) => self.scan_call(c, sc),
            _ => false,
        }
    }
}
