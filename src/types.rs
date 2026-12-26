//! J87 (#316): what the compiler can PROVE about a value, so a lowering may skip the JS-semantics
//! helper it would otherwise need (SUBSET.md, *Types: proven facts and the fast paths they take*).
//!
//! A fact is never taken from a TypeScript type alone: `any`, `as`, `!`, `JSON.parse` and every
//! adapter can put any value behind any annotation. Facts come from what the compiler itself
//! controls: literals, the result of an operation whose lowering fixes its Python type, every
//! assignment to a local (met over all of them), the return statements of a function (met over all
//! of them), and a parameter annotation only inside a body that is entered either from a call site
//! that proved the argument or through a guard that checked it at run time. Facts are found by a
//! greatest fixpoint over the whole module (`lib.rs` re-lowers until nothing changes), so a fact
//! that holds is one every assignment, return and call site in the final lowering re-proved.

use std::collections::{BTreeMap, BTreeSet};

use oxc_ast::ast::*;

/// What is proven about one value. Every flag is a property of the Python value itself; the type
/// flags (`str_` to `regex`) each also mean the value is neither `null` nor `undefined`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Fact {
    /// `type(v) is str`.
    pub str_: bool,
    /// A Python `int` (not a bool) or `float` that a JS double holds exactly: `_js_num(v) is v`.
    pub num: bool,
    /// J89-3: `type(v) is float` (so also `num`): a Float64Array element, a float literal, or
    /// arithmetic with such an operand. Python's float arithmetic on it is IEEE-754's.
    pub f64: bool,
    /// `type(v) is bool`.
    pub bool_: bool,
    /// `isinstance(v, list)`: a JS array.
    pub list: bool,
    /// J91-1 (#341): `type(v) is _JsMap`: a value `new Map(...)` made (never a subclass, never `None`
    /// or `undefined`). A property of the value, so a binding keeps it.
    pub map: bool,
    /// J105-LM8b: `type(v) is _JsSet`: a value `new Set(...)` made (never a subclass). A property of the
    /// value, so a binding keeps it: no property is ever written on a Set, so it has no own method.
    pub set: bool,
    /// J91-1 (#341): `type(v) is int` and `-2**53 <= v <= 2**53` (so also `num`): an int a JS
    /// double holds exactly, which is its own `_js_key` and compares by value under `===`.
    pub int_: bool,
    /// J91-1 (#341): `type(v) is int` and `0 <= v <= 2**52` (so also `int_`): an index. The sum of
    /// two is within 2**53, so `+` of two is exact Python arithmetic (`types::IDX_MAX`).
    pub idx: bool,
    /// J105-PT98: `type(v) is int`, made by counting alone (so also `int_`, and within 2**52 of zero): a whole literal
    /// or a length (each far below 2**51), or a `count` plus or minus a literal of at most `COUNT_STEP`. A
    /// property of the value, however it got here: each such sum moves it by 16 at most, so it takes 2**47 of
    /// them, a month of nothing else, to reach 2**52. The sum of two counts is no count (it may double).
    pub count: bool,
    /// What `re.exec` returns: `None` or a match array, whose element 0 is the matched `str`.
    pub match_: bool,
    /// A FRESH array (an array literal, or what a function returns when every return statement
    /// returns one): its exact length and what is proven about each element. Only an expression's
    /// value carries it, never a binding, because a binding's array can be mutated later.
    pub tuple: Option<Vec<Fact>>,
    /// What every element of an array (every property value of a plain object) is: through a
    /// frozen module constant (`lower.rs`), whose every use reads it, so nothing can mutate it;
    /// J91-3 (#341): or of an `own` array, Map or Set (for a Map, every entry it iterates: a fresh
    /// `[key, value]` pair, so `tuple` holds what the keys and the values are).
    pub elem: Option<Box<Fact>>,
    /// J91-3 (#341): a list, `_JsMap` or `_JsSet` that nothing else can reach: a value just made
    /// (an array literal, `new Map()`, `new Set(...)`, a `g` match), a sealed local's read, or what
    /// a function returns when every return is one (`RULES.md`, *J91-3 rules*). Only an `own`
    /// value's binding may keep `elem`: every later change to it is a use the compiler saw.
    pub own: bool,
    /// The optimistic "anything" of a key no round has assigned yet, passed through unchanged
    /// (a read of such a local, a call of such a function): it meets as the identity, so a value
    /// that never got one stays optimistic until a real value is seen.
    pub top: bool,
    /// What the value is whenever it is neither `null` nor `undefined` (a value that is "a `str`
    /// or `undefined`", such as an index into a string). A guard that rules out the nullish
    /// values narrows a `const` binding to it (`lower.rs`, narrowing).
    pub nn: Option<Box<Fact>>,
    /// Proven never `None` (`null`).
    pub no_null: bool,
    /// Proven never `_JS_UNDEFINED`.
    pub no_undef: bool,
    /// The literal `null` / the value `undefined` (their `nn` is vacuous: anything).
    pub is_null: bool,
    pub is_undef: bool,
    /// J103-U2: `type(v) is _JsBigInt` (so also `bigint`): a BigInt literal, `BigInt(x)` of a
    /// proven number, or `+` of two `bigint` values (each answers a fresh `_JsBigInt`), so `+` of
    /// two is `_JsBigInt(a.value + b.value)`, `_js_add`'s own branch for them.
    pub big: bool,
    /// J103-U2: `isinstance(v, _JsBigInt)`: what `typeof v === 'bigint'` proves (a subclass too).
    pub bigint: bool,
    /// J103-U3: `type(v) is dict`: a plain object (an object literal, or a binding a
    /// `typeof x === 'object'` guard split on `type(x) is dict` proves one). A property of the
    /// value, so a binding keeps it.
    pub dict_: bool,
    /// J103-U3: a number `Number.isFinite` answers `true` for (never NaN or an infinity): what
    /// `Number.isFinite(x)` being true proves. Says nothing of the value's type on its own.
    pub finite: bool,
    /// J105-TF2: never a float `_js_double_out` would answer differently (an integral float within
    /// +-2^53 that is not -0): what the number model's helpers answer (`_js_num(...)`, `_js_sub`,
    /// `_js_mul`, `_js_div`, `_js_mod`, `_js_neg`, an `_js_add` one of whose operands is not a
    /// float, a wrap), a literal, or a value of another type. A native float sum (`s + 0.5`) is
    /// not. A Python caller reads such a value as Node's number without a wrap (`is_canon`).
    pub canon: bool,
    /// J105-PT103 (`lower/decimals.rs`): a `str` (so also `str_`) that `float(...)` reads as `Number(...)` does.
    pub dec: bool,
    /// J105-PT94: `type(v) is` the Python class of this row of `AdapterTable::rows` (an `ImportedClass` with `plain`
    /// members): a guard tested it, or a row promises it of its member's value. A property of the value.
    pub host: Option<u32>,
}

impl Fact {
    pub fn top() -> Fact {
        Fact {
            top: true,
            ..Fact::default()
        }
    }

    /// J105-PT94: an instance of the class of the adapter row `row`.
    pub fn host(row: u32) -> Fact {
        Fact {
            host: Some(row),
            ..Fact::default()
        }
    }
    pub fn str_() -> Fact {
        Fact {
            str_: true,
            ..Fact::default()
        }
    }
    pub fn num() -> Fact {
        Fact {
            num: true,
            ..Fact::default()
        }
    }
    /// J89-3: a Python `float` (a proven number).
    pub fn f64() -> Fact {
        Fact {
            num: true,
            f64: true,
            ..Fact::default()
        }
    }
    pub fn bool_() -> Fact {
        Fact {
            bool_: true,
            ..Fact::default()
        }
    }
    pub fn list() -> Fact {
        Fact {
            list: true,
            ..Fact::default()
        }
    }
    /// J91-1: a Python `_JsMap` itself.
    pub fn map() -> Fact {
        Fact {
            map: true,
            ..Fact::default()
        }
    }
    /// J91-1: a safe int (`int_`), so also a proven number.
    pub fn int() -> Fact {
        Fact {
            num: true,
            int_: true,
            ..Fact::default()
        }
    }
    /// J103-U2: an exact `_JsBigInt`, so also `bigint`.
    pub fn big() -> Fact {
        Fact {
            big: true,
            bigint: true,
            ..Fact::default()
        }
    }
    /// J103-U2: a `_JsBigInt` or a subclass of it (`typeof v === 'bigint'`).
    pub fn bigint() -> Fact {
        Fact {
            bigint: true,
            ..Fact::default()
        }
    }
    /// J103-U3: a `dict` itself (a plain object).
    pub fn dict() -> Fact {
        Fact {
            dict_: true,
            ..Fact::default()
        }
    }
    /// J91-1: an index (`idx`), so also a safe int.
    pub fn idx() -> Fact {
        Fact {
            num: true,
            int_: true,
            idx: true,
            ..Fact::default()
        }
    }

    /// "`inner` or `undefined`" (never `null`).
    pub fn or_undefined(inner: Fact) -> Fact {
        Fact {
            nn: Some(Box::new(inner)),
            no_null: true,
            ..Fact::default()
        }
    }

    fn typed_flag(&self) -> bool {
        self.str_
            || self.num
            || self.bool_
            || self.list
            || self.map
            || self.set
            || self.bigint
            || self.dict_
            || self.host.is_some()
    }

    /// J105-TF2: `canon`, or a value no float can be: a string, a safe int, a boolean, an array,
    /// a Map, a BigInt, a plain object, a match, `null`, `undefined`, or one of those when defined.
    pub fn is_canon(&self) -> bool {
        !self.top
            && (self.canon
                || self.str_
                || self.int_
                || self.idx
                || self.bool_
                || self.list
                || self.map
                || self.set
                || self.big
                || self.bigint
                || self.dict_
                || self.host.is_some()
                || self.match_
                || self.is_null
                || self.is_undef
                || self.nn.as_ref().is_some_and(|nn| nn.is_canon()))
    }

