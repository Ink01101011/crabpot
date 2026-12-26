//! J105-PT4: a counted loop over bytes or code units that computes with whole numbers alone, as plain Python;
//! J105-PT102: and that writes them into bytes
//! (docs/compiler/subset.md, *Loops over bytes and code units*).

use super::super::*;
use index::{Poly, Row, Turn};

mod index;

/// J105-PT4: a counted loop `int_loop` versions (`int_loop_plan`).
pub(super) struct IntPlan {
    /// The loop variable, as the source and as Python names it.
    var: String,
    step: u64,
    /// The Python code of the bound.
    bound: String,
    /// The lines before the guard, each a source's view, and the tests of the guard.
    views: Vec<String>,
    guard: Vec<String>,
    /// How many `_js_view<n>` names the plan took, from `Lowerer::tmp` on.
    names: usize,
    scan: IntScan,
}

/// J105-PT4: the bytes or the string a loop of whole numbers reads by its variable.
struct IntSource {
    name: String,
    /// The Python name the copy indexes.
    view: String,
    /// The line that binds `view`; none for a string whose units are hoisted.
    line: Option<String>,
    text: bool,
    /// Its view is None when the value is none of these.
    checked: bool,
    /// Read at the loop variable (else its `.length` alone is).
    read: bool,
    /// J105-PT102: read or written at a place the guard's `checks` hold.
    placed: bool,
    /// J105-PT102: written, so the view is of an array that can be.
    written: bool,
    /// J105-PT102: a loop reads or writes a stretch of it (`Row`).
    cut: bool,
}

/// What a whole number lies between, both ends included.
type Span64 = (i64, i64);

/// J105-PT4: what one walk of a loop body proves. Every value in the copy is a Python `int` whose interval lies
/// within +-2^53, so each operator is Python's own on ints and answers the double JS computes.
#[derive(Default)]
struct IntScan {
    var: String,
    /// Per Python local, every value it holds in the copy.
    hulls: BTreeMap<String, Span64>,
    /// The locals of the body whose declaration the walk has passed.
    live: BTreeSet<String>,
    /// The function's locals the copy reads or assigns (Python name, source name), checked by the guard.
    outer: BTreeMap<String, String>,
    /// Those every assignment of the body only adds to (`v += e`, `v -= e`, `v++`, `v--`), and those another one
    /// reaches.
    summed: BTreeSet<String>,
    mixed: BTreeSet<String>,
    /// How many sums the body holds.
    sums: usize,
    /// What the guard admits of a local that does not only sum.
    entry: Span64,
    /// What the loop variable lies between.
    index: Span64,
    sources: Vec<IntSource>,
    /// The number of the first view.
    first: usize,
    changed: bool,
    /// The walk stopped at an interval, which a narrower `entry` may mend, not at a form it has no word for.
    wide: bool,
    /// J105-PT102: the loops around the statement the walk is at, the copied loop first.
    turns: Vec<Turn>,
    /// Every variable of a loop inside.
    turned: BTreeSet<String>,
    /// Per `const` of the body (Python name), the sum of products it is.
    fixed: BTreeMap<String, Poly>,
    /// The function's locals an index relies on to be no negative number.
    positive: BTreeSet<String>,
    /// Per loop (where it starts), the stretches of arrays it walks.
    rows: BTreeMap<u32, Vec<Row>>,
    /// What the guard asks of the indexes.
    checks: Vec<String>,
    /// The last walk: a `return` or a `throw` is lowered as any other statement.
    emit: bool,
}

/// Every double in it is exact, and so is the sum of two halves of it.
const EXACT: i64 = 1 << 53;
/// A sum starts within `SUM_ENTRY`, takes at most `SUM_SITES` terms of at most `SUM_TERM` a turn, and the loop turns
/// at most `TURNS` times: 2^51 + 8 * 2^16 * 2^32 = 2^52.
const SUM_ENTRY: i64 = 1 << 51;
const SUM_TERM: i64 = 1 << 16;
const SUM_SITES: usize = 8;
const TURNS: i64 = 1 << 32;
/// J105-PT102: what the guard may admit of a local two of which make an index by a product: 2^26 * 2^26 = 2^52.
const SIDE: Span64 = (0, 1 << 26);
const INT32: Span64 = (-(1 << 31), (1 << 31) - 1);

// Python's binding strengths between `CMP` and `ADD`.
const BIT_OR: u8 = 7;
const BIT_XOR: u8 = 8;
const BIT_AND: u8 = 9;
const SHIFT: u8 = 10;

/// An `int` of the copy: its code, how strongly it binds, and what it lies between.
struct Int {
    code: String,
    prec: u8,
    span: Span64,
}

impl Int {
    fn at(&self, min: u8) -> String {
        if self.prec < min {
            format!("({})", self.code)
        } else {
            self.code.clone()
        }
    }
    fn within(&self, (lo, hi): Span64) -> bool {
        lo <= self.span.0 && self.span.1 <= hi
    }
}

fn hull(a: Span64, b: Span64) -> Span64 {
    (a.0.min(b.0), a.1.max(b.1))
}

/// The smallest `2^k - 1` that is not below `n` (`n >= 0`).
fn ones(n: i64) -> i64 {
    (1i64 << (64 - n.leading_zeros())) - 1
}

