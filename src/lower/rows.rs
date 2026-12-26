//! J105-GE1: the lowering's dictionary call sites (`docs/compiler/dictionary.md` sections 2.3, 3,
//! 4.3). Every site where a row of the meaning dictionary may answer goes through `Lowerer::pick`:
//! a method call, an `Ns.name(...)` call, a global's call (each as a call or as a statement), a
//! `new` of an unshadowed global, and an unshadowed global or `Ns.name` read as a value. J105-LM0b: a
//! dotted path `Ns.a.b`, called or read (`path_namespace`), and a property read `x.k` (`pick_read`).
//!
//! What the site proves is gathered into a `dictionary::Site` (literals from the source, type facts
//! from the lowered `Py`s) and `Dictionary::select` chooses the row. When no row of the phrase reads
//! a type fact (every core row today), the row is chosen before anything is lowered, and the
//! unguarded verified row hands the site back to the lowering's own code for it (`Pick::Base`), so
//! today's programs compile to the same bytes. When some row of the phrase reads a type fact, the
//! receiver and the arguments are lowered first (once, left to right), the row is chosen on what
//! they proved (an optimistic fact proves nothing), and the chosen row is written here.
//!
//! This module owns only choosing and writing a row; the refusal machinery is the lowering's own
//! (`Lowerer::refuse`), and a row's `warn` is collected here and printed by `lib.rs`.

use std::collections::HashSet;

use oxc_ast::ast::*;
use oxc_span::Span;

use super::object_methods::{SlotCall, dispatch_with_text, may_be_object};
use super::{
    ADD, ATOM, CMP, LAMBDA, Lowerer, MUL, NOT, Py, answered, callee_text, counted, js_num, len_idx,
    py_str, ret_of, returned, row_ret, strip,
};
use crate::dictionary::template::{Binds, Need};
use crate::dictionary::{
    self, ArgSite, Dictionary, Emit, LitKind, LitValue, Meaning, Position, Returns, Site, Status,
    V_ALL, V_ARRAY, V_BIGINT, V_BOOL, V_FINITE_FLOAT, V_INDEX, V_INT, V_MAP, V_MATCH, V_NONFINITE,
    V_NULL, V_OBJECT, V_STR, V_UNDEF,
};
use crate::types::Fact;

/// What the dictionary sites of one lowering keep.
#[derive(Default)]
pub(super) struct RowState {
    /// The calls (by span start) that are a whole expression statement (`position = "statement"`).
    pub(super) statements: HashSet<u32>,
    /// Each translated site of a row with a `warn` (spec 2.1): where, and the text. A site visited
    /// twice (a function with a typed body is lowered twice) is printed once (`lib.rs`).
    pub(super) warnings: Vec<(Span, String)>,
    /// J105-GEX (GER B1): each site where a row was chosen (`Base`, a refusal or a written row), and
    /// the row's id. `dict verify` reads it to prove a case selected the row under test.
    pub(super) selected: Vec<(Span, String)>,
    /// J105-PT94: the call being lowered without its host row's `plain` (`Lowerer::host_call`).
    pub(super) host_general: Option<Span>,
}

impl RowState {
    /// J105-LMF1: `row` translates the site at `span`, written by the lowering's own code: its selection and
    /// its `warn` (spec 2.1) are recorded, as `Lowerer::write` records them.
    pub(super) fn chose(&mut self, span: Span, row: &Meaning) {
        self.selected.push((span, row.id.clone()));
        if let Some(warn) = &row.warn {
            self.warnings.push((span, warn.clone()));
        }
    }
}

/// The answer of `Lowerer::pick`.
pub(super) enum Pick {
    /// No row of the phrase holds here: the lowering does what it did before rows existed.
    None,
    /// The phrase's unguarded verified row holds and nothing more specific does: the lowering's own
    /// code for that row runs (its fast paths included), byte for byte as before J105-GE1.
    Base(&'static Meaning),
    /// The site is written (or refused) here.
    Done(Py),
}

/// The kind of phrase a site is.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Phrase<'n> {
    /// `.name` (`class_method`: a compiled or adapter class also declares the name).
    Method(&'n str, bool),
    /// `Ns.name`; J105-LM0b (D): `Ns.a.b` is the member `b` of `Ns.a`.
    Static(&'n str, &'n str),
    /// A global `name`.
    Global(&'n str),
    /// J105-MO1: `node:<module>.<name>`, called through its import's local binding.
    Node(&'n str, &'n str),
}

/// One dictionary site: the phrase, where it stands and its operands.
pub(super) struct RowCall<'b, 'a> {
    pub(super) phrase: Phrase<'b>,
    pub(super) position: Position,
    pub(super) receiver: Option<&'b Expression<'a>>,
    pub(super) args: &'b [Argument<'a>],
    pub(super) span: Span,
    /// A method call's callee (J105-RFX, RFR B6: its text for `_js_text=`); `None` elsewhere.
    pub(super) callee: Option<&'b Expression<'a>>,
}

impl Phrase<'_> {
    /// The row's `js` text (spec 2.2).
    fn js(&self) -> String {
        match self {
            Phrase::Method(m, _) => format!(".{m}"),
            Phrase::Static(ns, m) => format!("{ns}.{m}"),
            Phrase::Global(g) => (*g).to_string(),
            Phrase::Node(m, n) => format!("node:{m}.{n}"),
        }
    }

    /// The name in the lowering's refusal texts: `argument count for <what>` (spec 7.3).
    fn counted(&self, position: Position) -> String {
        match (self, position) {
            (Phrase::Method(m, _), _) => format!(".{m}"),
            (Phrase::Static(ns, m), _) => format!("{ns}.{m}"),
            (Phrase::Global(g), Position::New) => format!("new {g}"),
            (Phrase::Global(g), _) => format!("{g}()"),
            (Phrase::Node(m, n), Position::New) => format!("new {n} of node:{m}"),
            (Phrase::Node(m, n), _) => format!("{n}() of node:{m}"),
        }
    }

    /// The construct of a site some row of the phrase reads a type fact for, where none holds:
    /// worded as today's refusal of the phrase (so `classify.py` classes it as the phrase).
    fn unmatched(&self, position: Position) -> String {
        let what = match (self, position) {
            (Phrase::Method(m, _), _) => format!("builtin method .{m}"),
            (Phrase::Static(ns, m), _) => format!("builtin call {ns}.{m}"),
            (Phrase::Global(g), Position::New) => format!("new {g}"),
            (Phrase::Global(g), _) => format!("global {g}"),
            (Phrase::Node(m, n), _) => format!("import of {n} from node:{m}"),
        };
        format!("{what} (no dictionary row's guard holds here)")
    }
}

/// The literal an argument is written as (spec 3 `literal`: after parentheses and TS casts).
fn literal(e: &Expression<'_>) -> Option<(LitKind, Option<LitValue>)> {
    match strip(e) {
        Expression::StringLiteral(s) => Some((
            LitKind::String,
            s.value.as_str().map(|v| LitValue::Str(v.to_string())),
        )),
        Expression::NumericLiteral(n) => {
            Some((LitKind::Number, Some(LitValue::Num(n.value.to_bits()))))
        }
        Expression::UnaryExpression(u) if u.operator == UnaryOperator::UnaryNegation => {
            match strip(&u.argument) {
                Expression::NumericLiteral(n) => {
                    Some((LitKind::Number, Some(LitValue::Num((-n.value).to_bits()))))
                }
                _ => None,
            }
        }
        Expression::BooleanLiteral(b) => Some((LitKind::Boolean, Some(LitValue::Bool(b.value)))),
        Expression::NullLiteral(_) => Some((LitKind::Null, None)),
        _ => None,
    }
}

/// What an operator site knows of one operand (spec 3): its proven values, and its literal when `e` is one.
pub(super) fn operand_site(py: &Py, e: Option<&Expression<'_>>) -> ArgSite {
    let literal = e.and_then(literal);
    let mut values = values_of(&py.fact());
    if let Some((kind, _)) = &literal {
        values &= kind.values();
    }
    ArgSite { values, literal }
}