    /// Never `None`.
    pub fn never_null(&self) -> bool {
        self.top || self.no_null || self.typed_flag() || self.is_undef
    }

    /// Never `_JS_UNDEFINED`.
    pub fn never_undef(&self) -> bool {
        self.top || self.no_undef || self.typed_flag() || self.match_ || self.is_null
    }

    /// The type flags and contents alone, without nullability.
    fn core(&self) -> Fact {
        Fact {
            str_: self.str_,
            num: self.num,
            f64: self.f64,
            bool_: self.bool_,
            list: self.list,
            map: self.map,
            set: self.set,
            int_: self.int_,
            idx: self.idx,
            count: self.count,
            match_: self.match_,
            tuple: self.tuple.clone(),
            elem: self.elem.clone(),
            own: self.own,
            top: self.top,
            big: self.big,
            bigint: self.bigint,
            dict_: self.dict_,
            finite: self.finite,
            canon: self.canon,
            dec: self.dec,
            host: self.host,
            ..Fact::default()
        }
    }

    /// What holds whenever the value is neither `null` nor `undefined`: None when nothing does.
    /// It carries no nullability of its own (it describes a defined value).
    pub fn defined(&self) -> Option<Fact> {
        if self.top || self.is_null || self.is_undef {
            return Some(Fact::top());
        }
        let core = match &self.nn {
            Some(nn) => nn.core(),
            None => self.core(),
        };
        (!core.is_unknown()).then_some(core)
    }

    /// `meet_core` for the lowering (two narrowings of one binding, either of which holds).
    pub fn meet_core_pub(&self, other: &Fact) -> Fact {
        self.meet_core(other)
    }

    /// `meet` of two cores (no nullability to recompute, so no recursion but into contents).
    fn meet_core(&self, other: &Fact) -> Fact {
        if self.top {
            return other.clone();
        }
        if other.top {
            return self.clone();
        }
        Fact {
            str_: self.str_ && other.str_,
            num: self.num && other.num,
            f64: self.f64 && other.f64,
            bool_: self.bool_ && other.bool_,
            list: self.list && other.list,
            map: self.map && other.map,
            set: self.set && other.set,
            int_: self.int_ && other.int_,
            idx: self.idx && other.idx,
            count: self.count && other.count,
            match_: self.match_ && other.match_,
            own: self.own && other.own,
            big: self.big && other.big,
            bigint: self.bigint && other.bigint,
            dict_: self.dict_ && other.dict_,
            finite: self.finite && other.finite,
            canon: self.is_canon() && other.is_canon(),
            dec: self.dec && other.dec,
            host: self.host.filter(|_| self.host == other.host),
            tuple: match (&self.tuple, &other.tuple) {
                (Some(a), Some(b)) if a.len() == b.len() => {
                    Some(a.iter().zip(b).map(|(x, y)| x.meet(y)).collect())
                }
                _ => None,
            },
            elem: match (&self.elem, &other.elem) {
                (Some(a), Some(b)) => Some(Box::new(a.meet(b))),
                _ => None,
            },
            ..Fact::default()
        }
    }

    /// What holds for a value that is one of `self` or `other`.
    pub fn meet(&self, other: &Fact) -> Fact {
        if self.top {
            return other.clone();
        }
        if other.top {
            return self.clone();
        }
        let matchish = |f: &Fact| f.match_ || f.is_null;
        let nn = match (self.defined(), other.defined()) {
            (Some(a), Some(b)) => {
                let both = a.meet_core(&b);
                (!both.is_unknown() && !both.top).then(|| Box::new(both))
            }
            _ => None,
        };
        Fact {
            str_: self.str_ && other.str_,
            num: self.num && other.num,
            f64: self.f64 && other.f64,
            bool_: self.bool_ && other.bool_,
            list: self.list && other.list,
            map: self.map && other.map,
            set: self.set && other.set,
            int_: self.int_ && other.int_,
            idx: self.idx && other.idx,
            count: self.count && other.count,
            own: self.own && other.own,
            match_: matchish(self) && matchish(other) && !(self.is_null && other.is_null),
            tuple: match (&self.tuple, &other.tuple) {
                (Some(a), Some(b)) if a.len() == b.len() => {
                    Some(a.iter().zip(b).map(|(x, y)| x.meet(y)).collect())
                }
                _ => None,
            },
            elem: match (&self.elem, &other.elem) {
                (Some(a), Some(b)) => Some(Box::new(a.meet(b))),
                _ => None,
            },
            top: false,
            nn,
            no_null: self.never_null() && other.never_null(),
            no_undef: self.never_undef() && other.never_undef(),
            is_null: self.is_null && other.is_null,
            is_undef: self.is_undef && other.is_undef,
            big: self.big && other.big,
            bigint: self.bigint && other.bigint,
            dict_: self.dict_ && other.dict_,
            finite: self.finite && other.finite,
            canon: self.is_canon() && other.is_canon(),
            dec: self.dec && other.dec,
            host: self.host.filter(|_| self.host == other.host),
        }
    }

    /// Every flag `need` sets, `self` sets too (a call site's argument against a parameter).
    pub fn covers(&self, need: &Fact) -> bool {
        self.top
            || (!need.str_ || self.str_)
                && (!need.num || self.num)
                && (!need.f64 || self.f64)
                && (!need.bool_ || self.bool_)
                && (!need.list || self.list)
                && (!need.map || self.map)
                && (!need.set || self.set)
                && (!need.int_ || self.int_)
                && (!need.idx || self.idx)
                && (!need.count || self.count)
                && (!need.dec || self.dec)
                && (!need.big || self.big)
                && (!need.bigint || self.bigint)
                && (!need.dict_ || self.dict_)
                && (!need.finite || self.finite)
                && (need.host.is_none() || self.host == need.host)
    }

    /// What a BINDING may keep of a value: no array contents, here or in what it is when defined
    /// (the array may be mutated after the binding is made).
    pub fn shallow(&self) -> Fact {
        Fact {
            tuple: None,
            elem: None,
            own: false,
            nn: self.nn.as_ref().map(|nn| Box::new(nn.shallow())),
            ..self.clone()
        }
    }

    /// J105-LM7b: this fact with its contents (`tuple`, `elem`) at most `depth` levels deep: what lies
    /// deeper proves nothing. A value that holds itself (`f = (n) => n ? [f(n - 1)] : null`) proves one
    /// level more every round of the fixpoint, for ever; and each level is kept in `tuple`, `elem` and
    /// `nn`, so its size is exponential in its depth. A fact of more than `CONTENTS_SIZE` parts keeps
    /// fewer levels, but always two (a table's rows, as long as its source is).
    pub fn bounded(self, depth: usize) -> Fact {
        let fits = |f: &Fact| f.fits(depth, &mut { CONTENTS_SIZE });
        if fits(&self) {
            return self;
        }
        (3..=depth)
            .rev()
            .map(|d| self.cut(d))
            .find(fits)
            .unwrap_or_else(|| self.cut(depth.min(2)))
    }

    /// The contents are at most `depth` levels deep and have at most `left` parts.
    fn fits(&self, depth: usize, left: &mut usize) -> bool {
        if *left == 0 {
            return false;
        }
        *left -= 1;
        let contents = self.tuple.is_some() || self.elem.is_some();
        (depth > 0 || !contents)
            && self
                .tuple
                .iter()
                .flatten()
                .chain(self.elem.as_deref())
                .all(|f| f.fits(depth - 1, left))
            && self.nn.as_ref().is_none_or(|nn| nn.fits(depth, left))
    }

    fn cut(&self, depth: usize) -> Fact {
        let inner = |f: &Fact| f.cut(depth - 1);
        Fact {
            tuple: self
                .tuple
                .as_ref()
                .filter(|_| depth > 0)
                .map(|t| t.iter().map(inner).collect()),
            elem: self
                .elem
                .as_ref()
                .filter(|_| depth > 0)
                .map(|e| Box::new(inner(e))),
            nn: self.nn.as_ref().map(|nn| Box::new(nn.cut(depth))),
            ..*self
        }
    }

    /// Nothing proven.
    pub fn is_unknown(&self) -> bool {
        *self == Fact::default()
    }
}

/// J105-LM7b: how many levels of contents a fact keeps (`Fact::bounded`), and how many parts one of more
/// than two levels may have.
pub const CONTENTS_DEPTH: usize = 4;
const CONTENTS_SIZE: usize = 1 << 14;

/// J91-1 (#341): the largest `idx`. No index the compiler proves one exceeds it (a length is far
/// below it: `lower.rs`, `len_idx`), and two of them add up to at most `2**53`, a double's exact int.
pub const IDX_MAX: u64 = 1 << 52;

/// J105-PT98: the largest step and the largest literal a `Fact::count` is made of.
pub const COUNT_STEP: u64 = 16;
pub const COUNT_START: u64 = 1 << 31;

/// The key a fact is recorded under, across the fixpoint's rounds.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Key {
    /// A local (or parameter) of the function whose scope opens at `owner` (a span start), in the
    /// typed or the guarded/untyped body of its module function; or a module-level `const`
    /// (`owner == MODULE`).
    Var {
        typed: bool,
        owner: u32,
        name: String,
        /// J89-3: 0, or the span start of the counted loop whose proven copy (`lower.rs`,
        /// `fast_loop`) declares this binding: the copy's facts are kept apart from the loop's.
        ver: u32,
    },
    /// What a module function returns, from its typed or its untyped body.
    Ret { name: String, typed: bool },
}

/// The `owner` of a module-level binding.
pub const MODULE: u32 = u32::MAX;