/// J105-PT4: `left op right` on two ints, where Python's operator answers what JS's does: exact within 2^53, never
/// the -0 an int cannot spell, the bits of an int32. None: no such proof from these intervals.
fn int_binary(op: BinaryOperator, left: Int, right: Int) -> Option<Int> {
    use BinaryOperator as Op;
    let ((a, b), (c, d)) = (left.span, right.span);
    let literal = (c == d).then_some(c);
    let (word, prec, span) = match op {
        Op::Addition => ("+", ADD, (a + c, b + d)),
        Op::Subtraction => ("-", ADD, (a - d, b - c)),
        // A zero times a negative number is -0.
        Op::Multiplication if a >= 0 && c >= 0 => {
            ("*", MUL, (a.checked_mul(c)?, b.checked_mul(d)?))
        }
        // The answer has the dividend's sign: a negative one may answer -0, and Python's another number.
        Op::Remainder if a >= 0 && c >= 1 => ("%", MUL, (0, b.min(d - 1))),
        // A mask that is no negative int32 keeps the low bits, which ToInt32 keeps too.
        Op::BitwiseAnd if (c >= 0 && d <= INT32.1) || (a >= 0 && b <= INT32.1) => {
            let top = [(a, b), (c, d)]
                .into_iter()
                .filter(|(lo, hi)| *lo >= 0 && *hi <= INT32.1)
                .map(|(_, hi)| hi)
                .min()?;
            ("&", BIT_AND, (0, top))
        }
        Op::BitwiseOR | Op::BitwiseXOR if left.within(INT32) && right.within(INT32) => {
            let span = if a >= 0 && c >= 0 {
                (0, ones(b.max(d)))
            } else {
                INT32
            };
            if op == Op::BitwiseOR {
                ("|", BIT_OR, span)
            } else {
                ("^", BIT_XOR, span)
            }
        }
        Op::ShiftLeft if a >= 0 && left.within(INT32) && matches!(literal, Some(0..=31)) => {
            let span = (a << c, b << c);
            if span.1 > INT32.1 {
                return None;
            }
            ("<<", SHIFT, span)
        }
        Op::ShiftRight if left.within(INT32) && matches!(literal, Some(0..=31)) => {
            (">>", SHIFT, (a >> c, b >> c))
        }
        Op::ShiftRightZeroFill if matches!(literal, Some(0..=31)) => {
            // ToUint32: the low 32 bits.
            let whole = if left.within((0, u32::MAX as i64)) {
                left
            } else {
                Int {
                    code: format!("{} & 4294967295", left.at(BIT_AND)),
                    prec: BIT_AND,
                    span: (0, u32::MAX as i64),
                }
            };
            if c == 0 {
                return Some(whole);
            }
            let span = (whole.span.0 >> c, whole.span.1 >> c);
            return Some(Int {
                code: format!("{} >> {}", whole.at(SHIFT), right.at(ADD)),
                prec: SHIFT,
                span,
            });
        }
        _ => return None,
    };
    if span.0 < -EXACT || span.1 > EXACT {
        return None;
    }
    // Each groups to the left.
    Some(Int {
        code: format!("{} {word} {}", left.at(prec), right.at(prec + 1)),
        prec,
        span,
    })
}

/// The operator an assignment operator applies.
fn int_assign(op: AssignmentOperator) -> Option<BinaryOperator> {
    use AssignmentOperator as A;
    use BinaryOperator as B;
    Some(match op {
        A::Addition => B::Addition,
        A::Subtraction => B::Subtraction,
        A::Multiplication => B::Multiplication,
        A::Remainder => B::Remainder,
        A::BitwiseAnd => B::BitwiseAnd,
        A::BitwiseOR => B::BitwiseOR,
        A::BitwiseXOR => B::BitwiseXOR,
        A::ShiftLeft => B::ShiftLeft,
        A::ShiftRight => B::ShiftRight,
        A::ShiftRightZeroFill => B::ShiftRightZeroFill,
        _ => return None,
    })
}

/// What a byte holds.
const BYTE: Span64 = (0, 255);

/// The largest the variable of a loop to `bound` is.
fn scan_top(scan: &IntScan, bound: &str) -> i64 {
    let known = scan.hulls.get(bound).map(|span| span.1);
    known
        .or_else(|| bound.parse().ok())
        .unwrap_or(TURNS)
        .clamp(0, TURNS)
}

/// The bytes of a `Uint8Array` or a `Buffer` in the local `py`, exact types only; None: it is neither.
fn bytes_view(py: &str) -> String {
    format!(
        "{py}._js_view if isinstance({py}, _JsTypedBase) and type({py}).__name__ in (\"_JsBinUint8Array\", \"_JsBinBuffer\") else None"
    )
}

/// The rows whose words `int_loop` writes itself: a dictionary that replaces one of them gets the general loop.
const INT_ROWS: &[&str] = &[
    "op:+",
    "op:-",
    "op:*",
    "op:%",
    "op:&",
    "op:|",
    "op:^",
    "op:<<",
    "op:>>",
    "op:>>>",
    "op:<",
    "op:<=",
    "op:>",
    "op:>=",
    "op:===",
    "op:!==",
    "op:!",
    "op:&&",
    "op:||",
    "op:unary-",
    "op:~",
    ".charCodeAt",
    ".length",
    "Math.abs",
];