/// The values of a JS number (spec 3, type `number`).
pub(super) const NUMBER: u16 = V_INDEX | V_INT | V_FINITE_FLOAT | V_NONFINITE;

/// The values of a string (type `string`).
pub(super) const STRING: u16 = V_STR;

/// J105-LM10: the row of `op:<op>` in `d` for the operands `args`, where no site is recorded: a word the number model
/// borrows, or a counted loop's stride.
pub(super) fn row_of<'d>(d: &'d Dictionary, op: &str, args: Vec<ArgSite>) -> Option<&'d Meaning> {
    d.select(&format!("op:{op}"), &op_site(args, None))
}

/// J105-LM10: the row of `op:<op>` for two BigInts.
pub(super) fn bigint_row(op: &str) -> Option<&'static Meaning> {
    let big = || ArgSite {
        values: V_BIGINT,
        literal: None,
    };
    row_of(dictionary::active(), op, vec![big(), big()])
}

/// J105-LM10: the helper of the unguarded row of the phrase `js` in `d`.
pub(super) fn general_word<'d>(d: &'d Dictionary, js: &str) -> Option<&'d str> {
    d.rows_of(js).find(|row| !row.guarded).map(Meaning::helper)
}

/// J105-LM5d: every row of `op:<op>` is the core's own, and none refuses.
pub(super) fn all_core(op: &str) -> bool {
    dictionary::active()
        .rows_of(&format!("op:{op}"))
        .all(|row| row.is_cores_own() && row.status == Status::Verified)
}

/// The site of an operator (spec 3): its operands, and the global the right one of `instanceof` names.
fn op_site(args: Vec<ArgSite>, right: Option<&str>) -> Site {
    Site {
        position: Position::Call,
        receiver: V_ALL,
        args,
        spread: false,
        right: right.map(str::to_string),
    }
}

/// J105-LM10 (M24): what a binary operator's site knows of its two operands. A type known only through `Fact::nn` (a
/// `const` of `string | undefined` proven defined, `typeof x === 'number' ? x : 5`) is not told to the row: the number
/// model reads the operand's own flags, and the text is as it was before the rows.
pub(super) fn operand_sites(left: &Py, right: &Py, b: &BinaryExpression<'_>) -> [ArgSite; 2] {
    [(left, Some(&b.left)), (right, Some(&b.right))].map(|(py, e)| value_site(py, e))
}

/// One operand of `operand_sites`. J105-LM5e: a compound assignment's target has no expression: no literal is a target.
pub(super) fn value_site(py: &Py, e: Option<&Expression<'_>>) -> ArgSite {
    let literal = e.and_then(literal);
    let mut values = values_of(&Fact {
        nn: None,
        ..py.fact()
    });
    if let Some((kind, _)) = &literal {
        values &= kind.values();
    }
    ArgSite { values, literal }
}

/// J105-LM5e: `i + step` of an index and a whole number is the core's word, Python's `+`: a counted loop may write
/// its update itself (`Lowerer::counter`, `fast_loop_plan`).
pub(super) fn native_step() -> bool {
    let index = || ArgSite {
        values: V_INDEX,
        literal: None,
    };
    row_of(dictionary::active(), "+", vec![index(), index()])
        .is_some_and(|row| row.status == Status::Verified && row.helper() == "+")
}

/// J105-LM10: `site` where the lowering takes the operand as one of `values` though its fact says less: the
/// number model wraps it (`_js_num`), or a fixed-point round has not proven it yet.
pub(super) fn read_as(site: ArgSite, values: u16) -> ArgSite {
    ArgSite {
        values: if site.values & !values == 0 {
            site.values
        } else {
            values
        },
        ..site
    }
}

/// The value classes (spec 3, `dictionary::V_*`) a proven fact allows; `V_ALL` for an optimistic
/// (`top`) fact or one that proves nothing (spec 3: an optimistic value never satisfies a type key).
fn values_of(f: &Fact) -> u16 {
    if f.top {
        return V_ALL;
    }
    let mut v = V_ALL;
    let mut keep = |mask: u16| v &= mask;
    let number = V_INDEX | V_INT | V_FINITE_FLOAT | V_NONFINITE;
    if f.str_ {
        keep(V_STR);
    }
    if f.num {
        keep(number);
    }
    if f.f64 {
        keep(V_FINITE_FLOAT | V_NONFINITE);
    }
    if f.int_ {
        keep(V_INDEX | V_INT);
    }
    if f.idx {
        keep(V_INDEX);
    }
    if f.finite {
        keep(!V_NONFINITE);
    }
    if f.bool_ {
        keep(V_BOOL);
    }
    if f.bigint || f.big {
        keep(V_BIGINT);
    }
    // `isinstance(v, list)`: a match array (`_JsMatchArray(list)`) too.
    if f.list {
        keep(V_ARRAY | V_MATCH);
    }
    if f.map {
        keep(V_MAP);
    }
    if f.dict_ {
        keep(V_OBJECT);
    }
    if f.match_ {
        keep(V_MATCH | V_NULL);
    }
    if f.is_null {
        keep(V_NULL);
    }
    if f.is_undef {
        keep(V_UNDEF);
    }
    if f.no_null {
        keep(!V_NULL);
    }
    if f.no_undef {
        keep(!V_UNDEF);
    }
    if let Some(nn) = &f.nn {
        keep(values_of(nn) | V_NULL | V_UNDEF);
    }
    // Contradictory flags prove nothing usable: never let them satisfy every type key.
    if v == 0 { V_ALL } else { v }
}