/// One round's assumptions. A key that is absent is optimistic (anything): the first round starts
/// there, and every later round can only take facts away and add wrappers and escapes.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Assume {
    pub facts: BTreeMap<Key, Fact>,
    /// Module functions that need the guarded entry (exported, used as a value, or called with an
    /// argument a call site could not prove).
    pub wrapped: BTreeSet<String>,
    /// Module array constants that some use could mutate, so their elements prove nothing.
    pub escaped: BTreeSet<String>,
    /// Bindings whose UTF-16 view is computed once, beside the binding, and indexed inline: a
    /// parameter or declared local proven a `str`, never assigned again, that is indexed or has its
    /// `.length` read (`lower.rs`, `units_of`). J105-LM7b: by declaration (the key and where its name
    /// starts, `Lowerer::binding_at`): only a declaration that writes the view has one, not another
    /// binding of its name (a loop head, a pattern).
    pub hoist: BTreeSet<(Key, u32)>,
    /// `const` locals read somewhere other than a literal index, a nullish test or a truthiness
    /// test: their array contents prove nothing (`lower.rs`, `peek`).
    pub escaped_locals: BTreeSet<Key>,
    /// J90-P: parameters and declared locals no assignment rebinds: like a `const`, a guard may
    /// narrow them (`lower.rs`, `narrowable`). Syntactic, so it is the same every round after
    /// the first (which narrows none of them).
    pub stable: BTreeSet<Key>,
    /// J91-1 (#341): per binding, the span starts of every assignment target naming it (not its
    /// declaration). Syntactic, so the same every round after the first: a counted loop whose
    /// update is the only one proves its variable an index in the body (`lower.rs`, `counter`).
    pub assign_spans: BTreeMap<Key, BTreeSet<u32>>,
    /// J91-3 (#341): `const` locals some read of which is not a sealed use (`lower.rs`, `seal`):
    /// their value may be reached by code the compiler does not watch, so their binding keeps no
    /// `own` and no `elem`. Only grows.
    pub unsealed: BTreeSet<Key>,
    /// J91-3: per local, the scopes (owner span starts) of the nested functions that read it.
    pub captured: BTreeMap<Key, BTreeSet<u32>>,
    /// J91-3: per nested function a `const f = (...) => ...` declares (its scope's owner), the key
    /// of `f`: such a function is sealed when `f` is only ever called, directly, from the body
    /// that declares it, so it cannot run once that body has returned.
    pub closures: BTreeMap<u32, Key>,
    /// J103-UM2: the kept functions that run work at once or share a task with one that does:
    /// every `await` in them is a real one, one loop turn as in JS (`lower.rs`, `concurrent`).
    pub concurrent: BTreeSet<String>,
    /// J103-UM2: the module's async functions whose body holds an `await` (an erased one runs its
    /// awaits at once in Python, which a function that runs work at once may not wait on).
    pub awaiting: BTreeSet<String>,
    /// J105-MA2: where the names of the declarations of each block twin that needs its own Python
    /// local start (a closure one shared local cannot answer read it; `lower.rs`,
    /// `rename_block_twins`). Only grows.
    pub twins: BTreeSet<u32>,
    /// J105-SCX (SCR M2): where the names of the loop declarations that get a per-iteration cell
    /// start (a function made in the loop and a write the iteration makes after it share the
    /// binding; `lower.rs`, `rename_cells`). Only grows.
    pub cells: BTreeSet<u32>,
    /// J105-SCX (SCR m4): the catch bindings (their Python locals) some statement assigns: a
    /// function made in a loop that reads one cannot bind its value (`lower.rs`, `loop_binds`).
    /// Only grows.
    pub catch_writes: BTreeSet<String>,
    /// J105-LM5e: the bindings (a module `let` too) a nested function assigns: any call, getter or conversion may
    /// rebind them (`lower/temps.rs`, `hold_member`). Only grows.
    pub closure_writes: BTreeSet<Key>,
    /// J105-FX3: bindings some assignment binds to a number not proven an int (a native float sum
    /// may be integral: `1.0`), whatever else the binding holds (`let r: unknown = undefined; ...
    /// r = z + z`). A read of one where a Python caller reads it as it stands (a `return`, an
    /// array or object literal's element) is int-when-exact (`lower.rs`, `f64_out_of`). Only grows.
    pub maybe_float: BTreeSet<Key>,
    /// J105-FMX (FM4 leftover 1): module functions read as a value (anything but a direct
    /// callee): a caller the type checker does not hold to their parameters may call them with
    /// fewer or more arguments. Only grows.
    pub fn_values: BTreeSet<String>,
    /// J105-LM7c: the method names of the module's function-local classes (`lower/local_class.rs`): a
    /// function lowered before the one that declares the class may be handed an instance too.
    /// Only grows.
    pub local_methods: BTreeSet<String>,
    /// J105-ASX: where (span start) the first module-level statement with a top-level `await`
    /// starts, in package mode: from there to the module's end the body is one async evaluation
    /// (`lower.rs`, `tla_block`). Only moves earlier.
    pub tla_from: Option<u32>,
}

/// What one round observed, folded into the next round's assumptions.
#[derive(Default)]
pub struct Observed {
    pub seen: BTreeMap<Key, Fact>,
    pub read: BTreeSet<Key>,
    pub wrapped: BTreeSet<String>,
    pub escaped: BTreeSet<String>,
    /// Parameters and declared locals (a binding made once per execution of its declaration).
    pub declared: BTreeSet<Key>,
    /// Bindings an assignment rebinds.
    pub assigned: BTreeSet<Key>,
    /// J91-1: where (span starts) each binding is assigned.
    pub assign_spans: BTreeMap<Key, BTreeSet<u32>>,
    /// J105-LM7b: the declarations that can write their view (`hoist_line`).
    pub views: BTreeSet<(Key, u32)>,
    /// Bindings proven a `str` that are indexed or have their `.length` read.
    pub unit_reads: BTreeSet<Key>,
    pub escaped_locals: BTreeSet<Key>,
    /// J91-3 (#341): see `Assume`.
    pub unsealed: BTreeSet<Key>,
    pub captured: BTreeMap<Key, BTreeSet<u32>>,
    pub closures: BTreeMap<u32, Key>,
    /// J103-UM2: the kept functions that use a concurrent form themselves.
    pub concurrent: BTreeSet<String>,
    /// J103-UM2: (kept function, kept function it calls), both of this module.
    pub kept_edges: BTreeSet<(String, String)>,
    /// J103-UM2: see `Assume`.
    pub awaiting: BTreeSet<String>,
    /// J105-MA2: see `Assume`.
    pub twins: BTreeSet<u32>,
    /// J105-SCX: see `Assume`.
    pub cells: BTreeSet<u32>,
    /// J105-SCX: see `Assume`.
    pub catch_writes: BTreeSet<String>,
    /// J105-LM5e: see `Assume`.
    pub closure_writes: BTreeSet<Key>,
    /// J105-FX3: see `Assume`.
    pub maybe_float: BTreeSet<Key>,
    /// J105-FMX: see `Assume`.
    pub fn_values: BTreeSet<String>,
    /// J105-LM7c: see `Assume`.
    pub local_methods: BTreeSet<String>,
    /// J105-ASX: see `Assume`.
    pub tla_seen: Option<u32>,
}

impl Observed {
    pub fn observe(&mut self, key: Key, fact: Fact) {
        match self.seen.get_mut(&key) {
            Some(old) => *old = old.meet(&fact),
            None => {
                self.seen.insert(key, fact);
            }
        }
    }

    /// The next round: every key read, seen or assumed before, met with what this round saw. A
    /// local read but never bound this round proves nothing: every binding form records one, so a
    /// form this file forgot fails safe. A function's return that no round has seen stays
    /// optimistic: its only producers are `return` statements and falling off the end (both
    /// recorded), so a function none of whose returns was seen never returns a value at all (it
    /// always throws, or its typed body is not emitted yet because it was not wrapped until now).
    pub fn next(&self, assume: &Assume) -> Assume {
        let mut keys: BTreeSet<&Key> = self
            .read
            .iter()
            .filter(|key| matches!(key, Key::Var { .. }))
            .collect();
        keys.extend(self.seen.keys());
        keys.extend(assume.facts.keys());
        let mut facts = BTreeMap::new();
        for key in keys {
            let seen = self.seen.get(key).cloned().unwrap_or_default();
            let fact = match assume.facts.get(key) {
                Some(old) => old.meet(&seen),
                None => seen,
            }
            .bounded(CONTENTS_DEPTH);
            // Still optimistic: kept absent, as it started.
            if !fact.top {
                facts.insert(key.clone(), fact);
            }
        }
        let mut wrapped = assume.wrapped.clone();
        wrapped.extend(self.wrapped.iter().cloned());
        let mut escaped = assume.escaped.clone();
        escaped.extend(self.escaped.iter().cloned());
        let hoist = self
            .views
            .iter()
            .filter(|(key, _)| {
                self.declared.contains(key)
                    && facts.get(key).is_some_and(|f| f.str_)
                    && !self.assigned.contains(key)
                    && self.unit_reads.contains(key)
            })
            .cloned()
            .collect();
        let mut escaped_locals = assume.escaped_locals.clone();
        escaped_locals.extend(self.escaped_locals.iter().cloned());
        let stable = self.declared.difference(&self.assigned).cloned().collect();
        let mut unsealed = assume.unsealed.clone();
        unsealed.extend(self.unsealed.iter().cloned());
        let mut captured = assume.captured.clone();
        for (key, owners) in &self.captured {
            captured
                .entry(key.clone())
                .or_default()
                .extend(owners.iter().copied());
        }
        let mut closures = assume.closures.clone();
        closures.extend(self.closures.iter().map(|(k, v)| (*k, v.clone())));
        // J103-UM2: a kept function that runs work at once shares its tasks with every kept
        // function it calls or is called by (a callee runs while the caller's tasks are pending; a
        // caller resumes while a callee's leftover tasks still run): the closure over those calls.
        let mut concurrent = assume.concurrent.clone();
        concurrent.extend(self.concurrent.iter().cloned());
        loop {
            let before = concurrent.len();
            for (caller, callee) in &self.kept_edges {
                if concurrent.contains(caller) || concurrent.contains(callee) {
                    concurrent.insert(caller.clone());
                    concurrent.insert(callee.clone());
                }
            }
            if concurrent.len() == before {
                break;
            }
        }
        let mut awaiting = assume.awaiting.clone();
        awaiting.extend(self.awaiting.iter().cloned());
        let mut twins = assume.twins.clone();
        twins.extend(self.twins.iter().copied());
        let mut cells = assume.cells.clone();
        cells.extend(self.cells.iter().copied());
        let mut catch_writes = assume.catch_writes.clone();
        catch_writes.extend(self.catch_writes.iter().cloned());
        let mut closure_writes = assume.closure_writes.clone();
        closure_writes.extend(self.closure_writes.iter().cloned());
        let mut maybe_float = assume.maybe_float.clone();
        maybe_float.extend(self.maybe_float.iter().cloned());
        let mut fn_values = assume.fn_values.clone();
        fn_values.extend(self.fn_values.iter().cloned());
        let mut local_methods = assume.local_methods.clone();
        local_methods.extend(self.local_methods.iter().cloned());
        Assume {
            facts,
            wrapped,
            escaped,
            hoist,
            escaped_locals,
            stable,
            assign_spans: self.assign_spans.clone(),
            unsealed,
            captured,
            closures,
            concurrent,
            awaiting,
            twins,
            cells,
            catch_writes,
            closure_writes,
            maybe_float,
            fn_values,
            local_methods,
            tla_from: match (assume.tla_from, self.tla_seen) {
                (Some(a), Some(b)) => Some(a.min(b)),
                (a, b) => a.or(b),
            },
        }
    }
}