impl<'s> Lowerer<'s> {
    /// J105-PT4: a counted loop (`counted_head`) that reads bytes (`b[i]`, `b` declared a `Uint8Array` or a `Buffer`)
    /// or code units (`s.charCodeAt(i)`) and computes with nothing but whole numbers. Checked once
    /// before the loop: each `b` is bytes, each `s` a `str`, no shorter than the bound, and each number the body reads is an `int`
    /// within an interval. From those the walk proves every value of the body an `int` a double holds, so the copy is
    /// Python's own operators; the body calls nothing, so nothing can change a length while it runs.
    /// J105-PT102: it may write bytes too, and read and write at places the guard holds within the array (`ints/index.rs`).
    /// Two arrays may share bytes: the copy reads and writes the same memory in the source's order.
    pub(super) fn int_loop_plan(&mut self, f: &ForStatement<'_>) -> Option<IntPlan> {
        if self.in_fallback > 0 || self.scopes.is_empty() || self.hot_comp > 0 {
            return None;
        }
        let (var, test, step) = self.counted_head(f)?;
        let from = match &f.init {
            Some(ForStatementInit::VariableDeclaration(v)) => v.declarations[0]
                .init
                .as_ref()
                .and_then(|e| self.int_literal(e)),
            _ => None,
        };
        let rows = dictionary::active();
        if INT_ROWS
            .iter()
            .any(|js| rows.rows_of(js).any(|row| !row.core))
        {
            return None;
        }
        let first = self.tmp;
        let entries = [
            (-SUM_ENTRY, SUM_ENTRY),
            INT32,
            (0, u32::MAX as i64),
            (0, INT32.1),
            SIDE,
            (0, 65535),
        ];
        for entry in entries {
            let mut scan = IntScan {
                var: var.clone(),
                entry,
                first,
                index: (0, TURNS),
                ..IntScan::default()
            };
            // The bound: `.length` of what the loop reads, a literal, or a local the guard checks.
            let bound = match strip(&test.right) {
                Expression::StaticMemberExpression(m)
                    if m.property.name == "length" && !m.optional =>
                {
                    let at = self.int_source(&m.object, f.span.start, &mut scan)?;
                    format!("len({})", scan.sources[at].view)
                }
                _ => self.int_expr(&test.right, f.span.start, &mut scan)?.code,
            };
            let name = match strip(&test.right) {
                Expression::Identifier(id) if self.is_scoped(id.name.as_str()) => {
                    Some(bound.clone())
                }
                Expression::Identifier(_)
                | Expression::NumericLiteral(_)
                | Expression::StaticMemberExpression(_) => None,
                _ => return None,
            };
            let (Some(lo), Some(top)) = (
                match from {
                    Some(n) => Some(Poly::whole(n as i64)),
                    None => Some(Poly::name(&self.local_py(&var))),
                },
                match strip(&test.right) {
                    Expression::StaticMemberExpression(_) => Some(Poly::name(&bound)),
                    other => self.int_poly(other, &scan),
                }
                .and_then(|n| n.plus(&Poly::whole(1), -1)),
            ) else {
                return None;
            };
            let turn = Turn {
                js: var.clone(),
                py: self.local_py(&var),
                lo,
                end: top.plus(&Poly::whole(1), 1)?,
                top,
                site: f.span.start,
            };
            if entry == SIDE {
                scan.index = (0, scan_top(&scan, &bound));
            }
            let mut settled = false;
            // A mask of 32 bits is reached in as many doublings.
            for _ in 0..40 {
                scan.changed = false;
                scan.wide = false;
                scan.live.clear();
                scan.sums = 0;
                scan.fixed.clear();
                scan.checks.clear();
                scan.turns = vec![turn.clone()];
                for row in scan.rows.values_mut().flatten() {
                    row.used = false;
                }
                if self
                    .int_stmt(&f.body, f.span.start, &mut scan, 0, &mut Vec::new())
                    .is_none()
                {
                    break;
                }
                if !scan.changed {
                    settled = true;
                    break;
                }
                // An interval still grows.
                scan.wide = true;
            }
            if !settled {
                if scan.wide {
                    continue;
                }
                return None;
            }
            // A few turns that only read at places of their own cost less than the guard.
            if !scan.sources.iter().any(|s| s.read || s.written)
                && scan.turned.is_empty()
                && bound.parse::<i64>().is_ok_and(|n| n < 16)
            {
                return None;
            }
            // The narrower entry is for an index that is a product.
            if entry == SIDE && scan.checks.is_empty() {
                continue;
            }
            let var_py = self.local_py(&var);
            if !scan.sources.iter().any(|s| s.read || s.placed)
                || name.is_some_and(|n| {
                    n == var_py || scan.summed.contains(&n) || scan.mixed.contains(&n)
                })
                || scan.outer.contains_key(&var_py)
                || scan.turned.iter().any(|t| *t == var_py || scan.outer.contains_key(t))
                // Nothing says it is a string but a `charCodeAt`.
                || scan.sources.iter().any(|s| s.text && s.checked && !s.read)
            {
                return None;
            }
            let mut guard: Vec<String> = scan
                .sources
                .iter()
                .filter(|s| s.checked)
                .map(|s| format!("{} is not None", s.view))
                .collect();
            if from.is_none() {
                guard.push(format!("type({var_py}) is int"));
                guard.push(format!("0 <= {var_py}"));
            }
            for py in scan.outer.keys() {
                guard.push(format!("type({py}) is int"));
                let (lo, hi) = scan.guarded(py);
                guard.push(format!("{lo} <= {py} <= {hi}"));
            }
            if !bound.parse::<i64>().is_ok_and(|n| n <= TURNS) {
                guard.push(format!("{bound} <= {TURNS}"));
            }
            for s in scan.sources.iter().filter(|s| s.read) {
                if format!("len({})", s.view) != bound {
                    guard.push(format!("{bound} <= len({})", s.view));
                }
            }
            guard.append(&mut scan.checks);
            let views = scan.sources.iter().filter_map(|s| self.int_view(s));
            return Some(IntPlan {
                var: var_py,
                step,
                bound,
                views: views.collect(),
                guard,
                names: scan.sources.len(),
                scan,
            });
        }
        None
    }