impl Lowerer<'_> {
    /// Where a call stands: a whole expression statement (`call` records it) or a call.
    pub(super) fn call_position(&self, span: Span) -> Position {
        if self.rows.statements.contains(&span.start) {
            Position::Statement
        } else {
            Position::Call
        }
    }

    /// J105-GE1: choose the row of the dictionary for a site (see the module text).
    pub(super) fn pick(&mut self, call: &RowCall<'_, '_>) -> Pick {
        let d = dictionary::active();
        // J105-LM0b (D): a call written `Ns.a.b(...)` asks for its path's rows before `.b`'s.
        if let (Phrase::Method(name, _), Some(object)) = (call.phrase, call.receiver)
            && let Some(ns) = self.path_namespace(object, name)
        {
            let path = RowCall {
                phrase: Phrase::Static(&ns, name),
                receiver: None,
                callee: None,
                ..*call
            };
            match self.pick(&path) {
                Pick::None => {}
                picked => return picked,
            }
        }
        let js = call.phrase.js();
        if d.call_rows(&js).next().is_none() {
            return Pick::None;
        }
        if !d.typed(&js) {
            let site = Site {
                position: call.position,
                receiver: V_ALL,
                args: syntactic_args(call.args),
                spread: has_spread(call.args),
                right: None,
            };
            let chosen = d.select(&js, &site);
            if let Some(row) = chosen {
                self.rows.selected.push((call.span, row.id.clone()));
            }
            return match chosen {
                None => Pick::None,
                Some(row)
                    if row.status == Status::Verified && !row.guarded && base_writes(call, row) =>
                {
                    // J105-GEX (GER M2): the lowering's own code writes the site, but the row
                    // translated it: its `warn` is printed too (spec 2.1, every translated site).
                    if let Some(warn) = &row.warn {
                        self.rows.warnings.push((call.span, warn.clone()));
                    }
                    Pick::Base(row)
                }
                Some(row) if row.status == Status::Refuse => {
                    Pick::Done(self.refuse(call.span, row.why.clone()))
                }
                Some(row) => {
                    let Some((receiver, args)) = self.operands(call, row.callback) else {
                        return Pick::Done(Py::atom("None"));
                    };
                    Pick::Done(self.write(row, call, receiver, args))
                }
            };
        }
        // Some row reads a type fact: lower the operands once, left to right, then choose. The
        // arguments' callback slot must be the same in every row (it decides how they lower).
        let mut callbacks = d.call_rows(&js).map(|r| r.callback);
        let callback = callbacks.next().flatten();
        if callbacks.any(|c| c != callback) {
            let construct = format!(
                "{} (its dictionary rows disagree on the callback argument)",
                call.phrase.unmatched(call.position)
            );
            return Pick::Done(self.refuse(call.span, construct));
        }
        let Some((receiver, args)) = self.operands(call, callback) else {
            return Pick::Done(Py::atom("None"));
        };
        let mut site = Site {
            position: call.position,
            receiver: receiver.as_ref().map_or(V_ALL, |r| values_of(&r.fact())),
            args: Vec::new(),
            spread: has_spread(call.args),
            right: None,
        };
        for (arg, py) in call.args.iter().zip(&args) {
            let Some(e) = arg.as_expression() else {
                break;
            };
            let lit = literal(e);
            let mut values = values_of(&py.fact());
            if let Some((kind, _)) = &lit {
                values &= kind.values();
            }
            site.args.push(ArgSite {
                values,
                literal: lit,
            });
        }
        // J105-LM7: a fast form is `pick_fast`'s; a template that cannot be written here is passed over.
        let chosen = d.select_where(&js, &site, |row| {
            !row.fast && self.writable(row, call, receiver.as_ref(), &args)
        });
        if let Some(row) = chosen {
            self.rows.selected.push((call.span, row.id.clone()));
        }
        match chosen {
            None => {
                let construct = call.phrase.unmatched(call.position);
                Pick::Done(self.refuse(call.span, construct))
            }
            Some(row) if row.status == Status::Refuse => {
                Pick::Done(self.refuse(call.span, row.why.clone()))
            }
            Some(row) => Pick::Done(self.write(row, call, receiver, args)),
        }
    }

    /// The receiver and the arguments, lowered left to right as JS evaluates them.
    fn operands(
        &mut self,
        call: &RowCall<'_, '_>,
        callback: Option<usize>,
    ) -> Option<(Option<Py>, Vec<Py>)> {
        let receiver = call.receiver.map(|r| self.expr(r));
        // A spread argument is refused (`spread argument`), as the lowering's own code for a
        // global's or a builtin's call refuses it: a helper takes a fixed list of arguments. J105-GY2: unless
        // every row of the phrase takes any number.
        // J105-OC3: a class's own method of the name takes any value there, as in the lowering's own code.
        self.slot_class = callback.is_some()
            && match call.phrase {
                Phrase::Method(name, class_method) => self.object_slot(name) || class_method,
                _ => false,
            };
        self.slot_kept = callback.is_some()
            && match call.phrase {
                Phrase::Method(name, class_method) => self.own_may_keep(name, class_method),
                _ => false,
            };
        let args = self.args_py(call.args, callback, variadic(&call.phrase.js()))?;
        Some((receiver, args))
    }

    /// J105-LM7: the fast form of `call`, a method call whose operands the lowering has lowered
    /// (`FAST_METHODS`): the most specific core row for a receiver proven a string, a list or an
    /// index. None: the caller lowers the call the general way.
    pub(super) fn pick_fast(
        &mut self,
        call: &RowCall<'_, '_>,
        receiver: &Py,
        args: &[Py],
    ) -> Option<Py> {
        let Phrase::Method(method, _) = call.phrase else {
            return None;
        };
        let d = dictionary::active();
        let proven = if receiver.is_str {
            V_STR
        } else if receiver.is_list {
            V_ARRAY | V_MATCH
        } else if receiver.is_idx {
            V_INDEX
        } else {
            return None;
        };
        if !d.has_fast_forms(method) || receiver.top || args.iter().any(|a| a.top) {
            return None;
        }
        let args_sites = call.args.iter().zip(args).map(|(arg, py)| {
            let literal = arg.as_expression().and_then(literal);
            let kind = literal.as_ref().map_or(V_ALL, |(kind, _)| kind.values());
            ArgSite {
                values: kind & if py.is_str { V_STR } else { V_ALL },
                literal,
            }
        });
        let site = Site {
            position: call.position,
            receiver: proven,
            args: args_sites.collect(),
            spread: has_spread(call.args),
            right: None,
        };
        let row = d.select_where(&call.phrase.js(), &site, |row| {
            row.fast && self.writable(row, call, Some(receiver), args)
        })?;
        self.rows.selected.push((call.span, row.id.clone()));
        Some(self.write(row, call, Some(receiver.clone()), args.to_vec()))
    }

    /// J105-LM7 (T): the site shows what the row's template needs beside its guard (`Need`). Any
    /// other row can always be written.
    fn writable(
        &self,
        row: &Meaning,
        call: &RowCall<'_, '_>,
        receiver: Option<&Py>,
        args: &[Py],
    ) -> bool {
        if row.emit != Emit::Template {
            return true;
        }
        let (Some(t), Some(r)) = (dictionary::template::find(row.helper()), receiver) else {
            return false;
        };
        match t.need {
            Need::Nothing => true,
            // J105-LMF2: the frozen test comes before the arguments in the text, and JS runs them
            // first: they are quiet, or bound before the statement (`bound_before`).
            Need::PureReceiver => {
                r.pure
                    && (self.quiet_args(call.args, args)
                        || !self.scopes.is_empty()
                            && call.receiver.is_some_and(|e| self.fixed(e, r)))
            }
            Need::NamedReceiver => super::is_name(&r.code),
            // J105-LMF2: Python evaluates the argument first. Both are quiet, or one reads the same
            // whatever the other runs.
            Need::EitherPure => args.first().is_some_and(|a| {
                let fixed = |e: Option<&Expression<'_>>, py| e.is_some_and(|e| self.fixed(e, py));
                (r.pure || a.pure)
                    && (self.quiet_here(call.receiver, r)
                        && self.quiet_here(call.args.first().and_then(|a| a.as_expression()), a)
                        || fixed(call.receiver, r)
                        || fixed(call.args.first().and_then(|a| a.as_expression()), a))
            }),
            Need::AsciiLiteral => matches!(
                call.args.first().and_then(|a| a.as_expression()).and_then(literal),
                Some((LitKind::String, Some(LitValue::Str(s)))) if s.is_ascii()
            ),
            Need::CodePoint => call.receiver.is_some_and(|e| self.is_code_point(e)),
            Need::StripClass => self.strip_run(call.args.first()).is_some(),
        }
    }

    /// J105-LM7 (T): the text of the row's template on these operands: `{x}` before a `.` is an
    /// atom, inside a call's parentheses it is the operand as it stands, and beside an operator it
    /// binds tighter than a comparison (so do the arguments).
    fn templated(
        &self,
        row: &Meaning,
        call: &RowCall<'_, '_>,
        receiver: &Py,
        args: &[Py],
    ) -> String {
        let t = dictionary::template::find(row.helper()).expect("the loader checked the template");
        let strip = self.strip_run(call.args.first());
        let mut out = String::new();
        let mut rest = t.text;
        while let Some(open) = rest.find('{') {
            out.push_str(&rest[..open]);
            let close = open + rest[open..].find('}').expect("a template's hole closes");
            let hole = &rest[open + 1..close];
            rest = &rest[close + 1..];
            let min = if rest.starts_with('.') {
                ATOM
            } else if rest.starts_with([')', ',']) {
                0
            } else {
                CMP + 1
            };
            match (hole, &strip) {
                ("x", _) => out.push_str(&receiver.at(min)),
                ("0", _) if t.need == Need::AsciiLiteral => {
                    out.push_str(&self.affix(&args[0].code, call.span));
                }
                ("0", _) => out.push_str(&args[0].at(min)),
                ("*", _) => out.push_str(&tuple(args)),
                ("strip", Some((side, _))) => out.push_str(side),
                ("chars", Some((_, chars))) => out.push_str(&py_str(chars)),
                _ => unreachable!("`writable` checked the template's need"),
            }
        }
        out.push_str(rest);
        out
    }

    /// J105-LMF2: the items of a `push` are bound before its statement (`item_first`), as JS evaluates
    /// them before it tests the array: what the template writes for them, one name.
    fn bound_before(&mut self, mut items: Vec<Py>) -> Vec<Py> {
        let name = self.bound_item();
        let code = if items.len() == 1 {
            items.remove(0).code
        } else {
            tuple(&items)
        };
        self.item_first = Some((name.clone(), code));
        vec![Py::atom(name)]
    }

    /// J105-LMF1: write the static call `ns.name(<args>)`, its arguments already lowered, with the row that
    /// holds there (a host's), or refuse it with the row's text; `None` when no row holds.
    pub(super) fn ask_static(
        &mut self,
        ns: &str,
        name: &str,
        args: (&[Argument<'_>], Vec<Py>),
        span: Span,
    ) -> Option<Py> {
        let (args, lowered) = args;
        let call = RowCall {
            phrase: Phrase::Static(ns, name),
            position: Position::Call,
            receiver: None,
            args,
            span,
            callee: None,
        };
        let sites = args.iter().zip(&lowered);
        let site = Site {
            position: Position::Call,
            receiver: V_ALL,
            args: sites
                .map(|(arg, py)| operand_site(py, arg.as_expression()))
                .collect(),
            spread: has_spread(args),
            right: None,
        };
        let row = dictionary::active().select(&call.phrase.js(), &site)?;
        self.rows.selected.push((span, row.id.clone()));
        if row.status == Status::Refuse {
            return Some(self.refuse(span, row.why.clone()));
        }
        Some(self.write(row, &call, None, lowered))
    }

    /// Write the site with `row` (spec 2.3): its arity checked, its `warn` recorded.
    fn write(
        &mut self,
        row: &'static Meaning,
        call: &RowCall<'_, '_>,
        receiver: Option<Py>,
        mut args: Vec<Py>,
    ) -> Py {
        let slot_raw = self.slot_raw.take();
        let (min, max) = row.min_max();
        let spread = has_spread(call.args);
        // J105-GEX (GER m1): a dispatched site's arity is the receiver's to check at run time (a
        // class's own method may take other arguments), as the lowering's own dispatch does.
        if !spread && !dispatches(call, row) && (args.len() < min || args.len() > max) {
            // J105-OC3: a receiver nothing proves a builtin's may be an object with its own function, which takes
            // any number of arguments (as the unguarded rows, `calls.rs`).
            if let (Phrase::Method(name, _), Some(at), Some(callee), Some(object)) =
                (&call.phrase, call.receiver, call.callee, &receiver)
                && row.callback.is_none()
                && self.receiver_unproven(at)
                && let Some(text) = callee_text(callee)
            {
                let (helper, most) = if args.len() > max {
                    ("_js_member_extra", format!(", {max}"))
                } else {
                    ("_js_call_member", String::new())
                };
                let passed: Vec<&str> = args.iter().map(|a| a.code.as_str()).collect();
                return Py::atom(format!(
                    "{helper}({}, {}, {}, {}{most})({})",
                    object.code,
                    py_str(name),
                    py_str(&text),
                    args.len(),
                    passed.join(", ")
                ));
            }
            let construct = format!("argument count for {}", call.phrase.counted(call.position));
            return self.refuse(call.span, construct);
        }
        // J105-LMX1
        if let Some(name) = row.helper().strip_prefix("_js_m_")
            && let Some(refused) = self.untested_callback(name, call.span)
        {
            return refused;
        }
        if let Some(warn) = &row.warn {
            self.rows.warnings.push((call.span, warn.clone()));
        }
        let optimistic = receiver.as_ref().is_some_and(|r| r.top) || args.iter().any(|a| a.top);
        // J105-LMF5: JS tests the receiver before it runs an argument.
        let receiver = match (receiver, call.receiver, call.phrase) {
            (Some(r), Some(object), Phrase::Method(name, _)) => {
                let codes = args.iter().map(|a| a.code.as_str());
                Some(self.receiver_first((object, name), r, codes))
            }
            (receiver, ..) => receiver,
        };
        let claim = receiver.as_ref().map(|r| Py {
            code: String::new(),
            ..r.clone()
        });
        // J105-LM0a (R1): `returns = "same"` claims the receiver's JS type (`typeof`), the part of
        // its facts dict verify checks: a string, a number, a boolean or a BigInt.
        let same = receiver.as_ref().map(|r| Py {
            is_str: r.is_str,
            is_num: r.is_num && r.is_double,
            is_double: r.is_num && r.is_double,
            is_bool: r.is_bool,
            is_bigint: r.is_bigint,
            ..Py::atom(String::new())
        });
        let py = row.helper();
        let mut dispatch = false;
        let by_symbol = self.symbol_answers(row, &args);
        let code = match row.emit {
            Emit::Template => {
                let r = receiver.as_ref().expect("a template's row has a receiver");
                if dictionary::template::find(py).is_some_and(|t| t.need == Need::PureReceiver)
                    && !self.quiet_args(call.args, &args)
                {
                    args = self.bound_before(args);
                }
                self.templated(row, call, r, &args)
            }
            // Every argument is a literal (the load rule of 2.3), so dropping them drops no
            // effect; a method's receiver is still evaluated, first.
            Emit::Value => match &receiver {
                Some(r) => format!("({}, {py})[1]", r.code),
                // J105-LMX1: `Reflect` as a value is an object whose own functions have builtin methods' names.
                None if matches!(call.phrase, Phrase::Global("Reflect")) => {
                    for own in ["apply", "get", "has", "set"] {
                        self.note_object_name(own);
                    }
                    py.to_string()
                }
                // J105-LM0a (X1), J105-LM1b (X2): a negative literal, or a negated loanword, is an
                // operator in Python, so it is written in parentheses (`Number.MIN_SAFE_INTEGER`).
                None if py.starts_with('-') => format!("({py})"),
                None => py.to_string(),
            },
            Emit::Not => unreachable!("the loader allows not on op: rows only"),
            Emit::Call | Emit::Binop => {
                let mut all: Vec<String> = Vec::new();
                // J105-RFX (TF2R m1, merge of TF2 #94): `null_proto_text_arg` keeps RF's original
                // guard, `dispatches()` alone, so it does not run for a receiver TF2 proves is an
                // array; TF2's `receiver_not_instance` narrows only the dispatch itself.
                let rf_dispatch = dispatches(call, row);
                dispatch = rf_dispatch
                    && !receiver_not_instance(receiver.as_ref(), args.len(), row, spread);
                let text = match (call.phrase, &receiver, call.callee) {
                    (Phrase::Method(m, _), Some(r), Some(callee)) if !rf_dispatch || dispatch => {
                        self.null_proto_text_arg(m, r, callee)
                    }
                    _ => None,
                };
                let codes: Vec<String> = args.iter().map(|a| a.code.clone()).collect();
                // J105-OC3: a value in the callback slot is the instance's as it is, the builtin's checked.
                let mut receiver = receiver;
                let mut own_test = None;
                if let (Phrase::Method(m, _), Some(r), Some(raw)) =
                    (call.phrase, &mut receiver, slot_raw)
                    && (dispatch || may_be_object(&r.fact()))
                    && row.bind.is_empty()
                {
                    match self.slot_value_call(&r.code, m, py, &raw, &codes) {
                        SlotCall::Whole(code) => {
                            let called = Py::atom(code);
                            return if optimistic {
                                called.with_fact(None)
                            } else {
                                called
                            };
                        }
                        SlotCall::First { test, given } => {
                            r.code = given;
                            own_test = Some(test);
                        }
                    }
                }
                let own_slot = |code: String| match &own_test {
                    Some(test) => format!("({test} else {code})"),
                    None => code,
                };
                // J105-LM7c: the receiver may be an object that declares the name itself.
                if let (Phrase::Method(m, _), Some(r), Some(callee)) =
                    (call.phrase, &receiver, call.callee)
                    && let Some(own) = self.object_method_call(
                        (callee, call.args),
                        m,
                        r,
                        (row.own_args, row.own_partly()),
                        (&codes, None),
                        |object, args| {
                            let mut all = vec![object.to_string()];
                            if dispatch {
                                all.extend([py_str(m), py.to_string()]);
                            }
                            all.extend(row.bind.iter().cloned());
                            all.extend_from_slice(args);
                            if !dispatch {
                                all.extend(text.clone());
                            }
                            let helper = if dispatch { "_js_dispatch" } else { py };
                            format!("{helper}({})", all.join(", "))
                        },
                    )
                {
                    let top = r.top || args.iter().any(|a| a.top);
                    let called = Py::atom(own_slot(own));
                    return if top { called.with_fact(None) } else { called };
                }
                if let Some(r) = receiver {
                    all.push(r.code);
                }
                let worded = match (call.phrase, &text) {
                    (Phrase::Method(m, _), Some(text))
                        if dispatch
                            && row.bind.is_empty()
                            && !spread
                            && args.len() <= row.min_max().1 =>
                    {
                        Some(dispatch_with_text(
                            &all[0],
                            m,
                            py,
                            (text, self.text_kinds(m)),
                            &codes,
                        ))
                    }
                    _ => None,
                };
                if dispatch {
                    // A compiled class also declares the name: the receiver decides at run time,
                    // as the lowering's own dispatch does (`_js_dispatch`).
                    let Phrase::Method(m, _) = call.phrase else {
                        unreachable!("checked above")
                    };
                    all.insert(1, py_str(m));
                    all.insert(2, py.to_string());
                }
                // J105-LM0a (B): the row's bound literals, before the call's arguments.
                all.extend(row.bind.iter().cloned());
                all.extend(args.into_iter().map(|a| a.code));
                if !dispatch {
                    all.extend(text);
                }
                own_slot(if let Some(worded) = worded {
                    worded
                } else if dispatch {
                    format!("_js_dispatch({})", all.join(", "))
                } else {
                    format!("{py}({})", all.join(", "))
                })
            }
        };
        let result = match row.returns {
            // J105-LM8: a class's own method may answer, whatever the row says of the builtin's.
            // J105-GF2: so may the first argument's symbol method.
            _ if dispatch || by_symbol => Py::atom(code),
            // J105-GE1 (spec 2.4): a Python callable taking JS's arguments positionally: defined
            // (never `null` or `undefined`), nothing more. Held in a binding, a later call of it is
            // a call of that binding (`g(...)`, positionally); called where it stands
            // (`Function('return this')()`) it stays refused as a call of a computed callee.
            Some(Returns::Function) => Py {
                no_null: true,
                no_undef: true,
                ..Py::atom(code)
            },
            Some(r @ (Returns::Undefined | Returns::Bigint | Returns::Proto)) => kind_py(r, code),
            Some(Returns::Same) => match same {
                Some(s) => Py {
                    code,
                    prec: ATOM,
                    ..s
                },
                None => Py::atom(code),
            },
            _ => match (call.phrase, &claim) {
                (Phrase::Method(..), Some(r)) => answered(row, r, code),
                _ => returned(row_ret(row), code),
            },
        };
        let result = if row.index && result.is_num {
            len_idx(result)
        } else {
            result
        };
        // J105-LM7 (T): `{0} in {x}` is a comparison, not an atom.
        let result = match dictionary::template::find(py) {
            Some(t) if t.binds == Binds::Comparison => Py {
                prec: CMP,
                ..result
            },
            _ => result,
        };
        let result = if row.emit == Emit::Value && receiver_free(call) {
            Py {
                pure: true,
                ..result
            }
        } else {
            result
        };
        if optimistic {
            result.with_fact(None)
        } else {
            result
        }
    }

    /// J105-LM1b (M26, spec 2.7 K): the builtin `name` named as a callback, written by the row
    /// `Dictionary::callback_row` chose: a lambda that calls the row's `as_callback` helper (a host row
    /// in a core row's place may name none: its `py`) with the first `max` of the callback's arguments.
    /// `None`: refused.
    pub(super) fn builtin_callback(
        &mut self,
        row: &'static Meaning,
        name: &str,
        span: Span,
    ) -> Option<Py> {
        self.rows.selected.push((span, row.id.clone()));
        if row.status == Status::Refuse {
            self.refuse(span, row.why.clone());
            return None;
        }
        let (_, max) = row.min_max();
        if max == 0 || max == usize::MAX {
            let construct =
                format!("{name} as a callback (its dictionary row's arity has no such call)");
            self.refuse(span, construct);
            return None;
        }
        if let Some(warn) = &row.warn {
            self.rows.warnings.push((span, warn.clone()));
        }
        let helper = row.as_callback.as_deref().unwrap_or(row.helper());
        let params: Vec<String> = (0..max)
            .map(|k| format!("_js_a{k}=_JS_UNDEFINED"))
            .collect();
        let passed = (0..max).map(|k| format!("_js_a{k}"));
        let passed: Vec<String> = row.bind.iter().cloned().chain(passed).collect();
        Some(Py::new(
            format!(
                "lambda {}, *_: {helper}({})",
                params.join(", "),
                passed.join(", ")
            ),
            LAMBDA,
        ))
    }

    /// J105-GE1: `new <name>(...)` of an unshadowed global no code of the lowering builds: its
    /// `position = "new"` row, if one holds.
    pub(super) fn pick_new(&mut self, name: &str, n: &NewExpression<'_>) -> Option<Py> {
        let call = RowCall {
            phrase: Phrase::Global(name),
            position: Position::New,
            receiver: None,
            args: &n.arguments,
            span: n.span,
            callee: None,
        };
        match self.pick(&call) {
            Pick::Done(py) => Some(py),
            Pick::Base(_) | Pick::None => None,
        }
    }

    /// J105-GE1: an unshadowed global the lowering would refuse (`global <name>`) read as a value:
    /// its `position = "value"` row, if one holds.
    pub(super) fn pick_global_value(&mut self, name: &str, span: Span) -> Option<Py> {
        // J105-LM1 (M02): a constant (`Infinity`, `NaN`) is read by `resolve`, after the scopes.
        if !self.names_global(name) || super::is_constant_global(name) {
            return None;
        }
        self.pick_value(Phrase::Global(name), span)
    }

    /// The unshadowed global `e` names, or the builtin a `const` alias of one stands for.
    fn global_of(&self, e: &Expression<'_>) -> Option<String> {
        let Expression::Identifier(id) = strip(e) else {
            return None;
        };
        let name = id.name.as_str();
        self.builtin_alias(id)
            .or_else(|| self.names_global(name).then(|| name.to_string()))
    }

    /// J105-LM0b (D): `Ns.a`, where `<object>.<name>` is a dotted path `Ns.a.<name>` some row means
    /// at a site it may answer (spec 2.7): each link written plainly, `Ns` the unshadowed global (or
    /// a builtin's `const` alias), and no prefix a host adapter's (the host layer wins, spec 4.3).
    pub(super) fn path_namespace(&self, object: &Expression<'_>, name: &str) -> Option<String> {
        let d = dictionary::active();
        if !d.has_paths() {
            return None;
        }
        let Expression::StaticMemberExpression(inner) = strip(object) else {
            return None;
        };
        if inner.optional {
            return None;
        }
        let root = self.global_of(&inner.object)?;
        let ns = format!("{root}.{}", inner.property.name);
        let path = format!("{ns}.{name}");
        d.rows_of(&path).next()?;
        let adapted = [&root, &ns, &path]
            .iter()
            .any(|prefix| self.ctx.adapters.global(prefix).is_some());
        (!adapted).then_some(ns)
    }

    /// J105-GE1: `Ns.name` read as a value, `Ns` an unshadowed global: its `position = "value"`
    /// row, if one holds.
    /// J105-LM0b (D): or the path `Ns.a.b`.
    pub(super) fn pick_static_value(&mut self, m: &StaticMemberExpression<'_>) -> Option<Py> {
        if m.optional {
            return None;
        }
        if let Some(ns) = self.path_namespace(&m.object, m.property.name.as_str()) {
            return self.pick_value(Phrase::Static(&ns, m.property.name.as_str()), m.span);
        }
        let Expression::Identifier(ns) = strip(&m.object) else {
            return None;
        };
        // J105-FM4: `A.isArray` where `const A = Array`.
        let alias = self.builtin_alias(ns);
        let ns = match &alias {
            Some(builtin) => builtin.as_str(),
            None if self.is_host_global(ns.name.as_str()) => ns.name.as_str(),
            None => return None,
        };
        let phrase = Phrase::Static(ns, m.property.name.as_str());
        self.pick_value(phrase, m.span)
    }

    /// J105-LM0b (P): the property read `x.k` (`m`), its receiver lowered as `object`: the read row
    /// that holds writes it (or refuses it); `Err(object)` when none does, for the lowering's own
    /// read.
    pub(super) fn pick_read(
        &mut self,
        m: &StaticMemberExpression<'_>,
        object: Py,
    ) -> Result<Py, Py> {
        let d = dictionary::active();
        let name = m.property.name.as_str();
        if !d.is_read_name(name) {
            return Err(object);
        }
        let site = Site {
            position: Position::Value,
            receiver: values_of(&object.fact()),
            args: Vec::new(),
            spread: false,
            right: None,
        };
        let call = RowCall {
            phrase: Phrase::Method(name, false),
            position: Position::Value,
            receiver: Some(&m.object),
            args: &[],
            span: m.span,
            callee: None,
        };
        let Some(row) = d.select_where(&format!(".{name}"), &site, |row| {
            self.writable(row, &call, Some(&object), &[])
        }) else {
            return Err(object);
        };
        self.rows.selected.push((m.span, row.id.clone()));
        if row.status == Status::Refuse {
            return Ok(self.refuse(m.span, row.why.clone()));
        }
        if let Some(code) = self.fused_length(row, m, &object) {
            return Ok(counted(len_idx(returned(super::Ret::Num, code))));
        }
        let split = (object.usual == super::Ret::List).then(|| object.code.clone());
        let value = self.write(row, &call, Some(object), Vec::new());
        Ok(
            match split.and_then(|split| self.usual_length(&split, &value)) {
                Some(code) => Py {
                    code,
                    usual: super::Ret::Num,
                    ..value
                },
                None if name == "length" => counted(value),
                None => value,
            },
        )
    }

    /// J105-LM4 (M06): a phrase that reads `.length` and means it in fewer steps than its row
    /// writes (dictionary.md 7.2): code, keyed by the core row that answers the read.
    fn fused_length(
        &mut self,
        row: &Meaning,
        m: &StaticMemberExpression<'_>,
        object: &Py,
    ) -> Option<String> {
        if object.top || !row.is_cores_own() {
            return None;
        }
        match row.id.as_str() {
            // J87: a string whose UTF-16 view is hoisted: the view's count.
            "method.length.string" => {
                let units = self.units_of(&m.object, true)?;
                Some(format!("len({units})"))
            }
            // J94-4P: `s.split(sep).length` (the call itself, the `method.split` row's helper) is
            // `_js_split_len(s, sep)`: the count of `sep`'s units in `s`'s plus one for a non-empty
            // `str` separator of a `str`, else the general call's `len`.
            "method.length.array" => {
                // J94-4P: `[...s].length`, `s` a proven `str`: `len(s)`. Python iterates a `str` by code
                // point, so `[*s]` holds `len(s)` items whatever `s` holds; the list is not built. (JS
                // counts code points too, the J94-3P for-of argument.)
                if let Some(arg) = self.str_spread.take()
                    && matches!(strip(&m.object), Expression::ArrayExpression(_))
                    && object.code == format!("[*{arg}]")
                {
                    return Some(format!("len({arg})"));
                }
                let split = dictionary::active()
                    .method("split")
                    .filter(|split| split.id == "method.split" && split.is_cores_own())?;
                let inner = object
                    .code
                    .strip_prefix(split.helper())?
                    .strip_prefix('(')?
                    .strip_suffix(')')
                    .filter(|inner| super::one_expression(inner))?;
                Some(format!("_js_split_len({inner})"))
            }
            _ => None,
        }
    }

    /// J105-FM4: whether the global `name` has a verified `position = "value"` row that writes a
    /// builtin's value object (`_JS_V_<NAME>`, a builtin read as a value), without selecting it.
    pub(super) fn builtin_value(&self, name: &str) -> bool {
        let site = Site {
            position: Position::Value,
            receiver: V_ALL,
            args: Vec::new(),
            spread: false,
            right: None,
        };
        dictionary::active().select(name, &site).is_some_and(|row| {
            row.status == Status::Verified
                && row.emit == Emit::Value
                && (row.helper().starts_with("_JS_V_") || Self::class_value_row(row))
        })
    }

    /// J105-FMX (merge of BY #89): a value row whose value is the runtime's own class
    /// (`_JS_BIN_UINT8ARRAY`, `returns = "function"`), not a `_JsBuiltin` stand-in: a builtin by
    /// name as FM4's are (`const U = Uint8Array`, `new U(...)`, `U.from(...)`), whose other
    /// members are read from the class at run time (`U.BYTES_PER_ELEMENT`).
    fn class_value_row(row: &Meaning) -> bool {
        row.helper().starts_with("_JS_BIN_") && row.returns == Some(Returns::Function)
    }

    /// J105-FMX: whether the global `name`'s value row is the runtime's class itself
    /// (`class_value_row`).
    pub(super) fn builtin_class_value(&self, name: &str) -> bool {
        let site = Site {
            position: Position::Value,
            receiver: V_ALL,
            args: Vec::new(),
            spread: false,
            right: None,
        };
        dictionary::active().select(name, &site).is_some_and(|row| {
            row.status == Status::Verified && row.emit == Emit::Value && Self::class_value_row(row)
        })
    }

    pub(super) fn pick_value(&mut self, phrase: Phrase<'_>, span: Span) -> Option<Py> {
        let call = RowCall {
            phrase,
            position: Position::Value,
            receiver: None,
            args: &[],
            span,
            callee: None,
        };
        match self.pick(&call) {
            Pick::Done(py) => Some(py),
            Pick::Base(_) | Pick::None => None,
        }
    }

    /// J105-GEX (GER B1): the sites where a row was chosen, with the row's id, each once, in source
    /// order.
    pub fn selected_rows(&self) -> Vec<(Span, String)> {
        let mut seen = HashSet::new();
        let mut out: Vec<(Span, String)> = self
            .rows
            .selected
            .iter()
            .filter(|(span, id)| seen.insert((span.start, span.end, id.clone())))
            .cloned()
            .collect();
        out.sort_by_key(|(span, _)| (span.start, span.end));
        out
    }

    /// J105-GE1: the warnings of the translated sites (spec 2.1 `warn`), each site once, in source
    /// order.
    pub fn warnings(&self) -> Vec<(Span, String)> {
        let mut seen = HashSet::new();
        let mut out: Vec<(Span, String)> = self
            .rows
            .warnings
            .iter()
            .filter(|(span, text)| seen.insert((span.start, span.end, text.clone())))
            .cloned()
            .collect();
        out.sort_by_key(|(span, _)| (span.start, span.end));
        out
    }
}

/// J105-OP1: what an operator site's row is (`Lowerer::pick_op`).
pub(super) enum OpPick {
    /// No row of the operator holds here: the lowering refuses, or keeps its own code, as before.
    None,
    /// The core's unguarded verified row holds and nothing more specific does: where the lowering
    /// has its own code for the operator (truthiness, `== null`), that code writes it.
    Base(&'static Meaning),
    /// Another row holds (a guarded row, a `refuse` row, any host row): `write_op` writes it.
    Row(&'static Meaning),
}

/// J105-LM5d: `row` says `not <helper>(operands)`, `helper` the core's word of the operator that JS defines this one
/// as the negation of (`a !== b` is `!(a === b)`). The lowering then writes `not` of what THAT operator's row says at
/// the site, so a host's row of `===`, of `== null` or of `truthy` also has its say in the negated form.
pub(super) fn negation_of(row: &Meaning, helper: &str) -> bool {
    row.status == Status::Verified && row.emit == Emit::Not && row.helper() == helper
}

impl Lowerer<'_> {
    /// J105-OP1: choose the row of `op:<op>` for an operator site whose operands are already lowered
    /// (left to right, as JS evaluates them). Each operand's proven fact and, when it is written as
    /// one, its literal make the `Site` (spec 3: `args` are `[left, right]`, or `[operand]`). The
    /// chosen row is recorded for `dict verify`'s selection check.
    pub(super) fn pick_op(
        &mut self,
        op: &str,
        operands: &[(&Py, Option<&Expression<'_>>)],
        span: Span,
    ) -> OpPick {
        self.pick_op_named(op, operands, None, span)
    }

    /// `pick_op` where the right operand of `instanceof` is the global `right` (`when.right`; J105-LM5: the
    /// site recognises it, `Lowerer::instanceof_builtin`).
    pub(super) fn pick_op_named(
        &mut self,
        op: &str,
        operands: &[(&Py, Option<&Expression<'_>>)],
        right: Option<&str>,
        span: Span,
    ) -> OpPick {
        let args = operands.iter().map(|(py, e)| operand_site(py, *e));
        self.pick_op_site(op, args.collect(), right, span)
    }

    /// J105-LM5b (M22): the row of `==` (`op`, or `!=`) that answers `value == null` (`value` lowered from `e`). `null` and
    /// `undefined`, on either side, are the one site `x == null`: IsLooselyEqual tells neither apart.
    pub(super) fn pick_nullish(
        &mut self,
        op: &str,
        value: &Py,
        e: &Expression<'_>,
        span: Span,
    ) -> OpPick {
        let null = ArgSite {
            values: LitKind::Null.values(),
            literal: Some((LitKind::Null, None)),
        };
        self.pick_op_site(op, vec![operand_site(value, Some(e)), null], None, span)
    }

    /// J105-LM5d: `pick_op` of `===` / `!==`, which mean the same with their operands exchanged: a row guarded by
    /// one string (`args = ["any", "string"]`) also answers where only the LEFT operand is proven one (two rows,
    /// one a side, would be ambiguous). The row is written with the operands as the source has them.
    pub(super) fn pick_strict_op(
        &mut self,
        op: &str,
        operands: &[(&Py, Option<&Expression<'_>>)],
        span: Span,
    ) -> OpPick {
        let mut args: Vec<ArgSite> = operands
            .iter()
            .map(|(py, e)| operand_site(py, *e))
            .collect();
        if args[0].values == V_STR && args[1].values != V_STR {
            let guarded = |args: &[ArgSite]| {
                row_of(dictionary::active(), op, args.to_vec()).is_some_and(|row| row.guarded)
            };
            if !guarded(&args) {
                args.reverse();
                if !guarded(&args) {
                    args.reverse();
                }
            }
        }
        self.pick_op_site(op, args, None, span)
    }

    pub(super) fn pick_op_site(
        &mut self,
        op: &str,
        args: Vec<ArgSite>,
        right: Option<&str>,
        span: Span,
    ) -> OpPick {
        debug_assert!(
            dictionary::consulted(op),
            "op:{op}: set its flag in OPERATORS"
        );
        let d = dictionary::active();
        let js = format!("op:{op}");
        let Some(row) = d.select(&js, &op_site(args, right)) else {
            return OpPick::None;
        };
        self.rows.selected.push((span, row.id.clone()));
        // J105-LMF1: a host's row is written as itself, whatever it replaces.
        if row.is_cores_own() && !row.guarded {
            if let Some(warn) = &row.warn {
                self.rows.warnings.push((span, warn.clone()));
            }
            return OpPick::Base(row);
        }
        OpPick::Row(row)
    }

    /// The warning of a row whose site the lowering writes in its own spelling.
    pub(super) fn warn_of(&mut self, row: &Meaning, span: Span) {
        if let Some(warn) = &row.warn {
            self.rows.warnings.push((span, warn.clone()));
        }
    }

    /// J105-OP1: write an operator site with `row` (spec 2.3): `emit = "binop"` is `left <py>
    /// right`, `"call"` is `py(operands...)`, `"value"` is the loanword after the operand is
    /// evaluated (`(operand, py)[1]`, or the loanword alone when the operand has no effect). A
    /// `refuse` row refuses the site with its text.
    pub(super) fn write_op(&mut self, row: &'static Meaning, operands: Vec<Py>, span: Span) -> Py {
        if row.status == Status::Refuse {
            // J105-LM5e: optimistic, so a binding's proof does not end at the refused site: `let i = 0; i += 1`
            // refused by the row of two numbers is that row's site in the last round too.
            return self.refuse(span, row.why.clone()).with_fact(None);
        }
        self.warn_of(row, span);
        let optimistic = operands.iter().any(|o| o.top);
        let py = row.helper();
        let (code, prec) = match row.emit {
            Emit::Template => unreachable!("the loader allows a template on method rows only"),
            Emit::Binop => {
                let prec = match py {
                    "+" | "-" => ADD,
                    "*" => MUL,
                    _ => CMP,
                };
                // Two proven numbers compare (or add) as doubles: an int past 2**53 is read as the
                // double JS holds (`js_num`), as `===` of two numbers does.
                let numbers = operands.iter().all(|o| o.is_num);
                let mut parts = operands
                    .into_iter()
                    .map(|o| if numbers { js_num(o) } else { o });
                let (l, r) = (parts.next(), parts.next());
                let py = match (py, &l, &r) {
                    ("is" | "is not", Some(l), Some(r)) => identity(py, l, r),
                    _ => py,
                };
                match (l, r) {
                    // Python chains comparisons (`a == b == c`), so a comparison's left operand
                    // is parenthesized as its right one is.
                    (Some(l), Some(r)) => {
                        let left = if prec == CMP { prec + 1 } else { prec };
                        (format!("{} {py} {}", l.at(left), r.at(prec + 1)), prec)
                    }
                    _ => unreachable!("the loader allows binop only with two proven operands"),
                }
            }
            Emit::Call => {
                let all: Vec<String> = operands.into_iter().map(|o| o.code).collect();
                (format!("{py}({})", all.join(", ")), ATOM)
            }
            Emit::Not => {
                let all: Vec<String> = operands.into_iter().map(|o| o.code).collect();
                (format!("not {py}({})", all.join(", ")), NOT)
            }
            Emit::Value => match operands.into_iter().next() {
                Some(o) if !o.pure => (format!("({}, {py})[1]", o.code), ATOM),
                _ => (py.to_string(), ATOM),
            },
        };
        let result = match row.returns {
            Some(Returns::Boolean) => Py::boolean(code, prec),
            Some(r @ (Returns::Undefined | Returns::Bigint | Returns::Proto)) => Py {
                prec,
                ..kind_py(r, code)
            },
            other => Py {
                prec,
                ..returned(ret_of(other), code)
            },
        };
        let result = if row.index && result.is_num {
            len_idx(result)
        } else {
            result
        };
        if optimistic {
            result.with_fact(None)
        } else {
            result
        }
    }
}

/// J105-LM5d: the operator of an identity test (`py`, `is` or `is not`). Python prints a SyntaxWarning for `is` beside a
/// constant (`1 is _JS_UNDEFINED`), Node nothing: there `==` (`!=`) answers the same, as no constant equals `None` or
/// `_JS_UNDEFINED` (which compare by identity).
pub(super) fn identity(py: &'static str, l: &Py, r: &Py) -> &'static str {
    match (py, constant_text(&l.code) || constant_text(&r.code)) {
        ("is not", true) => "!=",
        (_, true) => "==",
        (py, false) => py,
    }
}

/// The Python text `code` is made of number and string literals and operators only, so CPython may fold it to a
/// constant (`1`, `-1`, `"a" + "b"`): no name, no keyword (`None` and `True` do not warn), no display.
fn constant_text(code: &str) -> bool {
    let mut chars = code.chars().peekable();
    let mut number = false;
    while let Some(ch) = chars.next() {
        match ch {
            '"' | '\'' => {
                number = false;
                while let Some(inner) = chars.next() {
                    if inner == '\\' {
                        chars.next();
                    } else if inner == ch {
                        break;
                    }
                }
            }
            '[' | '{' => return false,
            c if c.is_ascii_digit() || c == '.' => number = true,
            // `1e21`, `1e-7`: the exponent of a number.
            'e' if number => {}
            c if c.is_alphanumeric() || c == '_' => return false,
            _ => number = false,
        }
    }
    !code.is_empty()
}

/// J105-LM0a (R1): the answer of a row whose `returns` is `undefined`, `bigint` or `proto`, with the
/// facts the lowering's own code gives such an answer: `undefined` (the global's read), a BigInt
/// (`BigInt(x)` of a proven number: a `_JsBigInt` itself), an object of the prototype model
/// (`Object.prototype`: no Python type).
fn kind_py(returns: Returns, code: String) -> Py {
    match returns {
        Returns::Undefined => Py {
            is_undef: true,
            ..Py::atom(code)
        },
        Returns::Bigint => Py {
            is_big: true,
            is_bigint: true,
            ..Py::atom(code)
        },
        _ => Py::atom(code),
    }
}

/// The hole `{*}` of a template: the tuple of the arguments, or the one name they are bound to.
fn tuple(args: &[Py]) -> String {
    match args {
        [bound] => bound.code.clone(),
        _ => {
            let all: Vec<&str> = args.iter().map(|a| a.code.as_str()).collect();
            format!("({},)", all.join(", "))
        }
    }
}

/// The arguments as the source writes them: a literal's kind and value, nothing proven of the rest.
fn syntactic_args(args: &[Argument<'_>]) -> Vec<ArgSite> {
    let mut out = Vec::new();
    for arg in args {
        let Some(e) = arg.as_expression() else {
            break;
        };
        let lit = literal(e);
        out.push(ArgSite {
            values: lit.as_ref().map_or(V_ALL, |(kind, _)| kind.values()),
            literal: lit,
        });
    }
    out
}

/// J105-LM9 (owner question Q-LP-2 = A): the core row `id` of `js` where it is the row that answers
/// `js` written with `args`: the row a phrase the lowering recognises by its shape (dictionary.md 7.2)
/// takes its helper from, or fuses. `None` when the count is not the row's, or a host's row replaces
/// it (under the same id or another) or reads a type fact: the phrase is then not fused, and each of its parts asks `pick`.
pub(super) fn fused_row(
    js: &str,
    id: &str,
    position: Position,
    args: &[Argument<'_>],
) -> Option<&'static Meaning> {
    if dictionary::active().typed(js) {
        return None;
    }
    let row =
        row_at(js, position, args, |_| true).filter(|row| row.id == id && row.is_cores_own())?;
    let (min, max) = row.min_max();
    (min..=max).contains(&args.len()).then_some(row)
}

/// J105-LMF1: the row of `js`, among those that `may` answer here, that holds for `args` as they are written.
pub(super) fn row_at(
    js: &str,
    position: Position,
    args: &[Argument<'_>],
    may: impl Fn(&Meaning) -> bool,
) -> Option<&'static Meaning> {
    let site = Site {
        position,
        receiver: V_ALL,
        args: syntactic_args(args),
        spread: has_spread(args),
        right: None,
    };
    dictionary::active().select_where(js, &site, may)
}

/// J105-LMF1: no host row means the phrase `js` anywhere. Code that writes a core phrase in its own words where no
/// row's helper stands in the text (`new Map(Object.entries(x))`, `new Date(ms).toISOString()`) asks this of each
/// phrase it swallows; with a host row the parts are lowered apart, and each asks its rows.
pub(super) fn core_only(js: &str) -> bool {
    dictionary::active().rows_of(js).all(|row| row.core)
}

/// J105-LM4: `fused_row` for a property read: the core read row `id` of `.name`, where it alone answers
/// every read of the name (a host's row of the name, or in its place, means something else on some
/// receiver: the phrase is then not fused, and each of its reads asks `pick_read`).
pub(super) fn fused_read(name: &str, id: &str) -> Option<&'static Meaning> {
    let js = format!(".{name}");
    let mut reads = dictionary::active()
        .rows_of(&js)
        .filter(|row| row.is_read());
    let row = reads
        .next()
        .filter(|row| row.id == id && row.is_cores_own())?;
    reads.next().is_none().then_some(row)
}

fn has_spread(args: &[Argument<'_>]) -> bool {
    args.iter().any(|a| matches!(a, Argument::SpreadElement(_)))
}

/// J105-GEX (GER i1): the lowering's own code for the phrase writes what `row` means. Its method
/// code writes `_js_m_<name>` whatever the row says, so a method row with another `py` (a host
/// override, a host-only method) is written by `write`, with its own helper.
fn base_writes(call: &RowCall<'_, '_>, row: &Meaning) -> bool {
    // J105-LM0a (B): the lowering's own code writes no bound literal.
    if !row.bind.is_empty() {
        return false;
    }
    match call.phrase {
        Phrase::Method(m, _) => row.helper().strip_prefix("_js_m_") == Some(m),
        // J105-LM0b (D): the lowering has no code of its own for a dotted path's row.
        Phrase::Static(ns, _) => !ns.contains('.'),
        Phrase::Global(_) => true,
        // J105-MO1: no code of the lowering writes a `node:` export: its row does.
        Phrase::Node(..) => false,
    }
}

/// J105-GEX (GER M1): a compiled class also declares the method name and the row's receiver guard
/// admits a class instance (a plain object or the values no type names: `defined`, `any`, or no
/// `receiver` key), so the receiver decides at run time (`_js_dispatch`), as the lowering's own
/// dispatch does. A row whose receiver guard lies within the primitive, array, map, match, null and
/// undefined classes never holds for a class instance.
fn dispatches(call: &RowCall<'_, '_>, row: &Meaning) -> bool {
    matches!(call.phrase, Phrase::Method(_, true))
        && row.guard.receiver_values() & !NOT_INSTANCE != 0
}

/// J105-GEX: the values no class instance is (`dispatches`).
const NOT_INSTANCE: u16 = V_STR
    | V_INDEX
    | V_INT
    | V_FINITE_FLOAT
    | V_NONFINITE
    | V_BOOL
    | V_BIGINT
    | V_ARRAY
    | V_MAP
    | V_MATCH
    | V_NULL
    | V_UNDEF;

/// J105-TF2 row 2: a dispatched site (`dispatches`) whose receiver is proven an array
/// (`never_instance`: a fresh array, a callee's proven answer, a narrowing) is the row's helper
/// itself: `_js_dispatch` would hand it to the builtin. Only where the arguments fit the row's
/// arity (the dispatch would cut extra ones; the helper would raise).
fn receiver_not_instance(receiver: Option<&Py>, args: usize, row: &Meaning, spread: bool) -> bool {
    let (min, max) = row.min_max();
    receiver.is_some_and(|r| !r.top && never_instance(&r.fact()))
        && !spread
        && (min..=max).contains(&args)
}

/// J105-TF2 row 2: `f` proves an array (a list or a match array, else `null` or `undefined`),
/// which no class instance is. J105-TF2X row 5: or a `_JsMap` (`type(v) is _JsMap`, a value
/// `new Map(...)` made, never a subclass), the corpus's measured dispatch receiver (G6 class
/// `proven-receiver-direct`). A string's dispatch (`replace` in the pinned member) still waits:
/// its proven answer re-types whole bodies of the member, which no narrow class explains.
pub(super) fn never_instance(f: &Fact) -> bool {
    !f.top && values_of(f) & !(V_ARRAY | V_MATCH | V_MAP | V_NULL | V_UNDEF) == 0
}

/// The site has no receiver to evaluate (a value row's loanword is then a pure read).
fn receiver_free(call: &RowCall<'_, '_>) -> bool {
    call.receiver.is_none()
}

/// J105-GY2: every call row of the phrase `js` takes any number of arguments, so its helper takes a spread's.
pub(super) fn variadic(js: &str) -> bool {
    let d = dictionary::active();
    let mut rows = d.call_rows(js).filter(|row| !row.fast).peekable();
    rows.peek().is_some() && rows.all(|row| row.min_max().1 == usize::MAX)
}