/// Type declarations of one module, read before anything is lowered: what each interface or
/// type alias name proves (J87).
#[derive(Default)]
pub struct TypeDecls {
    /// The data fields a named object type declares (property signatures whose type is data, not a
    /// function), for interfaces and aliases of a type literal.
    pub fields: BTreeMap<String, BTreeSet<String>>,
    /// The fact a type alias of a primitive or literal union gives a guarded parameter.
    pub facts: BTreeMap<String, Fact>,
    /// Names whose type is data-shaped (never callable).
    pub data: BTreeSet<String>,
    /// J103-C1: type aliases of a function type that answers a `Promise`
    /// (`type Sampler = (s: string) => Promise<unknown>`): a call through a binding of one is an
    /// async call, which must be awaited (`returns_promise`).
    pub promise_fns: BTreeSet<String>,
    /// J103-CX (review F6): per interface and object-type alias, the properties typed as a sync
    /// function (`sync_props`).
    pub sync_fns: BTreeMap<String, BTreeSet<String>>,
    /// J103-U5 (row 2): the aliases and interfaces of a string-keyed record (`Record<string, T>`,
    /// an object type whose only members are string index signatures): `decl_ty`'s `record`.
    pub records: BTreeSet<String>,
    /// J105-PT94: the local names of the imported adapter classes with `plain` members, and their rows. A parameter
    /// annotated with one gets the guard `type(p) is <class>` (`param_fact`).
    pub hosts: BTreeMap<String, u32>,
}

impl TypeDecls {
    pub fn read(program: &Program<'_>) -> TypeDecls {
        let mut aliases: BTreeMap<String, &TSType<'_>> = BTreeMap::new();
        let mut interfaces: BTreeMap<String, &TSInterfaceDeclaration<'_>> = BTreeMap::new();
        // J103-CX: generic aliases too, for `promise_fns` only (`type AF<T> = () => Promise<T>`).
        let mut generic: BTreeMap<String, &TSType<'_>> = BTreeMap::new();
        for stmt in &program.body {
            let decl = match stmt {
                Statement::ExportDeclaration(e) => Some(&e.declaration),
                _ => stmt.as_declaration(),
            };
            match decl {
                Some(Declaration::TSTypeAliasDeclaration(a)) if a.type_parameters.is_some() => {
                    generic.insert(a.id.name.to_string(), &a.type_annotation);
                }
                Some(Declaration::TSTypeAliasDeclaration(a)) => {
                    aliases.insert(a.id.name.to_string(), &a.type_annotation);
                }
                Some(Declaration::TSInterfaceDeclaration(i)) if i.type_parameters.is_none() => {
                    interfaces.insert(i.id.name.to_string(), i);
                }
                _ => {}
            }
        }
        let env = Env {
            aliases: &aliases,
            interfaces: &interfaces,
        };
        let mut out = TypeDecls::default();
        // J103-C1: an alias of an alias of a Promise-answering function type is one too.
        loop {
            let known = &out.promise_fns;
            let found: Vec<String> = aliases
                .iter()
                .chain(&generic)
                .filter(|(name, t)| {
                    !known.contains(*name) && returns_promise(t, &|n| known.contains(n))
                })
                .map(|(name, _)| name.clone())
                .collect();
            if found.is_empty() {
                break;
            }
            out.promise_fns.extend(found);
        }
        for (name, t) in &aliases {
            if let Some(fields) = env.fields_of(t, 0) {
                out.fields.insert(name.clone(), fields);
            }
            if let Some(fact) = env.fact_of(t, 0) {
                out.facts.insert(name.clone(), fact);
            }
            if env.is_data(t, 0) {
                out.data.insert(name.clone());
            }
        }
        for (name, t) in &aliases {
            if let TSType::TSTypeLiteral(l) = t {
                out.sync_fns.insert(name.clone(), sync_props(&l.members));
            }
        }
        // J103-U5 (row 2): string-keyed record aliases and interfaces.
        for (name, t) in &aliases {
            if is_record_type(t) {
                out.records.insert(name.clone());
            }
        }
        for (name, i) in &interfaces {
            if i.extends.is_empty() && is_record_members(&i.body.body) {
                out.records.insert(name.clone());
            }
        }
        for (name, i) in &interfaces {
            out.sync_fns.insert(name.clone(), sync_props(&i.body.body));
            if let Some(fields) = env.signatures(&i.body.body, 0) {
                out.fields.insert(name.clone(), fields);
                out.data.insert(name.clone());
            }
        }
        out
    }

    /// The fact a parameter annotated `t` holds once a guard (or a proving call site) admitted it.
    pub fn param_fact(&self, t: &TSType<'_>) -> Option<Fact> {
        let empty_a = BTreeMap::new();
        let empty_i = BTreeMap::new();
        let env = Env {
            aliases: &empty_a,
            interfaces: &empty_i,
        };
        match t {
            TSType::TSTypeReference(r) => match &r.type_name {
                TSTypeName::IdentifierReference(id) if r.type_arguments.is_none() => {
                    let name = id.name.as_str();
                    self.facts
                        .get(name)
                        .cloned()
                        .or_else(|| self.hosts.get(name).map(|row| Fact::host(*row)))
                }
                _ => env.fact_of(t, 0),
            },
            _ => env.fact_of(t, 0),
        }
    }

    /// J103-CX: the sync-function properties an annotation declares (an object type, an
    /// interface or an alias of one: `sync_fns`).
    pub fn annotation_sync_fns(&self, t: &TSType<'_>) -> Option<BTreeSet<String>> {
        match t {
            TSType::TSTypeLiteral(l) => Some(sync_props(&l.members)),
            TSType::TSTypeReference(r) if r.type_arguments.is_none() => match &r.type_name {
                TSTypeName::IdentifierReference(id) => self.sync_fns.get(id.name.as_str()).cloned(),
                _ => None,
            },
            _ => None,
        }
    }

    /// The data fields an annotation declares (`{ get: number }`, an interface, an alias of one).
    pub fn annotation_fields(&self, t: &TSType<'_>) -> Option<BTreeSet<String>> {
        match t {
            TSType::TSTypeLiteral(l) => self.literal_fields(&l.members),
            TSType::TSTypeReference(r) if r.type_arguments.is_none() => match &r.type_name {
                TSTypeName::IdentifierReference(id) => self.fields.get(id.name.as_str()).cloned(),
                _ => None,
            },
            _ => None,
        }
    }

