//! J105-PT102: the places a copied loop of whole numbers reads and writes besides its own variable, `b[at + i - bpp]`:
//! each index is a sum of products of names that do not change while the copy runs and of the loops' variables, so
//! its smallest and its largest value are known before the first turn, and the guard asks them once.

use super::super::super::*;
use super::IntScan;

/// A sum of products of names that hold no negative number, each product with a whole factor other than 0. A name is
/// the Python code of a local, or `len(<view>)`; the product of nothing is 1.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Poly(BTreeMap<Vec<String>, i64>);

/// More products than this are no index anybody writes.
const TERMS: usize = 16;

impl Poly {
    pub(super) fn whole(n: i64) -> Poly {
        Poly(
            [(Vec::new(), n)]
                .into_iter()
                .filter(|(_, n)| *n != 0)
                .collect(),
        )
    }

    pub(super) fn name(name: &str) -> Poly {
        Poly([(vec![name.to_string()], 1)].into_iter().collect())
    }

    /// `self + factor * other`.
    pub(super) fn plus(&self, other: &Poly, factor: i64) -> Option<Poly> {
        let mut out = self.0.clone();
        for (names, n) in &other.0 {
            let sum = out
                .get(names)
                .copied()
                .unwrap_or(0)
                .checked_add(n.checked_mul(factor)?)?;
            if sum == 0 {
                out.remove(names);
            } else {
                out.insert(names.clone(), sum);
            }
        }
        (out.len() <= TERMS).then_some(Poly(out))
    }

    pub(super) fn times(&self, other: &Poly) -> Option<Poly> {
        let mut out = Poly::default();
        for (a, m) in &self.0 {
            for (b, n) in &other.0 {
                let mut names = [a.as_slice(), b.as_slice()].concat();
                names.sort();
                out = out.plus(
                    &Poly([(names, m.checked_mul(*n)?)].into_iter().collect()),
                    1,
                )?;
            }
        }
        Some(out)
    }

    /// The number it is, when no name is in it.
    pub(super) fn constant(&self) -> Option<i64> {
        match self.0.len() {
            0 => Some(0),
            1 => self.0.get(&Vec::new()).copied(),
            _ => None,
        }
    }

    pub(super) fn names(&self) -> impl Iterator<Item = &String> {
        self.0.keys().flatten()
    }

    /// The largest it can be (`most`) or the smallest over `lo <= var <= top`: no product is negative without its
    /// factor, so one with a factor above 0 grows with `var` and one below 0 falls. None: `var` twice in a product.
    fn extreme(&self, var: &Turn, most: bool) -> Option<Poly> {
        let mut out = Poly::default();
        for (names, n) in &self.0 {
            let mut rest = names.clone();
            let term = match rest.iter().position(|x| *x == var.py) {
                None => Poly([(rest, *n)].into_iter().collect()),
                Some(at) => {
                    rest.remove(at);
                    if rest.contains(&var.py) {
                        return None;
                    }
                    let end = if (*n > 0) == most { &var.top } else { &var.lo };
                    Poly([(rest, *n)].into_iter().collect()).times(end)?
                }
            };
            out = out.plus(&term, 1)?;
        }
        Some(out)
    }

    /// What `var` is held to by `0 <= self`: from below (true) or from above. None: `var` is not alone in a product
    /// with the factor 1 or -1.
    fn solved(&self, var: &str) -> Option<(bool, Poly)> {
        let key = vec![var.to_string()];
        let n = self.0.get(&key).copied().filter(|n| n.abs() == 1)?;
        let mut rest = self.clone();
        rest.0.remove(&key);
        if rest.names().any(|x| x == var) {
            return None;
        }
        let bound = if n == 1 {
            Poly::default().plus(&rest, -1)?
        } else {
            rest
        };
        Some((n == 1, bound))
    }

    /// The products with a factor above 0 (`sign` 1) or below, without a sign.
    fn side(&self, sign: i64) -> Vec<String> {
        self.0
            .iter()
            .rev()
            .filter(|(_, n)| n.signum() == sign)
            .map(|(names, n)| {
                let mut factors = names.clone();
                if n.abs() != 1 || names.is_empty() {
                    factors.push(n.abs().to_string());
                }
                factors.join(" * ")
            })
            .collect()
    }