    /// J105-PT4: the loop `plan` describes, twice: the copy under its guard, else the general loop.
    pub(super) fn int_loop(
        &mut self,
        f: &ForStatement<'_>,
        plan: IntPlan,
        indent: usize,
        out: &mut Vec<String>,
    ) {
        let Some(ForStatementInit::VariableDeclaration(v)) = &f.init else {
            unreachable!("counted_head matched a let init")
        };
        let p = pad(indent);
        self.var_decl(v, indent, out);
        self.tmp += plan.names;
        out.extend(plan.views.iter().map(|line| format!("{p}{line}")));
        out.push(format!("{p}if {}:", plan.guard.join(" and ")));
        let (i, bound) = (&plan.var, &plan.bound);
        let stride = if plan.step == 1 {
            String::new()
        } else {
            format!(", {}", plan.step)
        };
        let head = format!(
            "{}for {i} in range({i}, {bound}{stride}):  # noqa: B020",
            pad(indent + 1)
        );
        let mut scan = plan.scan;
        scan.live.clear();
        scan.fixed.clear();
        scan.sums = 0;
        scan.emit = true;
        // What a `return` in the copy reads: the variable is an index, the checked locals are ints.
        let depth = self.narrow.len();
        if let Some(key) = self.var_key(&scan.var) {
            self.narrow.push((key, Fact::idx()));
        }
        for name in scan.outer.values() {
            if let Some(key) = self.var_key(name) {
                self.narrow.push((key, Fact::int()));
            }
        }
        self.breaks.push(BreakTarget::Loop);
        let mut body = Vec::new();
        self.int_arm(&f.body, f.span.start, &mut scan, indent + 2, &mut body)
            .expect("int_loop_plan walked this body");
        out.extend(scan.row_lines(f.span.start, &scan.turns[0].end, &pad(indent + 1)));
        out.push(head);
        out.append(&mut body);
        self.breaks.pop();
        self.narrow.truncate(depth);
        out.push(format!("{p}else:"));
        self.fast_init_done = true;
        // J105-PT102: a loop inside keeps the copy it has without this one.
        let whole = usize::from(scan.turned.is_empty());
        self.in_fallback += whole;
        self.c_for_loop(f, indent + 1, out);
        self.in_fallback -= whole;
        self.fast_init_done = false;
    }

    /// J105-PT4: the Python local of `name`, a binding of the function being lowered that is bound before the loop at
    /// `from` starts and that no cell and no `catch` holds.
    fn int_local(&self, name: &str, pos: u32, from: u32) -> Option<String> {
        if self.scope_of(name, pos)? + 1 != self.scopes.len()
            || self.catch_param(name).is_some()
            || self.self_name(name).is_some()
            || self.site_at(name, pos) >= from
        {
            return None;
        }
        Some(self.local_py(name)).filter(|py| is_name(py))
    }

    /// J105-PT4: the source `e` names, noted once: its place in `IntScan::sources`.
    fn int_source(&mut self, e: &Expression<'_>, from: u32, scan: &mut IntScan) -> Option<usize> {
        let Expression::Identifier(id) = strip(e) else {
            return None;
        };
        let name = id.name.as_str();
        let py = self.int_local(name, id.span.start, from)?;
        if name == scan.var || self.typed_array(e).is_some() {
            return None;
        }
        if let Some(at) = scan.sources.iter().position(|s| s.name == name) {
            return Some(at);
        }
        let key = self.var_key(name)?;
        let text = self.current(&key).is_some_and(|f| f.str_ && !f.top);
        let mut view = format!("_js_view{}", scan.first + scan.sources.len());
        let line = if text {
            match self.units_of(strip(e), true) {
                Some(units) => {
                    view = units;
                    None
                }
                None => Some(format!("{view} = _js_code_units({py})")),
            }
        } else if self.decl_of(strip(e)).bytes {
            // The bytes themselves, exact types only: a subclass, a Proxy or an array is none of them.
            Some(format!(
                "{view} = {py} if type({py}) is bytes or type({py}) is bytearray else {}",
                bytes_view(&py)
            ))
        } else if self.site_at(name, id.span.start) == 0 {
            // A parameter no typed body proves a `str` is none in the general one.
            return None;
        } else {
            // No `str` by proof: one by the guard.
            Some(format!(
                "{view} = _js_code_units({py}) if type({py}) is str else None"
            ))
        };
        let bytes = !text && self.decl_of(strip(e)).bytes;
        scan.sources.push(IntSource {
            name: name.to_string(),
            view,
            line,
            text: !bytes,
            checked: !text,
            read: false,
            placed: false,
            written: false,
            cut: false,
        });
        Some(scan.sources.len() - 1)
    }

    /// The line that binds the view of `s`. J105-PT102: of an array the copy writes, an array of JS alone: what a
    /// write to a host's bytes does is the general loop's to say.
    fn int_view(&self, s: &IntSource) -> Option<String> {
        if s.cut && !s.written {
            // A stretch is no copy: a view of a view. A host`s `bytearray` may not be held, its length would be stuck.
            let py = self.local_py(&s.name);
            return Some(format!(
                "{} = memoryview({py}) if type({py}) is bytes else {}",
                s.view,
                bytes_view(&py)
            ));
        }
        if s.written {
            return Some(format!(
                "{} = {}",
                s.view,
                bytes_view(&self.local_py(&s.name))
            ));
        }
        s.line.clone()
    }