    /// J103-U5: `literal_fields`, for `decl_ty`.
    pub fn literal_fields_of(&self, members: &[TSSignature<'_>]) -> Option<BTreeSet<String>> {
        self.literal_fields(members)
    }

    fn literal_fields(&self, members: &[TSSignature<'_>]) -> Option<BTreeSet<String>> {
        let mut fields = BTreeSet::new();
        for member in members {
            match member {
                TSSignature::TSPropertySignature(p) if !p.computed => {
                    let Some(name) = signature_key(&p.key) else {
                        continue;
                    };
                    let data = p
                        .type_annotation
                        .as_ref()
                        .is_some_and(|a| self.shallow_data(&a.type_annotation));
                    if data {
                        fields.insert(name);
                    }
                }
                TSSignature::TSPropertySignature(_) | TSSignature::TSMethodSignature(_) => {}
                // A callable object type (`{ (): void }`) is a function, not an object of fields.
                _ => return None,
            }
        }
        Some(fields)
    }

    /// `shallow_data` with the module's named types already read (for a local `{...}` literal).
    pub fn shallow_data(&self, t: &TSType<'_>) -> bool {
        match t {
            TSType::TSTypeReference(r) if r.type_arguments.is_none() => match &r.type_name {
                TSTypeName::IdentifierReference(id) => self.data.contains(id.name.as_str()),
                _ => false,
            },
            TSType::TSUnionType(u) => u.types.iter().all(|t| self.shallow_data(t)),
            TSType::TSTypeLiteral(l) => self.literal_fields(&l.members).is_some(),
            other => {
                let empty_a = BTreeMap::new();
                let empty_i = BTreeMap::new();
                Env {
                    aliases: &empty_a,
                    interfaces: &empty_i,
                }
                .is_data(other, 0)
            }
        }
    }
}

struct Env<'e, 'a> {
    aliases: &'e BTreeMap<String, &'e TSType<'a>>,
    interfaces: &'e BTreeMap<String, &'e TSInterfaceDeclaration<'a>>,
}

/// How deep a chain of aliases is followed before giving up (a cycle proves nothing).
const DEPTH: usize = 16;

impl Env<'_, '_> {
    /// The single fact every value of `t` has, if one does: `string` and string literal types
    /// give `str`, `number` and numeric literals `num`, `boolean` and its literals `bool`, any
    /// array or tuple type `list`; a union whose members all give one flag gives it.
    fn fact_of(&self, t: &TSType<'_>, depth: usize) -> Option<Fact> {
        if depth > DEPTH {
            return None;
        }
        match t {
            TSType::TSStringKeyword(_) => Some(Fact::str_()),
            TSType::TSNumberKeyword(_) => Some(Fact::num()),
            TSType::TSBooleanKeyword(_) => Some(Fact::bool_()),
            TSType::TSArrayType(_) | TSType::TSTupleType(_) => Some(Fact::list()),
            TSType::TSTypeOperatorType(o) if o.operator == TSTypeOperatorOperator::Readonly => {
                match &o.type_annotation {
                    TSType::TSArrayType(_) | TSType::TSTupleType(_) => Some(Fact::list()),
                    _ => None,
                }
            }
            TSType::TSLiteralType(l) => match &l.literal {
                TSLiteral::StringLiteral(_) | TSLiteral::TemplateLiteral(_) => Some(Fact::str_()),
                // A numeric literal type admits only that finite number; `-1` is a unary minus.
                TSLiteral::NumericLiteral(_) | TSLiteral::UnaryExpression(_) => Some(Fact::num()),
                TSLiteral::BooleanLiteral(_) => Some(Fact::bool_()),
                TSLiteral::BigIntLiteral(_) => None,
            },
            TSType::TSUnionType(u) => {
                let mut facts = u.types.iter().map(|t| self.fact_of(t, depth + 1));
                let first = facts.next()??;
                for fact in facts {
                    if fact? != first {
                        return None;
                    }
                }
                Some(first)
            }
            TSType::TSParenthesizedType(p) => self.fact_of(&p.type_annotation, depth + 1),
            TSType::TSTypeReference(r) => match &r.type_name {
                TSTypeName::IdentifierReference(id) => {
                    let name = id.name.as_str();
                    if matches!(name, "Array" | "ReadonlyArray") && r.type_arguments.is_some() {
                        return Some(Fact::list());
                    }
                    if r.type_arguments.is_some() {
                        return None;
                    }
                    self.aliases
                        .get(name)
                        .and_then(|t| self.fact_of(t, depth + 1))
                }
                _ => None,
            },
            _ => None,
        }
    }

    /// `t` never admits a function: reading a member of this type is reading data.
    fn is_data(&self, t: &TSType<'_>, depth: usize) -> bool {
        if depth > DEPTH {
            return false;
        }
        match t {
            TSType::TSStringKeyword(_)
            | TSType::TSNumberKeyword(_)
            | TSType::TSBooleanKeyword(_)
            | TSType::TSBigIntKeyword(_)
            | TSType::TSNullKeyword(_)
            | TSType::TSUndefinedKeyword(_)
            | TSType::TSLiteralType(_)
            | TSType::TSArrayType(_)
            | TSType::TSTupleType(_) => true,
            TSType::TSTypeOperatorType(o) => {
                o.operator == TSTypeOperatorOperator::Readonly
                    && self.is_data(&o.type_annotation, depth + 1)
            }
            TSType::TSParenthesizedType(p) => self.is_data(&p.type_annotation, depth + 1),
            TSType::TSUnionType(u) => u.types.iter().all(|t| self.is_data(t, depth + 1)),
            TSType::TSTypeLiteral(l) => self.signatures(&l.members, depth + 1).is_some(),
            TSType::TSTypeReference(r) => match &r.type_name {
                TSTypeName::IdentifierReference(id) => {
                    let name = id.name.as_str();
                    if r.type_arguments.is_some() {
                        // Containers whose values are objects, never callables.
                        return matches!(
                            name,
                            "Array"
                                | "ReadonlyArray"
                                | "Record"
                                | "Map"
                                | "Set"
                                | "ReadonlyMap"
                                | "ReadonlySet"
                        );
                    }
                    if let Some(t) = self.aliases.get(name) {
                        return self.is_data(t, depth + 1);
                    }
                    self.interfaces
                        .get(name)
                        .is_some_and(|i| self.signatures(&i.body.body, depth + 1).is_some())
                }
                _ => false,
            },
            _ => false,
        }
    }

    /// The data fields of an object type's members, or None when the type is callable.
    fn signatures(&self, members: &[TSSignature<'_>], depth: usize) -> Option<BTreeSet<String>> {
        let mut fields = BTreeSet::new();
        for member in members {
            match member {
                TSSignature::TSPropertySignature(p) if !p.computed => {
                    let Some(name) = signature_key(&p.key) else {
                        continue;
                    };
                    let data = p
                        .type_annotation
                        .as_ref()
                        .is_some_and(|a| self.is_data(&a.type_annotation, depth + 1));
                    if data {
                        fields.insert(name);
                    }
                }
                TSSignature::TSPropertySignature(_)
                | TSSignature::TSMethodSignature(_)
                | TSSignature::TSIndexSignature(_) => {}
                _ => return None,
            }
        }
        Some(fields)
    }

    fn fields_of(&self, t: &TSType<'_>, depth: usize) -> Option<BTreeSet<String>> {
        if depth > DEPTH {
            return None;
        }
        match t {
            TSType::TSTypeLiteral(l) => self.signatures(&l.members, depth + 1),
            TSType::TSTypeReference(r) if r.type_arguments.is_none() => match &r.type_name {
                TSTypeName::IdentifierReference(id) => {
                    let name = id.name.as_str();
                    if let Some(t) = self.aliases.get(name) {
                        return self.fields_of(t, depth + 1);
                    }
                    self.interfaces
                        .get(name)
                        .and_then(|i| self.signatures(&i.body.body, depth + 1))
                }
                _ => None,
            },
            _ => None,
        }
    }
}

fn signature_key(key: &PropertyKey<'_>) -> Option<String> {
    match key {
        PropertyKey::StaticIdentifier(id) => Some(id.name.to_string()),
        PropertyKey::StringLiteral(s) => s.value.as_str().map(str::to_string),
        _ => None,
    }
}

/// J103-C1: `t` is a `Promise` (or `PromiseLike`) type, or a union or parenthesis holding one:
/// the type of a value an async call answers before it is awaited. crabpot erases `await`, so such
/// a value never exists in the generated Python, and a binding of this type is refused.
pub fn is_promise(t: &TSType<'_>) -> bool {
    match t {
        TSType::TSTypeReference(r) => matches!(
            &r.type_name,
            TSTypeName::IdentifierReference(id) if matches!(id.name.as_str(), "Promise" | "PromiseLike")
        ),
        TSType::TSUnionType(u) => u.types.iter().any(is_promise),
        TSType::TSParenthesizedType(p) => is_promise(&p.type_annotation),
        _ => false,
    }
}

/// J103-C1: `t` is a function type answering a `Promise`, a name `promise_fn` says is an alias of
/// one, or a union or parenthesis holding one (`((s: string) => Promise<T>) | null`): a call of a
/// binding of this type is an async call.
pub fn returns_promise(t: &TSType<'_>, promise_fn: &dyn Fn(&str) -> bool) -> bool {
    match t {
        TSType::TSFunctionType(f) => is_promise(&f.return_type.type_annotation),
        // J103-CX: a generic alias with its arguments (`AF<number>`) too.
        TSType::TSTypeReference(r) => matches!(
            &r.type_name,
            TSTypeName::IdentifierReference(id) if promise_fn(id.name.as_str())
        ),
        TSType::TSUnionType(u) => u.types.iter().any(|t| returns_promise(t, promise_fn)),
        TSType::TSParenthesizedType(p) => returns_promise(&p.type_annotation, promise_fn),
        _ => false,
    }
}

/// J103-CX: the member names an object type written in `t`, at any depth, declares as answering
/// a `Promise` (a method signature returning one; a property of a `returns_promise` type): an
/// inline `{ start(): Promise<void> }` as much as an interface's members.
pub fn promise_members(
    t: &TSType<'_>,
    promise_fn: &dyn Fn(&str) -> bool,
    out: &mut BTreeSet<String>,
) {
    let mut each = |t: &TSType<'_>| promise_members(t, promise_fn, out);
    match t {
        TSType::TSTypeLiteral(l) => promise_signatures(&l.members, promise_fn, out),
        TSType::TSUnionType(u) => u.types.iter().for_each(each),
        TSType::TSIntersectionType(u) => u.types.iter().for_each(each),
        TSType::TSParenthesizedType(p) => each(&p.type_annotation),
        TSType::TSTypeOperatorType(o) => each(&o.type_annotation),
        TSType::TSArrayType(a) => each(&a.element_type),
        TSType::TSTupleType(u) => u
            .element_types
            .iter()
            .filter_map(TSTupleElement::as_ts_type)
            .for_each(each),
        TSType::TSTypeReference(r) => r
            .type_arguments
            .iter()
            .flat_map(|a| &a.params)
            .for_each(each),
        TSType::TSFunctionType(f) => {
            promise_params(&f.params, promise_fn, out);
            promise_members(&f.return_type.type_annotation, promise_fn, out);
        }
        _ => {}
    }
}

/// J103-CX: `promise_members` of an interface's or object type's members, and of their types.
pub fn promise_signatures(
    members: &[TSSignature<'_>],
    promise_fn: &dyn Fn(&str) -> bool,
    out: &mut BTreeSet<String>,
) {
    for m in members {
        match m {
            TSSignature::TSMethodSignature(s) => {
                let ret = s.return_type.as_ref().map(|r| &r.type_annotation);
                if ret.is_some_and(is_promise) {
                    out.extend(signature_key(&s.key));
                }
                promise_params(&s.params, promise_fn, out);
                ret.into_iter()
                    .for_each(|t| promise_members(t, promise_fn, out));
            }
            TSSignature::TSPropertySignature(s) => {
                if let Some(a) = &s.type_annotation {
                    if returns_promise(&a.type_annotation, promise_fn) {
                        out.extend(signature_key(&s.key));
                    }
                    promise_members(&a.type_annotation, promise_fn, out);
                }
            }
            _ => {}
        }
    }
}

/// J103-CX (review F6): the properties `members` types as a function answering a primitive
/// (`boolean`, `number`, `string`, `bigint`), alone or with `null` / `undefined`: TypeScript lets
/// no async callable, nor a method answering a `Promise`, stand there (`() => void` or
/// `() => unknown` would).
fn sync_props(members: &[TSSignature<'_>]) -> BTreeSet<String> {
    fn sync_fn(t: &TSType<'_>) -> bool {
        match t {
            TSType::TSFunctionType(f) => matches!(
                f.return_type.type_annotation,
                TSType::TSBooleanKeyword(_)
                    | TSType::TSNumberKeyword(_)
                    | TSType::TSStringKeyword(_)
                    | TSType::TSBigIntKeyword(_)
            ),
            TSType::TSParenthesizedType(p) => sync_fn(&p.type_annotation),
            TSType::TSUnionType(u) => {
                u.types.iter().any(sync_fn)
                    && u.types.iter().all(|t| {
                        sync_fn(t)
                            || matches!(t, TSType::TSNullKeyword(_) | TSType::TSUndefinedKeyword(_))
                    })
            }
            _ => false,
        }
    }
    let typed = |p: &TSPropertySignature<'_>| {
        p.type_annotation
            .as_ref()
            .is_some_and(|a| sync_fn(&a.type_annotation))
    };
    members
        .iter()
        .filter_map(|m| match m {
            TSSignature::TSPropertySignature(p) if typed(p) => signature_key(&p.key),
            _ => None,
        })
        .collect()
}

/// J103-CX: `promise_members` of each parameter's annotation.
pub fn promise_params(
    params: &FormalParameters<'_>,
    promise_fn: &dyn Fn(&str) -> bool,
    out: &mut BTreeSet<String>,
) {
    for p in &params.items {
        if let Some(a) = &p.type_annotation {
            promise_members(&a.type_annotation, promise_fn, out);
        }
    }
}

/// The Python test a guard uses to admit a value with `fact` (one flag, from an annotation).
pub fn guard_test(fact: &Fact, name: &str) -> String {
    if fact.str_ {
        format!("type({name}) is str")
    } else if fact.num {
        format!("_js_is_double({name})")
    } else if fact.bool_ {
        format!("type({name}) is bool")
    } else {
        format!("type({name}) is list")
    }
}

/// Control can reach the end of `stmts` (so a function falls off it and returns `undefined`): it
/// does unless the last statement exits or is a `for (;;)` / `while (true)` no `break` leaves.
pub fn completes(stmts: &[Statement<'_>]) -> bool {
    match stmts.last() {
        None => true,
        Some(last) => !(crate::lower::exits_pub(last) || endless(last)),
    }
}

fn endless(s: &Statement<'_>) -> bool {
    let body = match s {
        Statement::ForStatement(f)
            if f.init.is_none() && f.test.is_none() && f.update.is_none() =>
        {
            &f.body
        }
        Statement::WhileStatement(w) if matches!(&w.test, Expression::BooleanLiteral(b) if b.value) => {
            &w.body
        }
        Statement::BlockStatement(b) => {
            return b.body.last().is_some_and(endless);
        }
        _ => return false,
    };
    !breaks_out(body) && !labelled_break(body)
}

/// J105-CF1: a `break L` anywhere in `s` (nested loops and switches included, function bodies
/// not): it may leave the loop `s` is the body of.
fn labelled_break(s: &Statement<'_>) -> bool {
    let any = |stmts: &[Statement<'_>]| stmts.iter().any(labelled_break);
    match s {
        Statement::BreakStatement(b) => b.label.is_some(),
        Statement::BlockStatement(b) => any(&b.body),
        Statement::IfStatement(i) => {
            labelled_break(&i.consequent) || i.alternate.as_ref().is_some_and(labelled_break)
        }
        Statement::LabeledStatement(l) => labelled_break(&l.body),
        Statement::TryStatement(t) => {
            any(&t.block.body)
                || t.handler.as_ref().is_some_and(|h| any(&h.body.body))
                || t.finalizer.as_ref().is_some_and(|f| any(&f.body))
        }
        Statement::WhileStatement(w) => labelled_break(&w.body),
        Statement::DoWhileStatement(w) => labelled_break(&w.body),
        Statement::ForStatement(f) => labelled_break(&f.body),
        Statement::ForOfStatement(f) => labelled_break(&f.body),
        Statement::ForInStatement(f) => labelled_break(&f.body),
        Statement::SwitchStatement(sw) => sw.cases.iter().any(|case| any(&case.consequent)),
        _ => false,
    }
}

/// A `break` in `s` that leaves the loop `s` is the body of (not one inside a nested loop, nor
/// the trailing `break` of a `switch` case, which leaves the switch).
fn breaks_out(s: &Statement<'_>) -> bool {
    match s {
        Statement::BreakStatement(_) => true,
        Statement::BlockStatement(b) => b.body.iter().any(breaks_out),
        Statement::IfStatement(i) => {
            breaks_out(&i.consequent) || i.alternate.as_ref().is_some_and(breaks_out)
        }
        Statement::LabeledStatement(_) => true,
        // J87-3.
        Statement::TryStatement(t) => {
            t.block.body.iter().any(breaks_out)
                || t.handler
                    .as_ref()
                    .is_some_and(|h| h.body.body.iter().any(breaks_out))
        }
        Statement::SwitchStatement(sw) => sw.cases.iter().any(|case| {
            let body = match case.consequent.last() {
                Some(Statement::BreakStatement(b)) if b.label.is_none() => {
                    &case.consequent[..case.consequent.len() - 1]
                }
                _ => &case.consequent[..],
            };
            body.iter().any(breaks_out)
        }),
        _ => false,
    }
}

// ------------------------------------------------------------- J103-U5: declared types

/// J103-U5: what a binding's DECLARED TypeScript type says, as far as the read-as-value and the
/// async-member checks use it (never a fact of the Python value: `lower.rs` only lifts a
/// compile-time refusal with it, and the read it allows is `_js_get`, which still refuses at run
/// time a method of the value's actual JS type).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DeclTy {
    /// The members every non-nullish member of the type declares as data (J87's sense; for a
    /// class, its data fields).
    pub fields: Option<BTreeSet<String>>,
    /// Every non-nullish member is a string-keyed record (`Record<string, T>`, an object type of
    /// string index signatures only, an alias or interface of one).
    pub record: bool,
    /// Every non-nullish member is a class (compiled or adapter), by key (`<module>#<Class>`).
    pub classes: Option<BTreeSet<String>>,
    /// A tuple type: each element's declared type.
    pub tuple: Option<Vec<DeclTy>>,
    /// J105-PT4: every non-nullish member is `Uint8Array` or `Buffer`, a claim a counted loop checks once before it
    /// reads the bytes themselves (`loops.rs`, `int_loop`).
    pub bytes: bool,
    /// J105-PT91: every non-nullish member is `RegExpExecArray` or `RegExpMatchArray`: which test a read of an
    /// index, `index` or `input` in a loop asks first (`members.rs`), never a proof.
    pub match_array: bool,
}

impl DeclTy {
    /// Nothing is declared (no proof).
    pub fn is_empty(&self) -> bool {
        self.fields.is_none()
            && !self.record
            && self.classes.is_none()
            && self.tuple.is_none()
            && !self.bytes
            && !self.match_array
    }

    /// The type of a value that is either `a` or `b`: what both prove.
    pub fn either(a: &DeclTy, b: &DeclTy) -> DeclTy {
        DeclTy {
            fields: match (&a.fields, &b.fields) {
                (Some(x), Some(y)) => Some(x.intersection(y).cloned().collect()),
                _ => None,
            },
            record: a.record && b.record,
            classes: match (&a.classes, &b.classes) {
                (Some(x), Some(y)) => Some(x.union(y).cloned().collect()),
                _ => None,
            },
            tuple: None,
            bytes: a.bytes && b.bytes,
            match_array: a.match_array && b.match_array,
        }
    }
}

/// J103-U5: a class as the read and async checks see it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ClassInfo {
    /// The class's own data fields (a property whose annotation is data or a known class, or
    /// whose initializer is a literal), never one a method or accessor of it shares.
    pub fields: BTreeSet<String>,
    /// Own methods that are sync: neither `async` nor annotated as answering a `Promise`.
    pub sync_methods: BTreeSet<String>,
    /// Own methods that are `async` or annotated as answering a `Promise` (or `PromiseLike`).
    pub async_methods: BTreeSet<String>,
    /// TypeScript types it nominally: it declares a `private` / `protected` / `#` member, so only
    /// its own instances and its subclasses' are of its type (no structural stand-in).
    pub nominal: bool,
    /// The name it `extends`, if any.
    pub base: Option<String>,
    /// J103-UM4: own methods declared `private` or `protected` (only the class calls them).
    pub private_methods: BTreeSet<String>,
    /// Fields typed by a bare type name that may be a class (`lib.rs` resolves them: a field
    /// holding a class instance is data).
    pub ref_fields: BTreeMap<String, String>,
    /// J105-CM1 (C05): the names its own code assigns through `this.<name> = ...` (any
    /// assignment operator, `++` / `--` too), read from its source text (`assigned_this_members`).
    /// Their type facts are unknown: nothing types them.
    pub assigned: BTreeSet<String>,
    /// J105-CM1: every name its instances answer from the class itself (methods, getters,
    /// setters, declared fields), so a subclass sees what its base declares.
    pub declared: BTreeSet<String>,
    /// J105-FM3 (FM1 spec 3.6): per own sync method with plain parameters, the property of
    /// `this` its body reads before anything else it evaluates (`return this.x ...`): called with
    /// a nullish `this`, it throws V8's read error for that property and nothing else.
    pub this_first: BTreeMap<String, String>,
    /// J105-FM3: own sync methods whose text names no `this` or `super` (any `this` is ignored).
    pub this_free: BTreeSet<String>,
    /// J105-FM3 (FM1 spec 5.2): each own sync method's JS `length`.
    pub lengths: BTreeMap<String, u32>,
    /// J105-SYX (B3): its public instance fields (a `declare` one excepted: it defines nothing)
    /// and its public getter / setter names, for a field / accessor clash along a chain.
    pub field_names: BTreeSet<String>,
    pub accessor_names: BTreeSet<String>,
    /// J105-SY2: its public getter names (`super.x` of one is Python's `super(C, self).x`).
    pub getter_names: BTreeSet<String>,
    /// J105-LMF6: its public static members, and whether each is a method.
    pub statics: BTreeMap<String, bool>,
    /// J105-PF1: its static methods, not async and no generator, that read no `this`: the methods each calls
    /// as `super.m(...)`, its only use of `super`.
    pub static_free: BTreeMap<String, BTreeSet<String>>,
    /// J105-LMF6b: the fields (`true`: a static one) whose declaration says they hold no function.
    pub uncalled: BTreeSet<(bool, String)>,
}

/// The names `text` calls as `super.m(...)`; `None` where it uses `super` in another way.
fn super_calls(text: &str) -> Option<BTreeSet<String>> {
    let word = |c: char| c.is_alphanumeric() || c == '_' || c == '$';
    let mut names = BTreeSet::new();
    for (at, found) in text.match_indices("super") {
        let rest = &text[at + found.len()..];
        if text[..at].ends_with(word) || rest.starts_with(word) {
            continue;
        }
        let (name, call) = rest.strip_prefix('.')?.split_once('(')?;
        if name.is_empty() || !name.chars().all(word) || call.is_empty() {
            return None;
        }
        names.insert(name.to_string());
    }
    Some(names)
}

/// J105-FM3: whether `text` holds `word` as a whole identifier (in a string or comment too).
fn has_word(text: &str, word: &str) -> bool {
    let b = text.as_bytes();
    let ident = |c: u8| c.is_ascii_alphanumeric() || c == b'_' || c == b'$' || c >= 0x80;
    text.match_indices(word).any(|(at, _)| {
        (at == 0 || !ident(b[at - 1])) && b.get(at + word.len()).is_none_or(|&c| !ident(c))
    })
}

/// J105-FM3 (FM1 spec 3.6): the property of `this` a method's first statement reads before it
/// evaluates anything else, if it does.
fn first_this_read(f: &Function<'_>) -> Option<String> {
    let plain = f.params.rest.is_none()
        && f.params.items.iter().all(|p| {
            p.initializer.is_none() && matches!(p.pattern, BindingPattern::BindingIdentifier(_))
        });
    if !plain {
        return None;
    }
    let first = f.body.as_ref()?.statements.first()?;
    let e = match first {
        Statement::ExpressionStatement(x) => &x.expression,
        Statement::ReturnStatement(r) => r.argument.as_ref()?,
        Statement::IfStatement(i) => &i.test,
        Statement::VariableDeclaration(v) => v.declarations.first()?.init.as_ref()?,
        _ => return None,
    };
    leftmost_this_read(e)
}

fn leftmost_this_read(e: &Expression<'_>) -> Option<String> {
    match e {
        Expression::ParenthesizedExpression(p) => leftmost_this_read(&p.expression),
        Expression::TSAsExpression(x) => leftmost_this_read(&x.expression),
        Expression::TSNonNullExpression(x) => leftmost_this_read(&x.expression),
        Expression::StaticMemberExpression(m) if !m.optional => match &m.object {
            Expression::ThisExpression(_) => Some(m.property.name.to_string()),
            object => leftmost_this_read(object),
        },
        Expression::ComputedMemberExpression(m) if !m.optional => {
            if matches!(m.object, Expression::ThisExpression(_)) {
                return None;
            }
            leftmost_this_read(&m.object)
        }
        Expression::CallExpression(c) if !c.optional => leftmost_this_read(&c.callee),
        Expression::BinaryExpression(b) => leftmost_this_read(&b.left),
        Expression::LogicalExpression(l) => leftmost_this_read(&l.left),
        Expression::ConditionalExpression(c) => leftmost_this_read(&c.test),
        Expression::UnaryExpression(u) => leftmost_this_read(&u.argument),
        Expression::TemplateLiteral(t) => leftmost_this_read(t.expressions.first()?),
        _ => None,
    }
}

/// J105-CM1 (C05): the member names `text` (a class's source) assigns through `this.<name>`
/// with an assignment operator (`=`, `+=`, `??=`, ...) or `++` / `--`. Comments and quoted
/// strings are skipped. The scan may over-approximate (a `this.x = 1` in a template literal or
/// a nested class): such a name reads `undefined` until assigned, which is what JS reads for a
/// property never assigned, so it changes no answer. It may under-approximate (a destructuring
/// target): a read of such a name stays refused.
pub fn assigned_this_members(text: &str) -> BTreeSet<String> {
    let b = text.as_bytes();
    let ident = |c: u8| c.is_ascii_alphanumeric() || c == b'_' || c == b'$' || c >= 0x80;
    let skip_ws = |mut i: usize| {
        while i < b.len() && b[i].is_ascii_whitespace() {
            i += 1;
        }
        i
    };
    let mut out = BTreeSet::new();
    let mut i = 0;
    while i < b.len() {
        let c = b[i];
        if c == b'/' && b.get(i + 1) == Some(&b'/') {
            while i < b.len() && b[i] != b'\n' {
                i += 1;
            }
            continue;
        }
        if c == b'/' && b.get(i + 1) == Some(&b'*') {
            i += 2;
            while i + 1 < b.len() && !(b[i] == b'*' && b[i + 1] == b'/') {
                i += 1;
            }
            i += 2;
            continue;
        }
        if c == b'\'' || c == b'"' {
            i += 1;
            while i < b.len() && b[i] != c && b[i] != b'\n' {
                i += if b[i] == b'\\' { 2 } else { 1 };
            }
            i += 1;
            continue;
        }
        let word = b[i..].starts_with(b"this")
            && (i == 0 || !(ident(b[i - 1]) || b[i - 1] == b'.'))
            && !b.get(i + 4).is_some_and(|&n| ident(n));
        if !word {
            i += 1;
            continue;
        }
        let before = i;
        i += 4;
        let dot = skip_ws(i);
        if b.get(dot) != Some(&b'.') {
            continue;
        }
        let start = skip_ws(dot + 1);
        let mut end = start;
        while end < b.len() && ident(b[end]) {
            end += 1;
        }
        if end == start {
            continue;
        }
        let name = &text[start..end];
        let rest = &b[skip_ws(end)..];
        let prefix = before >= 2 && matches!(&b[before - 2..before], b"++" | b"--");
        let assigns = prefix
            || rest.starts_with(b"++")
            || rest.starts_with(b"--")
            || (rest.first() == Some(&b'=') && !matches!(rest.get(1), Some(b'=') | Some(b'>')))
            || [
                &b"+="[..],
                b"-=",
                b"*=",
                b"/=",
                b"%=",
                b"**=",
                b"<<=",
                b">>=",
                b">>>=",
                b"&=",
                b"|=",
                b"^=",
                b"&&=",
                b"||=",
                b"??=",
            ]
            .iter()
            .any(|op| rest.starts_with(op));
        if assigns {
            out.insert(name.to_string());
        }
        i = end;
    }
    out
}

/// J103-U5: the top-level classes of `program` (exported or not), by name.
pub fn class_infos(program: &Program<'_>, decls: &TypeDecls) -> BTreeMap<String, ClassInfo> {
    let mut out = BTreeMap::new();
    for stmt in &program.body {
        let decl = match stmt {
            Statement::ExportDeclaration(e) => Some(&e.declaration),
            _ => stmt.as_declaration(),
        };
        let Some(Declaration::ClassDeclaration(c)) = decl else {
            continue;
        };
        let Some(id) = &c.id else { continue };
        let mut info = ClassInfo {
            base: match &c.heritage {
                Some(h) => match &h.expression {
                    Expression::Identifier(b) => Some(b.name.to_string()),
                    _ => Some(String::new()),
                },
                None => None,
            },
            ..ClassInfo::default()
        };
        let mut callable: BTreeSet<String> = BTreeSet::new();
        let mut candidates: BTreeSet<String> = BTreeSet::new();
        for element in &c.body.body {
            match element {
                ClassElement::MethodDefinition(m) => {
                    if m.accessibility
                        .is_some_and(|a| a != TSAccessibility::Public)
                        || matches!(m.key, PropertyKey::PrivateIdentifier(_))
                    {
                        info.nominal = true;
                    }
                    if m.r#static {
                        if let Some(name) = signature_key(&m.key) {
                            let text = m.value.span.source_text(program.source_text);
                            info.static_free.remove(&name);
                            if m.kind == MethodDefinitionKind::Method
                                && !m.value.r#async
                                && !m.value.generator
                                && !has_word(text, "this")
                                && let Some(supers) = super_calls(text)
                            {
                                info.static_free.insert(name.clone(), supers);
                            }
                            info.statics
                                .insert(name, m.kind == MethodDefinitionKind::Method);
                        }
                        continue;
                    }
                    let Some(name) = signature_key(&m.key) else {
                        continue;
                    };
                    callable.insert(name.clone());
                    if matches!(
                        m.kind,
                        MethodDefinitionKind::Get | MethodDefinitionKind::Set
                    ) {
                        info.accessor_names.insert(name.clone());
                    }
                    if m.kind == MethodDefinitionKind::Get {
                        info.getter_names.insert(name.clone());
                    }
                    if m.kind != MethodDefinitionKind::Method {
                        continue;
                    }
                    if m.accessibility
                        .is_some_and(|a| a != TSAccessibility::Public)
                    {
                        info.private_methods.insert(name.clone());
                    }
                    let promise = m.value.r#async
                        || m.value
                            .return_type
                            .as_ref()
                            .is_some_and(|r| is_promise(&r.type_annotation));
                    if promise {
                        info.async_methods.insert(name);
                    } else {
                        if let Some(first) = first_this_read(&m.value) {
                            info.this_first.insert(name.clone(), first);
                        }
                        let text = m.value.span.source_text(program.source_text);
                        if !has_word(text, "this") && !has_word(text, "super") {
                            info.this_free.insert(name.clone());
                        }
                        let length = m
                            .value
                            .params
                            .items
                            .iter()
                            .take_while(|p| p.initializer.is_none())
                            .count();
                        info.lengths.insert(name.clone(), length as u32);
                        info.sync_methods.insert(name);
                    }
                }
                ClassElement::PropertyDefinition(p) => {
                    if p.accessibility
                        .is_some_and(|a| a != TSAccessibility::Public)
                        || matches!(p.key, PropertyKey::PrivateIdentifier(_))
                    {
                        info.nominal = true;
                    }
                    let data = match (&p.type_annotation, &p.value) {
                        (Some(a), _) => decls.shallow_data(&a.type_annotation),
                        (None, Some(v)) => matches!(
                            v,
                            Expression::StringLiteral(_)
                                | Expression::NumericLiteral(_)
                                | Expression::BooleanLiteral(_)
                                | Expression::NullLiteral(_)
                                | Expression::TemplateLiteral(_)
                                | Expression::ArrayExpression(_)
                                | Expression::ObjectExpression(_)
                        ),
                        (None, None) => false,
                    };
                    let made = p.type_annotation.is_none()
                        && matches!(p.value, Some(Expression::NewExpression(_)));
                    if (data || made)
                        && let Some(name) = signature_key(&p.key)
                    {
                        info.uncalled.insert((p.r#static, name));
                    }
                    if p.r#static {
                        if let Some(name) = signature_key(&p.key) {
                            info.statics.insert(name, false);
                        }
                        continue;
                    }
                    let Some(name) = signature_key(&p.key) else {
                        continue;
                    };
                    if !p.declare {
                        info.field_names.insert(name.clone());
                    }
                    // A field typed by a bare name that is no data type of this module may name
                    // a class: `lib.rs` keeps it when the name resolves to one (`ref_fields`).
                    if let Some(a) = &p.type_annotation
                        && !decls.shallow_data(&a.type_annotation)
                        && let TSType::TSTypeReference(r) = &a.type_annotation
                        && r.type_arguments.is_none()
                        && let TSTypeName::IdentifierReference(t) = &r.type_name
                    {
                        info.ref_fields.insert(name.clone(), t.name.to_string());
                    }
                    if data {
                        candidates.insert(name);
                    } else if !info.ref_fields.contains_key(&name) {
                        callable.insert(name);
                    }
                }
                ClassElement::AccessorProperty(_) | ClassElement::TSIndexSignature(_) => {}
                ClassElement::StaticBlock(_) => {}
            }
        }
        // J105-PT1: a constructor's parameter properties (`private readonly data: Buffer`) are fields.
        for element in &c.body.body {
            let ClassElement::MethodDefinition(m) = element else {
                continue;
            };
            if m.kind != MethodDefinitionKind::Constructor || m.value.body.is_none() {
                continue;
            }
            for p in &m.value.params.items {
                let BindingPattern::BindingIdentifier(id) = &p.pattern else {
                    continue;
                };
                if p.accessibility.is_none() && !p.readonly && !p.r#override {
                    continue;
                }
                if p.accessibility
                    .is_some_and(|a| a != TSAccessibility::Public)
                {
                    info.nominal = true;
                }
                let name = id.name.to_string();
                info.field_names.insert(name.clone());
                let data = p
                    .type_annotation
                    .as_ref()
                    .is_some_and(|a| decls.shallow_data(&a.type_annotation));
                if data {
                    info.uncalled.insert((false, name.clone()));
                    candidates.insert(name);
                } else if let Some(a) = &p.type_annotation
                    && let TSType::TSTypeReference(r) = &a.type_annotation
                    && r.type_arguments.is_none()
                    && let TSTypeName::IdentifierReference(t) = &r.type_name
                {
                    info.ref_fields.insert(name, t.name.to_string());
                } else {
                    callable.insert(name);
                }
            }
        }
        info.fields = candidates.difference(&callable).cloned().collect();
        info.ref_fields.retain(|name, _| !callable.contains(name));
        info.declared = callable.union(&candidates).cloned().collect();
        info.assigned = assigned_this_members(c.span.source_text(program.source_text));
        out.insert(id.name.to_string(), info);
    }
    out
}

/// `Record<string, T>` (also `Readonly<Record<string, T>>`), or an object type literal whose
/// members are all string index signatures.
pub fn is_record_type(t: &TSType<'_>) -> bool {
    match t {
        TSType::TSParenthesizedType(p) => is_record_type(&p.type_annotation),
        TSType::TSTypeReference(r) => match (&r.type_name, &r.type_arguments) {
            (TSTypeName::IdentifierReference(id), Some(args)) if id.name == "Record" => {
                matches!(args.params.first(), Some(TSType::TSStringKeyword(_)))
            }
            (TSTypeName::IdentifierReference(id), Some(args)) if id.name == "Readonly" => {
                args.params.len() == 1 && is_record_type(&args.params[0])
            }
            _ => false,
        },
        TSType::TSTypeLiteral(l) => is_record_members(&l.members),
        _ => false,
    }
}

fn is_record_members(members: &[TSSignature<'_>]) -> bool {
    !members.is_empty()
        && members.iter().all(|m| match m {
            TSSignature::TSIndexSignature(i) => matches!(
                i.parameter.type_annotation.type_annotation,
                TSType::TSStringKeyword(_)
            ),
            _ => false,
        })
}

/// J103-U5: the declared type `t` is, in a module whose class names resolve through `classes`
/// (local name -> key) to `infos`, and whose interfaces and aliases are `decls`.
pub fn decl_ty(
    t: &TSType<'_>,
    decls: &TypeDecls,
    classes: &BTreeMap<String, String>,
    infos: &BTreeMap<String, ClassInfo>,
) -> DeclTy {
    match t {
        TSType::TSParenthesizedType(p) => decl_ty(&p.type_annotation, decls, classes, infos),
        TSType::TSUnionType(u) => {
            let mut members = u
                .types
                .iter()
                .filter(|t| !matches!(t, TSType::TSNullKeyword(_) | TSType::TSUndefinedKeyword(_)));
            let Some(first) = members.next() else {
                return DeclTy::default();
            };
            let mut out = decl_ty(first, decls, classes, infos);
            for t in members {
                out = DeclTy::either(&out, &decl_ty(t, decls, classes, infos));
            }
            out
        }
        TSType::TSTupleType(tuple) => {
            let mut elements = Vec::new();
            for e in &tuple.element_types {
                match e.as_ts_type() {
                    Some(t) => elements.push(decl_ty(t, decls, classes, infos)),
                    None => return DeclTy::default(),
                }
            }
            DeclTy {
                tuple: Some(elements),
                ..DeclTy::default()
            }
        }
        TSType::TSTypeLiteral(l) => DeclTy {
            fields: decls.literal_fields_of(&l.members),
            record: is_record_members(&l.members),
            ..DeclTy::default()
        },
        TSType::TSTypeReference(r) => {
            if is_record_type(t) {
                return DeclTy {
                    record: true,
                    ..DeclTy::default()
                };
            }
            let TSTypeName::IdentifierReference(id) = &r.type_name else {
                return DeclTy::default();
            };
            let name = id.name.as_str();
            // `Uint8Array<ArrayBuffer>` too.
            let bytes = matches!(name, "Uint8Array" | "Buffer") && !classes.contains_key(name);
            if r.type_arguments.is_some() {
                return DeclTy {
                    bytes,
                    ..DeclTy::default()
                };
            }
            if let Some(key) = classes.get(name) {
                return DeclTy {
                    fields: Some(infos.get(key).map(|i| i.fields.clone()).unwrap_or_default()),
                    classes: Some(BTreeSet::from([key.clone()])),
                    ..DeclTy::default()
                };
            }
            DeclTy {
                fields: decls.fields.get(name).cloned(),
                record: decls.records.contains(name),
                bytes,
                match_array: matches!(name, "RegExpExecArray" | "RegExpMatchArray"),
                ..DeclTy::default()
            }
        }
        _ => DeclTy::default(),
    }
}