    /// `0 <= self` in Python, each side without a minus.
    fn not_negative(&self) -> String {
        let side = |sign| Some(self.side(sign).join(" + ")).filter(|s| !s.is_empty());
        let zero = || "0".to_string();
        format!(
            "{} <= {}",
            side(-1).unwrap_or_else(zero),
            side(1).unwrap_or_else(zero)
        )
    }

    /// It in Python, in the names `fixed` gives such sums where one makes it shorter.
    fn code(&self, fixed: &BTreeMap<String, Poly>) -> String {
        let mut best = self.clone();
        let mut plus = Vec::new();
        for (name, sum) in fixed {
            if let Some(rest) = self.plus(sum, -1)
                && rest.0.len() < best.0.len()
            {
                best = rest;
                plus = vec![name.clone()];
            }
        }
        plus.extend(best.side(1));
        let mut code = plus.join(" + ");
        if code.is_empty() {
            code.push('0');
        }
        for term in best.side(-1) {
            code = format!("{code} - {term}");
        }
        code
    }
}

/// A loop of the copy around the statement the walk is at: what its variable lies between, both ends included,
/// whenever that statement runs.
#[derive(Clone, Debug)]
pub(super) struct Turn {
    /// The variable, as the source and as Python names it.
    pub(super) js: String,
    pub(super) py: String,
    pub(super) lo: Poly,
    pub(super) top: Poly,
    /// Where the loop starts in the source, and one more than the last `top` it began with.
    pub(super) site: u32,
    pub(super) end: Poly,
}

/// A stretch of an array one loop walks: `<view>[<from> + i]` for each `i` below the loop's end, cut out before the
/// loop, so that a turn adds nothing.
pub(super) struct Row {
    view: usize,
    from: Poly,
    name: String,
    pub(super) used: bool,
}

impl IntScan {
    /// The guard asks that `at` lies within the first `length` places wherever the walk is. None: it never does, or
    /// nothing says so before the loop.
    pub(super) fn index_held(&mut self, at: &Poly, length: &Poly) -> Option<()> {
        self.held(at)?;
        self.held(&length.plus(&Poly::whole(1), -1)?.plus(at, -1)?)
    }

    /// The guard asks `0 <= p` for every turn of the loops around.
    pub(super) fn held(&mut self, p: &Poly) -> Option<()> {
        let mut least = p.clone();
        let mut names: BTreeSet<String> = p.names().cloned().collect();
        for turn in self.turns.iter().rev() {
            least = least.extreme(turn, false)?;
            names.extend(least.names().cloned());
        }
        // The guard asks each to be no negative number: `extreme` relies on it.
        for name in names {
            if self.outer.contains_key(&name) && self.positive.insert(name.clone()) {
                let span = self.guarded(&name);
                self.hulls.insert(name, span);
                self.changed = true;
            }
        }
        match least.constant() {
            Some(n) => (n >= 0).then_some(()),
            None => {
                let text = least.not_negative();
                if !self.checks.contains(&text) {
                    self.checks.push(text);
                }
                Some(())
            }
        }
    }

    /// `0 <= p` for every turn of the loops around, by the signs alone.
    fn surely(&self, p: Option<Poly>) -> bool {
        let mut least = p;
        for turn in self.turns.iter().rev() {
            least = least.and_then(|p| p.extreme(turn, false));
        }
        least.is_some_and(|p| p.0.values().all(|n| *n >= 0))
    }