    /// J105-PT102: the place `m` names of an array of bytes, `<view>[<index>]`: the variable of the copied loop
    /// itself, or a whole number the guard holds within the array.
    fn int_place(
        &mut self,
        m: &ComputedMemberExpression<'_>,
        from: u32,
        scan: &mut IntScan,
    ) -> Option<(usize, String)> {
        if m.optional {
            return None;
        }
        if self.int_at(&m.expression, scan).is_some() {
            let at = self.int_source(&m.object, from, scan)?;
            let source = &mut scan.sources[at];
            if source.text {
                return None;
            }
            source.read = true;
            let code = format!("{}[{}]", source.view, self.local_py(&scan.var));
            return Some((at, code));
        }
        let at = self.int_source(&m.object, from, scan)?;
        if scan.sources[at].text {
            return None;
        }
        let index = self.int_expr(&m.expression, from, scan)?;
        let place = self.int_poly(&m.expression, scan)?;
        let source = &mut scan.sources[at];
        source.placed = true;
        let view = source.view.clone();
        scan.index_held(&place, &Poly::name(&format!("len({view})")))?;
        let code = scan
            .row_place(at, &place)
            .unwrap_or_else(|| format!("{view}[{}]", index.code));
        Some((at, code))
    }

    /// J105-PT102: `b[i] = value`, or `b[i] = b[i] op value`: the low eight bits, ToUint8 of a whole number.
    #[allow(clippy::too_many_arguments)]
    fn int_put(
        &mut self,
        m: &ComputedMemberExpression<'_>,
        op: Option<BinaryOperator>,
        right: Option<&Expression<'_>>,
        from: u32,
        scan: &mut IntScan,
        p: &str,
        out: &mut Vec<String>,
    ) -> Option<()> {
        let (at, code) = self.int_place(m, from, scan)?;
        scan.sources[at].written = true;
        let value = match right {
            Some(e) => self.int_expr(e, from, scan)?,
            None => Int {
                code: "1".to_string(),
                prec: ATOM,
                span: (1, 1),
            },
        };
        let value = match op {
            None => value,
            Some(op) => {
                let old = Int {
                    code: code.clone(),
                    prec: ATOM,
                    span: BYTE,
                };
                let done = int_binary(op, old, value);
                scan.wide |= done.is_none();
                done?
            }
        };
        let byte = if value.within(BYTE) {
            value.code
        } else {
            format!("{} & 255", value.at(BIT_AND))
        };
        out.push(format!("{p}{code} = {byte}"));
        Some(())
    }

    /// J105-PT102: a counted loop inside the copied one: its bounds are known when it starts, and its variable is
    /// never negative.
    fn int_for(
        &mut self,
        f: &ForStatement<'_>,
        from: u32,
        scan: &mut IntScan,
        indent: usize,
        out: &mut Vec<String>,
    ) -> Option<()> {
        // One loop inside another.
        if scan.turns.len() > 1 || !self.head_cells(f).is_empty() {
            return None;
        }
        let (var, test, step) = self.counted_head(f)?;
        let Some(ForStatementInit::VariableDeclaration(v)) = &f.init else {
            return None;
        };
        let init = v.declarations[0].init.as_ref()?;
        let py = Some(self.local_py(&var)).filter(|py| is_name(py))?;
        if scan.turns.iter().any(|t| t.py == py || t.js == var) {
            return None;
        }
        let lo = self.int_poly_of(init, from, scan)?;
        let bound = self.int_poly_of(&test.right, from, scan)?;
        scan.held(&lo.1)?;
        let hull = (
            lo.0.span.0.max(0),
            (bound.0.span.1 - 1).max(lo.0.span.1).max(0),
        );
        scan.turned.insert(py.clone());
        scan.hulls.insert(py.clone(), hull);
        scan.turns.push(Turn {
            js: var.clone(),
            py: py.clone(),
            lo: lo.1.clone(),
            top: bound.1.plus(&Poly::whole(1), -1)?,
            site: f.span.start,
            end: bound.1.clone(),
        });
        let range = match (lo.1.constant(), step) {
            (Some(0), 1) => bound.0.code,
            (_, 1) => format!("{}, {}", lo.0.code, bound.0.code),
            _ => format!("{}, {}, {step}", lo.0.code, bound.0.code),
        };
        let mut body = Vec::new();
        self.breaks.push(BreakTarget::Loop);
        let done = self.int_arm(&f.body, from, scan, indent + 1, &mut body);
        self.breaks.pop();
        scan.turns.pop();
        out.extend(scan.row_lines(f.span.start, &bound.1, &pad(indent)));
        out.push(format!("{}for {py} in range({range}):", pad(indent)));
        out.append(&mut body);
        done
    }

    fn int_poly_of(
        &mut self,
        e: &Expression<'_>,
        from: u32,
        scan: &mut IntScan,
    ) -> Option<(Int, Poly)> {
        Some((self.int_expr(e, from, scan)?, self.int_poly(e, scan)?))
    }

    /// J105-PT4: a statement of the copy; None for a form or an interval the copy has no proof for.
    fn int_stmt(
        &mut self,
        s: &Statement<'_>,
        from: u32,
        scan: &mut IntScan,
        indent: usize,
        out: &mut Vec<String>,
    ) -> Option<()> {
        let p = pad(indent);
        match s {
            Statement::EmptyStatement(_) => {}
            Statement::BlockStatement(b) => {
                let renamed = b
                    .body
                    .first()
                    .and_then(|first| self.block_renames.get(&first.span().start))
                    .cloned()
                    .unwrap_or_default();
                let undo = self.enter_renames(renamed);
                // Its constants end with it: the name may hold nothing after it, or another value.
                let fixed = scan.fixed.clone();
                let done = b
                    .body
                    .iter()
                    .try_for_each(|s| self.int_stmt(s, from, scan, indent, out));
                self.exit_renames(undo);
                scan.fixed = fixed;
                done?;
            }
            Statement::BreakStatement(b) if b.label.is_none() => out.push(format!("{p}break")),
            Statement::ContinueStatement(c) if c.label.is_none() => {
                out.push(format!("{p}continue"));
            }
            // It leaves the loop, whose locals hold what the general loop's would.
            Statement::ReturnStatement(_) | Statement::ThrowStatement(_)
                if scan.turns.len() == 1 =>
            {
                if scan.emit {
                    self.stmt(s, indent, out);
                }
            }
            Statement::IfStatement(i) => {
                let test = self.int_test(&i.test, from, scan)?.0;
                out.push(format!("{p}if {test}:"));
                self.int_where(&i.test, true, scan, |me, scan| {
                    me.int_arm(&i.consequent, from, scan, indent + 1, out)
                })?;
                if let Some(other) = &i.alternate {
                    out.push(format!("{p}else:"));
                    self.int_where(&i.test, false, scan, |me, scan| {
                        me.int_arm(other, from, scan, indent + 1, out)
                    })?;
                }
            }
            Statement::ForStatement(f) => {
                let renamed = self.head_renames.get(&f.span.start).cloned();
                let undo = self.enter_renames(renamed.unwrap_or_default());
                let done = self.int_for(f, from, scan, indent, out);
                self.exit_renames(undo);
                done?;
            }
            Statement::VariableDeclaration(v) => {
                if !matches!(
                    v.kind,
                    VariableDeclarationKind::Let | VariableDeclarationKind::Const
                ) {
                    return None;
                }
                for d in &v.declarations {
                    let BindingPattern::BindingIdentifier(id) = &d.id else {
                        return None;
                    };
                    let value = self.int_expr(d.init.as_ref()?, from, scan)?;
                    let py = Some(self.local_py(id.name.as_str())).filter(|py| is_name(py))?;
                    if id.name == scan.var.as_str()
                        || scan.outer.contains_key(&py)
                        || scan.turns.iter().any(|t| t.py == py)
                    {
                        return None;
                    }
                    let sum = (v.kind == VariableDeclarationKind::Const)
                        .then(|| self.int_poly(d.init.as_ref()?, scan))
                        .flatten();
                    match sum {
                        Some(sum) => scan.fixed.insert(py.clone(), sum),
                        None => scan.fixed.remove(&py),
                    };
                    scan.live.insert(py.clone());
                    scan.hold(&py, value.span);
                    out.push(format!("{p}{py} = {}", value.code));
                }
            }
            Statement::ExpressionStatement(x) => match strip(&x.expression) {
                Expression::UpdateExpression(u) => {
                    let one = Int {
                        code: "1".to_string(),
                        prec: ATOM,
                        span: (1, 1),
                    };
                    let op = match u.operator {
                        UpdateOperator::Increment => BinaryOperator::Addition,
                        UpdateOperator::Decrement => BinaryOperator::Subtraction,
                    };
                    let id = match &u.argument {
                        SimpleAssignmentTarget::AssignmentTargetIdentifier(id) => id,
                        SimpleAssignmentTarget::ComputedMemberExpression(m) => {
                            return self.int_put(m, Some(op), None, from, scan, &p, out);
                        }
                        // `b[i]!++`
                        SimpleAssignmentTarget::TSNonNullExpression(x) => {
                            let Expression::ComputedMemberExpression(m) = strip(&x.expression)
                            else {
                                return None;
                            };
                            return self.int_put(m, Some(op), None, from, scan, &p, out);
                        }
                        _ => return None,
                    };
                    self.int_store(id, Some(op), one, from, scan, &p, out)?;
                }
                Expression::AssignmentExpression(a) => {
                    let place = match &a.left {
                        AssignmentTarget::ComputedMemberExpression(m) => Some(&**m),
                        // `b[i]! += 1`
                        AssignmentTarget::TSNonNullExpression(x) => match strip(&x.expression) {
                            Expression::ComputedMemberExpression(m) => Some(&**m),
                            _ => None,
                        },
                        _ => None,
                    };
                    if let Some(m) = place {
                        let op = match a.operator {
                            AssignmentOperator::Assign => None,
                            op => Some(int_assign(op)?),
                        };
                        return self.int_put(m, op, Some(&a.right), from, scan, &p, out);
                    }
                    let AssignmentTarget::AssignmentTargetIdentifier(id) = &a.left else {
                        return None;
                    };
                    let (op, right) = match (a.operator, strip(&a.right)) {
                        // `v = v + e`, a sum as `v += e` is.
                        (AssignmentOperator::Assign, Expression::BinaryExpression(b))
                            if matches!(
                                b.operator,
                                BinaryOperator::Addition | BinaryOperator::Subtraction
                            ) && matches!(strip(&b.left), Expression::Identifier(l) if l.name == id.name) =>
                        {
                            (Some(b.operator), &b.right)
                        }
                        (AssignmentOperator::Assign, _) => (None, &a.right),
                        (op, _) => (Some(int_assign(op)?), &a.right),
                    };
                    let value = self.int_expr(right, from, scan)?;
                    self.int_store(id, op, value, from, scan, &p, out)?;
                }
                _ => return None,
            },
            _ => return None,
        }
        Some(())
    }

    /// J105-PT4: an arm of an `if` of the copy.
    fn int_arm(
        &mut self,
        s: &Statement<'_>,
        from: u32,
        scan: &mut IntScan,
        indent: usize,
        out: &mut Vec<String>,
    ) -> Option<()> {
        let start = out.len();
        self.int_stmt(s, from, scan, indent, out)?;
        if out.len() == start {
            out.push(format!("{}pass", pad(indent)));
        }
        Some(())
    }