    /// The place `at` of the source `view` (`index_held` took it) in a `Row` of the innermost loop; None: it is no
    /// place that moves with the loop, or the loop is too short to gain.
    pub(super) fn row_place(&mut self, view: usize, at: &Poly) -> Option<String> {
        let turn = self.turns.last()?.clone();
        let depth = if self.turns.len() == 1 { "r" } else { "s" };
        if turn.end.constant().is_some_and(|n| n < 16) {
            return None;
        }
        let var = Poly::name(&turn.py);
        let from = at.plus(&var, -1)?;
        if from.names().any(|name| *name == turn.py) {
            return None;
        }
        let rows = self.rows.entry(turn.site).or_default();
        // The nearest stretch that surely holds it: its own, or one before it in the same row.
        let candidates: Vec<(usize, Poly, Poly)> = rows
            .iter()
            .enumerate()
            .filter(|(_, row)| row.view == view)
            .filter_map(|(k, row)| Some((k, row.from.clone(), at.plus(&row.from, -1)?)))
            .collect();
        let mut best: Option<(usize, Poly)> = None;
        for (k, start, rest) in candidates {
            // J105-PT111: one cut for a read under a condition (`r > 0`) starts below the array where that is not so.
            if !self.surely(Some(start)) {
                continue;
            }
            if best
                .as_ref()
                .is_some_and(|(_, b)| b.0.len() <= rest.0.len())
            {
                continue;
            }
            let below = turn
                .end
                .plus(&Poly::whole(1), -1)
                .and_then(|top| top.plus(&rest, -1));
            if self.surely(Some(rest.clone())) && self.surely(below) {
                best = Some((k, rest));
            }
        }
        if best.is_none() && self.surely(Some(from.clone())) {
            let rows = self.rows.entry(turn.site).or_default();
            // The loop inside cuts its own while the outer one's are in use.
            let name = format!("{}{depth}{}", self.sources[view].view, rows.len());
            rows.push(Row {
                view,
                from,
                name,
                used: false,
            });
            self.changed = true;
            best = Some((rows.len() - 1, var));
        }
        let (k, rest) = best?;
        self.sources[view].cut = true;
        let row = &mut self.rows.get_mut(&turn.site)?[k];
        row.used = true;
        Some(format!("{}[{}]", row.name, rest.code(&BTreeMap::new())))
    }

    /// The lines that cut the stretches the loop at `site` uses, before it starts.
    pub(super) fn row_lines(&self, site: u32, end: &Poly, p: &str) -> Vec<String> {
        let rows = self.rows.get(&site).into_iter().flatten();
        rows.filter(|row| row.used)
            .map(|row| {
                let to = row.from.plus(end, 1).unwrap_or_default();
                let (from, to) = (row.from.code(&self.fixed), to.code(&self.fixed));
                let view = &self.sources[row.view].view;
                format!("{p}{} = {view}[{from}:{to}]", row.name)
            })
            .collect()
    }

    /// The loops around where `0 <= p` holds too: the innermost variable of `p` starts later or ends earlier.
    fn hold_to(&mut self, p: &Poly) {
        let Some(at) = self
            .turns
            .iter()
            .rposition(|t| p.names().any(|name| *name == t.py))
        else {
            return;
        };
        let Some((below, bound)) = p.solved(&self.turns[at].py) else {
            return;
        };
        let turn = &mut self.turns[at];
        let end = if below { &mut turn.lo } else { &mut turn.top };
        // Two numbers: the one that says more. Else the condition, which was written for a reason.
        if let (Some(old), Some(new)) = (end.constant(), bound.constant())
            && (old >= new) == below
        {
            return;
        }
        *end = bound;
    }
}

impl<'s> Lowerer<'s> {
    /// `e` makes the bytes a function fills, `new Uint8Array(n)` or `Buffer.alloc(n)`: as an annotation, what a loop
    /// asks its value to be, never a proof.
    pub(in crate::lower) fn makes_bytes(&self, e: &Expression<'_>) -> bool {
        let named = |e: &Expression<'_>, name: &str| {
            matches!(strip(e), Expression::Identifier(id) if id.name == name)
                && (self.names_global(name) || self.node_imports.contains_key(name))
        };
        match strip(e) {
            Expression::NewExpression(n) => named(&n.callee, "Uint8Array"),
            Expression::CallExpression(c) => {
                matches!(strip(&c.callee), Expression::StaticMemberExpression(m)
                    if m.property.name == "alloc" && named(&m.object, "Buffer"))
            }
            _ => false,
        }
    }

    /// `e`, a whole number of the copy (`int_expr` took it), as a `Poly`; None when it is none, or holds a local
    /// that changes.
    pub(super) fn int_poly(&self, e: &Expression<'_>, scan: &IntScan) -> Option<Poly> {
        match strip(e) {
            Expression::NumericLiteral(n)
                if n.value.fract() == 0.0 && n.value.abs() <= super::EXACT as f64 =>
            {
                Some(Poly::whole(n.value as i64))
            }
            Expression::Identifier(id) if !self.is_scoped(id.name.as_str()) => {
                self.int_literal(e).map(|n| Poly::whole(n as i64))
            }
            Expression::Identifier(id) => {
                let py = self.local_py(id.name.as_str());
                if scan.turns.iter().any(|t| t.py == py) {
                    return Some(Poly::name(&py));
                }
                if scan.live.contains(&py) {
                    return scan.fixed.get(&py).cloned();
                }
                if !scan.outer.contains_key(&py)
                    || scan.summed.contains(&py)
                    || scan.mixed.contains(&py)
                {
                    return None;
                }
                Some(Poly::name(&py))
            }
            Expression::StaticMemberExpression(m) if m.property.name == "length" => {
                let Expression::Identifier(id) = strip(&m.object) else {
                    return None;
                };
                let source = scan.sources.iter().find(|s| s.name == id.name.as_str())?;
                Some(Poly::name(&format!("len({})", source.view)))
            }
            Expression::BinaryExpression(b) => {
                let left = self.int_poly(&b.left, scan)?;
                let right = self.int_poly(&b.right, scan)?;
                match b.operator {
                    BinaryOperator::Addition => left.plus(&right, 1),
                    BinaryOperator::Subtraction => left.plus(&right, -1),
                    BinaryOperator::Multiplication => left.times(&right),
                    _ => None,
                }
            }
            _ => None,
        }
    }

    /// `walk` where the test `e` (`int_test` took it) came out as `truth`.
    pub(super) fn int_where<T>(
        &mut self,
        e: &Expression<'_>,
        truth: bool,
        scan: &mut IntScan,
        walk: impl FnOnce(&mut Self, &mut IntScan) -> T,
    ) -> T {
        let before = scan.turns.clone();
        self.int_learn(e, truth, scan);
        let out = walk(self, scan);
        scan.turns = before;
        out
    }

    fn int_learn(&self, e: &Expression<'_>, truth: bool, scan: &mut IntScan) {
        use BinaryOperator as Op;
        match strip(e) {
            Expression::UnaryExpression(u) if u.operator == UnaryOperator::LogicalNot => {
                self.int_learn(&u.argument, !truth, scan);
            }
            Expression::LogicalExpression(l)
                if l.operator
                    == if truth {
                        LogicalOperator::And
                    } else {
                        LogicalOperator::Or
                    } =>
            {
                self.int_learn(&l.left, truth, scan);
                self.int_learn(&l.right, truth, scan);
            }
            Expression::BinaryExpression(b) => {
                // Only a loop's variable learns.
                let of_turn = |e: &Expression<'_>| matches!(strip(e), Expression::Identifier(id) if scan.turns.iter().any(|t| t.js == id.name.as_str()));
                if !of_turn(&b.left) && !of_turn(&b.right) {
                    return;
                }
                let (Some(l), Some(r)) =
                    (self.int_poly(&b.left, scan), self.int_poly(&b.right, scan))
                else {
                    return;
                };
                // `0 <= big - small - gap`.
                let mut hold = |big: &Poly, small: &Poly, gap: i64| {
                    if let Some(p) = big
                        .plus(small, -1)
                        .and_then(|p| p.plus(&Poly::whole(gap), -1))
                    {
                        scan.hold_to(&p);
                    }
                };
                match (b.operator, truth) {
                    (Op::LessThan, true) | (Op::GreaterEqualThan, false) => hold(&r, &l, 1),
                    (Op::LessEqualThan, true) | (Op::GreaterThan, false) => hold(&r, &l, 0),
                    (Op::GreaterThan, true) | (Op::LessEqualThan, false) => hold(&l, &r, 1),
                    (Op::GreaterEqualThan, true) | (Op::LessThan, false) => hold(&l, &r, 0),
                    (Op::StrictEquality, true) | (Op::StrictInequality, false) => {
                        hold(&l, &r, 0);
                        hold(&r, &l, 0);
                    }
                    // Not its first value: a later one.
                    (Op::StrictEquality, false) | (Op::StrictInequality, true) => {
                        for (var, end) in [(&l, &r), (&r, &l)] {
                            for turn in &mut scan.turns {
                                if *var == Poly::name(&turn.py)
                                    && turn.lo == *end
                                    && let Some(next) = end.plus(&Poly::whole(1), 1)
                                {
                                    turn.lo = next;
                                }
                            }
                        }
                    }
                    _ => {}
                }
            }
            _ => {}
        }
    }
}