    /// J105-PT4: `id = value`, or `id = id op value`.
    #[allow(clippy::too_many_arguments)]
    fn int_store(
        &mut self,
        id: &IdentifierReference<'_>,
        op: Option<BinaryOperator>,
        value: Int,
        from: u32,
        scan: &mut IntScan,
        p: &str,
        out: &mut Vec<String>,
    ) -> Option<()> {
        if scan.turns.iter().any(|t| t.js == id.name.as_str()) {
            return None;
        }
        let old = self.int_name(id, from, scan)?;
        let py = old.code.clone();
        // A loop inside turns more often than `TURNS`.
        let sum = matches!(
            op,
            Some(BinaryOperator::Addition | BinaryOperator::Subtraction)
        ) && scan.turns.len() == 1;
        if scan.outer.contains_key(&py) && !scan.mixed.contains(&py) {
            scan.sums += 1;
            if scan.summed.insert(py.clone()) {
                scan.hulls
                    .insert(py.clone(), (-2 * SUM_ENTRY, 2 * SUM_ENTRY));
                scan.changed = true;
            }
            if sum && value.within((-SUM_TERM, SUM_TERM)) && scan.sums <= SUM_SITES {
                let word = if op == Some(BinaryOperator::Addition) {
                    "+"
                } else {
                    "-"
                };
                out.push(format!("{p}{py} = {py} {word} {}", value.at(MUL)));
                return Some(());
            }
            // Not only a sum: the walk starts over with what `entry` admits of it.
            scan.summed.remove(&py);
            scan.mixed.insert(py.clone());
            scan.hulls.insert(py, scan.entry);
            scan.changed = true;
            return Some(());
        }
        let value = match op {
            None => value,
            Some(op) => {
                let done = int_binary(op, old, value);
                scan.wide |= done.is_none();
                done?
            }
        };
        scan.hold(&py, value.span);
        out.push(format!("{p}{py} = {}", value.code));
        Some(())
    }

    /// J105-PT4: a local read in the copy.
    fn int_name(
        &mut self,
        id: &IdentifierReference<'_>,
        from: u32,
        scan: &mut IntScan,
    ) -> Option<Int> {
        let name = id.name.as_str();
        let py = self.local_py(name);
        let span = if name == scan.var {
            scan.index
        } else if scan.live.contains(&py) || scan.turns.iter().any(|t| t.py == py) {
            scan.hulls[&py]
        } else {
            // A local of the body read before its declaration (its dead zone) starts after `from`.
            let py = self.int_local(name, id.span.start, from)?;
            if scan.sources.iter().any(|s| s.name == name) {
                return None;
            }
            scan.outer.insert(py.clone(), name.to_string());
            let entry = scan.guarded(&py);
            *scan.hulls.entry(py).or_insert(entry)
        };
        is_name(&py).then_some(Int {
            code: py,
            prec: ATOM,
            span,
        })
    }

    /// J105-PT4: a whole number of the copy.
    fn int_expr(&mut self, e: &Expression<'_>, from: u32, scan: &mut IntScan) -> Option<Int> {
        let whole = |n: i64| Int {
            code: n.to_string(),
            prec: ATOM,
            span: (n, n),
        };
        match strip(e) {
            Expression::NumericLiteral(n) => (n.value.fract() == 0.0
                && (0.0..=EXACT as f64).contains(&n.value))
            .then(|| whole(n.value as i64)),
            Expression::Identifier(id) if !self.is_scoped(id.name.as_str()) => {
                self.int_literal(e).map(|n| whole(n as i64))
            }
            Expression::Identifier(id) => self.int_name(id, from, scan),
            Expression::ComputedMemberExpression(m) => Some(Int {
                code: self.int_place(m, from, scan)?.1,
                prec: ATOM,
                span: BYTE,
            }),
            Expression::CallExpression(c)
                if !c.optional && c.arguments.len() == 1 && self.is_math_abs(&c.callee) =>
            {
                let value = self.int_expr(c.arguments[0].as_expression()?, from, scan)?;
                let (lo, hi) = value.span;
                Some(Int {
                    code: format!("abs({})", value.code),
                    prec: ATOM,
                    span: if lo >= 0 {
                        (lo, hi)
                    } else if hi <= 0 {
                        (-hi, -lo)
                    } else {
                        (0, hi.max(-lo))
                    },
                })
            }
            Expression::CallExpression(c) if !c.optional && c.arguments.len() == 1 => {
                let Expression::StaticMemberExpression(m) = strip(&c.callee) else {
                    return None;
                };
                if m.optional || m.property.name != "charCodeAt" {
                    return None;
                }
                self.int_at(c.arguments[0].as_expression()?, scan)?;
                let at = self.int_source(&m.object, from, scan)?;
                let source = &mut scan.sources[at];
                if !source.text {
                    return None;
                }
                source.read = true;
                Some(Int {
                    code: format!("ord({}[{}])", source.view, self.local_py(&scan.var)),
                    prec: ATOM,
                    span: (0, 65535),
                })
            }
            Expression::StaticMemberExpression(m) if !m.optional && m.property.name == "length" => {
                let at = self.int_source(&m.object, from, scan)?;
                Some(Int {
                    code: format!("len({})", scan.sources[at].view),
                    prec: ATOM,
                    span: (0, crate::types::IDX_MAX as i64),
                })
            }
            Expression::UnaryExpression(u) => {
                let value = self.int_expr(&u.argument, from, scan)?;
                let (lo, hi) = value.span;
                let (word, span) = match u.operator {
                    // `-0` is no int.
                    UnaryOperator::UnaryNegation if lo > 0 || hi < 0 => ("-", (-hi, -lo)),
                    UnaryOperator::BitwiseNot if value.within(INT32) => ("~", (-1 - hi, -1 - lo)),
                    UnaryOperator::UnaryNegation | UnaryOperator::BitwiseNot => {
                        scan.wide = true;
                        return None;
                    }
                    _ => return None,
                };
                Some(Int {
                    code: format!("{word}{}", value.at(UNARY)),
                    prec: UNARY,
                    span,
                })
            }
            Expression::ConditionalExpression(c) => {
                let test = self.int_test(&c.test, from, scan)?;
                let yes = self.int_where(&c.test, true, scan, |me, scan| {
                    me.int_expr(&c.consequent, from, scan)
                })?;
                let no = self.int_where(&c.test, false, scan, |me, scan| {
                    me.int_expr(&c.alternate, from, scan)
                })?;
                let test = if test.1 < OR {
                    format!("({})", test.0)
                } else {
                    test.0
                };
                Some(Int {
                    code: format!("{} if {test} else {}", yes.at(OR), no.at(OR)),
                    prec: TERNARY,
                    span: hull(yes.span, no.span),
                })
            }
            Expression::BinaryExpression(b) => {
                use BinaryOperator as Op;
                if !matches!(
                    b.operator,
                    Op::Addition
                        | Op::Subtraction
                        | Op::Multiplication
                        | Op::Remainder
                        | Op::BitwiseAnd
                        | Op::BitwiseOR
                        | Op::BitwiseXOR
                        | Op::ShiftLeft
                        | Op::ShiftRight
                        | Op::ShiftRightZeroFill
                ) {
                    return None;
                }
                let left = self.int_expr(&b.left, from, scan)?;
                let right = self.int_expr(&b.right, from, scan)?;
                let done = int_binary(b.operator, left, right);
                scan.wide |= done.is_none();
                done
            }
            _ => None,
        }
    }

    /// J105-PT102: `e` is the global `Math.abs`.
    fn is_math_abs(&self, e: &Expression<'_>) -> bool {
        matches!(strip(e), Expression::StaticMemberExpression(m)
            if !m.optional && m.property.name == "abs"
                && matches!(strip(&m.object), Expression::Identifier(id) if id.name == "Math")
                && self.names_global("Math"))
    }

    /// J105-PT4: `e` is the loop variable.
    fn int_at(&self, e: &Expression<'_>, scan: &IntScan) -> Option<()> {
        matches!(strip(e), Expression::Identifier(id) if id.name == scan.var.as_str()).then_some(())
    }

    /// J105-PT4: a test of the copy (its code and how strongly it binds): comparisons of whole numbers, what `&&`,
    /// `||` and `!` make of them, and a whole number, false when 0 in both languages.
    fn int_test(
        &mut self,
        e: &Expression<'_>,
        from: u32,
        scan: &mut IntScan,
    ) -> Option<(String, u8)> {
        let at = |(code, prec): (String, u8), min: u8| {
            if prec < min {
                format!("({code})")
            } else {
                code
            }
        };
        match strip(e) {
            Expression::LogicalExpression(l) => {
                let (word, prec) = match l.operator {
                    LogicalOperator::And => ("and", AND),
                    LogicalOperator::Or => ("or", OR),
                    LogicalOperator::Coalesce => return None,
                };
                let left = self.int_test(&l.left, from, scan)?;
                let and = l.operator == LogicalOperator::And;
                let right = self.int_where(&l.left, and, scan, |me, scan| {
                    me.int_test(&l.right, from, scan)
                })?;
                Some((
                    format!("{} {word} {}", at(left, prec), at(right, prec)),
                    prec,
                ))
            }
            Expression::UnaryExpression(u) if u.operator == UnaryOperator::LogicalNot => {
                let value = self.int_test(&u.argument, from, scan)?;
                Some((format!("not {}", at(value, NOT)), NOT))
            }
            Expression::BinaryExpression(b)
                if matches!(
                    b.operator,
                    BinaryOperator::LessThan
                        | BinaryOperator::LessEqualThan
                        | BinaryOperator::GreaterThan
                        | BinaryOperator::GreaterEqualThan
                        | BinaryOperator::StrictEquality
                        | BinaryOperator::StrictInequality
                ) =>
            {
                let word = match b.operator {
                    BinaryOperator::LessThan => "<",
                    BinaryOperator::LessEqualThan => "<=",
                    BinaryOperator::GreaterThan => ">",
                    BinaryOperator::GreaterEqualThan => ">=",
                    BinaryOperator::StrictEquality => "==",
                    _ => "!=",
                };
                let left = self.int_expr(&b.left, from, scan)?;
                let right = self.int_expr(&b.right, from, scan)?;
                Some((
                    format!("{} {word} {}", left.at(CMP + 1), right.at(CMP + 1)),
                    CMP,
                ))
            }
            other => {
                let value = self.int_expr(other, from, scan)?;
                Some((value.code, value.prec))
            }
        }
    }
}

impl IntScan {
    /// What the guard admits of `py`.
    fn guarded(&self, py: &str) -> Span64 {
        if self.summed.contains(py) {
            (-SUM_ENTRY, SUM_ENTRY)
        } else if self.positive.contains(py) {
            (self.entry.0.max(0), self.entry.1)
        } else {
            self.entry
        }
    }

    /// `py` holds a value within `span` too.
    fn hold(&mut self, py: &str, span: Span64) {
        let now = self.hulls.get(py).map_or(span, |old| hull(*old, span));
        if self.hulls.insert(py.to_string(), now) != Some(now) {
            self.changed = true;
        }
    }
}
