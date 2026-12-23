//! TypeScript AST (oxc) to Python source, for the subset `SUBSET.md` lists.
//!
//! Every construct outside the subset is refused with a span and a construct name; lowering keeps
//! going after a refusal so one run reports every offence, and the caller writes nothing when any
//! refusal was recorded.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

use oxc_allocator::Allocator;
use oxc_ast::ast::*;
use oxc_parser::Parser;
use oxc_span::{GetSpan, SourceType, Span};

use crate::adapters::{AdapterKind, AdapterTable, Contract};
use crate::dictionary::{self, Returns};
use crate::pyfmt::{
    is_py_builtin, is_py_keyword, py_key, py_name, py_number, py_str, py_str_utf16,
};
use crate::types::{self, Assume, ClassInfo, DeclTy, Fact, Key, MODULE, Observed, TypeDecls};

// J105-GE1: the dictionary call sites (choosing and writing a row).
pub(crate) mod cjs_names;
pub(crate) mod kwattr;
mod local_class;
use local_class::local_class_binding;
// J105-G1B (row 3): an array literal with a hole.
mod array_holes;
// J105-G1B (row 1): `Array.prototype`'s methods read as values.
mod builtin_values;
// J105-G1B (row 2): whose `arguments` a read is, from a function's tokens.
mod assign;
mod control;
mod destructure;
mod facts;
mod fn_arguments;
mod globals;
mod inline;
mod literals;
mod loops;
mod members;
mod operators;
mod patterns;
mod reflect;
mod reflect_values;
mod regex;
mod rows;
mod temps;
mod text;
use assign::*;
use control::*;
use facts::*;
use globals::*;
use inline::*;
use literals::*;
use loops::*;
use members::*;
use operators::*;
pub use regex::translate_regex;
pub(crate) use regex::{ascii_pattern, group_depth, has_bad_control_escape};
use text::*;

use temps::{Place, combine, compound_op, is_logical, place, simple_place};

/// One refusal: where, and what construct.
pub struct Refusal {
    pub span: Span,
    pub construct: String,
}

// Python precedence levels, low to high. A child printed below the level its slot needs is
// parenthesised.
const LAMBDA: u8 = 1;
const TERNARY: u8 = 2;
const OR: u8 = 3;
const AND: u8 = 4;
const NOT: u8 = 5;
const CMP: u8 = 6;
const ADD: u8 = 11;
const MUL: u8 = 12;
const UNARY: u8 = 13;
const ATOM: u8 = 16;

/// ADLC B3 (#27), R2.13: what a destructuring pattern unpacks: a declaration's initializer, or a
/// parameter's positional temporary (`true`: an object pattern parameter comes before it).
#[derive(Clone, Copy)]
enum PatternSource<'a, 'b> {
    Init(Option<&'a Expression<'b>>),
    Param(&'a str, bool),
    /// J105-MA2 (C09): a for-of item's temporary (V8 words its `null` / `undefined` as `.for`).
    ForOf(&'a str),
    /// J105-SC1: the temporary holding what an enclosing pattern's element or property read, for
    /// a nested pattern, and how V8 words a value there that does not iterate (`Nest`).
    Nested(&'a str, Nest<'a>),
}

/// J105-SCX (SCR B3, m1, m3): how V8 words the value of a nested array pattern that does not
/// iterate (and of an empty nested object pattern that is `null` / `undefined`).
#[derive(Clone, Copy)]
enum Nest<'a> {
    /// In an array pattern, or after a default: by the value's kind (`_js_destructure`).
    Kind,
    /// Directly in a declaration's object pattern whose initializer V8 prints as this text
    /// (`v8_render`): `Cannot destructure property 'Symbol(Symbol.iterator)' of 'src' ...`,
    /// `src is not iterable ...`.
    Src(&'a str),
    /// Directly in an object pattern parameter: `null` / `undefined` worded by its kind.
    Param,
    /// Deeper in object patterns: by the value's kind; `null` / `undefined` a run-time refusal.
    Deep,
    /// Where V8 prints a source the subset does not render: a run-time refusal.
    Unknown,
    /// J105-SCX (SCR m6): a `for-of` declaration head's array pattern: V8 words any value that
    /// does not iterate `.for is not iterable`.
    ForOf,
}

impl Nest<'_> {
    /// The arguments `_js_destructure_nested` / `_js_destructure_open` take for it.
    fn args(self) -> String {
        match self {
            Nest::Kind => String::new(),
            Nest::Src(text) => format!(", text={}", py_str(text)),
            Nest::Param => ", how=\"param\"".to_string(),
            Nest::Deep => ", how=\"deep\"".to_string(),
            Nest::Unknown => ", how=None".to_string(),
            Nest::ForOf => ", how=\"forof\"".to_string(),
        }
    }
}

/// A lowered expression and what is statically known about its value.
#[derive(Clone, Default)]
struct Py {
    code: String,
    prec: u8,
    /// Always a Python `bool`, so it can stand in a condition without `_js_truthy`.
    is_bool: bool,
    /// Always a number that is not a bool, so `===` against a number literal may be `==`.
    is_num: bool,
    /// Always a `str`.
    is_str: bool,
    /// J89-3: always a Python `float` (`types::Fact::f64`); set only with `is_num` and `is_double`.
    is_f64: bool,
    /// A value a JS double holds exactly (or not a number at all), so `_js_num` would return it
    /// unchanged: a literal, a length, the result of an arithmetic lowering.
    is_double: bool,
    /// Evaluating it has no side effect, so `||`, `&&`, `??` may evaluate it eagerly.
    pure: bool,
    /// J86: a string whose first UTF-16 unit is known not to be a trail surrogate (or that is
    /// empty), so nothing concatenated before it can complete a surrogate pair.
    safe_start: bool,
    /// J86: a string whose last unit is known not to be a lead surrogate (or that is empty).
    safe_end: bool,
    /// J87: always a Python `list` (a JS array).
    is_list: bool,
    /// J91-1 (#341): always a `_JsMap` itself (`types::Fact::map`).
    is_map: bool,
    /// J91-1: always a safe int (`types::Fact::int_`); set only with `is_num` and `is_double`.
    is_int: bool,
    /// J91-1: always an index (`types::Fact::idx`); set only with `is_int`.
    is_idx: bool,
    /// J91-3: a list, Map or Set nothing else can reach (`types::Fact::own`).
    own: bool,
    /// J87: a fresh array of exactly these element facts (`types::Fact::tuple`).
    tuple: Option<Vec<Fact>>,
    /// J87: what every element is (a frozen module array only, `types::Fact::elem`).
    elem: Option<Box<Fact>>,
    /// J87: passed through from a key no round has assigned yet (`types::Fact::top`).
    top: bool,
    /// J87: nullability (`types::Fact::{match_, nn, no_null, no_undef, is_null, is_undef}`).
    is_match: bool,
    nn: Option<Box<Fact>>,
    no_null: bool,
    no_undef: bool,
    is_null: bool,
    is_undef: bool,
    /// J103-U2: always a `_JsBigInt` itself (`types::Fact::big`); set only with `is_bigint`.
    is_big: bool,
    /// J103-U2: always a `_JsBigInt` or a subclass of it (`types::Fact::bigint`).
    is_bigint: bool,
    /// J103-U3: always a `dict` itself (`types::Fact::dict_`).
    is_dict: bool,
    /// J103-U3: a number `Number.isFinite` is true of (`types::Fact::finite`).
    is_finite: bool,
    /// J103-U3: a hoisted callback (`hoisted_arrow`): what every call of it returns (the meet of
    /// its `return`s, `undefined` when it can run off its end). Read only by the call it is an
    /// argument of (`.map`); never part of the value's own fact.
    returns: Option<Box<Fact>>,
    /// J105-FX3: `_js_add(l, r)` neither operand of which is proven anything but a number (or
    /// nothing): its float+float fast path answers the native sum, which may be integral (`1.0`
    /// where the number model spells `1`). Never part of the value's own fact.
    raw_add: bool,
    /// J105-TF2: never a float `_js_double_out` would change (`types::Fact::canon`): the answer of
    /// a helper of the number model, or a wrap. `exact` adds what the other flags and a literal
    /// prove.
    canon: bool,
}

impl Py {
    fn new(code: impl Into<String>, prec: u8) -> Self {
        Py {
            code: code.into(),
            prec,
            ..Py::default()
        }
    }
    fn atom(code: impl Into<String>) -> Self {
        Py::new(code, ATOM)
    }
    fn boolean(code: impl Into<String>, prec: u8) -> Self {
        Py {
            is_bool: true,
            ..Py::new(code, prec)
        }
    }
    /// J87: what is proven about this value.
    fn fact(&self) -> Fact {
        if self.top {
            return Fact::top();
        }
        Fact {
            str_: self.is_str,
            num: self.is_num && self.is_double,
            f64: self.is_f64 && self.is_num && self.is_double,
            bool_: self.is_bool,
            list: self.is_list,
            map: self.is_map,
            int_: self.is_int && self.is_num && self.is_double,
            idx: self.is_idx && self.is_int && self.is_num && self.is_double,
            match_: self.is_match,
            tuple: self.tuple.clone(),
            elem: self.elem.clone(),
            own: self.own,
            top: false,
            nn: self.nn.clone(),
            no_null: self.no_null,
            no_undef: self.no_undef,
            is_null: self.is_null,
            is_undef: self.is_undef,
            big: self.is_big && self.is_bigint,
            bigint: self.is_bigint,
            dict_: self.is_dict,
            finite: self.is_finite,
            canon: self.exact(),
        }
    }

    /// J105-TF2: never a float `_js_double_out` would change (`types::Fact::is_canon`): `canon`, a
    /// value of a type that is no float, or a number literal (an integral one Python spells as an
    /// int; one it spells as a float is not integral, -0, or past 2^53: `f64_out`).
    fn exact(&self) -> bool {
        !self.top
            && (self.canon
                || self.is_int
                || self.is_str
                || self.is_bool
                || self.is_list
                || self.is_map
                || self.is_dict
                || self.is_bigint
                || self.is_match
                || self.is_null
                || self.is_undef
                || self.nn.as_ref().is_some_and(|nn| nn.is_canon())
                || is_int_literal(&self.code)
                || float_literal_exact(&self.code))
    }

    /// J87: this value with `fact` proven too (None: the optimistic first round, everything).
    fn with_fact(mut self, fact: Option<&Fact>) -> Py {
        match fact {
            None | Some(Fact { top: true, .. }) => {
                self.top = true;
                self.is_str = true;
                self.is_num = true;
                self.is_f64 = true;
                self.is_double = true;
                self.is_bool = true;
                self.is_list = true;
                self.is_map = true;
                self.is_int = true;
                self.is_idx = true;
                self.own = true;
                self.is_big = true;
                self.is_bigint = true;
                self.is_dict = true;
                self.is_finite = true;
            }
            Some(f) => {
                self.is_str |= f.str_;
                if f.num {
                    self.is_num = true;
                    self.is_double = true;
                }
                if f.f64 {
                    self.is_num = true;
                    self.is_double = true;
                    self.is_f64 = true;
                }
                self.is_bool |= f.bool_;
                self.is_list |= f.list;
                self.is_map |= f.map;
                if f.int_ {
                    self.is_num = true;
                    self.is_double = true;
                    self.is_int = true;
                }
                if f.idx {
                    self.is_num = true;
                    self.is_double = true;
                    self.is_int = true;
                    self.is_idx = true;
                }
                self.is_big |= f.big;
                self.is_bigint |= f.bigint || f.big;
                self.is_dict |= f.dict_;
                self.is_finite |= f.finite;
                self.canon |= f.canon;
                self.own |= f.own;
                self.is_match |= f.match_;
                self.no_null |= f.no_null;
                self.no_undef |= f.no_undef;
                self.is_null |= f.is_null;
                self.is_undef |= f.is_undef;
                if f.tuple.is_some() {
                    self.tuple = f.tuple.clone();
                }
                if f.elem.is_some() {
                    self.elem = f.elem.clone();
                }
                if f.nn.is_some() {
                    self.nn = f.nn.clone();
                }
            }
        }
        self
    }

    /// J87: the facts both `self` and `other` prove, on `code` (a value that is one of the two).
    fn meet_into(&self, other: &Py, code: Py) -> Py {
        let both = self.fact().meet(&other.fact());
        Py {
            is_bool: both.bool_,
            is_num: self.is_num && other.is_num,
            is_double: self.is_double && other.is_double,
            is_f64: both.f64,
            is_str: both.str_,
            is_list: both.list,
            is_map: both.map,
            is_int: both.int_,
            is_idx: both.idx,
            own: both.own,
            tuple: both.tuple,
            elem: both.elem,
            top: both.top,
            is_match: both.match_,
            nn: both.nn,
            no_null: both.no_null,
            no_undef: both.no_undef,
            is_null: both.is_null,
            is_undef: both.is_undef,
            is_dict: both.dict_,
            is_finite: both.finite,
            canon: both.canon,
            ..code
        }
    }

    fn at(&self, min: u8) -> String {
        if self.prec < min {
            format!("({})", self.code)
        } else {
            self.code.clone()
        }
    }
}

/// What a builtin method is known to return.
#[derive(Clone, Copy, PartialEq)]
enum Ret {
    Bool,
    Str,
    /// Always a number (never `undefined`).
    Num,
    /// J87: always a `list` (the helper raises on any receiver it would not return one for).
    List,
    /// J87: `None` or a match array (`_js_m_exec`).
    Match,
    Any,
}

/// J103-U3: `xs.sort(...)` answers `xs` itself, reordered: what every element of a proven list is
/// still holds of the answer (not `own`: the binding reaches the same list).
fn sorted_in_place(receiver: &Py, result: Py) -> Py {
    match &receiver.elem {
        Some(e) if receiver.is_list && !receiver.top && !e.top => Py {
            elem: Some(e.clone()),
            ..result
        },
        _ => result,
    }
}

/// J103-U3: `obj.key` / `obj['key']` of a value proven `type(obj) is dict` (`types::Fact::dict_`),
/// `key` a literal that names no `Object.prototype` member: the dict's own value or `undefined`,
/// which is `_js_get`'s first branch for exactly that pair (`dict`, `str`). A receiver that is a
/// name is read as `(o["k"] if "k" in o else _JS_UNDEFINED)` (no method call: under mypyc the
/// generic `.get` costs more than the two lookups), anything else as `o.get("k", _JS_UNDEFINED)`.
fn dict_read(object: &Py, key: &str) -> Option<Py> {
    if !object.is_dict || object.top || is_object_proto_name(key) {
        return None;
    }
    let k = py_str(key);
    Some(if is_name(&object.code) {
        let o = &object.code;
        Py::atom(format!("({o}[{k}] if {k} in {o} else _JS_UNDEFINED)"))
    } else {
        Py::atom(format!("{}.get({k}, _JS_UNDEFINED)", object.at(ATOM)))
    })
}

/// J103-UM1: `await` of a kept function where the caller is neither kept nor a boundary.
const KEPT_IN_ERASED_REFUSAL: &str = "await of a kept async function in an erased function (give the caller an async_kept or an async_boundary row)";

/// J103-UM5: the same, for a kept export of another compiled module: UM1's sentence, naming it.
fn kept_import_in_erased(module: &str) -> String {
    format!(
        "await of a kept async function of {module} in an erased function (give the caller an async_kept or an async_boundary row)"
    )
}

/// J103-UM5: a kept export re-exported: the module that awaits it must import it from the module
/// its row names, where the compiler sees the row.
const KEPT_RE_EXPORT_REFUSAL: &str = "re-export of a kept async function (a module that awaits it imports it from the module that declares it)";

/// J103-UM5: the private Python name of a kept body whose TypeScript name is public: `py` is the
/// name the function or method would have had. ONE convention for functions and methods (J103-UM4
/// uses it for `private` methods).
pub fn kept_py_name(py: &str) -> String {
    format!("_js_kept_{py}")
}

/// J103-UM1: a kept function called but not awaited (held, returned, or called from sync code).
const KEPT_UNAWAITED_REFUSAL: &str = "call of a kept async function anywhere but as the operand of await in a kept or boundary function";

/// J103-UM1: `await` of a kept function where the lowering writes a lambda (`&&`, `||`, `??`).
const KEPT_IN_LAMBDA_REFUSAL: &str =
    "await of a kept async function inside &&, || or ?? (await it in its own statement)";

/// J103-UM2: `await` of an erased async call where every `await` is a real one.
const CONCURRENT_ERASED_AWAIT_REFUSAL: &str = "await of an erased async call in a kept function that runs work at once (Python finishes it before any other task moves, Node interleaves its awaits: give it an async_kept row)";

/// J103-UM2: `await` where the lowering writes a lambda, in a kept function that runs work at once.
const CONCURRENT_IN_LAMBDA_REFUSAL: &str = "await inside &&, || or ?? in a kept function that runs work at once (await it in its own statement)";

/// J103-UM2: a promise (a combinator, a `.then` chain) that nothing observes.
const PROMISE_UNOBSERVED_REFUSAL: &str = "promise that is not awaited, combined, chained or held in a const (Node reports a rejection nobody observes, Python does not)";

/// J103-UM2: a promise held in a `const` read where it is not observed.
const PROMISE_LOCAL_READ_REFUSAL: &str =
    "promise held in a const read anywhere but where it is awaited, combined or chained";

/// J103-UM2: a promise held in a `const` that something could leave or wait before observing.
const PROMISE_LOCAL_LATE_REFUSAL: &str = "promise held in a const and not awaited, combined or chained in its own block before the function waits or leaves (an await, return, throw, break or continue, or its end): a rejection there would go unobserved";

/// J103-UM2: `Promise.any`.
const PROMISE_ANY_REFUSAL: &str = "Promise.any (AggregateError is not in the subset)";

/// J103-UM2: `Promise.race` that could never settle, or over members the compiler cannot count.
const PROMISE_RACE_REFUSAL: &str =
    "Promise.race over anything but a non-empty array literal (an empty one never settles)";

/// J103-UM2: an async arrow in a kept function where it is not a const, a handler or a callback.
const KEPT_ASYNC_ARROW_REFUSAL: &str = "async arrow function anywhere but a const, a promise handler or the .map callback of a combinator in a kept function";

/// J103-C1: the refusal of `Promise` (a construction, a static call, the name as a value).
const PROMISE_REFUSAL: &str = "Promise (each async call is awaited where it is made)";

/// J103-UM3: an async arrow handed to a registration adapter where no `[[async_callback]]` row
/// names the parameter.
const HOST_CALLBACK_SLOT_REFUSAL: &str = "async arrow function handed to a registration adapter at a parameter no async_callback row names";

/// J103-UM3: a host callback the lowering cannot define before its statement.
const HOST_CALLBACK_PLACE_REFUSAL: &str = "host callback inside a callback argument or outside a function (register it in a function body)";

/// J103-UM3: what an `[[async_callback]]` parameter is handed must be awaitable on the host's loop.
const HOST_CALLBACK_VALUE_REFUSAL: &str = "host callback that is not an async arrow, an async arrow held in a const or a kept async function (the host awaits what it is handed)";

/// J103-UM3: an async arrow a `const` of a non-kept function holds for a host callback.
const HOST_ARROW_READ_REFUSAL: &str = "async arrow held for a host callback read anywhere but as a host callback, the callee of await or a Promise-callable argument of a kept call in a kept body";

/// J103-UM3: a Promise-callable binding a kept function hands on: it may hold an `async def`.
const KEPT_BINDING_ESCAPE_REFUSAL: &str = "Promise-callable binding handed on from a kept function to anything but a kept call (an erased callee would call it without awaiting the coroutine)";

/// J103-UM4: a held field (a Promise-callable binding a class keeps for its kept methods) read
/// anywhere else.
const HELD_FIELD_REFUSAL: &str = "member holding a Promise-callable binding for a class's kept methods read anywhere but in those kept methods (elsewhere it would be called without awaiting the coroutine)";

/// J105-AS1: an `await` the package-mode lowering would have to write inside a lambda.
const PM_AWAIT_IN_LAMBDA_REFUSAL: &str =
    "await inside an expression the lowering writes as a lambda (await it in its own statement)";

/// J103-C1: the refusal of an async arrow (a module `const`, a callback, a local).
const ASYNC_ARROW_REFUSAL: &str = "async arrow function (declare an async function instead)";

/// J103-C1: the refusal of a binding annotated `Promise<T>`.
const PROMISE_TYPED_REFUSAL: &str =
    "Promise-typed binding (an async call is awaited where it is made)";

/// J103-C1: the refusal of an async member (`ModuleCtx::async_members`) read but not called.
const ASYNC_MEMBER_REFUSAL: &str =
    "async member read as a value (it may only be called, as the operand of await)";

/// J103-CX: the refusal of a Promise-callable binding (`Lowerer::async_locals`) read as a value
/// where no `async_read_ok` place allows it.
const ASYNC_BINDING_REFUSAL: &str =
    "Promise-callable binding read as a value (it may only be called, as the operand of await)";

/// J103-CX: the refusal of an object type, written inside a body, with a member answering a
/// `Promise` that no module-level declaration of the call names (`async_members`).
const INLINE_ASYNC_REFUSAL: &str =
    "async member of an object type written inside a function (declare the type at module level)";

/// J105-NGX (NGR M1): a block binding named like an NG1 global: name, its scope's range, its function's range, span.
type BlockShadow = (String, (u32, u32), (u32, u32), Span);

/// J105-NGX (NGR M1): the byte offsets in `code` (comments already blanked) where `name` stands as an
/// identifier token, except a member name after a single `.` (`...name` is a spread of it). Strings, templates
/// and regexes are read as code too (telling a regex from a division needs the parser): their text can only add
/// offsets, so the scan may refuse a binding it could keep, never keep one it must refuse.
fn identifier_offsets(code: &str, name: &str) -> Vec<usize> {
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

/// J105-CM1 (C05): whether a member the class assigns but never declares may be an attribute of
/// the attribute bag: an ASCII Python identifier (Python reads a non-ASCII one NFKC-folded, JS
/// does not), no Python keyword, no `__` name (mangled in a class body) or runtime `_js` name,
/// none of the attributes Python's exceptions carry on an Error subclass, and no name an object
/// inherits from `Object.prototype` (read before its assignment, JS answers the inherited
/// function). Any other name stays refused.
///
/// J105-CMX (B1): on an Error subclass `stack` is refused too. V8 gives every Error an own,
/// non-enumerable `stack` string from construction on, so JS reads it as a string and `in` answers
/// true before any assignment, and an assignment keeps it out of own keys and spread; a bag member
/// is `undefined` until assigned and enumerable after.
///
/// J105-CMX (B4): `then` is refused on every class: a callable `then` makes the instance a
/// thenable, which JS's `await` and an async return call. (J105-FM3, CMR M2: an erased `await`
/// adopts one now, `_js_adopt`; a kept one, a `Promise.resolve` and a `.then` callback's answer
/// do not, so the bag name stays refused.)
fn bag_name_ok(name: &str, is_error: bool) -> bool {
    let mut chars = name.chars();
    chars
        .next()
        .is_some_and(|c| c.is_ascii_alphabetic() || c == '_')
        && chars.all(|c| c.is_ascii_alphanumeric() || c == '_')
        && !is_py_keyword(name)
        && name != "then"
        && !name.starts_with("__")
        && !name.to_ascii_lowercase().starts_with("_js")
        && !(is_error && matches!(name, "args" | "with_traceback" | "add_note" | "stack"))
        && !is_object_proto_name(name)
}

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
type PendingObject = (String, String, Vec<(String, String)>);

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

/// Everything about the other modules of a multi-module compile a module needs (J86).
#[derive(Clone, Default)]
pub struct ModuleCtx {
    /// This module's path, as printed (`src/memory/factfile.ts`).
    pub path: String,
    /// ADLC B3 (#27): in the package layout, the package this module's relative imports start
    /// from (its directory's, or its own for an `__init__`); `None` in the flat layout.
    pub package: Option<Vec<String>>,
    /// Every compiled module, by its normalised `.ts` path.
    pub modules: HashMap<String, ModuleExports>,
    /// ADLC B3 (#27): the packages mapped for bare specifiers (`Options::packages`).
    pub packages: Vec<Package>,
    /// ADLC B3 (#27, owner ruling 2026-12-18): the modules of the call left out (`barrel_skips`):
    /// an `export *` of one re-exports nothing.
    pub skipped: HashSet<String>,
    /// J105-MA1 (C02): what `esm::desugar` rewrote in this module (namespace members and values,
    /// the `export * as` namespaces, the name exported as `default`).
    pub esm: crate::esm::Desugar,
    /// Method names declared by any class in any compiled module, and by the adapter classes.
    pub class_methods: HashSet<String>,
    /// J105-SY1 (row 5): the generator methods (`*m() {}`) of any class in any compiled module,
    /// by name: a call of one stands only where a generator function's may (a for-of's iterable,
    /// an array spread), whatever its receiver.
    pub generator_methods: HashSet<String>,
    /// J103-C1: member names a call of which is an async call, in any compiled module
    /// (`async_members`): async methods, and members typed as a function answering a `Promise`.
    /// A call `x.name(...)` must be the operand of `await` whatever `x` is.
    pub async_members: HashSet<String>,
    /// J103-C1: type aliases of a function type answering a `Promise`, in any compiled module
    /// (`types::TypeDecls::promise_fns`), so a module importing the type sees it.
    pub promise_fns: HashSet<String>,
    /// J103-CX (review F6): the names of the sync methods of every compiled class and adapter
    /// class (`sync_methods`), which a declared sync-function property may still hold.
    pub sync_methods: HashSet<String>,
    /// J103-CX: per module-level function and class (its constructor) of any compiled module, by
    /// name, which parameters are annotated Promise-callable (`promise_params`): the places a
    /// Promise-callable binding may be passed on. A name two modules declare differently keeps
    /// only the parameters both annotate so.
    pub promise_params: HashMap<String, Vec<bool>>,
    /// Where the hand-written adapters are imported from (`._crabpot_adapters`).
    pub adapter_module: String,
    /// #337: the host's adapter rows (`host.rs`).
    pub adapters: std::sync::Arc<AdapterTable>,
    /// J90-2: the compiled modules this one imports that import it back, directly or not (an
    /// import cycle, as `hotindex.ts` and `memory/store.ts` are). Their names are imported at
    /// the END of the Python module (`late_imports`), when every name of this one is bound.
    pub cyclic_imports: HashSet<String>,
    /// J105-MO1 (C02): this module is in an import cycle one of whose modules reads, at module
    /// level, a binding imported from the cycle (`lib.rs`: the modules whose first lowering met
    /// such a read, `Lowerer::cycle_eval_use`, and every module of their cycles). Then Node's
    /// evaluation order is Python's: every import is written where Node links it (before the
    /// body, in source order; a cyclic one as its module object, `_jsm_<leaf>`, each read
    /// `_jsm_<leaf>.<name>`), the module's functions and `var`s are bound before its imports
    /// (Node initializes them when it links the module), and a read of a binding its module has
    /// not initialized yet is Node's `ReferenceError` (the module's `__getattr__`).
    pub ordered_cycle: bool,
    /// G8-2 (J96-X): this module's Python names a `[[rebound]]` row names. A call of one from
    /// this module runs its guarded entry by name (read from the module's globals at call time),
    /// never its typed body, and proves nothing of its answer: a hand-written shim may have
    /// rebound it.
    pub rebound: HashSet<String>,
    /// J103-U4: this module's classes a `[[python_args]]` row names (source name -> the docstring
    /// the row gives): constructed as CPython constructs an exception (`_JsPyArgsError`).
    pub python_args: HashMap<String, Option<String>>,
    /// J103-U5 (row 4): the class method names a property READ in this module is held to (`lib.rs`:
    /// the adapter classes', this module's, and the exported classes' of the compiled modules it
    /// imports, directly or not); `None`: every class's (`class_methods`).
    pub read_methods: Option<HashSet<String>>,
    /// J103-U5 (rows 3 and 5): every class of the call's compiled modules and of the modules its
    /// class adapter rows name, by key (`<module>#<Class>`).
    pub class_infos: BTreeMap<String, ClassInfo>,
    /// J103-U5 (row 5): (class name, method) where some class of those, extending that name
    /// directly or not (by name), declares the method async: an instance typed by that class may
    /// be one whose method answers a Promise.
    pub async_overrides: HashSet<(String, String)>,
    /// J103-UX2 (e5): each function adapter row's declared return type, read from its TypeScript
    /// module when that file can be read (`lib.rs`, `class_registry`), as (module, name).
    pub adapter_fn_decls: HashMap<(String, String), DeclTy>,
    /// J103-UX3 (M2): the host file has an `[[async_kept]]` row: some caller may hand an
    /// `async def` where the TypeScript takes a Promise-callable.
    pub mixed: bool,
    /// J103-UM1: this module's top-level functions an `[[async_kept]]` row names (`async def`).
    pub kept_fns: HashSet<String>,
    /// J103-UM1: this module's top-level functions an `[[async_boundary]]` row names.
    pub boundary_fns: HashSet<String>,
    /// J103-UM1: the adapter functions an `[[async_kept]]` row names, as (module, name).
    pub kept_adapters: HashSet<(String, String)>,
    /// J103-UM3: the registration adapters an `[[async_callback]]` row names, as (module, name),
    /// and the parameters (0-based) that take a host callback.
    pub callback_adapters: HashMap<(String, String), BTreeSet<usize>>,
    /// J103-UM4: every kept METHOD of the call, as (class key `<module>#<Class>`, method): a
    /// compiled class's an `[[async_kept]]` row names `Class.method`, or an adapter class's.
    pub kept_methods: HashSet<(String, String)>,
    /// J103-UM4: the boundary methods of the call, as (class key, method).
    pub boundary_methods: HashSet<(String, String)>,
    /// J103-UM4: the kept methods declared `private`: `_js_kept_<name>` in Python, so no Python
    /// public name becomes async (mixed mode 2).
    pub private_kept: HashSet<(String, String)>,
    /// J103-UM5: this module's exported kept functions, by source name: whether a sync wrapper
    /// keeps the Python public name (`public = "boundary"`) or no public name is emitted
    /// (`public = "none"`). The kept body is `_js_kept_<name>` either way.
    pub kept_public: HashMap<String, bool>,
    /// J103-UM5: the kept PUBLIC methods of exported classes of the call, as (class key, method),
    /// with the same flag: `_js_kept_<name>` in Python, called through `_js_invoke_kept`.
    pub public_kept: HashMap<(String, String), bool>,
    /// J103-UM4: held fields, by name: the class keys whose constructor stores a parameter
    /// annotated Promise-callable there, for its kept methods to await.
    pub held_fields: HashMap<String, HashSet<String>>,
    /// J103-UM4: per class key, the constructor parameters stored into a held field.
    pub holder_params: HashMap<String, BTreeSet<usize>>,
    /// J105-RF1 (object model 2.3): the unit's rule-P plan, from the last lowering pass.
    pub reflect: std::sync::Arc<crate::reflect::Plan>,
    /// J105-AS1 (async-model.md 1.2): package mode, a compile with no host file: promises are
    /// `_JsPromise` values and every async function answers one (`_async.py`).
    pub promise_model: bool,
}

/// J103-UM1: how the function body being lowered treats an `await` of a kept function.
#[derive(Clone, Copy, Default, PartialEq)]
enum AsyncMode {
    /// Erased (R1): `await` of a kept function is refused.
    #[default]
    Erased,
    /// `async def`: `await` of a kept function stays `await`.
    Kept,
    /// Erased, and `await` of a kept function is `_js_run_sync(...)`.
    Boundary,
}

/// J103-UM4: how a call `object.name(...)` dispatches when some class of the call keeps `name`.
enum Dispatch {
    /// No implementation that may answer the call is kept: an ordinary (erased) call.
    Plain,
    /// Every implementation that may answer the call is a kept method: an `async def`.
    Kept,
    /// Some are kept, some are not: refused, with this sentence.
    Mixed(String),
}

/// A class being lowered: its members as JS spells them.
#[derive(Clone, Default)]
struct ClassCtx {
    /// Fields, methods and getters this class (or a compiled base) declares.
    members: HashSet<String>,
    /// Methods only (callable as `this.m(...)`).
    methods: HashSet<String>,
    /// J105-CM1 (C05): the members no declaration types, which the class's code (or a compiled
    /// base's) assigns through `this.<name> = ...`: an own property only once assigned, read
    /// as `undefined` before (`_JsObject.__getattr__`). Their type facts are unknown.
    bag: HashSet<String>,
    /// J105-CM1: the class's own getters (a write to one is `_js_put`'s strict TypeError).
    getters: HashSet<String>,
    /// J105-CM1 (row 3): members of `bag` that are also methods of the class: an own value,
    /// once assigned, shadows the method (`_js_object_get`, `_js_call_value`).
    shadow: HashSet<String>,
    /// J105-SY2: the class's code assigns `this.constructor` (its read is then no class).
    constructor_assigned: bool,
    /// J105-SY3 (q18): the heritage is known only at run time (`_js_cls_heritage`: a function
    /// constructor, a class value), so a member the class does not declare may be inherited:
    /// `this.x` is `_js_get(self, "x")` and `this.m(...)` `_js_call_member`'s, both reading the
    /// chain as JS does.
    open_base: bool,
}

/// J91-3 (#341): how a local is read where the read lets nothing else reach its value
/// (RULES.md, *J91-3 rules*). Any other read of a `const` local unseals it (`Assume::unsealed`).
#[derive(Clone, Copy, PartialEq)]
enum Seal {
    /// The receiver of `push` / `set` / `get` / `has` / `add`, the object of `.length` / `.size`,
    /// or a for-of's iterable: the value is read or changed in place, in a way the compiler sees.
    Use,
    /// `return x` in the body that declares `x`: the caller gets the only reference, provided no
    /// nested function that reads `x` can run after the return (`returnable`).
    Return,
    /// `f(...)`, `f` a `const` arrow, called from the body that declares it.
    Call,
}

/// What an unlabelled `break` would leave: a loop (Python's `break` does the same) or a `switch`
/// (lowered to an if-chain, so only a trailing `break` is accepted and dropped).
/// J105-CF1: or a labelled statement that is no loop (`L: { ... break L; }`), which only a
/// `break L` leaves.
#[derive(Clone, Copy, PartialEq)]
enum BreakTarget {
    Loop,
    Switch,
    Block,
}

/// J105-CF1 (C10): one statement a `break` or `continue` may leave, innermost last (`Breaks`).
/// `py_loop`: it is lowered as a Python loop of its own, so a Python `break` (`continue`) leaves
/// (continues) it; a `switch` lowered as an if-chain is not one. A jump that must leave Python
/// loops nested inside its target sets a flag (`_js_jump<n>`) and breaks the innermost; after
/// each such loop the flag is tested (`Lowerer::stmt`, `jump_checks`): a `break` again while
/// a loop inside the target is still left, then the target's own `break` or `continue`.
struct JumpFrame {
    kind: BreakTarget,
    labels: Vec<String>,
    py_loop: bool,
    id: usize,
    /// The flags of jumps to this frame, one for its `break`s and one for its `continue`s (each
    /// set to `False` before the statement).
    owned: Vec<(String, bool)>,
    /// The jumps that leave this Python loop on their way out: flag, target frame id, continue.
    crossed: Vec<(String, usize, bool)>,
}

/// J86: what an unlabelled `break` would leave, innermost last. J105-CF1: with the labels each
/// loop, `switch` or block carries and the jumps that cross a Python loop (`JumpFrame`).
#[derive(Default)]
struct Breaks {
    frames: Vec<JumpFrame>,
    /// The labels of the loop statement being lowered (`Lowerer::stmt` sets them), which a
    /// `Loop` frame pushed for it carries.
    labels: Vec<String>,
    /// The labels the next loop (`Lowerer::stmt`) or `switch` statement takes.
    next_labels: Vec<String>,
    /// Frames popped since the statement being lowered began (`Lowerer::stmt` drains them).
    finished: Vec<JumpFrame>,
    next_id: usize,
}

impl Breaks {
    fn push(&mut self, kind: BreakTarget) {
        let labels = if kind == BreakTarget::Loop {
            self.labels.clone()
        } else {
            Vec::new()
        };
        self.push_frame(kind, labels, kind == BreakTarget::Loop);
    }

    fn push_frame(&mut self, kind: BreakTarget, labels: Vec<String>, py_loop: bool) {
        self.next_id += 1;
        self.frames.push(JumpFrame {
            kind,
            labels,
            py_loop,
            id: self.next_id,
            owned: Vec::new(),
            crossed: Vec::new(),
        });
    }

    fn pop(&mut self) {
        if let Some(frame) = self.frames.pop() {
            self.finished.push(frame);
        }
    }

    fn last(&self) -> Option<&BreakTarget> {
        self.frames.last().map(|f| &f.kind)
    }

    fn contains(&self, kind: &BreakTarget) -> bool {
        self.frames.iter().any(|f| f.kind == *kind)
    }
}

pub struct Lowerer<'s> {
    src: &'s str,
    /// J105-RFX (RFR B6): the module's text can make an object with no prototype
    /// (`Object.create(`, `setPrototypeOf(`, a `__proto__: null` literal key; J105-G1C row 2: or
    /// reads the identifier `Symbol`, so an object may have its own `[Symbol.toPrimitive]`,
    /// `note_makes_symbols`), so a call of an `Object.prototype` method name on a receiver
    /// not proven ordinary passes its callee text (`_js_text=`), which V8 prints when the receiver
    /// has no such method (`n.toString is not a function`). Other modules' output does not move.
    null_proto_text: bool,
    /// J105-RFX (RFR B4): the module's text names `Proxy`, so `Array.isArray(x)` is a call of
    /// `_js_is_array` (a proxy's IsArray, V8's TypeError for a revoked one), not the inline
    /// `isinstance(x, list)`. Other modules' output does not move.
    proxy_text: bool,
    /// ADLC B3 (#27), R2.24: the spans of the module's comments, delimiters included, in source
    /// order (`program.comments`), so a textual check can read code without them.
    comments: Vec<Span>,
    pub refusals: Vec<Refusal>,
    /// Hoisted regex constants: translated pattern and whether it has the `g` flag, in first-use order.
    /// ADLC DR (#48, DR8.2): the literals that take the run-time RegExp path, `(source, flags)` in
    /// `dgimsuvy` order, hoisted as `_JS_REP_<n>` and deduplicated.
    regex_programs: Vec<(String, String)>,
    /// ADLC DR (#48, DR20.4a): each function value and class lowered to a `def` or `class`, as the
    /// sidecar of function source texts (`fnsrc.rs`) identifies it in the final module text.
    pub fn_sources: Vec<crate::fnsrc::FnRecord>,
    /// Module-level source name -> Python name.
    globals: HashMap<String, String>,
    /// J87-3: source names of the Error classes visible here (an adapter `ErrorClass`, or a class
    /// declared here that extends one or `Error`), which a compiled class may extend.
    error_classes: HashSet<String>,
    /// J87-3: source names of adapter functions, which may be passed as a `.sort` comparator.
    adapter_fns: HashSet<String>,
    /// J105-MO1 (C02): each local an import of a `node:` builtin module binds to its dictionary
    /// rows (`node/<module>.toml`): the module (without `node:`) and the export's name.
    node_imports: HashMap<String, (String, String)>,
    /// J103-UX2 (e5): the imported adapter functions whose TypeScript declares a return type
    /// (`ModuleCtx::adapter_fn_decls`), by local name.
    adapter_decls: HashMap<String, DeclTy>,
    /// J90-P2 (#337): source names of adapter functions whose row promises
    /// `Contract::CompareCodepoints`.
    codepoint_fns: HashSet<String>,
    /// J90-P6 (#337): source names bound to Node's `createHash` (`node:crypto`).
    hash_fns: HashSet<String>,
    /// J87-3: the enclosing `catch (e)` bindings, innermost last: (source name, the temporary
    /// holding what was caught). The only use accepted is rethrowing it (`throw e`).
    catch_params: Vec<(String, String)>,
    /// J105-SC1: per entry of `catch_params`, how many renames were in force when it was bound:
    /// a rename of its name pushed since (a block `let` of the same name in the handler) is the
    /// binding a reference reaches (`catch_param`).
    catch_depths: Vec<(usize, usize)>,
    /// Python names of exported bindings.
    pub exports: Vec<String>,
    /// Local scopes, innermost last: a function's locals, then each enclosing lambda's params.
    scopes: Vec<HashSet<String>>,
    /// ADLC B3 (#27): per scope, the names declared more than once in its function, one of them in
    /// a nested block outside any loop (see `check_block_capture`).
    scope_redecl: Vec<HashSet<String>>,
    /// What `declare_pattern` counted since the last `push_scope`: name -> (declarations, one in a
    /// nested non-loop block).
    decl_tally: HashMap<String, (u32, bool)>,
    /// ADLC B3 (#27), J105-CP1: per name, each declaration of it in the function being collected:
    /// the source range of the block it is scoped to and whether it is a `const`.
    decl_sites: HashMap<String, Vec<DeclSite>>,
    /// ADLC B3 (#27), J105-CP1: per scope in `scopes`, the declarations of each name declared
    /// `const` at least once there. A write resolves to the innermost one whose block holds it:
    /// assigning a `const` throws in JS; its `let` twin in another block is assigned as usual.
    scope_const: Vec<HashMap<String, Vec<DeclSite>>>,
    /// J105-MAX (J105-MAR B2): per scope in `scopes`, the declarations of each name declared more
    /// than once there, in a block, a loop body or a `for` head alike (`check_block_capture`).
    scope_sites: Vec<HashMap<String, Vec<DeclSite>>>,
    /// J105-SCX (MOR f13, f02): every `let`/`const` declaration site of each function scope (one
    /// site included), for `out_of_reach`.
    scope_all_sites: Vec<HashMap<String, Vec<DeclSite>>>,
    /// J105-CP1: the source ranges of the blocks being collected, innermost last (J105-MA2: and
    /// whether the range is a `{ ... }` block's).
    collect_ranges: Vec<(u32, u32, bool, bool)>,
    /// J105-NGX (NGR M1): block-scoped bindings named like a global J105-NG1 mapped (`NG1_SCOPED_GLOBALS`): the
    /// name, the source range its scope covers, the range of the Python function it is a local of, and the
    /// declaration's span. Decided at the end of the module
    /// (`block_shadow_reads`).
    block_shadows: Vec<BlockShadow>,
    /// J105-NGX (Q-NGR-1 = A): the module reads `process.argv` or names `process.exitCode`, so it ends with the program-entry trailer
    /// (`if __name__ == "__main__": _js_program_end()`, `lib.rs`), which applies `process.exitCode` as the exit
    /// status when the module runs as a program.
    pub program_end: bool,
    /// J105-MA2 (CP1's cause B, the `let` side): the Python local of each block declaration that
    /// gets its own, by the block's range (`block`), and the ones in force while lowering.
    block_renames: HashMap<u32, Vec<(String, String)>>,
    /// Where each such declaration's name starts, and its Python local (`check_renamed`).
    renamed_at: HashMap<u32, String>,
    /// Per scope in `scopes`: `rename_block_twins`' answer for the function.
    scope_twins: Vec<HashMap<String, (Vec<DeclSite>, bool)>>,
    /// The names `rename_block_twins` could give block locals, with where their declarations'
    /// names start, until a closure asks for them (`Assume::twins`).
    /// Per scope in `scopes`, as `scope_twins`.
    twin_candidates: Vec<HashMap<String, Vec<u32>>>,
    renames: Vec<(String, String)>,
    /// J105-FM2 (FM1 spec 8.3): the name of each named function expression being lowered, the
    /// Python name of its `def`, and the index its own scope has in `scopes`: inside it (and not
    /// shadowed there), the name is the function itself.
    self_names: Vec<(String, String, usize)>,
    /// J105-FM2 (FM1 spec 8.1): where each nested function declaration this lowering hoists
    /// starts (one at the top level of a function body, collected by `collect_stmt`).
    hoisted_fns: HashSet<u32>,
    /// J105-G1A (row 1): the function-local class declarations `collect_stmt` declared (by span
    /// start), and the one being lowered (`local_class`).
    local_classes: HashSet<u32>,
    local_class: Option<u32>,
    /// J105-G1A (row 2): the bindings an annotation types (but `any` / `unknown`), by scope owner.
    annotated: HashSet<(u32, String)>,
    /// J105-G1A (row 1): each function-local class nothing reassigns, by its binding's scope
    /// owner and Python name, with its static methods (`local_ctor`, `local_static`).
    local_statics: HashMap<(u32, String), BTreeSet<String>>,
    /// J105-FM2 (FM1 spec 8.2): the function about to be made is a callback a builtin method
    /// calls before it returns and does not keep (`args_py`'s callback slot).
    sync_slot: bool,
    /// J105-FM2: the call whose arguments are being lowered is a builtin method's (no compiled
    /// class declares a method of its name), so its callback slot is a `sync_slot`.
    slot_sync: bool,
    rename_count: usize,
    /// J105-CP1: the end of the declaration `declare_pattern` is collecting.
    collect_decl_end: u32,
    collect_loops: u32,
    /// Python name -> the source name that claimed it, so two names never fold into one.
    owners: HashMap<String, String>,
    /// J105-MA3: a local source name whose Python spelling another source name had claimed (`v4`
    /// and `_v4`, `coll` and `Coll`) -> its own spelling `_jsa<n>_<name>` (`claim_local`).
    local_alias: HashMap<String, String>,
    alias_count: usize,
    /// J105-MA3: the names a module's `export { ... }` lists name (`declare_global`).
    listed: HashSet<String>,
    tmp: usize,
    /// J86: the multi-module context (other modules' exports, adapters, class methods).
    ctx: ModuleCtx,
    /// J86: source names of classes visible here (declared or imported) -> Python name.
    classes: HashMap<String, String>,
    /// J86: `from <module> import <names>` lines this module needs, by module.
    pub imports: BTreeMap<String, BTreeSet<String>>,
    /// J105-MSX (MSR B1): the order the `imports` of compiled modules are written in: the order
    /// their import statements stand in the source, as Node evaluates the modules a module
    /// imports in that order. `(module, None)` is the module's `from` line; `(package,
    /// Some(entry))` a live binding's module object (`from . import m as _jsm_m`), written on a
    /// line of its own where its first import stands. Imports no slot names (the adapter
    /// module's) follow, sorted.
    pub import_order: Vec<(String, Option<String>)>,
    /// J105-G1A (row 3): an ES import of a CommonJS module whose names Node's lexer finds:
    /// `(module, entry, lines)`, the lines written right after the `from <module>` line holding
    /// `entry` (the snapshot of the names, `_js_ob_cjs_ns`, and each named import's binding).
    pub cjs_after: Vec<(String, String, Vec<String>)>,
    /// J105-G1A (row 3): the snapshot variable of each CommonJS module this one imports, by path.
    cjs_ns: BTreeMap<String, String>,
    /// J105-MSX: each module object imported here (`module_object`) -> its alias.
    module_aliases: HashMap<String, String>,
    /// J90-2: the same, from a module of an import cycle (`ModuleCtx::cyclic_imports`): written
    /// after the body, so the cycle imports whichever module comes first without a name unbound.
    pub late_imports: BTreeMap<String, BTreeSet<String>>,
    /// J90-2: the Python names `late_imports` binds; none may be read while the module itself is
    /// being executed (a module-level initializer, an `extends`), when it may not be bound yet.
    cyclic_py: HashSet<String>,
    /// J105-MO1: a module-level read of a name imported in a cycle was met (`module_eval_use`):
    /// `lib.rs` lowers the module's cycle again as an ordered cycle (`ModuleCtx::ordered_cycle`).
    pub cycle_eval_use: bool,
    /// J105-MO1: in an ordered cycle, each module object of the cycle this module reads: (its
    /// alias, its relative reference, its export table for `_JsPendingModule`).
    pending_objects: Vec<PendingObject>,
    /// J86: the class whose body is being lowered.
    class_ctx: Option<ClassCtx>,
    /// J103-U4: the constructor being lowered (its depth in `rets`, and whether its class extends
    /// an Error class), for `new.target.name` and a `return` of a value.
    ctor: Option<(usize, bool)>,
    /// J105-NGX (driver gate, semver `new SemVer(version)` answering `version`): the Python name of
    /// the base class whose constructor is being lowered, and whether a `return` of a value was
    /// written in it (`_js_cls_ctor_return(self, value, Class)`): the class then takes the
    /// metaclass `_JsClsNew`, whose call answers that value from `new`.
    ctor_answers: Option<(String, bool)>,
    /// J103-UX (review F2): the constructor being lowered is a `[[python_args]]` class's: its
    /// `this.k = v` sets `k` only where a Python subclass does not define it (`_js_init_own`).
    python_args_ctor: bool,
    /// J103-U4: lowering the arguments of a constructor's opening `super(...)`, where `this` is
    /// not bound yet.
    before_super: bool,
    /// J103-U4: the base an Error subclass's constructor opens with (`super(...)` as its first
    /// statement lowers to `<base>.__init__(self, ...)`); taken by that one call.
    super_base: Option<String>,
    /// J86: index into `scopes` where each enclosing `def` starts, innermost last, with the names
    /// it must declare `nonlocal`.
    defs: Vec<(usize, BTreeSet<String>)>,
    /// J105-MS1: per nested `def` in `defs`, the module `let`s/`var`s it assigns (`global`).
    def_globals: Vec<BTreeSet<String>>,
    /// J86: what an unlabelled `break` would leave, innermost last (J105-CF1: `Breaks`).
    breaks: Breaks,
    /// J87: this round's assumptions (`types::Assume`), and what this round observed.
    assume: Assume,
    observed: Observed,
    /// J105-FX2 row 3: the code of each direct call of a typed twin, in a body a Python caller
    /// runs, whose answer may be a float (`module_call`); `ret_out` hands one returned on
    /// int-when-exact.
    twin_float_calls: BTreeSet<String>,
    /// J87: the owner (the span start of the function, arrow or method) of each scope in `scopes`.
    scope_owner: Vec<u32>,
    /// J87: lowering the typed body of a module function, so its locals are keyed apart from the
    /// guarded entry's untyped body.
    typed: bool,
    /// J87: the return key of each enclosing body, innermost last (None: a closure or a method).
    rets: Vec<Option<Key>>,
    /// J87: module functions (declarations and `const` arrows), by source name.
    sigs: HashMap<String, Sig>,
    /// J87: module-level `const` bindings of a value (not an arrow).
    module_consts: HashSet<String>,
    /// J90-P: module-level `const` arrows `(v) => Object.entries(v)`, which `new Map(f(x))`
    /// reads as `new Map(Object.entries(x))`.
    entries_aliases: HashSet<String>,
    /// J105-FM4 (FM1 spec 7.1): `const` bindings of a builtin read as a value (`const O = Object`),
    /// by binding key: the builtin's name, whose facts (statics, `new`, `instanceof`) they carry.
    builtin_aliases: HashMap<Key, String>,
    /// J105-FM4: module-level `const` names bound to a bare name (`const O = Object`).
    module_builtin_inits: HashMap<String, String>,
    /// J105-G1B (row 1): module-level names bound to `Array.prototype` and only read through
    /// (`builtin_values.rs`), and the span starts of those `Array.prototype` initializers.
    array_proto_aliases: HashSet<String>,
    array_proto_inits: HashSet<u32>,
    /// J105-FM4: the expression being lowered is an operand of `===` / `!==` (`eq_operand`).
    proto_operand: bool,
    /// J89-2: module-level `let` bindings (Python module globals a function may assign).
    module_lets: HashSet<String>,
    /// J105-MS1: names this module re-exports that are live bindings of another module:
    /// (exported Python name, the module object's alias, the attribute), served by the module's
    /// `__getattr__` (it binds no copy).
    live_exports: Vec<(String, String, String)>,
    /// J105-MS1: the imported names read through their module object (`live_binding`).
    live_reads: HashSet<String>,
    /// J105-MS1: how many module-level statements are lowered so far (`_js_top<n>`).
    top_statements: usize,
    /// J105-MS2 (C01): while an import a CommonJS `require` became is bound, the start of the
    /// statement it is written at (`cjs::CjsInfo::inplace`, `synthetic`).
    inplace_at: Option<u32>,
    /// J105-MS2: those imports, by statement start: module -> entries, written where it stands.
    inplace_imports: BTreeMap<u32, BTreeMap<String, BTreeSet<String>>>,
    /// J105-MS1: the `var`s of the function `collect_block` is reading (taken by `push_scope`),
    /// and by name; true while it reads a module-level statement (its `var`s are module ones).
    collected_vars: Vec<String>,
    collect_var_names: HashSet<String>,
    collect_module_stmt: bool,
    /// J105-MS1: per scope in `scopes`, its `var`s not yet bound to `undefined` (`block`).
    scope_vars: Vec<Vec<String>>,
    /// J105-MS1: lowering a module-level statement's body (`module_statement`).
    in_top_statement: bool,
    /// J105-ASX (ASR B1): `self.rets.len()` inside the `_js_top<n>` body being lowered (0 outside
    /// one): an `await` at that depth is at module level.
    top_statement_rets: usize,
    /// J105-ASX (ASR M1): in package mode, the parameters of module-level functions and of
    /// methods, where a host's callback arrives: a call of one checks its answer
    /// (`_js_host_answer`), so a Python coroutine is never dropped unseen.
    host_params: HashSet<Key>,
    /// J105-MS1: the item `program` is lowering (its index among the module's items).
    cur_item: usize,
    /// J105-MS1: each module-level `let` binding: (source name, its item, the index of the line
    /// that binds it in that item, its span), for `tdz_names`.
    module_decls: Vec<(String, usize, usize, Span)>,
    /// J105-MSX (MSR B3): each module-level `const` and class whose Python name is a Python
    /// builtin (`pyfmt::is_py_builtin`): (source name, Python name, its item, the index of the
    /// line that binds it, its span). A read of one in its dead zone would find the builtin, not
    /// Python's `NameError`: refused when module-time code may reach one (`tdz_names`).
    module_builtin_decls: Vec<(String, String, usize, usize, Span)>,
    /// J105-MOX (MOR M1): every module-level `const` and class, (source name, Python name): in an
    /// ordered cycle a partner may run a hoisted function that reads one before it is bound.
    module_lexical_decls: Vec<(String, String)>,
    /// J105-MOX (Q-MOR-1 (A)): the spans of the class bodies lowered so far (strict code, also in
    /// a sloppy-mode module): `sloppy_at`.
    strict_spans: Vec<(u32, u32)>,
    /// J105-MS1: the module-level `var` names, in the order they are first declared (each is
    /// bound to `undefined` before any statement of the module runs, as JS hoists it).
    module_vars: Vec<String>,
    /// J89-2: per function being lowered, the module `let`s it assigns (`global` declarations).
    global_writes: Vec<BTreeSet<String>>,
    /// J105-MA3: every module-level `let` a function of this module assigns (`global_writes`).
    pub let_writes: BTreeSet<String>,
    /// J105-RF1 (object model 2.3): this module's reflective writes with a non-default effect,
    /// and how it binds each local name (`reflect.rs`).
    pub reflect_sites: Vec<crate::reflect::Site>,
    pub reflect_binds: crate::reflect::Binds,
    /// J105-MA3: each module-level `let` of another compiled module this one imports: (the
    /// declaring module's path, its source name, the import's span).
    pub let_imports: Vec<(String, String, Span)>,
    /// J87: non-exported module `const`s bound to an array literal: frozen unless a use escapes.
    frozen: HashSet<String>,
    /// J87: the module's interfaces and type aliases.
    types: TypeDecls,
    /// J87: the data fields a binding's annotation declares, by (scope owner, source name).
    declared: HashMap<(u32, String), BTreeSet<String>>,
    /// J103-CX: the sync-function properties a binding's annotation declares (`declared_sync`).
    declared_sync: HashMap<(u32, String), BTreeSet<String>>,
    /// J103-U5: a binding's declared type (its annotation, or what its initializer declares:
    /// `decl_of`), by (scope owner, source name).
    decl_tys: HashMap<(u32, String), DeclTy>,
    /// J103-U5: an imported function's module and exported name, by local name.
    imported_from: HashMap<String, (String, String)>,
    /// J105-MA1 (C02): each local an import of a compiled module binds: (the module the import
    /// names, the name imported from it), so `export { local }` can re-export it.
    import_sources: HashMap<String, (String, String)>,
    /// J105-MA1 (C02): per namespace import, the line building its namespace object, written
    /// where the import stands (`top_level`).
    ns_lines: HashMap<u32, Vec<String>>,
    /// J105-MA1: the imported binding each imported Python name holds (`claim_binding`).
    py_binding: HashMap<String, String>,
    /// ADLC B3 (#27): the module-level functions declared with a body (an overload signature of
    /// one of them is erased).
    implemented: HashSet<String>,
    /// J87: the call being lowered is a whole expression statement.
    statement_call: bool,
    /// J105-GE1: what the dictionary call sites keep (`rows.rs`).
    rows: rows::RowState,
    /// J89-4a: a spread argument must be an array PROVEN a list (`a.splice(i, n, ...xs)`).
    spread_list: bool,
    /// J105-FX4: the next `expr` lowers a value that leaves where a Python caller or a container
    /// reads it as it stands (`exit_expr`): a conditional's branches and a logical operator's
    /// operands are each handed back int-when-exact (`f64_out`) where it is one of those.
    exit_wrap: bool,
    /// J105-FX4: `exit_wrap` as the expression `expr` is lowering took it (read by the
    /// conditional and the logical operators only, before anything nested is lowered).
    exit_now: bool,
    /// J105-TF2: the exit `exit_wrap` marks is a typed body's own `return` (`own_typed_ret`),
    /// whose proven float its typed callers and its guarded entry read as such (FX1 row 5). Every
    /// other exit of a typed body (an element, a property, a closure's answer) is not.
    exit_typed: bool,
    /// J105-TF2: `exit_typed` as `expr` took it, beside `exit_now`.
    exit_typed_now: bool,
    /// J105-TF2X (TF2R M1): the next `exit_expr` is the value of a statement-level store in a
    /// typed body (`xs.push(v);`, `o.k = v;`, `xs[i] = v;`, `m.set(k, v);`), never inside a
    /// comprehension's iterable or a class body, so a proven float leaves through the inline
    /// `(_js_f if not (_js_f := v).is_integer() else _js_double_out(_js_f))` (`f64_walrus`): no
    /// call for a value that is not integral. `exit_expr_at` takes it, so no inner exit sees it.
    exit_walrus: bool,
    /// J105-TF2X: `exit_walrus` for each exit argument of the call being lowered (`args_py`).
    exit_walrus_args: bool,
    /// J105-FX4: the inline arrow of the `reduce` call being lowered, and whether its answer may be
    /// an integral float (`call` wraps the call's answer then, not each step).
    reduce_cb: Option<(Span, bool)>,
    /// J105-FX4: the next `args_py` lowers each argument from this index on as an exit value
    /// (`push`, `unshift`, `splice`'s items, `Map.set`, `Set.add`: a container keeps it).
    exit_args: Option<usize>,
    /// ADLC B3 (#27), R2.14: the next `args_py` lowers `...xs` into a call of a compiled function,
    /// method or class as `*_js_spread_args(xs, ...)`.
    spread_call: bool,
    /// J89-4a: lowering the body of a `function*` (a module generator function): a `yield`
    /// statement is allowed and a `return` takes no value.
    in_generator: bool,
    /// J89-4a: the `yield` statements lowered in the current generator body.
    yields: usize,
    /// J89-4a: how many `try` statements enclose the statement being lowered.
    try_depth: usize,
    /// J89-4a: the methods of the `ImportedClass` adapters this module imports.
    imported_methods: HashSet<String>,
    /// J89-4a: the generator functions this module declares or imports, by source name.
    generator_fns: HashSet<String>,
    /// J105-SY1 (row 1): the names only an erased (`declare` or type-only) namespace binds.
    ambient: HashSet<String>,
    /// J105-SY1 (row 2): lowering a class's static field initializer or static block: the
    /// class's Python name (`this`) and its static fields.
    static_this: Option<(String, BTreeSet<String>)>,
    /// J105-SYX (m2): there, the base class's Python name when it is a class this module knows
    /// (`super.x` reads it as `C.x` would).
    static_super: Option<String>,
    /// J105-SY2: lowering an instance member (constructor, field, method, accessor) of a derived
    /// class: its Python name, which `super.x` starts its lookup after (`super(C, self)`).
    instance_super: Option<String>,
    /// J105-SY2: lowering a static method of a derived class: its Python name and its base's
    /// (`super.m(...)` there is `super(C, C).m(...)`, the class as `this`).
    static_method_super: Option<(String, String)>,
    /// J105-SY1 (row 2): the lines of the class just lowered that run once it exists.
    static_lines: Vec<String>,
    /// J105-SY1 (row 2): the static fields of the classes this module declares, by source name.
    class_statics: HashMap<String, BTreeSet<String>>,
    /// J105-SYX (B4): each class's static METHODS, its bases' included: `C.m` read as a value is
    /// refused at compile time, as a method is.
    class_static_methods: HashMap<String, BTreeSet<String>>,
    /// J105-SY1 (rows 3-4): the private names of each class being lowered, innermost last.
    privates: Vec<HashMap<String, Private>>,
    /// J89-4a: the call being lowered is a for-of's iterable or an array spread's argument, the
    /// two places a generator function may be called.
    generator_call_ok: bool,
    /// J103-C1: the module-level names a call of which is an async call: the `async function`s
    /// this module declares or imports from a compiled module, and the adapter functions whose
    /// row says `promise = true`. Each may only be called, as the operand of `await`.
    async_fns: HashSet<String>,
    /// J103-C1: bindings (parameters, `const`s, `let`s) annotated with a function type answering
    /// a `Promise`: a call through one must be the operand of `await`; the value may be passed on.
    async_locals: HashSet<String>,
    /// J103-C1: the call that is the operand of the `await` being lowered.
    awaited_call: Option<Span>,
    /// J103-UM1: the names (module functions and imported adapters) a call of which runs a kept
    /// function: an `async def` in Python, a coroutine until awaited.
    kept_callees: HashSet<String>,
    /// J103-UM5: the kept exports of other compiled modules imported here: local name -> the
    /// module's display path.
    kept_imports: HashMap<String, String>,
    /// J103-UM1: the mode `function_body` gives the next module function it lowers.
    next_mode: AsyncMode,
    /// J103-UM1: the innermost module function in a mode other than `Erased`: its mode, its
    /// depth in `rets`, the lambdas open when it began, and the kept awaits / crossings counted.
    async_fn: Option<(AsyncMode, usize, usize, usize)>,
    /// J103-UM2: the innermost kept body runs work at once (`Assume::concurrent`, or an async
    /// arrow): every `await` in it is a real one, one loop turn as in JS (`_js_await`).
    async_concurrent: bool,
    /// J103-UM2: the module function being lowered (source name, `async`), for the observations
    /// of the concurrency fixpoint and the refusals' hint.
    cur_fn: Option<(String, bool)>,
    /// J103-UM2: expressions (by span) in a place that observes a promise: the operand of `await`,
    /// a member of a combinator's array, the receiver of `.then` / `.catch` / `.finally`, a
    /// handler's expression body, the initializer of a `const`.
    promise_slots: HashSet<Span>,
    /// J103-UM2: the kept function's `const` locals bound to a promise.
    promise_locals: HashSet<String>,
    /// J103-UM2: promise locals not yet observed in the block that declares them (name, indent,
    /// declaration).
    unconsumed: Vec<(String, usize, Span)>,
    /// J103-UM2: the kept function's `const f = async (...) => ...` locals (`async def`).
    kept_locals: HashSet<String>,
    /// J103-UX (F3, UM2 residual 3): the live-promise lists of the blocks being lowered (a block
    /// of a kept body that holds a promise in a `const`), innermost last; each promise local's
    /// list; and the next list's number.
    live_lists: Vec<String>,
    live_of: HashMap<String, String>,
    live_count: usize,
    /// J103-UM3: the imported registration adapters (local name) and their host-callback
    /// parameters (`ModuleCtx::callback_adapters`).
    callback_locals: HashMap<String, BTreeSet<usize>>,
    /// J103-UM3: this module imports a registration adapter (by name or through a namespace): a
    /// `const` of a function that is not kept may hold an async arrow for a host callback.
    registers: bool,
    /// J103-UM3: the arguments (by span) handed to a host-callback parameter.
    callback_slots: HashSet<Span>,
    /// J103-UM3: async arrows (by span) handed to a registration adapter at another parameter.
    wrong_slots: HashSet<Span>,
    /// J103-UM3: the next arrow `nested_def_with` lowers is an `async def` outside a kept body (a
    /// host callback, or an async arrow held for one).
    host_async: bool,
    /// J103-UM3: the `const` locals of a function that is not kept holding an async arrow for a
    /// host callback (each is also in `kept_locals`).
    host_arrows: HashSet<String>,
    /// J103-UM3: names (by span) handed to a Promise-callable parameter of a kept call in a kept
    /// body: an `async def` may be handed there.
    kept_args: HashSet<Span>,
    /// J103-UM3: names (by span) a kept body hands to a Promise-callable parameter or member of
    /// anything but a kept call.
    kept_escape: HashSet<Span>,
    /// J103-CX: the names and members, by span, that may be read though they are Promise-callable
    /// (`allow_async_read`): tested against `null` / `undefined` or for truth, or handed to a
    /// binding, member or parameter itself annotated Promise-callable.
    async_read_ok: HashSet<Span>,
    /// J103-UM4: the key (`<module>#<Class>`) of the class whose members are being lowered.
    cur_class: Option<String>,
    /// J103-UM4: lowering the body of a kept method of `cur_class` (where its held fields may be
    /// read).
    in_kept_method: bool,
    /// J87: frozen module constants bound to an object literal (read by member only).
    frozen_objects: HashSet<String>,
    /// J94-4P: module `const`s bound to a plain object literal (`plain_object`): a `dict` in
    /// Python whatever is done to it later (no rebinding, no prototype change in the subset).
    plain_objects: HashSet<String>,
    /// J94-4P: the argument's code of the array literal just lowered when it is `[...s]`, one
    /// spread of a proven `str` and nothing else (`array` sets it, a `.length` read takes it).
    str_spread: Option<String>,
    /// J94-4 (#316 G6): module `const`s bound to an object literal whose every property is a
    /// plain key naming a module function (`{ write: writeSeam }`, a seam table): each key and
    /// the function it names, so `o.key(...)` is `o["key"](...)`.
    fn_objects: HashMap<String, HashMap<String, String>>,
    /// J87: `const` bindings (never reassigned), which a guard may narrow.
    consts: HashSet<Key>,
    /// J87: narrowed facts in force, innermost last: (binding, what it is here).
    narrow: Vec<(Key, Fact)>,
    /// J87: the identifier being lowered is read where its value cannot escape (`peek`).
    peek_read: bool,
    /// J91-3 (#341): the identifier lowered next is read in a sealed use of this kind (`seal`).
    seal: Option<Seal>,
    /// J91-3 (#341): imported functions of the other compiled modules, with what a call proves.
    imported_rets: HashMap<String, Fact>,
    /// J91-3 (#341): adapter functions whose row promises a `str` (`Contract::Str`).
    str_fns: HashSet<String>,
    /// J94-3P: the `const` bindings of a for-of over a proven `str`, each element one code point
    /// (Python iterates a `str` by code point, as a JS for-of does), so `ch.codePointAt(0)` is
    /// `ord(ch)`.
    code_points: HashSet<Key>,
    /// J94-3P: adapter functions whose row promises a `bool` (`Contract::Bool`).
    bool_fns: HashSet<String>,
    /// J88-2: `import * as fs from 'node:fs'`: local name -> the module specifier.
    namespaces: HashMap<String, String>,
    /// J105-MAX (B1): the local names of the namespace imports of compiled modules, module-level
    /// names whether or not the namespace object is built (a local of that name is refused as a
    /// local that shadows a module-level name).
    esm_namespaces: HashSet<String>,
    /// J88-2: lines to emit before the statement being lowered (an arrow function used as a value
    /// becomes a nested `def` there), and that statement's indent.
    pre: Vec<String>,
    cur_indent: usize,
    /// J88-2: how many callback lambdas enclose the expression being lowered.
    in_callback: usize,
    /// J105-FM2b: how many of them are an optional chain's `_js_opt_then` lambdas, whose one
    /// parameter no source name reads: a function value made there may be a `def` before the
    /// statement (making a closure has no effect, so the chain's short-circuit is kept).
    chain_lambdas: usize,
    /// J105-FM2b (FM1 spec 5.5): the non-arrow function being lowered takes its arguments as
    /// `*_js_args` (it reads `arguments`); an arrow inside it reads the same tuple.
    arguments_fn: bool,
    /// J105-PM2 (object model 6.8): the function being lowered read `arguments` as a value, so it
    /// makes its arguments object once (`_js_argobj`, one object per call).
    arguments_value: bool,
    /// J105-G1X (G1R B2): the non-arrow function being lowered has mapped arguments its body may
    /// change through a parameter (`mapped_params`): its parameters' Python names, in order.
    arguments_mapped: Option<Vec<String>>,
    /// J105-PM2 (NamedEvaluation): the name an anonymous class expression about to be lowered
    /// takes, set by the assignment or declaration whose right side it is.
    class_name_ctx: Option<String>,

    /// J105-FM2b row 5: the callback slot being lowered is a `sort` / `toSorted` comparator, where
    /// `undefined` is the default order.
    callback_sort: bool,
    /// J105-FM2b: what `nested_def_closure` sets `arguments_fn` to for the next closure it writes:
    /// `Some(..)` for a non-arrow function, `None` for an arrow (it keeps the enclosing one's).
    next_arguments: Option<bool>,
    /// J105-FM3 (FM1 spec 3): one entry per non-arrow function being lowered, outermost first:
    /// whether its own body (or an arrow in it) read `this`. Such a function takes `this` as the
    /// keyword-only parameter `_js_this`; an arrow reads the enclosing one's. `None` for a class
    /// body, where a `this` outside an instance method (a static one's) stays refused.
    this_frames: Vec<Option<bool>>,
    /// J105-PMX (PMR B1, object model 6.1): one entry per non-arrow function being lowered: the
    /// `this_frames` depth of its frame, and whether its body (or an arrow in it) read
    /// `new.target`. Such a function takes it as the keyword-only `_js_new_target`, which only
    /// `new` passes (`_js_ob_construct`); `new_target_read` is the answer of the one just left.
    new_target_frames: Vec<(usize, bool)>,
    new_target_read: bool,
    /// J105-FM3: the lowered `thisArg` of the callback method call whose arguments are being
    /// lowered: the callback function gets it as `this`.
    callback_this: Option<String>,
    /// J105-FM3 (CMR M2): the `rets` depth of the async function being lowered whose `return`
    /// resolves its promise, and whether it is kept: a thenable returned is adopted
    /// (`_js_adopt`, erased) or stops loudly (`_js_kept_return`, kept).
    async_ret_depth: Option<(usize, bool)>,
    /// J105-AS1 (async-model.md 3.2): the package-mode async body being lowered, a Python
    /// generator: its depth in `rets` and the open lambdas when it started (an `await` is a
    /// `yield`, legal in its own body only, never in a lambda the lowering writes).
    pm_async: Option<(usize, usize)>,
    /// J105-AS1: the `yield`s (awaits) the current package-mode async body wrote.
    pm_yields: usize,
    /// J105-AS2 (async-model.md 6): the `rets` depth of the package-mode `async function*` being
    /// lowered: a JS `yield v` is `(yield _JsAsyncYield((yield v)))`, `yield*` delegates through
    /// `_js_p_ag_delegate`, `return v` awaits `v`.
    pm_agen: Option<usize>,
    /// J105-AS1: the module uses the promise model: a compiled program entry drains it.
    /// J105-AS1: the module uses the promise model, so a program entry ends by running the loop
    /// (`lib.rs`, `program_trailer`).
    pub pm_used: bool,
    /// J105-SY3 (q14): each class member named like a Python keyword, with its span: the module's
    /// code is rewritten (`kwattr`), and one it cannot rewrite is refused at the member.
    pub kw_members: Vec<(String, Span)>,
    /// J105-ASX: the module awaits at top level (package mode): from its first statement that
    /// does, the body is one async evaluation (`tla_block`), which a program entry hands to
    /// `_js_p_main` (`lib.rs`, `program_trailer`).
    pub tla_used: bool,
    /// J105-ASX: the module-level statement being lowered is in that async evaluation.
    tla_active: bool,
    /// J105-ASX: each top-level `await`'s line, column and source line (Node's warning for an
    /// evaluation that never settles names the one it waits at).
    tla_sites: Vec<(usize, usize, String)>,
    /// J105-ASX: where the module-level statement being lowered starts.
    cur_top_start: u32,
    /// J105-AS1: the next `nested_def_closure` is a package-mode async declaration's.
    next_pm_async: bool,
    /// J105-ASX: the next nested `def` is an `async function*` (package mode): its body an async
    /// generator's (`pm_agen`), its name answering the generator object (`pm_agen_wrap`).
    next_pm_agen: bool,
    /// J105-AS1: the next `nested_def_closure` is a promise job's own function (a `.then`
    /// handler, an executor, `Promise.try`'s callback): its `throw` of any value rejects.
    next_pm_handler: bool,
    /// J105-AS2: arrows handed to a timer global of package mode (`setTimeout(() => ..., d)`):
    /// each runs later, as a promise handler does (`handler`).
    timer_args: HashSet<Span>,
    /// J105-AS1: the `rets` depth of the promise job function being lowered.
    pm_throw_depth: Option<usize>,
    /// J105-FM3: `nested_def_closure` writes a non-arrow function (it pushes a `this_frames`
    /// entry) when set.
    next_this_fn: bool,
    /// J105-PM1: the next nested `def` is a function declaration or expression (`Some(its JS
    /// name)`), which `new` may construct (`_js_ob_ctor_fn`).
    next_ctor: Option<String>,
    /// J90-P2: the operand of `&&` being lowered cannot change an array's length (`pure_test`),
    /// so `x.length === N` on the left may narrow `x` to an array of exactly N elements there.
    length_ok: bool,
    /// J89-3: `const` bindings of a `new Float64Array(n)` (SUBSET.md, *Typed arrays*).
    typed_arrays: HashSet<Key>,
    /// J89-3: `const` bindings of an array literal: a fresh array no parameter can alias.
    fresh_arrays: HashSet<Key>,
    /// J89-3: the proven copy of a counted loop being lowered (`fast_loop`).
    fast: Option<FastLoop>,
    /// J89-3: `fast_loop` emitted the loop's init already; `c_for_loop` skips it once.
    fast_init_done: bool,
    /// J89-3: an assignment in the proven copy gave a carried `let` a value not proven a number.
    fast_carry_failed: bool,
    /// J90-P3: the proven copies enclosing `fast` (a counted loop nested in another's copy),
    /// innermost last: a binding the outer copy declares keeps its key inside the inner one.
    fast_outer: Vec<FastLoop>,
    /// J90-P3: module `const`s bound to a positive integer literal (a counted loop's stride).
    int_consts: HashMap<String, u64>,

    /// J90-P3: lowering the general loop of a proven copy (the path a failed guard takes): a
    /// counted loop nested in it is lowered once, without a copy of its own.
    in_fallback: usize,

    /// J90-P6: lowering a comprehension's iterable, where an assignment expression is a
    /// SyntaxError: a guarded inline expansion there binds no temporary (`hot`).
    no_walrus: usize,
    /// J90-P6: lowering an inline callback's body (a comprehension element): no expansion.
    hot_comp: usize,
    /// ADLC B3 (#27): the links of an optional chain lowered inside its `_js_opt_then` lambda: the
    /// span of the object the optional link reads, and the lambda's parameter that stands for it.
    chain_subst: Vec<(Span, String)>,
    /// J93-PF (#316 G5): indices into `scopes` of the scopes a generator expression binds (the
    /// parameter of an inline `every` / `some`, `all(... for u in xs)` / `any(...)`).
    genexp_scopes: Vec<usize>,
    /// J93-PF: the lambdas being lowered, innermost last: the length of `scopes` when each opened,
    /// and the generator-expression variables its body reads, which it binds as defaults
    /// (`lambda u=u: ...`, `open_lambda` / `lambda_binds`).
    lambda_caps: Vec<(usize, BTreeSet<String>)>,
    /// J105-CP1: per entry of `lambda_caps`, where that lambda starts, or `None` for a thunk its
    /// helper calls at once, before the expression that holds it ends (the right side of `&&`,
    /// `||`, `??`).
    lambda_start: Vec<Option<u32>>,
    /// ADLC B3 (#27), R2.9: the loops being lowered in the current function, innermost last.
    loops: Vec<LoopFrame>,
    /// ADLC B3 (#27), R2.9: the nested functions being lowered, innermost last.
    def_frames: Vec<DefFrame>,
    /// J90-P6: the temporaries `hot` has bound, for unique names.
    hot_tmp: usize,
    /// J105-CFX2: each declaration-head for-of line written with `_js_for_of`, mapped to the same
    /// line without it. A guarded entry whose body differs from its typed body only there (the
    /// typed body proves the operand iterates) is still one body (J90-P2): the wrapped one, right
    /// for every value.
    for_of_raw: HashMap<String, String>,
    /// ADLC B3 (#27): the statements being lowered, innermost last: the span of each, and whether
    /// it may hold an update expression whose value is used (`update_expr`).
    stmt_spans: Vec<(Span, bool)>,
    /// ADLC B3 (#27): lowering a module-level initializer (`module_init_expr`).
    module_init: bool,
    /// J91-1 (#341): per Python name, what the last read of it proved, stamped with `fact_seq`
    /// when it was read. A guarded expansion takes an operand's fact only from a read made while
    /// lowering that very expression (`proven`): every operand it would test is a name read there.
    name_facts: HashMap<String, (Fact, u64)>,
    fact_seq: u64,
    /// J103-U3: the span start of the `if` statement `split_dict` is lowering the general copy of
    /// (so that statement is not split again).
    dict_split_general: Option<u32>,
    /// J103-U3: the Python names the copy `split_dict` is lowering proves a `dict` (the guarded
    /// binding and its `const` aliases), and how many dict-proven reads of them the copy made.
    dict_split_names: Vec<String>,
    dict_split_hits: usize,
    /// J103-U3: per nested `def` being lowered, the depth of `rets` its body runs at and the meet
    /// of what its `return`s gave so far (None: none yet).
    ret_facts: Vec<(usize, Option<Fact>)>,
    /// J103-U3: the `xs.sort(...)` about to be lowered is the receiver an inline comprehension
    /// iterates at once, so its answer (`xs` itself) is not held: a sealed use of `xs`.
    sealed_sort: bool,
    /// J103-U3: what a `sort` comparator's two parameters are (`element_param` of the receiver),
    /// for the `callback` the comparator is lowered by next.
    sort_elem: Option<Fact>,
    /// J105-SC1: the bindings of the declaration (or parameter) whose pattern is being lowered,
    /// with where each name starts: a default naming one bound at or after it is refused.
    pattern_ids: Vec<(u32, String)>,
    /// J105-SC1: the declarations `declare_pattern` found shadowing an enclosing block's binding
    /// or a module-level name in the function being collected (`push_scope` renames them).
    shadow_sites: Vec<ShadowSite>,
    /// J105-SC1: the catch bindings of the handlers being collected (a block declaration of one's
    /// name shadows it).
    collect_catches: Vec<String>,
    /// J105-SCX (SCR B1): while a function made inside another is collected, the names its
    /// enclosing functions bind where it is made, and its source range: a declaration of such a
    /// name the function also reads outside the declaration's reach is a shadowing one.
    collect_outer: HashSet<String>,
    collect_fn: Option<Span>,
    /// J105-SCX (SCR M3): the shadowing locals that start as the TDZ mark (`ShadowSite::cell`),
    /// and, while a read is lowered, whether it is a closure's read of one before its
    /// declaration may have run (`_js_tdz_read`).
    tdz_cells: HashSet<String>,
    tdz_read: bool,
    /// J105-SCX (SCR M2): the Python locals that hold a per-iteration cell (`rename_cells`).
    cell_py: HashSet<String>,
    /// J105-SCX (SCR M3): the clause (`ShadowSite::clause`) of each shadowing local declared
    /// directly in a `switch` body, and the clause being collected.
    switch_clause: HashMap<String, (u32, u32)>,
    collect_clause: Option<(u32, u32)>,
    /// J105-SC1: the shadowing declarations of a `for` / for-of / for-in head, by the loop's start
    /// (a `{ ... }` block's are in `block_renames`).
    head_renames: HashMap<u32, Vec<(String, String)>>,
    /// J105-SC1: each shadowing declaration's Python local -> the end of its declaration and
    /// whether it shadows a module-level name.
    shadow_py: HashMap<String, (u32, bool)>,
}

/// J105-SC1: a `let` / `const` that shadows a binding of an enclosing block of its function (or a
/// parameter), or a module-level name: a binding of its own, given its own Python local
/// (`_jsb<n>_<name>`) in force over its block (`Lowerer::rename_shadows`).
#[derive(Clone)]
struct ShadowSite {
    name: String,
    at: u32,
    start: u32,
    block: bool,
    decl_end: u32,
    module: bool,
    /// J105-SCX (SCR M3): a function made in its block before the declaration may read it (in
    /// its dead zone, or after): its local starts as the TDZ mark (`_JS_TDZ_MARK`).
    cell: bool,
    /// J105-SCX (SCR M3): declared directly in a `switch` body, in this clause (its source
    /// range): another clause may read it before its clause ran.
    clause: Option<(u32, u32)>,
}

/// J105-SC1: a name `hide_name` took out of force, for `unhide_name` to restore.
struct Hidden {
    name: String,
    scopes: Vec<usize>,
    mask: Option<ModuleMask>,
    /// The renames of the name taken out, each with its index in `renames`, so `unhide_name`
    /// puts it back where it stood (`exit_renames` truncates the stack by depth: J105-SCR B2).
    renames: Vec<(usize, (String, String))>,
}

/// J105-SC1: what `enter_renames` changed, for `exit_renames` to undo.
#[derive(Default)]
struct RenameUndo {
    depth: usize,
    inserted: Vec<String>,
    masked: Vec<ModuleMask>,
}

/// J105-SC1: a module-level name's entries in the module tables, taken out while a local of the
/// same name is in force (`Lowerer::mask_module`), so no lookup by name can answer the module's.
#[derive(Default)]
struct ModuleMask {
    name: String,
    sets: Vec<usize>,
    adapter_decl: Option<DeclTy>,
    class: Option<String>,
    sig: Option<Sig>,
    fn_object: Option<HashMap<String, String>>,
    int_const: Option<u64>,
    imported_ret: Option<Fact>,
    namespace: Option<String>,
    kept_import: Option<String>,
    imported_from: Option<(String, String)>,
    import_source: Option<(String, String)>,
    global: Option<String>,
}

/// J89-3: what the proven copy of a counted loop `for (let i = a; i < b; i += 1)` may assume: `i`
/// is an int with `0 <= i < b`, `b` is at most the length of every array the body indexes by `i`,
/// each plain array so indexed holds only proven numbers in that range, and nothing in the body
/// can change any of it (`Lowerer::fast_loop_plan`).
#[derive(Clone)]
struct FastLoop {
    /// The loop's span start (the `ver` of the keys the copy declares).
    span: u32,
    /// Names the body declares.
    declared: HashSet<String>,
    /// The loop variable (source name).
    var: String,
    /// Float64Arrays the body indexes by `i` (source names).
    typed: HashSet<String>,
    /// Plain arrays the body reads by `i`, checked by `_js_doubles` (source names).
    plain: HashSet<String>,
    /// J90-P3: plain arrays the body reads by `i` (or `i + c`) as values only, bounds-checked.
    pass: HashSet<String>,
    /// Fresh local arrays (`fresh_arrays`) the body writes at `i`, checked a list long enough.
    filled: HashSet<String>,
    /// Outer `let`s the body assigns and uses as operands, checked a number before the loop and
    /// proven one throughout it when every assignment in the copy assigns a proven number.
    carried: HashSet<String>,
}

/// J87: a module function's signature, as the fixpoint and its call sites need it.
#[derive(Clone)]
struct Sig {
    /// The Python name (the guarded entry when the function is wrapped).
    py: String,
    /// The Python name of the typed body when the function is wrapped.
    typed_py: String,
    exported: bool,
    /// Per parameter: the fact its annotation proves inside the typed body (None: not guarded).
    params: Vec<Option<Fact>>,
    /// DR-T13F1: the function declares a rest parameter (not counted in `params`).
    rest: bool,
    /// J105-FX2: the function declares it returns `number`.
    declared_number: bool,
    /// J105-FM2 (CM1's arity finding): how many leading arguments its `def` needs (the parameters
    /// up to the last one `params` spells without a default); a call that passes fewer passes
    /// `_JS_UNDEFINED` for the rest, as JS reads a missing argument.
    required: usize,
    /// J105-FM2: its `def` takes extra arguments (a rest parameter, or `*_js_extra`).
    extra_ok: bool,
    /// J105-FM2b (FM1 spec 5.5): it reads `arguments`, so its `def` takes `*_js_args`: a call
    /// passes exactly what JS passes (no padding), and a callback slot passes every argument.
    arguments: bool,
    /// J105-FM3: its text names `this` (its `def` may take `_js_this`).
    this: bool,
}

impl Sig {
    fn typed(&self) -> bool {
        self.params.iter().any(Option::is_some)
    }
}

/// ADLC B3 (#27): what `nested_def_closure` needs of an arrow or an object-literal method.
struct Closure<'b, 'a> {
    span: Span,
    is_async: bool,
    params: &'b FormalParameters<'a>,
    body: ClosureBody<'b, 'a>,
}

enum ClosureBody<'b, 'a> {
    Block(&'b FunctionBody<'a>),
    Expr(&'b Expression<'a>),
}

/// ADLC B3 (#27), R2.9: a `let` / `const` (or catch parameter) declared inside a loop statement:
/// JS gives each iteration its own binding of it.
#[derive(Clone)]
struct LoopDecl {
    is_const: bool,
    /// The end of the declaring statement: a function defined before it would read it in its TDZ,
    /// and the `def` is written before its own statement, so before a declaration it shares.
    end: u32,
    /// Declared in a C-style `for` head, which JS copies from one iteration to the next.
    head: bool,
    /// J105-MA2 (CPR F1): the source range of the block (or `for` / `switch` / `catch`) the
    /// declaration is scoped to, and how deep that block is in the loop statement.
    start: u32,
    scope_end: u32,
    depth: usize,
}

impl LoopDecl {
    /// J105-MA2 (CPR F1): the declaration of a loop a reference at `at` reaches, as
    /// `DeclSite::resolve` finds it: the innermost whose block holds it (`shadowed binding` is
    /// refused, so at most one per depth holds `at`).
    fn resolve(decls: &[LoopDecl], at: u32) -> Option<&LoopDecl> {
        decls
            .iter()
            .filter(|d| d.start <= at && at < d.scope_end)
            .max_by_key(|d| d.depth)
    }
}

/// ADLC B3 (#27), R2.9: a loop being lowered: what it declares per iteration, the names assigned
/// in it, and the loop-scoped names functions defined in it read (checked once the loop is done,
/// when every assignment has been seen).
/// J105-MA2 (CPR F1): `assigned` and `captures` name the declaration (its `end`, unique per
/// declaration of a name) a write or a read reaches, not only the name.
struct LoopFrame {
    decls: HashMap<String, Vec<LoopDecl>>,
    assigned: HashSet<(String, u32)>,
    captures: Vec<(String, u32, Span)>,
    /// J105-SC1: the loop statement's source range, and a C-style `for`'s body's.
    span: (u32, u32),
    body: Option<(u32, u32)>,
    /// J105-SC1: where each write to a declaration of the loop stands (name, declaration end,
    /// position), and per capture of a `for (let ...;;)` head binding (name, declaration end, the
    /// function's span) the ranges of the loops between the head's loop and the function.
    assigned_at: Vec<(String, u32, u32)>,
    head_captures: Vec<HeadCapture>,
}

/// ADLC B3 (#27), J105-CP1: one declaration of a name in a function: the source range of the
/// block (or `for` / `switch`) it is scoped to, how deep that block is, whether it is a `const`.
/// Python gives a function one binding per name; JS one per block, so a write is checked against
/// the declaration it reaches in JS (`resolve`).
#[derive(Clone, Copy, Debug)]
struct DeclSite {
    start: u32,
    end: u32,
    depth: usize,
    konst: bool,
    /// The end of the declaring statement (a closure that starts before it may run in the TDZ).
    decl_end: u32,
    /// Declared directly in a `switch` body, whose cases a jump may enter past the declaration.
    in_switch: bool,
    /// J105-MA2: scoped to a `{ ... }` block (not a `for` head or a `switch` body), declared in
    /// no loop of the function, and where its name starts (for a diagnostic).
    block: bool,
    in_loop: bool,
    at: u32,
}

impl DeclSite {
    /// The declaration a reference at `at` reaches: the innermost whose block holds it. Blocks
    /// nest or are disjoint and a name is never declared again in a block nested inside one that
    /// declares it (`shadowed binding`), so at most one per depth holds `at`.
    fn resolve(sites: &[DeclSite], at: u32) -> Option<&DeclSite> {
        sites
            .iter()
            .filter(|site| site.start <= at && at < site.end)
            .max_by_key(|site| site.depth)
    }
}

/// ADLC B3 (#27), R2.9: a nested function being lowered: the index of its own scope, how many
/// catch bindings were in force, the names it reads and assigns that belong to an enclosing scope.
/// J105-CP1: where it starts, and the `const` bindings of a block it binds as keyword-only
/// defaults (`check_block_capture`).
struct DefFrame {
    scope: usize,
    catches: usize,
    reads: BTreeSet<String>,
    assigns: BTreeSet<String>,
    catch_read: bool,
    start: u32,
    binds: BTreeSet<String>,
}

/// J87: which function body a lowering is emitting.
#[derive(Clone, Copy)]
enum FnSource<'b, 'a> {
    Decl(&'b Function<'a>),
    Arrow(&'b ArrowFunctionExpression<'a>),
}

impl<'s> Lowerer<'s> {
    pub fn new(src: &'s str) -> Self {
        Self::with_ctx(src, ModuleCtx::default())
    }

    pub fn with_ctx(src: &'s str, ctx: ModuleCtx) -> Self {
        Self::with_assume(src, ctx, Assume::default())
    }

    fn push_scope(&mut self, locals: HashSet<String>, owner: u32) {
        self.scopes.push(locals);
        self.scope_vars
            .push(std::mem::take(&mut self.collected_vars));
        self.collect_var_names.clear();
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
    fn ask_cell(&mut self, name: &str, end: u32) {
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
    fn enter_renames(&mut self, renamed: Vec<(String, String)>) -> RenameUndo {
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

    fn exit_renames(&mut self, undo: RenameUndo) {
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
    fn shadow_tdz(&self, name: &str, at: usize, span: Span) -> bool {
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
    fn other_clause(&self, name: &str, span: Span) -> bool {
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
    fn local_py(&self, name: &str) -> String {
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
    fn local_base(&self, name: &str) -> String {
        match self.renames.iter().rev().find(|(js, _)| js == name) {
            Some((_, py)) => py.clone(),
            None => match self.local_alias.get(name) {
                Some(py) => py.clone(),
                None => py_name(name, false, false),
            },
        }
    }

    /// J105-MA3: a fresh spelling for `name`, whose own (`py`) another source name claimed:
    /// `_jsa<n>_<py>`. The `_js` prefix is the compiler's (`py_name` spells every source name
    /// that starts with it `_jsv...`), and `n` counts aliases in claim order, so it is unique and
    /// the same on every lowering of the module.
    fn fresh_alias(&mut self, name: &str, py: &str) -> String {
        let alias = format!("_jsa{}_{}", self.alias_count, py.trim_start_matches('_'));
        self.alias_count += 1;
        self.local_alias.insert(name.to_string(), alias.clone());
        alias
    }

    /// J105-MS1: the live binding `name` of the compiled module `path` (through any chain of
    /// re-exports) is, if it is one: (the module object's alias, imported here, and the
    /// attribute that holds the binding).
    fn live_binding(&mut self, path: &str, name: &str) -> Option<(String, String)> {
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
    fn module_object(&mut self, path: &str, m: &ModuleExports) -> String {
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

    /// J105-MA3: `name` of the compiled module `path`, imported or re-exported here: when it is a
    /// module-level `let` of the module that declares it, note it (`let_imports`), so that an
    /// import of one its module assigns is refused after the compile (`lib.rs`).
    fn note_let(&mut self, path: &str, name: &str, span: Span) {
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
    fn claim_local(&mut self, name: &str, span: Span) -> String {
        let py = self.local_base(name);
        let py = match self.owners.get(&py_key(&py)) {
            Some(owner) if owner != name && !self.renames.iter().any(|(js, _)| js == name) => {
                self.fresh_alias(name, &py)
            }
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
    fn check_block_capture(&mut self, name: &str, at: usize, span: Span, read: bool) {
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

    fn pop_scope(&mut self) {
        self.scopes.pop();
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
    fn take_pre(&mut self, mark: usize, indent: usize) -> Vec<String> {
        let lines = self.pre.split_off(mark.min(self.pre.len()));
        let extra = pad(indent.saturating_sub(self.cur_indent));
        lines.into_iter().map(|l| format!("{extra}{l}")).collect()
    }

    fn open_lambda(&mut self, start: u32) {
        self.lambda_caps.push((self.scopes.len(), BTreeSet::new()));
        self.lambda_start.push(Some(start));
    }

    /// J105-CP1: a lambda `_js_and` / `_js_or` / `_js_coalesce` calls at once, if at all, while
    /// the expression is evaluated: a name it reads is read where it stands, as a plain read is
    /// (`check_block_capture`).
    fn open_thunk(&mut self) {
        self.lambda_caps.push((self.scopes.len(), BTreeSet::new()));
        self.lambda_start.push(None);
    }

    /// J93-PF: the defaults the lambda `open_lambda` opened binds: `["u=u"]`, or none.
    fn lambda_binds(&mut self) -> Vec<String> {
        let (_, caps) = self
            .lambda_caps
            .pop()
            .expect("open_lambda before lambda_binds");
        self.lambda_start.pop();
        caps.into_iter().map(|py| format!("{py}={py}")).collect()
    }

    /// J87: the key a binding's facts are kept under, if it is a local or a module value `const`.
    fn var_key(&self, name: &str) -> Option<Key> {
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

    /// J87: what this round assumes for `key` (None: nothing yet, so anything), noting the read.
    fn lookup(&mut self, key: &Key) -> Option<Fact> {
        self.observed.read.insert(key.clone());
        self.assume.facts.get(key).cloned()
    }

    /// J87: `name` is bound to `value` (a declaration, an assignment, a loop or parameter binding).
    /// A binding keeps the flags only: its array may be mutated after this point.
    fn bind(&mut self, name: &str, fact: Fact) {
        if let Some(key) = self.var_key(name) {
            self.observed.observe(key, fact.shallow());
        }
    }

    /// J87: a parameter or declared local bound to `fact` (one binding per execution).
    fn bind_decl(&mut self, name: &str, fact: Fact) {
        if let Some(key) = self.var_key(name) {
            self.observed.declared.insert(key);
        }
        self.bind(name, fact);
    }

    /// J87: the Python name of the UTF-16 view of `name`, when that binding's view is hoisted
    /// (`types::Assume::hoist`): computed once beside the binding and indexed inline.
    fn units_of(&mut self, object: &Expression<'_>, proven_str: bool) -> Option<String> {
        if !proven_str {
            return None;
        }
        let Expression::Identifier(id) = strip_parens(object) else {
            return None;
        };
        if !self.is_scoped(id.name.as_str()) {
            return None;
        }
        let key = self.var_key(id.name.as_str())?;
        self.observed.unit_reads.insert(key.clone());
        self.assume
            .hoist
            .contains(&key)
            .then(|| units_name(&self.local_base(id.name.as_str())))
    }

    /// J87: `_jsu_<name> = _js_code_units(<name>)` after a binding whose view is hoisted.
    fn hoist_line(&mut self, name: &str, indent: usize, out: &mut Vec<String>) {
        if let Some(key) = self.var_key(name)
            && self.assume.hoist.contains(&key)
        {
            out.push(format!(
                "{}{} = _js_code_units({})",
                pad(indent),
                units_name(&self.local_base(name)),
                self.local_py(name)
            ));
        }
    }

    /// J103-CX: refuse an object type in `t` whose member answering a `Promise` is not among the
    /// call's `async_members` (each module-level declaration's are; one written in a body is not).
    fn check_inline_async(&mut self, t: &TSType<'_>, span: Span) {
        let mut found = BTreeSet::new();
        let promise_fns = &self.ctx.promise_fns;
        types::promise_members(t, &|n| promise_fns.contains(n), &mut found);
        if found.iter().any(|m| !self.ctx.async_members.contains(m)) {
            self.refuse(span, INLINE_ASYNC_REFUSAL);
        }
    }

    /// J103-CX: each argument handed to a parameter of `callee` (a module-level function or class
    /// of the call) annotated Promise-callable (`ModuleCtx::promise_params`) may be read there.
    /// J103-UM3: in a kept body, a name handed to a kept call (`kept`) may hold an `async def`
    /// (`kept_args`); one handed to anything else is refused (`kept_escape`).
    /// J103-UM4: `held` names the parameters of a constructor stored into a held field (a kept
    /// method awaits it): a kept body may hand a binding there as to a kept call.
    fn allow_promise_args(
        &mut self,
        callee: &str,
        args: &[Argument<'_>],
        kept: bool,
        held: Option<&BTreeSet<usize>>,
    ) {
        // J103-UM5: an import bound under another name (`import { render as r }`) is the
        // function its module declares.
        let declared = self
            .imported_from
            .get(callee)
            .map_or(callee, |(_, name)| name.as_str());
        let Some(flags) = self.ctx.promise_params.get(declared).cloned() else {
            return;
        };
        for (at, (arg, ok)) in args.iter().zip(flags).enumerate() {
            if let (true, Some(e)) = (ok, arg.as_expression()) {
                self.allow_async_read(e);
                if self.in_kept() {
                    self.mark_names(e, kept || held.is_some_and(|h| h.contains(&at)));
                }
            }
        }
    }

    /// J103-UM3: the names `e` evaluates to (itself, or either branch of a conditional) go to
    /// `kept_args` (`kept`) or `kept_escape`.
    fn mark_names(&mut self, e: &Expression<'_>, kept: bool) {
        match strip(e) {
            Expression::Identifier(id) => {
                if kept {
                    self.kept_args.insert(id.span);
                } else {
                    self.kept_escape.insert(id.span);
                }
            }
            Expression::ConditionalExpression(c) => {
                self.mark_names(&c.consequent, kept);
                self.mark_names(&c.alternate, kept);
            }
            _ => {}
        }
    }

    /// J103-CX: `e`, a name or a member, may be read here though it is Promise-callable.
    /// J103-UM3: so may either branch of a conditional `e` (each is the value handed on).
    fn allow_async_read(&mut self, e: &Expression<'_>) {
        match strip(e) {
            Expression::Identifier(id) => {
                self.async_read_ok.insert(id.span);
            }
            Expression::StaticMemberExpression(m) => {
                self.async_read_ok.insert(m.span);
            }
            Expression::ConditionalExpression(c) => {
                self.allow_async_read(&c.consequent);
                self.allow_async_read(&c.alternate);
            }
            _ => {}
        }
    }

    /// J103-CX (review F6): the receiver's declared type makes `name` a property holding a sync
    /// function (`types::TypeDecls::sync_fns`), where TypeScript lets no async callable or async
    /// method stand: the async-member rule does not hold it. With `method_too`, it is no method
    /// read as a value either, unless a builtin, compiled class or adapter class has a sync method
    /// so named (one of those could stand there).
    fn declared_sync(&self, object: &Expression<'_>, name: &str, method_too: bool) -> bool {
        let declared = self
            .declared_key(object)
            .and_then(|key| self.declared_sync.get(&key))
            .is_some_and(|props| props.contains(name));
        declared
            && !(method_too
                && (is_js_method_name(name)
                    || is_method_row(name)
                    || self.ctx.sync_methods.contains(name)))
    }

    /// J103-U5 (row 5): the receiver's declared type is one or more classes (compiled, or a class
    /// adapter row's, read from its module), each NOMINAL (a `private` / `protected` / `#` member,
    /// so TypeScript lets only its instances and its subclasses' stand there), each declaring
    /// `name` as its own sync method, and no class of the call or of those modules that extends
    /// one of them (by name, directly or not) declares `name` async: a call `r.name()` is then a
    /// sync call, outside the async-member set. CX-8 (`declared_sync`) is the property half.
    fn sync_receiver(&self, object: &Expression<'_>, name: &str) -> bool {
        let Some(classes) = self.decl_of(object).classes else {
            return false;
        };
        !classes.is_empty()
            && classes.iter().all(|key| {
                let class = key.rsplit('#').next().unwrap_or_default();
                self.ctx.class_infos.get(key).is_some_and(|info| {
                    info.nominal
                        && info.sync_methods.contains(name)
                        && !self
                            .ctx
                            .async_overrides
                            .contains(&(class.to_string(), name.to_string()))
                        && !self
                            .ctx
                            .async_overrides
                            .contains(&("*".to_string(), name.to_string()))
                })
            })
    }

    fn refuse(&mut self, span: Span, construct: impl Into<String>) -> Py {
        self.refusals.push(Refusal {
            span,
            construct: construct.into(),
        });
        Py {
            pure: true,
            ..Py::atom("None")
        }
    }

    fn text(&self, span: Span) -> &'s str {
        &self.src[span.start as usize..span.end as usize]
    }

    /// ADLC B3 (#27), R2.24: the source text of `span` with every comment inside it blanked to
    /// ASCII spaces of the same byte length, so a textual scan reads only code (a comment still
    /// separates the tokens around it, as in JS).
    fn code_text(&self, span: Span) -> String {
        let mut bytes = self.text(span).as_bytes().to_vec();
        for c in &self.comments {
            if c.start >= span.start && c.end <= span.end {
                bytes[(c.start - span.start) as usize..(c.end - span.start) as usize].fill(b' ');
            }
        }
        String::from_utf8(bytes).expect("a comment span ends on a character boundary")
    }

    /// Record that `src` is spelled `py`, refusing a fold of two names. J105-MA2 (C09): a name
    /// with the reserved `_js` prefix is spelled `_jsv...` (`py_name`), so it is claimed as any.
    ///
    /// J105-NK1: `owners` is keyed by the name Python reads (`py_key`, NFKC), not the spelling:
    /// `ﬁx` and `fix` are one Python variable.
    fn claim(&mut self, src: &str, py: &str, span: Span) {
        let key = py_key(py);
        match self.owners.get(&key) {
            Some(owner) if owner != src => {
                let construct = if key == py && owner.is_ascii() && src.is_ascii() {
                    format!("name collision ({owner} and {src} both lower to {py})")
                } else {
                    format!(
                        "name collision under Python's NFKC ({owner} and {src} both lower to {key})"
                    )
                };
                self.refuse(span, construct);
            }
            Some(_) => {}
            None => {
                self.owners.insert(key, src.to_string());
            }
        }
    }

    // ---------------------------------------------------------------- module

    /// Lower a whole program to the module body (everything below `__all__`).
    pub fn program(&mut self, program: &Program<'_>) -> String {
        self.comments = program.comments.iter().map(|c| c.span).collect();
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
                        if is_py_keyword(&py) {
                            self.refuse(id.span, "class name that is a Python keyword");
                        }
                        // J105-NKX (NKR B2): an exported (or default) class keeps its spelling, so
                        // one Python reads as a builtin (`len`, `ｌｅｎ`, `sum`) would shadow it for
                        // the whole module, the generated bodies' own `len(xs)` too.
                        if is_py_builtin(&py) {
                            self.refuse(id.span, CLASS_BUILTIN_REFUSAL);
                        }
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
                        // J105-MS2 (C01): `const { a, b: c } = x`, each name a module `const`.
                        if let (BindingPattern::ObjectPattern(o), VariableDeclarationKind::Const) =
                            (&d.id, v.kind)
                        {
                            for p in &o.properties {
                                if let BindingPattern::BindingIdentifier(id) = &p.value {
                                    self.declare_global(id.name.as_str(), exported, id.span);
                                    self.module_consts.insert(id.name.to_string());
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
                                        self.declare_annotation(
                                            id.name.as_str(),
                                            d.type_annotation.as_deref(),
                                        );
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
        let tdz = self.tdz_names(&items, &fn_items);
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
            for (i, (source, flags)) in self.regex_programs.iter().enumerate() {
                body.push_str(&format!(
                    "_JS_REP_{i} = _js_regexp_program_literal({}, {})\n",
                    py_str(source),
                    py_str(flags)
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
        for (i, (source, flags)) in self.regex_programs.iter().enumerate() {
            body.push_str(&format!(
                "_JS_REP_{i} = _js_regexp_program_literal({}, {})\n",
                py_str(source),
                py_str(flags)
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

    fn tdz_put(&self, name: &str, right: &Expression<'_>, value: String) -> String {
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
    fn tdz_names(&mut self, items: &[Vec<String>], fn_items: &[bool]) -> Vec<(String, String)> {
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
                out.push(format!("from {module} import {}", entries.join(", ")));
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
                    self.export_star(e);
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
        self.promise_locals.clear();
        self.unconsumed.clear();
        self.kept_locals.clear();
        self.host_arrows.clear();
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
                            self.refuse(d.span, "destructuring declaration");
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
                        BindingPattern::ObjectPattern(o) => {
                            self.module_object_pattern(o, d, out);
                            continue;
                        }
                        _ => {
                            self.refuse(d.span, "destructuring declaration");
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

    // ---------------------------------------------------------------- functions

    /// J87: record a module function's signature; one whose parameters carry a provable annotation
    /// gets a typed body (and, when wrapped, a guarded entry under its own name).
    fn add_sig(
        &mut self,
        name: &str,
        exported: bool,
        params: &FormalParameters<'_>,
        returns: Option<&TSTypeAnnotation<'_>>,
    ) {
        let py = self.globals[name].clone();
        let facts: Vec<Option<Fact>> = params
            .items
            .iter()
            .map(|p| {
                if p.optional
                    || p.initializer.is_some()
                    || !matches!(p.pattern, BindingPattern::BindingIdentifier(_))
                {
                    return None;
                }
                p.type_annotation
                    .as_ref()
                    .and_then(|a| self.types.param_fact(&a.type_annotation))
            })
            .collect();
        let js = self.js_source();
        let mut after_default = false;
        let mut required = 0;
        for (i, p) in params.items.iter().enumerate() {
            if !param_defaulted(p, js, after_default) {
                required = i + 1;
            }
            after_default |= p.initializer.is_some();
        }
        let sig = Sig {
            typed_py: format!("_{}__typed", py.trim_start_matches('_')),
            py,
            exported,
            params: facts,
            required,
            extra_ok: params.rest.is_some() || js,
            rest: params.rest.is_some(),
            declared_number: returns
                .is_some_and(|t| matches!(t.type_annotation, TSType::TSNumberKeyword(_))),
            arguments: false,
            this: false,
        };
        if sig.typed() && exported {
            self.observed.wrapped.insert(name.to_string());
        }
        self.sigs.insert(name.to_string(), sig);
    }

    /// Reserve typed implementation names only after all source-level module
    /// bindings are claimed. Preserve the ordinary spelling when available;
    /// two distinct functions may share that spelling (f and _f), so give the
    /// later implementation a deterministic private name instead of refusing.
    fn allocate_typed_names(&mut self) {
        let mut names: Vec<String> = self
            .sigs
            .keys()
            .filter(|name| self.is_wrapped(name))
            .cloned()
            .collect();
        // Public wrappers keep their usual internal spelling where possible.
        names.sort_by(|a, b| {
            self.sigs[b]
                .exported
                .cmp(&self.sigs[a].exported)
                .then_with(|| a.cmp(b))
        });
        for name in names {
            let sig = self.sigs.get_mut(&name).expect("recorded signature");
            let owner = format!("{name} (its typed body)");
            if self.owners.contains_key(&py_key(&sig.typed_py)) {
                let base = format!("_js_typed_body_{}_impl", sig.py);
                let mut candidate = base.clone();
                let mut suffix = 0;
                while self.owners.contains_key(&py_key(&candidate)) {
                    suffix += 1;
                    candidate = format!("{base}_{suffix}");
                }
                sig.typed_py = candidate;
            }
            self.owners.insert(py_key(&sig.typed_py), owner);
        }
    }

    /// J105-FX1 row 5: `f64_out` where the value leaves a body a Python caller may run: every body
    /// but a typed one (a typed twin, or the one typed body of a function only proven compiled
    /// calls reach), whose callers read its proven float as such, so the fast arithmetic around a
    /// call of it (`s += half(i)` in a loop) stays native.
    ///
    /// J105-FX3 (the wide wrap, owner ruling 2026-12-22): `e`'s value `value` int-when-exact too
    /// when it may be an integral float (`maybe_float_out`: an unproven `_js_add`, `Math.max`), or
    /// it is a read of a binding some assignment binds to such a value or a proven float
    /// (`Assume::maybe_float`) that this read does not prove something else (an int, a string,
    /// ...): `r if type(r) is not float else _js_double_out(r)`. A native float sum (`s += 0.5`,
    /// `_js_add(a, b)` of two floats) may be integral (`1.0`) where Node answers `1`. In a typed
    /// body as well (only FX1's proven-float rule is not), so a typed twin and its guarded entry
    /// stay line for line the same where they were (J90-P2's collapse).
    ///
    /// J105-TF2: FX1's typed exemption holds for a typed body's own `return` only (`typed_ret`,
    /// `own_typed_ret`). An element, a property or `Map` value, a pushed item or a closure's answer
    /// in a typed body reaches whoever reads the container as it stands (the guarded entry hands
    /// the container back unwrapped): `[s - 1]` was `[1.0]` where Node answers `[1]`.
    fn f64_out(&self, e: &Expression<'_>, value: Py) -> Py {
        self.f64_out_at(e, value, false)
    }

    /// J105-TF2: `f64_out`, `typed_ret` true at a typed body's own `return` (`own_typed_ret`).
    fn f64_out_at(&self, e: &Expression<'_>, value: Py, typed_ret: bool) -> Py {
        let value = if typed_ret { value } else { f64_out(value) };
        if value.is_f64 || value.code.starts_with("_js_double_out(") && balanced_call(&value.code) {
            return value;
        }
        if let Expression::Identifier(id) = strip(e)
            && is_name(&value.code)
            && !value.top
            && may_float(&value)
            && self
                .var_key(id.name.as_str())
                .is_some_and(|k| self.assume.maybe_float.contains(&k))
        {
            return name_out(value);
        }
        // J105-FX4: an assignment's value (`[(t = s)]`), the value its target, a binding that may
        // hold a float, is bound to.
        if let Expression::AssignmentExpression(a) = strip(e)
            && let AssignmentTarget::AssignmentTargetIdentifier(id) = &a.left
            && !value.top
            && may_float(&value)
            && self
                .var_key(id.name.as_str())
                .is_some_and(|k| self.assume.maybe_float.contains(&k))
        {
            return Py {
                is_num: value.is_num,
                is_double: value.is_double,
                is_finite: value.is_finite,
                no_null: value.no_null,
                no_undef: value.no_undef,
                pure: value.pure,
                canon: true,
                ..Py::atom(format!("_js_double_out({})", value.code))
            };
        }
        maybe_float_out(value)
    }

    /// J105-FX2 row 3: `f64_out` of a returned value, and a direct call of a typed twin that
    /// answers a number not proven an int (`return _parse__typed(value)` in a body a Python caller
    /// runs) handed back int-when-exact the way the guarded entry hands it back (row 2): the twin's
    /// native product (`n * _y`) is `31557600000.0` where the number model answers an int.
    ///
    /// J105-TF2: `typed_ret` is `own_typed_ret` at the `return` (false at a `yield`).
    fn ret_out(&self, e: &Expression<'_>, value: Py, typed_ret: bool) -> Py {
        if self.typed || value.is_f64 || !self.twin_float_calls.contains(&value.code) {
            return self.f64_out_at(e, value, typed_ret);
        }
        Py {
            canon: true,
            ..Py::new(
                format!(
                    "_js_ret if type(_js_ret := {}) is not float else _js_double_out(_js_ret)",
                    value.code
                ),
                TERNARY,
            )
        }
    }

    /// J105-TF2: a `return` here is the typed body's own (not a closure's or a method's inside it):
    /// its answer goes to the guarded entry (which hands a float back int-when-exact) or to a
    /// typed caller, which reads a proven float as such.
    fn own_typed_ret(&self) -> bool {
        self.typed && matches!(self.rets.last(), Some(Some(Key::Ret { typed: true, .. })))
    }

    /// J105-FM2: the module is JavaScript (`.js`, `.mjs`, `.cjs`): no type checker held its calls
    /// to its functions' parameter counts.
    fn js_source(&self) -> bool {
        let path = self.ctx.path.as_str();
        path.ends_with(".js") || path.ends_with(".mjs") || path.ends_with(".cjs")
    }

    /// J105-FM2 (CM1's arity finding): a JavaScript function's parameters and `*_js_extra`, which
    /// takes the arguments JS passes beyond the declared ones (a rest parameter already does).
    fn extra_params(&self, names: &[(String, String)]) -> Vec<(String, String)> {
        let mut names = names.to_vec();
        if self.js_source() && !names.iter().any(|(_, py)| py.starts_with('*')) {
            names.push((String::new(), "*_js_extra".to_string()));
        }
        names
    }

    fn is_wrapped(&self, name: &str) -> bool {
        self.sigs
            .get(name)
            .is_some_and(|sig| sig.typed() && (sig.exported || self.assume.wrapped.contains(name)))
    }

    /// A module function: one body, or (J87) a typed body whose parameters hold what their
    /// annotations say, plus, when anything may call it with an unproven argument, a guarded entry
    /// under the function's own name that checks the arguments and runs the typed body or the
    /// untyped one (SUBSET.md, Types).
    fn module_function(&mut self, src: &str, source: FnSource<'_, '_>, out: &mut Vec<String>) {
        // J103-UM2: the function whose observations and hints its body gives.
        let async_fn = matches!(source, FnSource::Decl(f) if f.r#async);
        let saved_fn = self.cur_fn.replace((src.to_string(), async_fn));
        self.promise_locals.clear();
        self.unconsumed.clear();
        self.kept_locals.clear();
        self.host_arrows.clear();
        self.module_function_inner(src, source, out);
        self.cur_fn = saved_fn;
    }

    fn module_function_inner(
        &mut self,
        src: &str,
        source: FnSource<'_, '_>,
        out: &mut Vec<String>,
    ) {
        let sig = self.sigs[src].clone();
        // J103-UM1: the mode its row gives it (`ModuleCtx::kept_fns`, `boundary_fns`).
        let async_fn = matches!(source, FnSource::Decl(f) if f.r#async);
        let mode = if async_fn && self.ctx.kept_fns.contains(src) {
            AsyncMode::Kept
        } else if async_fn && self.ctx.boundary_fns.contains(src) {
            AsyncMode::Boundary
        } else {
            AsyncMode::Erased
        };
        self.next_mode = mode;
        let ret = |typed: bool| Key::Ret {
            name: src.to_string(),
            typed,
        };
        self.note_fn_source(&sig.py, &source, true);
        if !sig.typed() {
            self.typed = false;
            let def_at = out.len();
            self.function_body(&sig.py, source, &[], None, ret(false), out);
            // J103-UM5: an exported kept function runs work at once (another module's kept body
            // or a host may await it beside other work, as a kept method), and its public name,
            // when its row keeps one, is a sync `def` crossing into the kept body.
            if mode == AsyncMode::Kept
                && let Some(&wrapper) = self.ctx.kept_public.get(src)
            {
                self.observed.concurrent.insert(src.to_string());
                if wrapper {
                    let public = py_name(src, true, false);
                    out.extend(sync_wrapper(&out[def_at], &sig.py, &public, ""));
                }
            }
            return;
        }
        let wrapped = self.is_wrapped(src);
        let typed_name = if wrapped {
            sig.typed_py.clone()
        } else {
            sig.py.clone()
        };
        self.typed = true;
        let typed_at = out.len();
        self.function_body(&typed_name, source, &sig.params, None, ret(true), out);
        if wrapped {
            self.typed = false;
            let guard = (sig.typed_py.as_str(), sig.params.as_slice());
            let mut untyped = Vec::new();
            self.next_mode = mode;
            self.function_body(&sig.py, source, &[], Some(guard), ret(false), &mut untyped);
            // J90-P2: when the guarded entry's own body is the typed body line for line (the
            // annotations proved nothing the lowering used), one body serves both names: the
            // entry without its guard, and the typed name bound to it.
            let guard_at = untyped
                .iter()
                .position(|l| l.starts_with("    if ") && l.ends_with(':'))
                .filter(|&k| {
                    // J105-FX2 row 2: the guard's call may be wrapped (`_js_double_out`).
                    untyped.get(k + 1).is_some_and(|l| {
                        l.starts_with(&format!("        return {}(", sig.typed_py))
                            || l.starts_with(&format!(
                                "        return _js_double_out({}(",
                                sig.typed_py
                            ))
                            || l.starts_with(&format!(
                                "        return _js_ret if type(_js_ret := {}(",
                                sig.typed_py
                            ))
                    })
                });
            // J90-P3: line for line up to the compiler's own temporaries (`_js_caught3` in one
            // body, `_js_caught9` in the other): each is local to its body, so renaming them
            // consistently changes nothing the body does.
            let same = guard_at.is_some_and(|k| {
                let typed = &out[typed_at..];
                let head = |l: &str, name: &str| {
                    l.strip_prefix(&format!("def {name}(")).map(str::to_string)
                };
                // J105-CFX2: a for-of wrapped in `_js_for_of` (its operand not proven to iterate)
                // compares as the raw line on both sides, so a body the typed one differs from
                // only there is still one body.
                let raw = &self.for_of_raw;
                let a: Vec<&String> = typed[1..k]
                    .iter()
                    .chain(&typed[k..])
                    .map(|l| raw.get(l).unwrap_or(l))
                    .collect();
                let b: Vec<&String> = untyped[1..k]
                    .iter()
                    .chain(&untyped[k + 2..])
                    .map(|l| raw.get(l).unwrap_or(l))
                    .collect();
                typed.len() + 2 == untyped.len()
                    && head(&typed[0], &sig.typed_py).is_some()
                    && head(&typed[0], &sig.typed_py) == head(&untyped[0], &sig.py)
                    && canonical_temps(&a) == canonical_temps(&b)
            });
            if let Some(k) = guard_at.filter(|_| same) {
                out.truncate(typed_at);
                untyped.drain(k..k + 2);
                out.extend(untyped);
                out.push(String::new());
                out.push(String::new());
                out.push(format!("{} = {}", sig.typed_py, sig.py));
            } else {
                out.push(String::new());
                out.push(String::new());
                out.extend(untyped);
            }
        }
        self.typed = false;
    }

    /// ADLC DR (#48, DR20.4a): a module-level function value (a declaration or a function-valued
    /// `const`) the sidecar may give the source text of. Its Python name is its qualname.
    fn note_fn_source(&mut self, py: &str, source: &FnSource<'_, '_>, module_level: bool) {
        let (span, kind, params) = match source {
            FnSource::Decl(f) => (f.span, crate::fnsrc::FnKind::Function, &f.params),
            FnSource::Arrow(a) => (a.span, crate::fnsrc::FnKind::Arrow, &a.params),
        };
        self.fn_sources.push(crate::fnsrc::FnRecord {
            leaf: py.to_string(),
            span,
            kind,
            module_level,
            length: Some(js_length(params)),
        });
    }

    fn function_body(
        &mut self,
        name: &str,
        source: FnSource<'_, '_>,
        facts: &[Option<Fact>],
        guard: Option<(&str, &[Option<Fact>])>,
        ret: Key,
        out: &mut Vec<String>,
    ) {
        let (params, owner, statements) = match source {
            FnSource::Decl(f) => {
                // J89-4a: a module `function*` lowers to a Python generator function.
                // J103-C1: an `async function` lowers to a plain `def` (its `await`s erased).
                // J105-AS2: in package mode an `async function*` is an async generator.
                if f.r#async && f.generator && !(self.ctx.promise_model && !self.in_kept()) {
                    self.refuse(f.span, "async generator function");
                }
                let body = f.body.as_ref().map(|b| b.statements.as_slice());
                (&f.params, f.span.start, body)
            }
            FnSource::Arrow(a) => {
                // J105-AS2: in package mode an async arrow is an async function value (below).
                if a.r#async && !self.ctx.promise_model {
                    self.refuse(a.span, ASYNC_ARROW_REFUSAL);
                }
                let body = match &a.body {
                    ArrowFunctionBody::FunctionBody(b) => Some(b.statements.as_slice()),
                    _ => None,
                };
                (&a.params, a.span.start, body)
            }
        };
        let mut names = self.params(params);
        // J105-FM4 (driver note 3, MOR f14): an arrow is a value a caller the type checker does not
        // see may call with fewer arguments (`pick as unknown as () => string`): every parameter
        // reads `undefined` when its argument is missing, as JS's do (it was Python's TypeError).
        if matches!(source, FnSource::Arrow(_)) {
            default_all(&mut names);
        }
        // J105-FMX (FM4 leftover 1; driver ruling `def-arity-head`): so is a module function
        // declaration read as a value (`const g: any = two; g(1)`): its entry and typed body read
        // `undefined` for a missing argument and drop one it does not declare (`*_js_extra`), as
        // JS's do. A function only ever called directly keeps its parameters as written.
        let value_fn = matches!(source, FnSource::Decl(_))
            && self.cur_fn.as_ref().is_some_and(|(f, _)| {
                self.assume.fn_values.contains(f)
                    && self
                        .sigs
                        .get(f)
                        .is_some_and(|sig| sig.py == name || sig.typed_py == name)
            });
        if value_fn {
            default_all(&mut names);
        }
        let mut locals = self.param_locals(params, &names);
        if let Some(statements) = statements {
            let mut stack = vec![locals.clone()];
            self.collect_block(statements, &mut stack, &mut locals);
        }
        let agen = matches!(source, FnSource::Decl(f) if f.r#async && f.generator)
            && self.ctx.promise_model
            && !self.in_kept();
        let generator = matches!(source, FnSource::Decl(f) if f.generator) && !agen;
        let saved_generator = std::mem::replace(&mut self.in_generator, generator);
        let saved_yields = std::mem::replace(&mut self.yields, 0);
        let saved_try = std::mem::replace(&mut self.try_depth, 0);
        if generator {
            // Its call answers a generator object, of which nothing is proven.
            self.observed.observe(ret.clone(), Fact::default());
        }
        self.push_scope(locals, owner);
        self.rets.push(Some(ret.clone()));
        self.bind_params(params, facts);
        // J103-UM1: a kept function is an `async def`; a boundary stays a `def`.
        let mode = std::mem::take(&mut self.next_mode);
        let saved_async_fn = self.async_fn;
        let saved_concurrent = self.async_concurrent;
        if mode != AsyncMode::Erased {
            self.async_fn = Some((mode, self.rets.len(), self.lambda_caps.len(), 0));
        }
        // J103-UM2: a kept function the fixpoint found running work at once (`Assume::concurrent`).
        self.async_concurrent = mode == AsyncMode::Kept
            && self
                .cur_fn
                .as_ref()
                .is_some_and(|(f, _)| self.assume.concurrent.contains(f));
        let def = if mode == AsyncMode::Kept {
            "async def"
        } else {
            "def"
        };
        // J105-FM2b (FM1 spec 5.5): a declaration that reads `arguments` takes them all.
        let takes_args = matches!(source, FnSource::Decl(f)
            if !f.r#async && !f.generator && own_arguments(&self.code_text(f.span)));
        let saved_arguments = std::mem::replace(&mut self.arguments_fn, takes_args);
        let saved_argval = std::mem::replace(&mut self.arguments_value, false);
        // J105-FM3 (FM1 spec 3): a declaration's own `this`.
        let saved_this = matches!(source, FnSource::Decl(_)).then(|| self.enter_this_fn());
        // J105-AS1: a package-mode async function: its body is a generator (`await` is `yield`),
        // its name a function answering the promise (`pm_async_wrap`).
        // J105-AS2: so is a module-level async arrow.
        let pm = self.ctx.promise_model
            && match source {
                FnSource::Decl(f) => f.r#async && (!f.generator || agen),
                FnSource::Arrow(a) => a.r#async,
            };
        let saved_agen = std::mem::replace(&mut self.pm_agen, agen.then_some(self.rets.len()));
        // J105-FM3 (CMR M2): an async function's `return` adopts a thenable (in package mode
        // the promise's own resolve function does).
        let saved_async_ret = std::mem::replace(
            &mut self.async_ret_depth,
            matches!(source, FnSource::Decl(f) if f.r#async && !pm)
                .then_some((self.rets.len(), mode == AsyncMode::Kept)),
        );
        let saved_pm = std::mem::replace(
            &mut self.pm_async,
            pm.then_some((self.rets.len(), self.lambda_caps.len())),
        );
        let saved_pm_yields = std::mem::replace(&mut self.pm_yields, 0);
        if pm {
            // Its call answers a promise, of which nothing is proven.
            self.observed.observe(ret.clone(), Fact::default());
            self.pm_used = true;
        }
        let head_at = out.len();
        if takes_args {
            out.push(format!("{def} {name}(*_js_args):"));
        } else {
            let mut names = self.extra_params(&names);
            if value_fn && !names.iter().any(|(_, py)| py.starts_with('*')) {
                names.push((String::new(), "*_js_extra".to_string()));
            }
            out.push(format!("{def} {name}({}):", join_params(&names)));
        }
        let def_at = out.len();
        if takes_args {
            out.extend(arguments_unpack(&names, 1));
        }
        let argobj_at = out.len();
        self.global_writes.push(BTreeSet::new());
        if let Some((typed, admitted)) = guard {
            let bare: Vec<&str> = names
                .iter()
                .map(|(_, py)| py.split('=').next().unwrap_or(py))
                .collect();
            let tests: Vec<String> = admitted
                .iter()
                .zip(&bare)
                .filter_map(|(fact, name)| fact.as_ref().map(|f| types::guard_test(f, name)))
                .collect();
            out.push(format!("    if {}:", tests.join(" and ")));
            // J105-FX1 row 5: the typed body answers its proven float as it is; the guarded
            // entry, which a Python caller runs, hands it back int-when-exact (`f64_out`).
            // J105-FX2 row 2: so for any number the typed body may answer as a float: an
            // accumulator (`let s = 0; ... s += a[i] * b[i]; return s`) is an int or a float,
            // proven neither, and its native sum leaked as `6666166675000.0`. A proven number not
            // proven an int, or an answer proven nothing in a function declared `: number` (the
            // accumulator `_js_add` sums), is handed back int-when-exact; an int, and an answer
            // of any other declared type, as it is. Once per call of the entry; the typed body's
            // loops are unchanged.
            let declared_number = match &source {
                FnSource::Decl(f) => f.return_type.as_deref(),
                FnSource::Arrow(a) => a.return_type.as_deref(),
            }
            .is_some_and(|t| matches!(t.type_annotation, TSType::TSNumberKeyword(_)));
            let twin = match &ret {
                Key::Ret { name, .. } => self.lookup(&Key::Ret {
                    name: name.clone(),
                    typed: true,
                }),
                _ => None,
            };
            let twin_f64 = twin.as_ref().is_some_and(|f| f.f64);
            // J105-TF2: an answer proven `canon` on every return (an accumulator of `_js_num`
            // sums, a count) is an int wherever it is integral: no hand-back.
            let twin_maybe_f64 = twin.as_ref().is_some_and(|f| {
                !f.top
                    && !f.int_
                    && !f.is_canon()
                    && (f.num || declared_number && !f.str_ && !f.bool_ && !f.list)
            });
            if twin_f64 {
                out.push(format!(
                    "        return _js_double_out({typed}({}))",
                    bare.join(", ")
                ));
            } else if twin_maybe_f64 {
                // An int (the common answer) costs one `type` test, not a call.
                out.push(format!(
                    "        return _js_ret if type(_js_ret := {typed}({})) is not float else _js_double_out(_js_ret)",
                    bare.join(", ")
                ));
            } else {
                out.push(format!("        return {typed}({})", bare.join(", ")));
            }
        }
        // J105-G1X (G1R B2): a sloppy declaration's mapped arguments.
        let mapped = match source {
            FnSource::Decl(f) if takes_args => {
                self.mapped_params(f.span, &f.params, f.body.as_deref(), &names)
            }
            _ => None,
        };
        let saved_mapped = std::mem::replace(&mut self.arguments_mapped, mapped);
        self.rest_param_line(params, 1, out);
        self.param_defaults(params, &names, 1, out);
        self.hoist_params(params, 1, out);
        match (source, statements) {
            (_, Some(statements)) => {
                self.block(statements, 1, out);
                if agen {
                    if !ends_in_exit(statements) {
                        out.push("    return _JS_UNDEFINED".to_string());
                    }
                    // An `async function*` body is a generator even with no `yield` or `await`.
                    if self.pm_yields == 0 {
                        out.push("    yield  # an async function* is a generator".to_string());
                    }
                } else if generator {
                    // J89-4a: a body with no `yield` is still a generator, as `function*` is.
                    if self.yields == 0 {
                        if !ends_in_exit(statements) {
                            out.push("    return".to_string());
                        }
                        out.push("    yield  # a function* is a generator".to_string());
                    }
                } else if !ends_in_exit(statements) {
                    // J86: a body that can run off its end returns `undefined`, as JS does
                    // (Python: `None`).
                    out.push("    return _JS_UNDEFINED".to_string());
                }
                if types::completes(statements) {
                    self.observed.observe(ret, Fact::default());
                }
            }
            (FnSource::Arrow(a), None) => {
                let expr = a
                    .body
                    .as_expression()
                    .expect("an arrow body is a block or an expression");
                let mark = self.pre.len();
                let own = self.own_typed_ret();
                self.exit_wrap = true;
                self.exit_typed = own;
                let value = self.expr(expr);
                let value = self.ret_out(expr, value, own);
                out.extend(self.take_pre(mark, 1));
                out.push(format!("    return {}", value.code));
                self.observed.observe(ret, value.fact());
            }
            (FnSource::Decl(_), None) => {}
        }
        let writes = self.global_writes.pop().unwrap_or_default();
        self.let_writes.extend(writes.iter().cloned());
        if !writes.is_empty() {
            let names: Vec<String> = writes.iter().map(|n| self.globals[n].clone()).collect();
            out.insert(def_at, format!("    global {}", names.join(", ")));
        }
        // J103-UM1: a row is held to what the body does: a kept function awaits a kept function
        // (UM2: or runs work at once), a boundary crosses into one.
        if mode != AsyncMode::Erased
            && let (Some((_, _, _, 0)), FnSource::Decl(f)) = (self.async_fn, source)
        {
            match mode {
                AsyncMode::Kept => {
                    self.refuse(
                        f.span,
                        "async_kept row for a function that needs no event loop",
                    );
                }
                AsyncMode::Boundary => {
                    self.refuse(
                        f.span,
                        "async_boundary row for a function that awaits no kept function",
                    );
                }
                AsyncMode::Erased => {}
            }
        }
        // J103-UM2: a promise held in a const and never observed.
        if mode == AsyncMode::Kept {
            self.unobserved_at_end();
        }
        self.async_fn = saved_async_fn;
        self.async_concurrent = saved_concurrent;
        self.rets.pop();
        self.pop_scope();
        self.in_generator = saved_generator;
        self.yields = saved_yields;
        self.try_depth = saved_try;
        self.arguments_fn = saved_arguments;
        self.arguments_mapped = saved_mapped;
        if std::mem::replace(&mut self.arguments_value, saved_argval) && takes_args {
            out.insert(
                argobj_at,
                "    _js_argobj = _js_ob_arguments(_js_args)".to_string(),
            );
        }
        self.async_ret_depth = saved_async_ret;
        // J105-FM3 (FM1 spec 2.1): a declaration that reads its own `this` takes it keyword-only
        // (it has one body, untyped: `Sig::this`).
        let mut reads_this = false;
        self.new_target_read = false;
        if saved_this.is_some_and(|saved| self.leave_this_fn(saved)) {
            // `Sig::this` gave it one untyped body; a typed one would not hand `this` on.
            if self.typed || guard.is_some() {
                let span = match source {
                    FnSource::Decl(f) => f.span,
                    FnSource::Arrow(a) => a.span,
                };
                self.refuse(span, "this outside a class");
            }
            out[head_at] = with_this_param(&out[head_at]);
            out.push(format!("_js_this_fn({name})"));
            reads_this = true;
        }
        // J105-PMX (PMR B1): one that reads `new.target` takes it keyword-only.
        let reads_nt = std::mem::take(&mut self.new_target_read);
        if reads_nt {
            out[head_at] = with_keyword_param(&out[head_at], "_js_new_target=_JS_UNDEFINED");
            out.push(format!("_js_ob_new_target_fn({name})"));
        }
        // J105-PM1 (object model 6.1): a declaration `new` may construct: one that reads its own
        // `this`, or one the module uses as a constructor.
        if let FnSource::Decl(f) = source
            && !f.r#async
            && !f.generator
            && (reads_this
                || reads_nt
                || f.id.as_ref().is_some_and(|id| {
                    named_ctor(
                        &self.code_text(Span::new(0, self.src.len() as u32)),
                        id.name.as_str(),
                    )
                }))
        {
            out.push(format!("_js_ob_ctor_fn({name})"));
        }
        if pm {
            let at = if out.last().is_some_and(|l| l.starts_with("_js_this_fn(")) {
                out.len() - 1
            } else {
                out.len()
            };
            let yields = self.pm_yields > 0;
            let span = match source {
                FnSource::Decl(f) => f.span,
                FnSource::Arrow(a) => a.span,
            };
            self.pm_check_lambdas(&out[head_at..at], span);
            let wrapper = if agen {
                pm_agen_wrap(&mut out[head_at], name, false)
            } else {
                pm_async_wrap(&mut out[head_at], name, yields, false)
            };
            out.splice(at..at, wrapper);
        }
        self.pm_async = saved_pm;
        self.pm_yields = saved_pm_yields;
        self.pm_agen = saved_agen;
    }

    /// J87: bind each parameter to what the body may assume of it: its annotation's fact in the
    /// typed body, nothing anywhere else.
    fn bind_params(&mut self, params: &FormalParameters<'_>, facts: &[Option<Fact>]) {
        // J105-RF1: a parameter is bound to whatever a caller passes (`reflect.rs`, rule P.3).
        for p in &params.items {
            let mut ids = Vec::new();
            binding_ids(&p.pattern, &mut ids);
            for (_, name) in ids {
                self.reflect_binds.other(&name);
            }
        }
        if let Some(rest) = &params.rest {
            let mut ids = Vec::new();
            binding_ids(&rest.rest.argument, &mut ids);
            for (_, name) in ids {
                self.reflect_binds.other(&name);
            }
        }
        let host = self.ctx.promise_model && self.rets.len() == 1;
        for (i, p) in params.items.iter().enumerate() {
            if let BindingPattern::BindingIdentifier(id) = &p.pattern {
                let fact = facts.get(i).cloned().flatten().unwrap_or_default();
                self.bind_decl(id.name.as_str(), fact);
                self.declare_annotation(id.name.as_str(), p.type_annotation.as_deref());
                if host
                    && may_answer_promise(p.type_annotation.as_deref())
                    && let Some(key) = self.var_key(id.name.as_str())
                {
                    self.host_params.insert(key);
                }
            }
        }
        // ADLC B3 (#27), R2.14: a rest parameter is always a list (`rest_param_line`).
        if let Some(rest) = &params.rest
            && let BindingPattern::BindingIdentifier(id) = &rest.rest.argument
        {
            let fact = Fact {
                list: true,
                ..Fact::default()
            };
            self.bind_decl(id.name.as_str(), fact);
            self.declare_annotation(id.name.as_str(), rest.type_annotation.as_deref());
        }
    }

    /// J87: the hoisted UTF-16 views of the parameters, at the top of a body.
    fn hoist_params(
        &mut self,
        params: &FormalParameters<'_>,
        indent: usize,
        out: &mut Vec<String>,
    ) {
        for p in &params.items {
            if let BindingPattern::BindingIdentifier(id) = &p.pattern {
                self.hoist_line(id.name.as_str(), indent, out);
            }
        }
    }

    /// J87: a `return` of `fact` from the innermost body that records its returns.
    fn observe_return(&mut self, fact: Fact) {
        // J103-U3: a `return` of the nested `def` itself (not of a function nested in it).
        let depth = self.rets.len();
        if let Some((at, slot)) = self.ret_facts.last_mut()
            && *at == depth
        {
            *slot = Some(match slot.take() {
                Some(seen) => seen.meet(&fact),
                None => fact.clone(),
            });
        }
        if let Some(Some(key)) = self.rets.last().cloned() {
            self.observed.observe(key, fact);
        }
    }

    /// `if p is _JS_UNDEFINED: p = <default>` for each defaulted parameter, in order: JS applies a
    /// default when the argument is missing or `undefined`, evaluated at call time (J86).
    fn param_defaults(
        &mut self,
        params: &FormalParameters<'_>,
        names: &[(String, String)],
        indent: usize,
        out: &mut Vec<String>,
    ) {
        for (i, p) in params.items.iter().enumerate() {
            match &p.pattern {
                BindingPattern::BindingIdentifier(id) => {
                    let Some(init) = &p.initializer else {
                        continue;
                    };
                    // ADLC B3 (#27), R2.13: beside a pattern parameter, a default is held to the
                    // same scope rules (`param_default_hazard`).
                    if params.items.iter().any(|q| {
                        matches!(
                            q.pattern,
                            BindingPattern::ObjectPattern(_) | BindingPattern::ArrayPattern(_)
                        )
                    }) && let Some(span) = self.param_default_hazard(params, i)
                    {
                        self.refuse(
                            span,
                            "parameter default that reads a later binding or a body local",
                        );
                        continue;
                    }
                    let name = self.local_py(id.name.as_str());
                    let (value, defs) = self.default_value(init, indent + 1);
                    out.push(format!("{}if {name} is _JS_UNDEFINED:", pad(indent)));
                    out.extend(defs);
                    out.push(format!("{}{name} = {}", pad(indent + 1), value.code));
                }
                pattern => {
                    // ADLC B3 (#27), R2.13: params bind left to right, each default evaluated at
                    // call time, only for `undefined`; then the pattern unpacks the temporary.
                    let Some((_, spelled)) = names.get(i) else {
                        continue;
                    };
                    let temp = spelled.split('=').next().unwrap_or(spelled).to_string();
                    if let Some(span) = self.param_default_hazard(params, i) {
                        self.refuse(
                            span,
                            "parameter default that reads a later binding or a body local",
                        );
                        continue;
                    }
                    if let Some(init) = &p.initializer {
                        let (value, defs) = self.default_value(init, indent + 1);
                        out.push(format!("{}if {temp} is _JS_UNDEFINED:", pad(indent)));
                        out.extend(defs);
                        out.push(format!("{}{temp} = {}", pad(indent + 1), value.code));
                    }
                    // J105-MA2 (#51): an arrow a property default holds is a `def` before the
                    // pattern's lines (no statement drains `pre` here).
                    let saved_pre = std::mem::take(&mut self.pre);
                    let saved_indent = std::mem::replace(&mut self.cur_indent, indent);
                    let start = out.len();
                    self.pattern_ids.clear();
                    binding_ids(pattern, &mut self.pattern_ids);
                    match pattern {
                        BindingPattern::ObjectPattern(o) => {
                            self.object_pattern_decl(
                                o,
                                PatternSource::Param(&temp, false),
                                p.span,
                                indent,
                                out,
                            );
                        }
                        BindingPattern::ArrayPattern(a) => {
                            // V8 words a nullish array parameter differently after an object
                            // pattern one: not modelled, so a run-time refusal there.
                            let after_object = params.items[..i]
                                .iter()
                                .any(|q| matches!(q.pattern, BindingPattern::ObjectPattern(_)));
                            self.array_pattern_decl(
                                a,
                                PatternSource::Param(&temp, after_object),
                                p.span,
                                indent,
                                out,
                            );
                        }
                        _ => {}
                    }
                    self.cur_indent = saved_indent;
                    let pre = std::mem::replace(&mut self.pre, saved_pre);
                    out.splice(start..start, pre);
                }
            }
        }
    }

    /// J105-MA2 (#51): a parameter default lowered at `indent` (inside its `if p is
    /// _JS_UNDEFINED:`), with the `def`s it hoists (an arrow default is a nested `def` there, so it
    /// is made only when the argument is missing and closes over the parameters before it). No
    /// statement drains `pre` for a parameter, so the lines are returned to be emitted.
    fn default_value(&mut self, init: &Expression<'_>, indent: usize) -> (Py, Vec<String>) {
        let saved_pre = std::mem::take(&mut self.pre);
        let saved_indent = std::mem::replace(&mut self.cur_indent, indent);
        let value = self.expr(init);
        self.cur_indent = saved_indent;
        let defs = std::mem::replace(&mut self.pre, saved_pre);
        (value, defs)
    }

    /// ADLC B3 (#27), R2.13: the span of a default of pattern parameter `at` that JS reads in
    /// parameter scope but Python would read as another local: a binding a later parameter (or a
    /// later property of the same pattern) makes (a ReferenceError in JS), or a body local (the
    /// outer name in JS).
    fn param_default_hazard(&self, params: &FormalParameters<'_>, at: usize) -> Option<Span> {
        let mut bound: Vec<Vec<String>> = Vec::new();
        for p in &params.items {
            let mut names = Vec::new();
            binding_names(&p.pattern, &mut names);
            bound.push(names);
        }
        let mut param_names: HashSet<&str> = HashSet::new();
        for names in &bound {
            param_names.extend(names.iter().map(String::as_str));
        }
        let body_only: Vec<&String> = self
            .scopes
            .last()
            .into_iter()
            .flatten()
            .filter(|n| !param_names.contains(n.as_str()))
            .collect();
        let p = &params.items[at];
        let check = |default: &Expression<'_>, later: Vec<&String>| -> Option<Span> {
            let text = self.text(default.span());
            let reads = |n: &String| reads_ident(text, n);
            (later.into_iter().any(reads) || body_only.iter().copied().any(reads))
                .then(|| default.span())
        };
        let after: Vec<&String> = bound[at + 1..].iter().flatten().collect();
        if let Some(init) = &p.initializer {
            let own: Vec<&String> = bound[at].iter().chain(after.iter().copied()).collect();
            if let Some(span) = check(init, own) {
                return Some(span);
            }
        }
        if let BindingPattern::ObjectPattern(o) = &p.pattern {
            for (k, property) in o.properties.iter().enumerate() {
                let BindingPattern::AssignmentPattern(d) = &property.value else {
                    continue;
                };
                let mut later: Vec<String> = Vec::new();
                for rest in &o.properties[k..] {
                    binding_names(&rest.value, &mut later);
                }
                if let Some(rest) = &o.rest {
                    binding_names(&rest.argument, &mut later);
                }
                let later: Vec<&String> = later.iter().chain(after.iter().copied()).collect();
                if let Some(span) = check(&d.right, later) {
                    return Some(span);
                }
            }
        }
        None
    }

    /// ADLC B3 (#27), R2.13: the locals of a parameter list: the named parameters and every name a
    /// pattern parameter binds.
    fn param_locals(
        &mut self,
        params: &FormalParameters<'_>,
        names: &[(String, String)],
    ) -> HashSet<String> {
        let mut locals: HashSet<String> = names
            .iter()
            .filter(|(src, _)| !src.is_empty())
            .map(|(src, _)| src.clone())
            .collect();
        for p in &params.items {
            if matches!(
                p.pattern,
                BindingPattern::ObjectPattern(_) | BindingPattern::ArrayPattern(_)
            ) {
                let mut stack = vec![locals.clone()];
                self.declare_pattern(&p.pattern, false, &mut stack, &mut locals);
            }
        }
        locals
    }

    /// Parameter list: `(source name, python spelling)`. An optional parameter defaults to
    /// `undefined`, which is what JS passes for a missing argument.
    fn params(&mut self, params: &FormalParameters<'_>) -> Vec<(String, String)> {
        let mut names = Vec::new();
        // J105-FM2 (FM1 spec 5.2, probe p03): a parameter after the first default has one too
        // (`function b(x, y = 1, z)` was Python that does not parse); and (CM1's arity finding)
        // one JS may be called without (`param_defaulted`) reads `undefined` when it is missing.
        let js = self.js_source();
        let mut after_default = false;
        for p in &params.items {
            let defaulted = param_defaulted(p, js, after_default);
            after_default |= p.initializer.is_some();
            let BindingPattern::BindingIdentifier(id) = &p.pattern else {
                // ADLC B3 (#27), R2.13: an object or array pattern is a positional temporary the
                // body's first lines unpack (`param_defaults`), a default (`= {}`) applied to it
                // first. Any other form stays refused.
                if !matches!(
                    p.pattern,
                    BindingPattern::ObjectPattern(_) | BindingPattern::ArrayPattern(_)
                ) {
                    self.refuse(p.span, "destructuring parameter");
                }
                let temp = format!("_js_arg{}", self.tmp);
                self.tmp += 1;
                let spelled = if defaulted {
                    format!("{temp}=_JS_UNDEFINED")
                } else {
                    temp
                };
                names.push((String::new(), spelled));
                continue;
            };
            let py = self.claim_local(id.name.as_str(), id.span);
            let spelled = if defaulted {
                format!("{py}=_JS_UNDEFINED")
            } else {
                py
            };
            names.push((id.name.to_string(), spelled));
        }
        // ADLC B3 (#27), R2.14: `...name` is Python's `*name`; the body's first line makes it a
        // list (`rest_param_line`). Any other rest form (`...[a, b]`) stays refused.
        if let Some(rest) = &params.rest {
            match &rest.rest.argument {
                BindingPattern::BindingIdentifier(id) => {
                    let py = self.claim_local(id.name.as_str(), id.span);
                    names.push((id.name.to_string(), format!("*{py}")));
                }
                _ => {
                    self.refuse(rest.span, "rest parameter that is a destructuring pattern");
                }
            }
        }
        names
    }

    /// ADLC B3 (#27), R2.14: `name = list(name)`, the first line of a body whose last parameter is
    /// `...name`: Python hands the extra arguments over as a tuple, JS as a fresh mutable array.
    fn rest_param_line(&self, params: &FormalParameters<'_>, indent: usize, out: &mut Vec<String>) {
        if let Some(rest) = &params.rest
            && let BindingPattern::BindingIdentifier(id) = &rest.rest.argument
        {
            let py = self.local_py(id.name.as_str());
            out.push(format!("{}{py} = list({py})", pad(indent)));
        }
    }

    // ---------------------------------------------------------------- binding analysis

    fn collect_block(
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
                for d in &v.declarations {
                    self.declare_pattern(
                        &d.id,
                        v.kind == VariableDeclarationKind::Const,
                        stack,
                        all,
                    );
                }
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
                    self.declare_pattern(
                        &d.id,
                        v.kind == VariableDeclarationKind::Const,
                        stack,
                        all,
                    );
                }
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
                        self.declare_pattern(
                            &d.id,
                            v.kind == VariableDeclarationKind::Const,
                            stack,
                            all,
                        );
                    }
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
        if self.globals.contains_key(&name) || self.esm_namespaces.contains(&name) {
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
                        module: true,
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
    /// J105-NGX (NGR M1): a kept block binding of an `NG1_SCOPED_GLOBALS` name is refused if the Python
    /// function it is a local of (the body, nested functions included) names the global outside the scopes of
    /// its bindings of that name: one Python local per name per function, so that read would answer the
    /// binding instead of the global. Another function's read of the global is unaffected.
    fn block_shadow_reads(&mut self, whole: Span) {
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
        if NG1_SCOPED_GLOBALS.contains(&name) {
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

    fn declare_pattern(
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
        let enclosing = !own && self.enclosing_shadow(&name, id.span, start);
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

    fn resolve(&mut self, name: &str, span: Span) -> Py {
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
            return Py::atom(self.catch_params[index].1.clone());
        }
        if let Some(at) = self.scope_of(name, span.start) {
            for frame in &mut self.def_frames {
                if at < frame.scope {
                    frame.reads.insert(name.to_string());
                }
            }
            // J105-SC1: a shadowing binding read in its TDZ.
            if self.shadow_tdz(name, at, span) {
                return Py::atom(format!("_js_tdz({})", py_str(name)));
            }
            // J105-SCX (SCR M3): a read in another clause of the `switch` whose body declares it.
            if self.other_clause(name, span) {
                let py = self.local_py(name);
                return Py::atom(format!("_js_tdz_read({py}, {})", py_str(name)));
            }
            self.tdz_read = false;
            self.check_block_capture(name, at, span, true);
            if std::mem::take(&mut self.tdz_read) {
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
                .var_key(name)
                .is_some_and(|key| self.typed_arrays.contains(&key))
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
            return self.global_read(name, span, true);
        }
        if name == "undefined" {
            return Py {
                pure: true,
                is_undef: true,
                ..Py::atom("_JS_UNDEFINED")
            };
        }
        // J86: the two non-finite number globals.
        if name == "Infinity" || name == "NaN" {
            return Py {
                pure: true,
                is_num: true,
                is_double: true,
                ..Py::atom(if name == "NaN" {
                    "_JS_NAN"
                } else {
                    "_JS_INFINITY"
                })
            };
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
        if NG1_SCOPED_GLOBALS.contains(&name)
            && self.block_shadows.iter().any(|shadow| shadow.0 == name)
        {
            return Py::atom(name);
        }
        let construct = format!("global {name}");
        self.refuse(span, construct)
    }

    /// J105-MO1 (C01): `name` is `module`, `exports` or `require`, bound nowhere in this module,
    /// which Node runs as an ES module for certain (`esm::esm_for_certain`): no binding at all.
    /// J105-MO1 (C02): an export of a `node:` builtin module read as a value: its `position =
    /// "value"` row, if one holds; else refused (its rows are calls).
    fn node_import_value(&mut self, module: &str, export: &str, span: Span) -> Py {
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
    fn free_cjs_global(&self, name: &str, pos: u32) -> bool {
        matches!(name, "module" | "exports" | "require")
            && self.ctx.esm.esm_free
            && self.ctx.esm.cjs.is_none()
            && !self.globals.contains_key(name)
            && self.scope_of(name, pos).is_none()
            && !self.catch_params.iter().any(|(n, _)| n == name)
    }

    /// J105-SCX (MOR f13, f02): the innermost function scope whose binding of `name` a
    /// reference at `pos` reaches. A name the function binds only by block declarations (none of
    /// them shadowing one, which keeps the other binding in reach) is out of its reach outside
    /// those blocks: there it is an enclosing function's, the module's or an undeclared global.
    fn scope_of(&self, name: &str, pos: u32) -> Option<usize> {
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

    fn is_scoped(&self, name: &str) -> bool {
        self.scopes.iter().any(|scope| scope.contains(name))
    }

    fn is_local(&self, name: &str) -> bool {
        self.scopes.iter().any(|scope| scope.contains(name)) || self.globals.contains_key(name)
    }

    /// ADLC B3 (#27), R2.22: `structuredClone` or `globalThis.structuredClone`, the one global
    /// function value the subset knows (`typeof` of it is `"function"`).
    fn is_structured_clone(&self, e: &Expression<'_>) -> bool {
        match strip(e) {
            Expression::Identifier(id) => {
                id.name == "structuredClone" && self.is_host_global("structuredClone")
            }
            Expression::StaticMemberExpression(m) => {
                !m.optional
                    && m.property.name == "structuredClone"
                    && matches!(strip(&m.object), Expression::Identifier(o)
                        if o.name == "globalThis" && self.is_host_global("globalThis"))
            }
            _ => false,
        }
    }

    /// J105-FM2b (FM1 spec 8.1, probe p48): a hoisted function declaration `f` used (named) by a
    /// statement of its body before a `const` / `let` / `class` of the body it names is declared:
    /// JS reads that binding in its temporal dead zone if the call runs then (a catchable
    /// `ReferenceError`), Python an unbound free variable (a `NameError` no `catch` sees), so it is
    /// refused where it is first named. The scan is by text (a property of the same name counts):
    /// a refusal, never a different answer.
    fn tdz_hazard(&mut self, stmts: &[Statement<'_>], f: &Function<'_>) {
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

    /// J103-UX (F3): a top-level `const` of `stmts` bound to a promise (`is_promise_expr`, plus
    /// what the block itself makes one before it: a promise `const` read as an alias, the call
    /// of an async arrow it holds in a `const`, a chain on either).
    fn block_holds_promise(&self, stmts: &[Statement<'_>]) -> bool {
        let mut arrows: HashSet<&str> = HashSet::new();
        let mut promises: HashSet<&str> = HashSet::new();
        let mut found = false;
        for s in stmts {
            let Statement::VariableDeclaration(v) = s else {
                continue;
            };
            if v.kind != VariableDeclarationKind::Const {
                continue;
            }
            for d in &v.declarations {
                let (BindingPattern::BindingIdentifier(id), Some(init)) = (&d.id, &d.init) else {
                    continue;
                };
                if let Expression::ArrowFunctionExpression(a) = strip(init)
                    && a.r#async
                {
                    arrows.insert(id.name.as_str());
                } else if self.promise_init(init, &arrows, &promises) {
                    promises.insert(id.name.as_str());
                    found = true;
                }
            }
        }
        found
    }

    fn promise_init(
        &self,
        e: &Expression<'_>,
        arrows: &HashSet<&str>,
        promises: &HashSet<&str>,
    ) -> bool {
        match strip(e) {
            Expression::Identifier(id) if promises.contains(id.name.as_str()) => true,
            Expression::CallExpression(c) => match strip(&c.callee) {
                Expression::Identifier(id) if arrows.contains(id.name.as_str()) => true,
                Expression::StaticMemberExpression(m)
                    if matches!(m.property.name.as_str(), "then" | "catch" | "finally")
                        && self.promise_init(&m.object, arrows, promises) =>
                {
                    true
                }
                _ => self.is_promise_expr(e),
            },
            _ => self.is_promise_expr(e),
        }
    }

    /// A nested body: always at least one line.
    fn body(&mut self, s: &Statement<'_>, indent: usize, out: &mut Vec<String>) {
        let start = out.len();
        match s {
            Statement::BlockStatement(b) => self.block(&b.body, indent, out),
            other => self.stmt(other, indent, out),
        }
        if out.len() == start {
            out.push(format!("{}pass", pad(indent)));
        }
    }

    fn stmt(&mut self, s: &Statement<'_>, indent: usize, out: &mut Vec<String>) {
        // J88-2: an arrow function used as a value inside this statement is a nested `def`
        // emitted just before it (`pre`); a statement nested inside keeps its own.
        let start = out.len();
        let saved_pre = std::mem::take(&mut self.pre);
        let saved_indent = std::mem::replace(&mut self.cur_indent, indent);
        // ADLC B3 (#27): a statement lowered once, its expressions in JS order (no loop header).
        let updates = matches!(
            s,
            Statement::ExpressionStatement(_)
                | Statement::VariableDeclaration(_)
                | Statement::ReturnStatement(_)
                | Statement::ThrowStatement(_)
        );
        self.stmt_spans.push((s.span(), updates));
        let is_loop = matches!(
            s,
            Statement::WhileStatement(_)
                | Statement::DoWhileStatement(_)
                | Statement::ForStatement(_)
                | Statement::ForOfStatement(_)
                | Statement::ForInStatement(_)
        );
        if is_loop {
            let mut decls = HashMap::new();
            loop_decls(s, &mut decls);
            let body = match s {
                Statement::ForStatement(f) => Some((f.body.span().start, f.body.span().end)),
                _ => None,
            };
            self.loops.push(LoopFrame {
                decls,
                assigned: HashSet::new(),
                captures: Vec::new(),
                span: (s.span().start, s.span().end),
                body,
                assigned_at: Vec::new(),
                head_captures: Vec::new(),
            });
        }
        // J105-CF1: a loop carries the labels of the statement that labels it (none otherwise).
        let labels = is_loop.then(|| {
            let next = std::mem::take(&mut self.breaks.next_labels);
            std::mem::replace(&mut self.breaks.labels, next)
        });
        let finished = self.breaks.finished.len();
        // J105-SC1: a loop head's shadowing declarations, in force over the loop statement.
        let head = match s {
            Statement::ForStatement(_)
            | Statement::ForOfStatement(_)
            | Statement::ForInStatement(_)
            | Statement::SwitchStatement(_) => self.head_renames.get(&s.span().start).cloned(),
            _ => None,
        };
        // J105-SCX (SCR M3): a `switch` body's shadowing declarations, in force over the switch,
        // start as the TDZ mark (a clause may read one its clause has not declared yet).
        for (_, py) in head.iter().flatten() {
            if self.tdz_cells.contains(py) {
                out.push(format!("{}{py} = _JS_TDZ_MARK", pad(indent)));
            }
        }
        let undo = head.map(|renamed| self.enter_renames(renamed));
        self.stmt_inner(s, indent, out);
        if let Some(undo) = undo {
            self.exit_renames(undo);
        }
        if let Some(labels) = labels {
            self.breaks.labels = labels;
        }
        self.jump_checks(finished, start, indent, out);
        if is_loop {
            let frame = self.loops.pop().expect("pushed above");
            // J105-SC1: a closure over a `for (let ...;;)` head binding binds the iteration's
            // value; a write the body makes after the closure is made (or in a loop around both)
            // would reach JS's binding but not that copy.
            for (name, end, span, inner) in &frame.head_captures {
                let (start, stop) = frame.body.unwrap_or(frame.span);
                let late = frame.assigned_at.iter().any(|(n, e, at)| {
                    n == name
                        && e == end
                        && start <= *at
                        && *at < stop
                        && (*at > span.start || inner.iter().any(|(s, e)| s <= at && at < e))
                });
                if late {
                    self.ask_cell(name, *end);
                    let why = format!(
                        "it reads `{name}`, a `for (let ...;;)` head binding the body assigns after the function is made"
                    );
                    self.refuse_loop_def(*span, &why);
                }
            }
            for (name, end, span) in &frame.captures {
                let konst = frame.decls[name]
                    .iter()
                    .find(|d| d.end == *end)
                    .is_some_and(|d| d.is_const);
                if konst || !frame.assigned.contains(&(name.clone(), *end)) {
                    continue;
                }
                self.ask_cell(name, *end);
                let why = format!("it reads `{name}`, a `let` the loop assigns after declaring it");
                self.refuse_loop_def(*span, &why);
            }
        }
        self.stmt_spans.pop();
        self.cur_indent = saved_indent;
        let pre = std::mem::replace(&mut self.pre, saved_pre);
        if !pre.is_empty() {
            out.splice(start..start, pre);
        }
    }

    fn stmt_inner(&mut self, s: &Statement<'_>, indent: usize, out: &mut Vec<String>) {
        let p = pad(indent);
        match s {
            Statement::ExpressionStatement(e) => self.expr_statement(&e.expression, indent, out),
            // J105-G1A (row 1): `const C = class { ... }` in a function (`local_class`).
            Statement::VariableDeclaration(v)
                if local_class_binding(v)
                    .is_some_and(|(_, c)| self.local_classes.contains(&c.span.start)) =>
            {
                let (id, c) = local_class_binding(v).expect("matched above");
                let reassignable = v.kind != VariableDeclarationKind::Const;
                self.local_class(c, Some(id), reassignable, indent, out);
            }
            Statement::VariableDeclaration(v) => self.var_decl(v, indent, out),
            // J89-4a: in a generator, `return;` ends it; a value it would return is refused (no
            // compiled consumer reads it).
            Statement::ReturnStatement(r) if self.in_generator => {
                if r.argument.is_some() {
                    self.refuse(r.span, "return with a value in a generator function");
                } else {
                    out.push(format!("{p}return"));
                }
            }
            // J103-U4: a constructor's `return;` ends `__init__` (which answers `None`); a value
            // returned from an Error subclass's constructor is refused (JS would answer it from
            // `new`).
            Statement::ReturnStatement(r)
                if let Some((depth, is_error)) = self.ctor
                    && depth == self.rets.len()
                    && (is_error || r.argument.is_none()) =>
            {
                if r.argument.is_some() {
                    self.refuse(r.span, "return of a value in a constructor");
                } else {
                    out.push(format!("{p}return"));
                }
            }
            // J105-AS2: an async generator's `return v` awaits `v` (14.10.1, async); `return;`
            // does not.
            Statement::ReturnStatement(r)
                if self.pm_agen == Some(self.rets.len()) && r.argument.is_some() =>
            {
                let arg = r.argument.as_ref().expect("checked above");
                let value = self.expr(arg);
                self.observe_return(Fact::default());
                self.pm_yields += 1;
                out.push(format!("{p}return (yield {})", value.code));
            }
            // J105-SY2X (SY2R B1): a value returned from a base class's constructor. JS answers it from
            // `new` when it is an object, and from `new` of every class that extends this one (whose
            // `super()` it becomes); a primitive, and `this` itself, leave `this` the answer. Python's
            // `__init__` can answer neither (a `super().__init__()` drops it), so `this` and a
            // primitive end `__init__`, and an object other than `this` is refused at run time.
            Statement::ReturnStatement(r)
                if let Some((depth, _)) = self.ctor
                    && depth == self.rets.len()
                    && let Some(arg) = &r.argument =>
            {
                if matches!(strip_parens(arg), Expression::ThisExpression(_)) {
                    out.push(format!("{p}return"));
                } else {
                    let value = self.expr(arg);
                    match &mut self.ctor_answers {
                        Some((class, answers)) => {
                            *answers = true;
                            out.push(format!(
                                "{p}return _js_cls_ctor_return(self, {}, {class})",
                                value.code
                            ));
                        }
                        None => out.push(format!(
                            "{p}return _js_cls_ctor_return(self, {})",
                            value.code
                        )),
                    }
                }
            }
            Statement::ReturnStatement(r) => match &r.argument {
                Some(arg) => {
                    // J91-3 (#341): `return x` hands the caller `x` (`Seal::Return`).
                    self.seal_next(arg, Seal::Return);
                    let own = self.own_typed_ret();
                    self.exit_wrap = true;
                    self.exit_typed = own;
                    let value = self.expr(arg);
                    let value = self.ret_out(arg, value, own);
                    self.observe_return(value.fact());
                    self.unobserved_before(r.span);
                    // J105-FM3 (CMR M2): an async function's promise adopts a thenable returned.
                    let code = match self.async_ret_depth {
                        Some((depth, kept))
                            if depth == self.rets.len()
                                && may_be_thenable(arg, &value)
                                && !matches!(strip(arg), Expression::CallExpression(c)
                                    if self.is_async_callee(&c.callee)) =>
                        {
                            let helper = if kept { "_js_kept_return" } else { "_js_adopt" };
                            format!("{helper}({})", value.code)
                        }
                        _ => value.code,
                    };
                    out.push(format!("{p}return {code}"));
                }
                None => {
                    self.observe_return(Fact::default());
                    self.unobserved_before(r.span);
                    out.push(format!("{p}return _JS_UNDEFINED"));
                }
            },
            // J103-U3: `if (T) A else B`, `T` an `object_guard` on `x`: first the branch a `dict`
            // takes, under `x: dict`, then the statement as before, its `if` an `elif`. `T` reads
            // only `x` and calls only `Array.isArray`, so not evaluating it for a `dict` is not
            // observable.
            Statement::IfStatement(i)
                if let Some((key, x, when)) = self.object_guard(&i.test, i.span.start)
                    && let Some(taken) = if when {
                        Some(&i.consequent)
                    } else {
                        i.alternate.as_ref()
                    }
                    && stmt_size(taken) <= SPLIT_MAX_STATEMENTS =>
            {
                let (lines, gained) = self.dict_copy(&x, |me, lines| {
                    me.dict_branch(&key, &i.test, when, taken, indent, lines);
                });
                // A copy that read nothing as a `dict` is dropped: the statement as before.
                if gained {
                    out.extend(lines);
                }
                let start = out.len();
                let saved = self.dict_split_general.replace(i.span.start);
                self.stmt_inner(s, indent, out);
                self.dict_split_general = saved;
                if !gained {
                    return;
                }
                let head = format!("{p}if ");
                if out.get(start).is_some_and(|l| l.starts_with(&head)) {
                    out[start] = format!("{p}elif {}", &out[start][head.len()..]);
                } else {
                    // Not an `if` line first (a lowering that writes another statement): the
                    // general copy, as it is, under `else:`.
                    for line in &mut out[start..] {
                        if !line.is_empty() {
                            line.insert_str(0, "    ");
                        }
                    }
                    out.insert(start, format!("{p}else:"));
                    if out.len() == start + 1 {
                        out.push(format!("{p}    pass"));
                    }
                }
            }
            // J103-U2: `if (typeof x === 'number') N else O` (or `!==` with `N` the alternate):
            // `N` split on the exact type of `x` (`split_number`), then `O`.
            Statement::IfStatement(i)
                if let Some((key, x, positive)) = self.number_guard(&i.test)
                    && let Some(number) = if positive {
                        Some(&i.consequent)
                    } else {
                        i.alternate.as_ref()
                    }
                    && stmt_size(number) <= SPLIT_MAX_STATEMENTS =>
            {
                self.condition(&i.test);
                let narrow = positive.then_some(&i.test);
                self.split_number(key, &x, Region::Body(number), narrow, indent, out);
                let mark = self.narrow.len();
                if !positive {
                    out.push(format!("{p}else:"));
                    self.narrow_on(&i.test, true);
                    self.body(&i.consequent, indent + 1, out);
                    self.narrow.truncate(mark);
                    return;
                }
                let mut alternate = i.alternate.as_ref();
                while let Some(alt) = alternate {
                    if let Statement::IfStatement(next) = alt {
                        let test = self.condition(&next.test);
                        out.push(format!("{p}elif {test}:"));
                        self.narrow_on(&next.test, true);
                        self.body(&next.consequent, indent + 1, out);
                        self.narrow.truncate(mark);
                        alternate = next.alternate.as_ref();
                    } else {
                        out.push(format!("{p}else:"));
                        self.narrow_on(&i.test, false);
                        self.body(alt, indent + 1, out);
                        self.narrow.truncate(mark);
                        alternate = None;
                    }
                }
            }
            Statement::IfStatement(i) => {
                let test = self.condition(&i.test);
                out.push(format!("{p}if {test}:"));
                // J87: the consequent runs only when the test was true.
                let mark = self.narrow.len();
                self.narrow_on(&i.test, true);
                self.body(&i.consequent, indent + 1, out);
                self.narrow.truncate(mark);
                if let Some(alt) = &i.alternate
                    && !matches!(alt, Statement::IfStatement(_))
                {
                    out.push(format!("{p}else:"));
                    self.narrow_on(&i.test, false);
                    self.body(alt, indent + 1, out);
                    self.narrow.truncate(mark);
                    return;
                }
                let mut alternate = i.alternate.as_ref();
                while let Some(alt) = alternate {
                    if let Statement::IfStatement(next) = alt {
                        let test = self.condition(&next.test);
                        out.push(format!("{p}elif {test}:"));
                        // J103-U2: the consequent of an `else if` runs only when its test was true.
                        let mark = self.narrow.len();
                        self.narrow_on(&next.test, true);
                        self.body(&next.consequent, indent + 1, out);
                        self.narrow.truncate(mark);
                        alternate = next.alternate.as_ref();
                    } else {
                        out.push(format!("{p}else:"));
                        self.body(alt, indent + 1, out);
                        alternate = None;
                    }
                }
            }
            Statement::WhileStatement(w) => {
                let test = self.condition(&w.test);
                out.push(format!("{p}while {test}:"));
                self.breaks.push(BreakTarget::Loop);
                self.body(&w.body, indent + 1, out);
                self.breaks.pop();
            }
            // ADLC B3 (#27), R2.17.
            Statement::DoWhileStatement(w) => self.do_while(w, indent, out),
            // J86: `for (;;)` only; a C-style loop with a clause stays refused.
            Statement::ForStatement(f)
                if f.init.is_none() && f.test.is_none() && f.update.is_none() =>
            {
                out.push(format!("{p}while True:"));
                self.breaks.push(BreakTarget::Loop);
                self.body(&f.body, indent + 1, out);
                self.breaks.pop();
            }
            // J87-3: a C-style loop with a `let` init, a test and an assignment update.
            Statement::ForStatement(f) => self.c_for(f, indent, out),
            Statement::TryStatement(t) => self.try_stmt(t, indent, out),
            Statement::SwitchStatement(sw) => self.switch(sw, indent, out),
            // J87-3: `throw e` inside `catch (e)` rethrows what was caught, as it is.
            Statement::ThrowStatement(t)
                if matches!(strip(&t.argument), Expression::Identifier(id)
                    if self.catch_param(id.name.as_str()).is_some()) =>
            {
                let Expression::Identifier(id) = strip(&t.argument) else {
                    unreachable!("matched above")
                };
                let index = self.catch_param(id.name.as_str()).expect("matched above");
                let caught = self.catch_params[index].1.clone();
                self.unobserved_before(t.span);
                out.push(format!("{p}raise {caught}"));
            }
            Statement::ThrowStatement(t) => {
                let value = self.expr(&t.argument);
                self.unobserved_before(t.span);
                if self.is_error_construction(&t.argument) {
                    out.push(format!("{p}raise {}", value.code));
                } else if self.pm_async.is_some_and(|(d, _)| d == self.rets.len())
                    || self.pm_throw_depth == Some(self.rets.len())
                {
                    // J105-AS1 (a40): a package-mode async body rejects its promise with any
                    // value; a `catch` that would take a non-Error stays the `throw` refusal.
                    out.push(format!("{p}raise _js_p_throw({})", value.code));
                } else {
                    out.push(format!("{p}raise _js_throw({})", value.code));
                }
            }
            Statement::ForOfStatement(f) => self.for_of(f, indent, out),
            Statement::ForInStatement(f) => self.for_in(f, indent, out),
            Statement::BlockStatement(b) => self.block(&b.body, indent, out),
            Statement::BreakStatement(b) => {
                let label = b.label.as_ref().map(|l| l.name.as_str());
                self.jump(label, false, b.span, indent, out);
            }
            Statement::ContinueStatement(c) => {
                let label = c.label.as_ref().map(|l| l.name.as_str());
                self.jump(label, true, c.span, indent, out);
            }
            Statement::EmptyStatement(_) => {}
            Statement::TSTypeAliasDeclaration(_) | Statement::TSInterfaceDeclaration(_) => {}
            // J105-FM2: a hoisted one was made at the top of its body (`block`).
            Statement::FunctionDeclaration(f) if self.hoisted_fns.contains(&f.span.start) => {}
            Statement::FunctionDeclaration(f) => {
                self.refuse(f.span, "nested function declaration");
            }
            Statement::LabeledStatement(l) => self.labelled(l, indent, out),
            Statement::ClassDeclaration(c) if self.local_classes.contains(&c.span.start) => {
                self.local_class(c, None, false, indent, out);
            }
            other => {
                self.refuse(other.span(), statement_kind(other));
            }
        }
    }

    /// ADLC B3 (#27): `new Array(n).fill(v)` / `Array(n).fill(v)` (the builtin `Array`, one
    /// argument each): `_js_array_filled(n, v)`, `n` then `v` evaluated as JS evaluates them. A
    /// number `n` must be an array length (else Node's `RangeError: Invalid array length`) and
    /// gives `n` copies of `v`, never a hole; any other `n` is the one-element array `[n]`, filled:
    /// `[v]`. `new Array(n)` alone is `array_holey`.
    fn array_filled(&mut self, c: &CallExpression<'_>) -> Option<Py> {
        let Expression::StaticMemberExpression(m) = strip(&c.callee) else {
            return None;
        };
        if m.property.name != "fill" || m.optional || c.arguments.len() != 1 {
            return None;
        }
        let (callee, args) = match strip(&m.object) {
            Expression::NewExpression(n) => (&n.callee, &n.arguments),
            Expression::CallExpression(a) if !a.optional => (&a.callee, &a.arguments),
            _ => return None,
        };
        if !self.builtin_array(callee) || args.len() != 1 {
            return None;
        }
        let (Some(length), Some(value)) = (args[0].as_expression(), c.arguments[0].as_expression())
        else {
            return None;
        };
        let length = self.expr(length);
        let value = self.expr(value);
        Some(Py {
            is_list: true,
            pure: false,
            ..Py::atom(format!("_js_array_filled({}, {})", length.code, value.code))
        })
    }

    /// ADLC B3 (#27): `Object.prototype.hasOwnProperty.call(o, k)` (the builtin `Object`) is
    /// `Object.hasOwn(o, k)`: `_js_object_has_own`. The two convert `o` and `k` in the other order,
    /// which no one sees unless converting `k` runs code, so that form needs `k` proven a string or
    /// a number. J105-TF1: any other `k` is `_js_has_own(o, k)`, which converts `k` first
    /// (ToPropertyKey: an object's `toString` runs before a nullish `o` throws), as
    /// `hasOwnProperty` does.
    fn has_own_property_call(&mut self, c: &CallExpression<'_>) -> Option<Py> {
        let Expression::StaticMemberExpression(call) = strip(&c.callee) else {
            return None;
        };
        let Expression::StaticMemberExpression(has) = strip(&call.object) else {
            return None;
        };
        let Expression::StaticMemberExpression(proto) = strip(&has.object) else {
            return None;
        };
        if c.optional
            || call.optional
            || has.optional
            || proto.optional
            || call.property.name != "call"
            || has.property.name != "hasOwnProperty"
            || proto.property.name != "prototype"
            || !matches!(strip(&proto.object), Expression::Identifier(o) if o.name == "Object")
            || self.is_local("Object")
            || self.scopes.iter().any(|s| s.contains("Object"))
            || self.globals.contains_key("Object")
            || c.arguments.len() != 2
        {
            return None;
        }
        let (Some(object), Some(key)) = (
            c.arguments[0].as_expression(),
            c.arguments[1].as_expression(),
        ) else {
            return None;
        };
        let object = self.expr(object);
        let key = self.expr(key);
        let helper = if key.is_str || key.is_num {
            "_js_object_has_own"
        } else {
            "_js_has_own"
        };
        Some(Py {
            is_bool: true,
            ..Py::atom(format!("{helper}({}, {})", object.code, key.code))
        })
    }

    /// `callee` names the builtin `Array` (no binding of this module or scope shadows it).
    fn builtin_array(&self, callee: &Expression<'_>) -> bool {
        let Expression::Identifier(id) = strip(callee) else {
            return false;
        };
        // J105-FM4: or a `const` alias of it.
        if id.name != "Array" {
            return self.builtin_alias(id.name.as_str()).as_deref() == Some("Array");
        }
        !self.is_local("Array")
            && !self.scopes.iter().any(|s| s.contains("Array"))
            && !self.globals.contains_key("Array")
    }

    /// ADLC B3 (#27, owner ruling: a list that tracks its holes): `new Array(n)` / `Array(n)` (the
    /// builtin `Array`, one argument): `_js_array_holey(n)`, `n` holes (a `_JsHoleyArray`; Node's
    /// `RangeError` for an invalid length), or `[n]` for any other `n`. A hole reads as
    /// `undefined`; what tells a hole from `undefined` raises outside the subset at run time while
    /// any is left. The value carries no list fact of its own, but the list fact is
    /// `isinstance(v, list)` (`types.rs`), so one reaches it through `Array.isArray` narrowing, a
    /// return, parameter or element fact. Every inline path for a list either tests
    /// `type(xs) is list` (which a `_JsHoleyArray` fails, so it takes the runtime's helpers) or is
    /// hole-correct: the `every` / `some` / `filter` / `map` comprehension's `_js_bounded` /
    /// `_js_bounded_map` carry the hole test (J105-TF1X B1; `tests/holey_array.rs` holds the table).
    fn array_holey(
        &mut self,
        callee: &Expression<'_>,
        args: &oxc_allocator::Vec<'_, Argument<'_>>,
    ) -> Option<Py> {
        if !self.builtin_array(callee) || args.len() != 1 {
            return None;
        }
        let length = self.expr(args[0].as_expression()?);
        Some(Py {
            pure: false,
            ..Py::atom(format!("_js_array_holey({})", length.code))
        })
    }

    /// J105-SC1: take `name` out of every scope that binds it and, if it is a module-level name,
    /// out of the module tables (`mask_module`), with the renames in force for it, until
    /// `unhide_name`.
    fn hide_name(&mut self, name: &str) -> Hidden {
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

    fn unhide_name(&mut self, hidden: Hidden) {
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

    /// J103-UM2: `for await (const x of it)` in a kept function: `_JsForAwait` over an array
    /// literal (its members observed) or a call's answer (a list, or an async iterator), each step
    /// awaited as JS awaits it, and an iterator left early (break, return, a throw in the body)
    /// closed by the `async with` it is entered by (`__aexit__`: no `await` in an `except` or a
    /// `finally`, which mypyc 2.4.1 compiles losing the exception being handled).
    fn for_await(&mut self, f: &ForOfStatement<'_>, indent: usize, out: &mut Vec<String>) {
        let p = pad(indent);
        self.note_concurrent();
        let ForStatementLeft::VariableDeclaration(v) = &f.left else {
            self.refuse(f.left.span(), "for await over anything but a const name");
            return;
        };
        let id = match (v.kind, v.declarations.as_slice()) {
            (VariableDeclarationKind::Const, [d]) => match &d.id {
                BindingPattern::BindingIdentifier(id) => id,
                _ => {
                    self.refuse(v.span, "for await over anything but a const name");
                    return;
                }
            },
            _ => {
                self.refuse(v.span, "for await over anything but a const name");
                return;
            }
        };
        // The call's name as V8 prints it in its TypeError (`f(...)`), None for an array literal.
        let call = match strip(&f.right) {
            Expression::ArrayExpression(array) => {
                for element in &array.elements {
                    if let Some(e) = element.as_expression() {
                        self.promise_slots.insert(strip(e).span());
                    }
                }
                "None".to_string()
            }
            Expression::CallExpression(c) => {
                py_str(&format!("{}(...)", self.text(c.callee.span())))
            }
            other => {
                self.refuse(
                    other.span(),
                    "for await over anything but an array literal or a call",
                );
                return;
            }
        };
        let right = self.expr(&f.right);
        self.unobserved_before(f.span);
        let n = self.tmp;
        self.tmp += 1;
        let it = format!("_js_l{n}");
        let name = self.local_py(id.name.as_str());
        self.bind(id.name.as_str(), Fact::default());
        if let Some(key) = self.var_key(id.name.as_str()) {
            self.consts.insert(key);
        }
        out.push(format!(
            "{p}async with _JsForAwait({}, {call}) as {it}:",
            right.code
        ));
        out.push(format!("{p}    while True:"));
        out.push(format!("{p}        {name} = await {it}.next()"));
        out.push(format!("{p}        if {name} is _JS_DONE:"));
        out.push(format!("{p}            break"));
        self.breaks.push(BreakTarget::Loop);
        self.body(&f.body, indent + 2, out);
        self.breaks.pop();
    }

    /// J105-AS2 (async-model.md 6): `for await (const x of it)` in a package-mode async body (a
    /// generator): GetIterator async (`_js_p_fa_open`), each step's `next()` awaited
    /// (`(yield ...)`), its result checked (`_js_p_fa_step`). Left by a `break`, a `return` or a
    /// generator's return, the iterator's `return()` is awaited and its answer checked
    /// (`finally`); left by a JS throw, it is awaited and whatever it does dropped (`except`). A
    /// body dropped while suspended (GeneratorExit) closes nothing, as JS never resumes it.
    fn pm_for_await(&mut self, f: &ForOfStatement<'_>, indent: usize, out: &mut Vec<String>) {
        let p = pad(indent);
        // The head: one name, or an array pattern of names and holes (`[k, v]`, read through the
        // value's iterator, `_js_destructure`).
        let mut bound: Vec<(String, Option<String>)> = Vec::new();
        match &f.left {
            ForStatementLeft::VariableDeclaration(v)
                if v.kind != VariableDeclarationKind::Var && v.declarations.len() == 1 =>
            {
                match &v.declarations[0].id {
                    BindingPattern::BindingIdentifier(id) => {
                        bound.push((id.name.to_string(), None))
                    }
                    BindingPattern::ArrayPattern(pattern) if pattern.rest.is_none() => {
                        for element in &pattern.elements {
                            match element {
                                Some(BindingPattern::BindingIdentifier(id)) => {
                                    bound.push((id.name.to_string(), Some(String::new())))
                                }
                                None => bound.push((String::new(), Some(String::new()))),
                                _ => {
                                    self.refuse(v.span, "for await with this destructuring head");
                                    return;
                                }
                            }
                        }
                    }
                    _ => {
                        self.refuse(v.span, "for await with this destructuring head");
                        return;
                    }
                }
            }
            other => {
                self.refuse(
                    other.span(),
                    "for await over anything but a const or let name",
                );
                return;
            }
        }
        // A generator function's call iterates here as in a for-of (J89-4a).
        self.generator_call_ok = matches!(strip(&f.right), Expression::CallExpression(_));
        let right = self.expr(&f.right);
        self.generator_call_ok = false;
        let (text, call) = iter_operand_text(&f.right);
        let n = self.tmp;
        self.tmp += 1;
        let rec = format!("_js_fa{n}");
        let live = format!("_js_fa{n}x");
        let caught = format!("_js_fa{n}e");
        let closing = format!("_js_fa{n}c");
        let pattern = bound.first().is_some_and(|(_, p)| p.is_some());
        let mut names = Vec::new();
        for (js, _) in &bound {
            if js.is_empty() {
                names.push("_js_hole".to_string());
            } else {
                names.push(self.local_py(js));
                self.bind(js, Fact::default());
            }
        }
        self.pm_yields += 1;
        out.push(format!(
            "{p}{rec} = _js_p_fa_open({}, {text}, {call})",
            right.code
        ));
        out.push(format!("{p}{live} = False"));
        out.push(format!("{p}try:"));
        out.push(format!("{p}    while True:"));
        out.push(format!("{p}        {live} = False"));
        out.push(format!(
            "{p}        if _js_p_fa_step({rec}, (yield _js_p_fa_next({rec}))):"
        ));
        out.push(format!("{p}            break"));
        out.push(format!("{p}        {live} = True"));
        if pattern {
            out.push(format!(
                "{p}        {}{} = _js_destructure({rec}.value, {})",
                names.join(", "),
                if names.len() == 1 { "," } else { "" },
                names.len()
            ));
        } else {
            out.push(format!("{p}        {} = {rec}.value", names[0]));
        }
        let start = out.len();
        self.breaks.push(BreakTarget::Loop);
        self.body(&f.body, indent + 2, out);
        self.breaks.pop();
        if out.len() == start {
            out.push(format!("{p}        pass"));
        }
        out.push(format!("{p}except BaseException as {caught}:"));
        out.push(format!("{p}    if {live}:"));
        out.push(format!("{p}        {live} = False"));
        out.push(format!(
            "{p}        if _js_p_fa_exit({rec}, {caught}) == 1:"
        ));
        out.push(format!(
            "{p}            {closing} = _js_p_fa_close_quiet({rec})"
        ));
        out.push(format!("{p}            if {closing} is not None:"));
        out.push(format!("{p}                try:"));
        out.push(format!("{p}                    (yield {closing})"));
        out.push(format!("{p}                except Exception:"));
        out.push(format!("{p}                    pass"));
        out.push(format!(
            "{p}        elif _js_p_fa_exit({rec}, {caught}) == 2:"
        ));
        out.push(format!("{p}            {closing} = _js_p_fa_close({rec})"));
        out.push(format!("{p}            if {closing} is not None:"));
        out.push(format!(
            "{p}                _js_p_fa_closed((yield {closing}))"
        ));
        out.push(format!("{p}    raise"));
        out.push(format!("{p}finally:"));
        out.push(format!("{p}    if {live}:"));
        out.push(format!("{p}        {live} = False"));
        out.push(format!("{p}        {closing} = _js_p_fa_close({rec})"));
        out.push(format!("{p}        if {closing} is not None:"));
        out.push(format!("{p}            _js_p_fa_closed((yield {closing}))"));
    }

    /// An expression in a condition slot: a Python bool, through `_js_truthy` unless it already is.
    fn condition(&mut self, e: &Expression<'_>) -> String {
        self.allow_async_read(e);
        let value = self.peek(e);
        self.truthy(value, e).code
    }

    // ---------------------------------------------------------------- expressions

    fn expr(&mut self, e: &Expression<'_>) -> Py {
        if let Some(name) = self.substituted(e) {
            return Py::atom(name);
        }
        // J103-U4: `this.x`, `this.m()`, `this[k]` in the arguments of a constructor's `super(...)`.
        if self.before_super
            && let Some(span) = this_root(e)
        {
            return self.refuse(span, "this before super(...)");
        }
        // J105-FX4: an exit value's conditional or logical operator wraps its own branches; a
        // parenthesis or a type assertion passes the flag on to what it holds.
        let exit = std::mem::take(&mut self.exit_wrap);
        let typed = std::mem::take(&mut self.exit_typed);
        if matches!(
            e,
            Expression::ParenthesizedExpression(_)
                | Expression::TSAsExpression(_)
                | Expression::TSSatisfiesExpression(_)
                | Expression::TSNonNullExpression(_)
        ) {
            self.exit_wrap = exit;
            self.exit_typed = typed;
        } else {
            self.exit_now = exit;
            self.exit_typed_now = typed;
        }
        let since = self.fact_seq;
        let value = self.expr_inner(e);
        self.exit_now = false;
        self.exit_typed_now = false;
        self.hot(value, since)
    }

    /// J105-FX4: `e` lowered as a value that leaves where a Python caller or a container reads it
    /// as it stands (an element `push`, `unshift` or `splice` puts in an array, a `Map.set` key or
    /// value, a `Set.add` item, a property or element write): int-when-exact the way a returned
    /// value or an array literal's element is (`f64_out`), each branch of a conditional and each
    /// operand of `||`, `&&`, `??` on its own (`flag ? s : 1`, `s || 7`).
    fn exit_expr(&mut self, e: &Expression<'_>) -> Py {
        self.exit_expr_at(e, false)
    }

    /// J105-TF2: `exit_expr`, `typed_ret` true for a branch of a typed body's own `return`.
    fn exit_expr_at(&mut self, e: &Expression<'_>, typed_ret: bool) -> Py {
        let walrus = std::mem::take(&mut self.exit_walrus);
        self.exit_wrap = true;
        self.exit_typed = typed_ret;
        let value = self.expr(e);
        self.exit_wrap = false;
        self.exit_typed = false;
        if walrus && !typed_ret && self.typed && value.is_f64 && !value.top {
            return f64_walrus(value);
        }
        self.f64_out_at(e, value, typed_ret)
    }

    /// J105-TF2X: `exit_expr` of a statement-level store's value (`exit_walrus`).
    fn store_expr(&mut self, e: &Expression<'_>) -> Py {
        self.exit_walrus = self.typed;
        let value = self.exit_expr(e);
        self.exit_walrus = false;
        value
    }

    /// `o.k` (lifted out of `expr_inner` for ADLC B3 #27: a link of an optional chain).
    /// J105-FM2b (FM1 spec 5.5): the value a spread iterates; `...arguments` is a list of them.
    fn spread_value(&mut self, e: &Expression<'_>) -> Py {
        if self.is_arguments(e) && self.arguments_fn {
            return Py {
                is_list: true,
                ..Py::atom(format!("list({})", self.args_now()))
            };
        }
        self.expr(e)
    }

    /// J105-FM2b (FM1 spec 5.5): `e` is the identifier `arguments`, not a binding of the source.
    fn is_arguments(&self, e: &Expression<'_>) -> bool {
        matches!(strip(e), Expression::Identifier(id) if id.name == "arguments")
            && !self.is_scoped("arguments")
            && !self.globals.contains_key("arguments")
    }

    /// J105-FM2b (FM1 spec 5.5): `Array.from(arguments)` and
    /// `Array.prototype.slice.call(arguments, ...)`, a new array of them.
    fn arguments_call(&mut self, c: &CallExpression<'_>) -> Option<Py> {
        let first = c.arguments.first()?.as_expression()?;
        if !self.is_arguments(first)
            || self.is_scoped("Array")
            || self.globals.contains_key("Array")
        {
            return None;
        }
        let Expression::StaticMemberExpression(m) = strip(&c.callee) else {
            return None;
        };
        let array = |e: &Expression<'_>| matches!(strip(e), Expression::Identifier(id) if id.name == "Array");
        let from = m.property.name == "from" && array(&m.object) && c.arguments.len() == 1;
        let slice = m.property.name == "call"
            && c.arguments.len() <= 3
            && matches!(strip(&m.object), Expression::StaticMemberExpression(s)
                if s.property.name == "slice"
                    && matches!(strip(&s.object), Expression::StaticMemberExpression(p)
                        if p.property.name == "prototype" && array(&p.object)));
        if !(from || slice) || c.arguments.iter().any(|a| a.as_expression().is_none()) {
            return None;
        }
        if !self.arguments_fn {
            return Some(self.refuse(first.span(), "arguments read as a value"));
        }
        let all = format!("list({})", self.args_now());
        let mut codes = vec![all.clone()];
        for a in &c.arguments[1..] {
            let e = a.as_expression().expect("checked above");
            codes.push(self.expr(e).code);
        }
        let code = if from {
            all
        } else {
            format!("_js_m_slice({})", codes.join(", "))
        };
        Some(Py {
            is_list: true,
            ..Py::atom(code)
        })
    }

    fn expr_inner(&mut self, e: &Expression<'_>) -> Py {
        match e {
            Expression::BooleanLiteral(b) => Py {
                pure: true,
                ..Py::boolean(if b.value { "True" } else { "False" }, ATOM)
            },
            Expression::NullLiteral(_) => Py {
                pure: true,
                is_null: true,
                ..Py::atom("None")
            },
            Expression::NumericLiteral(n) => match py_number(n.value) {
                Some(code) => {
                    let prec = if code.starts_with('-') { UNARY } else { ATOM };
                    // J89-3: a literal Python spells as a float (`0.75`, `-0.0`, `1e+21`).
                    let is_f64 = code.contains(['.', 'e']);
                    // J91-1 (#341): a whole literal Python spells as an int (`py_number`: below
                    // 2**53, not -0) is a safe int, and one in `[0, IDX_MAX]` an index.
                    let is_int = !is_f64 && code.bytes().all(|b| b.is_ascii_digit());
                    let is_idx = is_int && n.value <= crate::types::IDX_MAX as f64;
                    Py {
                        is_num: true,
                        is_double: true,
                        is_f64,
                        is_int,
                        is_idx,
                        pure: true,
                        ..Py::new(code, prec)
                    }
                }
                None => self.refuse(n.span, "non-finite number literal"),
            },
            Expression::StringLiteral(s) => {
                let units: Vec<u16> = s.value.encode_utf16().collect();
                Py {
                    is_str: true,
                    pure: true,
                    safe_start: !units.first().is_some_and(|u| is_trail(*u)),
                    safe_end: !units.last().is_some_and(|u| is_lead(*u)),
                    ..Py::atom(py_str_utf16(units))
                }
            }
            Expression::TemplateLiteral(t) => self.template(t),
            Expression::Identifier(id) => {
                let name = id.name.as_str();
                // J103-UM3: an async arrow held for a host callback is handed to one, or to a kept
                // call's Promise-callable parameter in a kept body; a kept function is a value
                // only where a host callback is.
                if self.is_scoped(name) && self.host_arrows.contains(&self.local_base(name)) {
                    if self.callback_slots.contains(&id.span) || self.kept_args.contains(&id.span) {
                        return self.resolve(name, id.span);
                    }
                    return self.refuse(id.span, HOST_ARROW_READ_REFUSAL);
                }
                if !self.is_scoped(name)
                    && self.callback_slots.contains(&id.span)
                    && self.ctx.kept_fns.contains(name)
                {
                    return self.resolve(name, id.span);
                }
                if self.async_locals.contains(name) && self.kept_escape.contains(&id.span) {
                    return self.refuse(id.span, KEPT_BINDING_ESCAPE_REFUSAL);
                }
                // J103-UM2: a kept function's async arrow is only ever called; its promise held in
                // a const is read only where it is observed.
                if self.is_scoped(name) && self.kept_locals.contains(&self.local_base(name)) {
                    return self.refuse(id.span, "async function used as a value (it may only be called, as the operand of await)");
                }
                if self.is_scoped(name) && self.promise_locals.contains(&self.local_base(name)) {
                    if !self.promise_slots.contains(&id.span) {
                        return self.refuse(id.span, PROMISE_LOCAL_READ_REFUSAL);
                    }
                    self.consume_local(name);
                    // J103-UX (F3): observed here, so out of its block's live list.
                    if let Some(list) = self.live_of.get(&self.local_base(name)).cloned() {
                        let held = self.resolve(name, id.span);
                        return Py::atom(format!("_js_seen({list}, {})", held.code));
                    }
                }
                // J103-C1: an async function (or a Promise adapter) is only ever called, so every
                // call of it is seen and awaited; `Promise` itself is not in the subset.
                if !self.is_scoped(name) && self.async_fns.contains(name) && !self.ctx.promise_model
                {
                    return self.refuse(id.span, "async function used as a value (it may only be called, as the operand of await)");
                }
                // J103-CX: a Promise-callable binding is not aliased, stored or handed on unseen.
                // J105-AS2: in package mode it is an ordinary function value.
                if !self.ctx.promise_model
                    && self.async_locals.contains(name)
                    && !self.async_read_ok.contains(&id.span)
                {
                    return self.refuse(id.span, ASYNC_BINDING_REFUSAL);
                }
                if name == "Promise" && !self.is_local(name) {
                    return self.refuse(id.span, PROMISE_REFUSAL);
                }
                // J105-GE1: a `position = "value"` row of the global (`rows.rs`).
                if let Some(py) = self.pick_global_value(name, id.span) {
                    // J105-G1C (row 1): `Object` / `Reflect` as a value (`reflect_values.rs`).
                    self.note_reflective_value(name, id.span);
                    return py;
                }
                self.resolve(name, id.span)
            }
            Expression::ArrayExpression(a) => self.array(a),
            Expression::ObjectExpression(o) => self.object(o),
            Expression::BinaryExpression(b) => self.binary(b),
            Expression::LogicalExpression(l) => self.logical(l),
            Expression::UnaryExpression(u) => self.unary(u),
            Expression::ConditionalExpression(c) => {
                // J94-5P (G6-12): `Object.hasOwn(o, k) ? o[k] : undefined`, `o` and `k` names or
                // literals read twice by the source itself: `_js_own_get(o, k)`, the own value or
                // `undefined` (`dict.get` for a plain object and a `str` key, else the test and the
                // read as written here).
                if let Some((object, key)) = self.own_read(c) {
                    let (o, k) = (self.expr(object), self.expr(key));
                    if simple_operand(&o.code) && simple_operand(&k.code) {
                        return Py::atom(format!("_js_own_get({}, {})", o.code, k.code));
                    }
                }
                let exit = std::mem::take(&mut self.exit_now);
                let typed = std::mem::take(&mut self.exit_typed_now);
                self.allow_async_read(&c.test);
                let test = self.expr(&c.test);
                let test = self.truthy(test, &c.test);
                // J90-P: each branch under what the test being true (false) proves.
                let depth = self.narrow.len();
                self.narrow_on(&c.test, true);
                let yes = self.branch_out(&c.consequent, exit, typed);
                self.narrow.truncate(depth);
                self.narrow_on(&c.test, false);
                let no = self.branch_out(&c.alternate, exit, typed);
                self.narrow.truncate(depth);
                let code = Py::new(
                    format!("{} if {} else {}", yes.at(OR), test.at(OR), no.at(TERNARY)),
                    TERNARY,
                );
                yes.meet_into(&no, code)
            }
            Expression::CallExpression(c) => {
                let py = self.call(c);
                // J105-ASX (ASR M1): a host callback's answer is checked where it is made.
                if !self.host_params.is_empty()
                    && let Expression::Identifier(id) = strip(&c.callee)
                    && self
                        .var_key(id.name.as_str())
                        .is_some_and(|key| self.host_params.contains(&key))
                {
                    return Py::atom(format!("_js_host_answer({})", py.code));
                }
                py
            }
            Expression::NewExpression(n) => self.new_expr(n),
            Expression::StaticMemberExpression(m) => self.static_member(m),
            Expression::ComputedMemberExpression(m) => self.computed_member(m),
            Expression::RegExpLiteral(r) => self.regex(r),
            Expression::ParenthesizedExpression(p) => self.expr(&p.expression),
            // J103-CX: a cast's object type is held to `check_inline_async` as an annotation is.
            Expression::TSAsExpression(x) => {
                self.check_inline_async(&x.type_annotation, x.span);
                self.expr(&x.expression)
            }
            Expression::TSSatisfiesExpression(x) => {
                self.check_inline_async(&x.type_annotation, x.span);
                self.expr(&x.expression)
            }
            Expression::TSNonNullExpression(x) => self.expr(&x.expression),
            Expression::TSTypeAssertion(x) => {
                self.check_inline_async(&x.type_annotation, x.span);
                self.expr(&x.expression)
            }
            Expression::TSInstantiationExpression(x) => self.expr(&x.expression),
            // J88-2: an arrow used as a value (passed to a function, say) is a nested `def` emitted
            // before the statement, which closes over the enclosing locals as the arrow does;
            // refused inside a callback lambda (whose parameters the `def` could not see) and,
            // by `nested_def`, inside a loop.
            // J105-AS2: a timer's callback runs later, as a promise handler does.
            Expression::ArrowFunctionExpression(a)
                if self.timer_args.contains(&a.span) && a.body.as_expression().is_some() =>
            {
                self.handler(a)
            }
            Expression::ArrowFunctionExpression(a) => self.hoisted_arrow(a),
            Expression::ThisExpression(t) => {
                if self.before_super {
                    self.refuse(t.span, "this before super(...)")
                } else if let Some((class, _)) = &self.static_this {
                    // J105-SY1 (row 2): in a static initializer or block, `this` is the class.
                    Py {
                        pure: true,
                        ..Py::atom(class.clone())
                    }
                } else if self.class_ctx.is_some() {
                    Py {
                        pure: true,
                        ..Py::atom("self")
                    }
                } else if let Some(frame) = self.this_frames.last_mut() {
                    // J105-FM3 (FM1 spec 3.1): a non-arrow function's own `this`, which the call
                    // site passes as `_js_this` (`undefined` when it passes none).
                    match frame {
                        Some(own) => {
                            *own = true;
                            // J105-FMX (function-model.md 4.2): in sloppy code a call without an
                            // object receiver gives `globalThis` or a boxed primitive, neither
                            // modelled: a loud stop when that happens.
                            if self.sloppy_at(t.span.start) {
                                return Py::atom("_js_sloppy_this(_js_this)");
                            }
                            Py {
                                pure: true,
                                ..Py::atom("_js_this")
                            }
                        }
                        None => self.refuse(t.span, "this outside a class"),
                    }
                } else {
                    self.module_this(t.span)
                }
            }
            // J103-C1: `await e` is `e`. Under the subset every async call is the operand of an
            // `await` (`call`), so the call has run to its end, effects and throw included, before
            // anything after the `await` runs, on Node as in Python.
            Expression::AwaitExpression(a) => {
                // J105-ASX (ASR B1): in package mode a module-level statement's `await` (its
                // `_js_top<n>` body) is one too: the erased lowering would drop it.
                if self.rets.is_empty()
                    || (self.ctx.promise_model && self.top_statement_rets == self.rets.len())
                {
                    return self.top_level_await(a);
                }
                // J105-AS1: package mode: the body is a generator, `await` a `yield`.
                if let Some(py) = self.pm_await(a) {
                    return py;
                }
                // J103-UM2: the async functions whose body awaits (an erased one runs its awaits
                // at once in Python), observed only where a kept function could wait on one.
                if !self.ctx.kept_fns.is_empty()
                    && let Some((f, _)) = &self.cur_fn
                {
                    self.observed.awaiting.insert(f.clone());
                }
                let depth = self.rets.len();
                if matches!(self.async_fn, Some((AsyncMode::Kept, at, _, _)) if at == depth) {
                    // The operand is where a kept function observes a promise.
                    self.promise_slots.insert(strip(&a.argument).span());
                    if self.async_concurrent {
                        return self.concurrent_await(a);
                    }
                    // J103-UM3: the await of a call through a Promise-callable binding is a real
                    // one (`concurrent_await`): the function runs work at once.
                    if let Expression::CallExpression(c) = strip(&a.argument)
                        && self.is_promise_binding(&c.callee)
                    {
                        self.note_concurrent();
                    }
                }
                let saved = self.awaited_call.take();
                let mut kept = false;
                if let Expression::CallExpression(c) = strip(&a.argument) {
                    self.awaited_call = Some(c.span);
                    kept = self.is_kept_callee(&c.callee);
                    if kept {
                        self.note_kept_edge(&c.callee);
                    }
                }
                let value = self.expr(&a.argument);
                self.awaited_call = saved;
                if !kept {
                    // J103-UX3 (M2): erased, the await of a call through a VALUE (a
                    // Promise-callable parameter, a field, a local) is the call itself. In a host
                    // file that keeps functions that value may be an `async def` (the one a kept
                    // chain is handed): its coroutine is run to its end where a boundary awaits it
                    // (`_js_cross`: the boundary's row names the crossing), and refused anywhere
                    // else (`_js_erased`), never left un-awaited.
                    if self.ctx.mixed
                        && let Expression::CallExpression(c) = strip(&a.argument)
                        && self.calls_a_value(&c.callee)
                    {
                        let depth = self.rets.len();
                        let crossing = matches!(
                            self.async_fn,
                            Some((AsyncMode::Boundary, at, ..)) if at == depth
                        );
                        let helper = if crossing { "_js_cross" } else { "_js_erased" };
                        return Py::atom(format!("{helper}({})", value.code));
                    }
                    // J105-FM3 (CMR M2): `await` of a value that may be a thenable (an object
                    // whose `then` is a function) calls its `then` (`_js_adopt`); a compiled
                    // async function's answer was adopted by its own `return`.
                    let async_call = matches!(strip(&a.argument), Expression::CallExpression(c)
                        if self.is_async_callee(&c.callee));
                    if !async_call && may_be_thenable(&a.argument, &value) {
                        return self.adopt(value);
                    }
                    return value;
                }
                // J103-UM1: the call answers a coroutine. A kept function awaits it; a boundary
                // runs it to its end (`_js_run_sync`); any other function may not reach it.
                let depth = self.rets.len();
                let lambdas = self.lambda_caps.len();
                match &mut self.async_fn {
                    Some((AsyncMode::Kept, at, open, n)) if *at == depth => {
                        if lambdas > *open {
                            return self.refuse(a.span, KEPT_IN_LAMBDA_REFUSAL);
                        }
                        *n += 1;
                        Py::atom(format!("(await {})", value.code))
                    }
                    Some((AsyncMode::Boundary, at, _, n)) if *at == depth => {
                        *n += 1;
                        Py::atom(format!("_js_run_sync({})", value.code))
                    }
                    _ => {
                        // J103-UM5: a kept export of another module is named by its module.
                        let from = match strip(&a.argument) {
                            Expression::CallExpression(c) => match strip(&c.callee) {
                                Expression::Identifier(id) if !self.is_scoped(id.name.as_str()) => {
                                    self.kept_imports.get(id.name.as_str()).cloned()
                                }
                                _ => None,
                            },
                            _ => None,
                        };
                        match from {
                            Some(module) => self.refuse(a.span, kept_import_in_erased(&module)),
                            None => self.refuse(a.span, KEPT_IN_ERASED_REFUSAL),
                        }
                    }
                }
            }
            Expression::YieldExpression(y) if self.pm_agen == Some(self.rets.len()) => {
                self.pm_agen_yield(y)
            }
            Expression::YieldExpression(y) => self.refuse(y.span, "yield"),
            // J105-SY1 (rows 3-4): `o.#x` and `#x in o`.
            Expression::PrivateFieldExpression(p) => self.private_read(p),
            Expression::PrivateInExpression(p) => self.private_in(p),
            Expression::ClassExpression(c) => self.class_value(c),
            Expression::FunctionExpression(f) => self.function_value(f),
            // J105-FM2 (FM1 spec 5.6): a function that is not a class constructor is never called
            // with `new` in the subset (1.2), so its `new.target` is `undefined`. In a class
            // (where an arrow reads its constructor's) the refusal stays.
            Expression::NewTarget(_) if self.ctor.is_none() && !self.rets.is_empty() => {
                // J105-PM2 (object model 6.1): since J105-PM1 a function may be called with `new`
                // (`_js_ob_construct`). J105-PMX (PMR B1): its `new.target` is the keyword-only
                // `_js_new_target` only `new` passes (a call, `F.call(this)` inside another
                // constructor, a method called from it: `undefined`); an arrow reads the
                // enclosing function's. A static method's is `undefined`.
                let depth = self.this_frames.len();
                match self.new_target_frames.last_mut() {
                    Some((at, read)) if *at == depth => {
                        *read = true;
                        Py::atom("_js_new_target")
                    }
                    _ => Py::atom("_JS_UNDEFINED"),
                }
            }
            Expression::AssignmentExpression(a) => self.assign_expr(a),
            Expression::UpdateExpression(u) => self.update_expr(u),
            Expression::ChainExpression(c) => self.chain(c),
            Expression::SequenceExpression(s) => self.sequence(s),
            Expression::TaggedTemplateExpression(t) => self.refuse(t.span, "tagged template"),
            // J86: a BigInt is `_JsBigInt` (exact, never equal to a number).
            // J103-U2: a fresh `_JsBigInt` itself (`types::Fact::big`).
            Expression::BigIntLiteral(b) => Py {
                pure: true,
                is_big: true,
                is_bigint: true,
                ..Py::atom(format!("_JsBigInt({})", b.value.as_str()))
            },
            other => self.refuse(other.span(), "expression"),
        }
    }

    fn args(
        &mut self,
        args: &[Argument<'_>],
        callback: Option<usize>,
        spread_ok: bool,
    ) -> Option<Vec<String>> {
        let lowered = self.args_py(args, callback, spread_ok)?;
        Some(lowered.into_iter().map(|a| a.code).collect())
    }

    /// The arguments lowered, with what each proves (J87). A spread argument's code starts `*`.
    fn args_py(
        &mut self,
        args: &[Argument<'_>],
        callback: Option<usize>,
        spread_ok: bool,
    ) -> Option<Vec<Py>> {
        let spread_list = std::mem::take(&mut self.spread_list);
        let spread_call = std::mem::take(&mut self.spread_call);
        let exit_from = self.exit_args.take();
        let walrus = std::mem::take(&mut self.exit_walrus_args);
        let mut out = Vec::new();
        for (i, arg) in args.iter().enumerate() {
            let Some(e) = arg.as_expression() else {
                // J105-FM2b (FM1 spec 5.5): `f(...arguments)` passes them as they came.
                if let Argument::SpreadElement(spread) = arg
                    && (spread_call || spread_ok)
                    && self.is_arguments(&spread.argument)
                    && self.arguments_fn
                {
                    out.push(Py::atom(format!("*{}", self.args_now())));
                    continue;
                }
                if let Argument::SpreadElement(spread) = arg
                    && (spread_call || spread_ok)
                {
                    // ADLC B3 (#27), R2.14: `f(...xs)` iterates `xs` as JS does (`_js_spread_args`),
                    // in order with the other arguments; V8 words a null or undefined `xs` with the
                    // source text of the spread (as `callee_text` prints it) when it is the last
                    // argument, and without it otherwise.
                    self.generator_call_ok =
                        matches!(strip(&spread.argument), Expression::CallExpression(_));
                    self.seal_next(&spread.argument, Seal::Use);
                    let value = self.expr(&spread.argument);
                    self.generator_call_ok = false;
                    // `a.splice(i, n, ...xs)` takes an array proven to be one.
                    if spread_list && !value.is_list {
                        self.refuse(spread.span, "spread of a value not proven an array");
                        return None;
                    }
                    let text =
                        callee_text(&spread.argument).map_or("None".to_string(), |t| py_str(&t));
                    let last = if i + 1 == args.len() { "True" } else { "False" };
                    out.push(Py::atom(format!(
                        "*_js_spread_args({}, {text}, {last})",
                        value.code
                    )));
                    continue;
                }
                self.refuse(arg.span(), "spread argument");
                return None;
            };
            if callback == Some(i) {
                // J105-FM3: a `thisArg` reaches a function that reads `this` (an arrow ignores it).
                let this = self.callback_this.take();
                let with_this = |code: String| match &this {
                    Some(t) => format!("_js_with_this({code}, {t})"),
                    None => code,
                };
                match strip(e) {
                    Expression::ArrowFunctionExpression(a) => {
                        self.sync_slot = self.slot_sync;
                        let value = self.callback(a);
                        self.sync_slot = false;
                        out.push(value);
                    }
                    // J105-FM2 (FM1 spec 3.4): a function expression is the loose nested `def`
                    // a block-bodied arrow is (`function_value`); it reads no `this`, so the
                    // `thisArg` a callback method passes is not observed.
                    Expression::FunctionExpression(f) => {
                        self.sync_slot = self.slot_sync;
                        let value = self.function_value(f);
                        self.sync_slot = false;
                        if this.is_some() && value.code != "None" {
                            out.push(Py::atom(with_this(value.code)));
                        } else {
                            out.push(value);
                        }
                    }
                    // J88-2: a module function by name (`rows.map(dumpsLine)`): called with as
                    // many of the callback's arguments as it declares parameters, as JS binds
                    // them (the rest JS passes are ignored by a function that declares none).
                    Expression::Identifier(id)
                        if !self.is_scoped(id.name.as_str())
                            && self.sigs.contains_key(id.name.as_str())
                            && !self.generator_fns.contains(id.name.as_str()) =>
                    {
                        // J105-FM2b: one that reads `arguments` is passed every argument.
                        let n = if self.sigs[id.name.as_str()].arguments {
                            0
                        } else {
                            self.sigs[id.name.as_str()].params.len()
                        };
                        let callee = self.resolve(id.name.as_str(), id.span);
                        let args: Vec<String> =
                            (0..n).map(|k| format!("_js_a{k}=_JS_UNDEFINED")).collect();
                        let pass: Vec<String> = (0..n).map(|k| format!("_js_a{k}")).collect();
                        // DR-T13F1: a rest parameter takes every argument the slot passes beyond
                        // the declared ones.
                        let rest = self.sigs[id.name.as_str()].rest
                            || self.sigs[id.name.as_str()].arguments;
                        let mut params = args;
                        let mut pass = pass;
                        if let Some(t) = this.as_ref().filter(|_| self.sigs[id.name.as_str()].this)
                        {
                            pass.push(format!("_js_this={t}"));
                        }
                        if rest {
                            params.push("*_js_rest".to_string());
                            pass.push("*_js_rest".to_string());
                        } else {
                            params.push("*_".to_string());
                        }
                        out.push(Py::new(
                            format!(
                                "lambda {}: {}({})",
                                params.join(", "),
                                callee.code,
                                pass.join(", ")
                            ),
                            LAMBDA,
                        ));
                    }
                    // ADLC B3 (#27): a one-argument `Math` function by name (`xs.map(Math.abs)`):
                    // called with the callback's first argument, the rest ignored as JS's
                    // `Math.abs` ignores them.
                    Expression::StaticMemberExpression(m)
                        if matches!(strip(&m.object), Expression::Identifier(o) if o.name == "Math")
                            && !self.is_local("Math")
                            && !self.scopes.iter().any(|s| s.contains("Math"))
                            && !self.globals.contains_key("Math")
                            && let Some(helper) = dictionary::active()
                                .static_call("Math", m.property.name.as_str())
                                .filter(|row| row.min_max() == (1, 1))
                                .map(|row| row.helper()) =>
                    {
                        out.push(Py::new(
                            format!("lambda _js_a0=_JS_UNDEFINED, *_: {helper}(_js_a0)"),
                            LAMBDA,
                        ));
                    }
                    // J105-FM2 row 3 (FM1 spec 3.4): a builtin function by name (`xs.map(String)`,
                    // `xs.map(parseInt)`): its call row's helper, called with as many of the
                    // callback's arguments as the builtin takes, as JS passes them (`parseInt`
                    // reads the index as its radix: `1,NaN,NaN`).
                    Expression::Identifier(id)
                        if !self.is_scoped(id.name.as_str())
                            && !self.globals.contains_key(id.name.as_str())
                            && matches!(
                                id.name.as_str(),
                                "String"
                                    | "Number"
                                    | "Boolean"
                                    | "parseInt"
                                    | "parseFloat"
                                    | "isNaN"
                                    | "isFinite"
                            )
                            && let Some(row) =
                                dictionary::active().rows_of(id.name.as_str()).find(|row| {
                                    matches!(
                                        row.guard.position(),
                                        None | Some(dictionary::Position::Call)
                                    ) && !row.guard.typed()
                                })
                            && row.min_max().1 >= 1 =>
                    {
                        let n = row.min_max().1;
                        // J105-FMX (m3): `String` called on a Symbol answers its descriptive
                        // string, which ToString (`_js_str`, also `+`'s) refuses.
                        let helper = if id.name == "String" {
                            "_js_fx_string".to_string()
                        } else {
                            row.helper().to_string()
                        };
                        let params: Vec<String> =
                            (0..n).map(|k| format!("_js_a{k}=_JS_UNDEFINED")).collect();
                        let pass: Vec<String> = (0..n).map(|k| format!("_js_a{k}")).collect();
                        out.push(Py::new(
                            format!(
                                "lambda {}, *_: {helper}({})",
                                params.join(", "),
                                pass.join(", ")
                            ),
                            LAMBDA,
                        ));
                    }
                    // J105-FM2 row 3 (FM1 spec 3.4): a function value by name (a parameter, a local,
                    // a module binding that holds one): handed over as it is, cut to the arguments
                    // it declares (`_js_callback`, `_js_loosen`); a value that is not a
                    // function is a loud stop, not Python's own TypeError.
                    Expression::Identifier(id)
                        if (self.is_scoped(id.name.as_str())
                            || self.self_name(id.name.as_str()).is_some()
                            || self.globals.contains_key(id.name.as_str()))
                            && !self.generator_fns.contains(id.name.as_str()) =>
                    {
                        let value = self.expr(e);
                        out.push(Py::atom(format!("_js_callback({})", with_this(value.code))));
                    }
                    // J105-FM4 (FM1 spec 7.1): any other builtin with a value row by name
                    // (`xs.map(encodeURIComponent)`): its value object, which takes the arguments
                    // its JS function declares (`_JsBuiltin`); a class is a loud stop.
                    Expression::Identifier(id)
                        if self.builtin_named(id.name.as_str()).is_some() =>
                    {
                        let value = self.expr(e);
                        if value.code == "None" {
                            return None;
                        }
                        out.push(Py::atom(format!("_js_callback({})", value.code)));
                    }
                    // J105-FM3: a call's answer (`xs.map(f.bind(t))`), checked as a function value.
                    Expression::CallExpression(_) => {
                        let value = self.expr(e);
                        if value.code == "None" {
                            return None;
                        }
                        out.push(Py::atom(format!("_js_callback({})", with_this(value.code))));
                    }
                    // J105-FM2b row 5 (FM1 spec 3.4, 6.1): a member read as a callback
                    // (`keys.sort(options.sort)`, `.sort(ctx.sortMapEntries)`): the property's value,
                    // read where JS reads it (a method of a proven receiver stays refused by the
                    // read); a function value of the subset reads no `this`. `undefined` is the
                    // default order in a `sort` slot; anything else not a function is a loud stop.
                    Expression::StaticMemberExpression(m)
                        if !m.optional
                            && !self.class_this(&m.object)
                            && !matches!(strip(&m.object), Expression::Super(_))
                            && !matches!(strip(&m.object), Expression::Identifier(o)
                                if !self.is_scoped(o.name.as_str())
                                    && !self.globals.contains_key(o.name.as_str())) =>
                    {
                        let value = self.expr(e);
                        let sort = if self.callback_sort { "True" } else { "False" };
                        out.push(Py::atom(format!(
                            "_js_callback_member({}, {sort})",
                            with_this(value.code)
                        )));
                    }
                    other => {
                        self.refuse(
                            other.span(),
                            "callback that is not an inline arrow function",
                        );
                        return None;
                    }
                }
            } else if exit_from.is_some_and(|from| i >= from) {
                self.exit_walrus = walrus;
                out.push(self.exit_expr(e));
                self.exit_walrus = false;
            } else {
                out.push(self.expr(e));
            }
        }
        Some(out)
    }

    /// An inline arrow passed as a callback: a lambda that also swallows the index and array JS
    /// passes after the element. A parameter may be an array pattern of names (J86), read through
    /// the iterator as a declaration's pattern is.
    fn callback(&mut self, a: &ArrowFunctionExpression<'_>) -> Py {
        if a.r#async {
            // J103-UM2: a kept function's async arrow handed to a combinator's `.map` or as a
            // promise handler.
            if self.in_kept() && self.promise_slots.contains(&a.span) {
                return self.async_callback(a);
            }
            // J105-AS2: in package mode an async arrow is a function value: the nested `def` an
            // arrow used as a value is (a lambda cannot hold a generator body).
            if self.ctx.promise_model && !self.in_kept() {
                if self.in_callback > 0 || self.scopes.is_empty() && !self.module_init {
                    return self.refuse(a.span, "async arrow function inside a callback");
                }
                return self.hoisted_arrow(a);
            }
            let construct = if self.in_kept() {
                KEPT_ASYNC_ARROW_REFUSAL.to_string()
            } else {
                self.keep_hint(ASYNC_ARROW_REFUSAL)
            };
            return self.refuse(a.span, construct);
        }
        let body = match &a.body {
            // J88-2: a block body is a loose nested `def` before the statement (`hoisted_arrow`).
            ArrowFunctionBody::FunctionBody(b) => {
                if self.in_callback > 0 || self.scopes.is_empty() {
                    return self.refuse(b.span, "block-bodied arrow function in a callback");
                }
                return self.hoisted_arrow(a);
            }
            other => other
                .as_expression()
                .expect("an arrow body is a block or an expression"),
        };
        // ADLC B3 (#27), R2.14: a rest parameter that is a plain name; any other form stays
        // refused.
        let mut rest: Option<(String, Span)> = None;
        if let Some(r) = &a.params.rest {
            let BindingPattern::BindingIdentifier(id) = &r.rest.argument else {
                return self.refuse(r.span, "rest parameter that is a destructuring pattern");
            };
            rest = Some((id.name.to_string(), id.span));
        }
        // ADLC B3 (#27), R2.13: an object pattern parameter is unpacked by statements, so the
        // arrow is the nested `def` an arrow used as a value is (a lambda has no statements).
        if a.params
            .items
            .iter()
            .any(|p| matches!(p.pattern, BindingPattern::ObjectPattern(_)))
            && self.in_callback == 0
            && (!self.scopes.is_empty() || self.module_init)
        {
            return self.hoisted_arrow(a);
        }
        let rest: Option<(String, String)> = rest.map(|(name, span)| {
            let py = self.claim_local(&name, span);
            (name, py)
        });
        let mut params: Vec<String> = Vec::new();
        let mut scope: HashSet<String> = HashSet::new();
        // (argument name, the names it destructures into)
        let mut unpack: Vec<(String, Vec<String>)> = Vec::new();
        for p in &a.params.items {
            if p.initializer.is_some() {
                return self.refuse(p.span, "default parameter in a callback");
            }
            match &p.pattern {
                BindingPattern::BindingIdentifier(id) => {
                    let py = self.claim_local(id.name.as_str(), id.span);
                    scope.insert(id.name.to_string());
                    params.push(py);
                }
                BindingPattern::ArrayPattern(pattern) if pattern.rest.is_none() => {
                    let mut names = Vec::new();
                    for element in &pattern.elements {
                        match element {
                            Some(BindingPattern::BindingIdentifier(id)) => {
                                let py = self.claim_local(id.name.as_str(), id.span);
                                scope.insert(id.name.to_string());
                                names.push(py);
                            }
                            // J105-SCX (EXR B2): a hole binds the compiler's own name, never a
                            // source binding spelled `_`.
                            // (one per hole: a lambda's parameters must differ). A lone hole
                            // where no source `_` is in reach keeps `_` (the same code).
                            None => {
                                let holes = pattern.elements.iter().filter(|e| e.is_none()).count();
                                if holes == 1 && !self.is_local("_") {
                                    names.push("_".to_string());
                                } else {
                                    names.push(format!("_js_hole{}", names.len()));
                                }
                            }
                            Some(other) => {
                                return self.refuse(other.span(), "destructuring pattern");
                            }
                        }
                    }
                    let arg = format!("_js_arg{}", self.tmp);
                    self.tmp += 1;
                    params.push(arg.clone());
                    unpack.push((arg, names));
                }
                other => return self.refuse(other.span(), "destructuring parameter"),
            }
        }
        // J105-FMX (m2): a parameter a slot may not pass reads `undefined` (JS's arity rule): every
        // callback slot of the subset passes at least the element and its index (a comparator its
        // two elements); any parameter after those takes the default.
        for param in params.iter_mut().skip(2) {
            param.push_str("=_JS_UNDEFINED");
        }
        let callback_params: Vec<String> = scope.iter().cloned().collect();
        if let Some((name, _)) = &rest {
            scope.insert(name.clone());
        }
        // J103-U3: a `sort` comparator's parameters are two elements of the receiver.
        let element = self.sort_elem.take().unwrap_or_default();
        self.open_lambda(a.span.start);
        self.push_scope(scope, a.span.start);
        if let Some((name, _)) = &rest {
            self.bind_decl(
                name,
                Fact {
                    list: true,
                    ..Fact::default()
                },
            );
            if let Some(key) = self.var_key(name) {
                self.consts.insert(key);
            }
        }
        for name in callback_params {
            self.bind(&name, element.clone());
            // J90-P: an expression body cannot assign a parameter (an assignment inside an
            // expression is refused), so each is a `const` there, which a guard may narrow.
            if let Some(key) = self.var_key(&name) {
                self.consts.insert(key);
            }
        }
        // J89-5: an annotated parameter declares its data fields (`(o: Omission) => o.count`), as
        // a function's parameter does (`bind_params`).
        for p in &a.params.items {
            if let BindingPattern::BindingIdentifier(id) = &p.pattern {
                self.declare_annotation(id.name.as_str(), p.type_annotation.as_deref());
            }
        }
        self.rets.push(None);
        self.in_callback += 1;
        // J105-FX4: the callback's answer is handed to the runtime as it stands (a `map` lambda's
        // element), as an arrow body's is. A `reduce` callback's is its accumulator: the call's
        // answer is wrapped instead (`call`), once.
        let value = match self.reduce_cb {
            Some((span, _)) if span == a.span => {
                let value = self.expr(body);
                if self.f64_out(body, value.clone()).code != value.code {
                    self.reduce_cb = Some((span, true));
                }
                value
            }
            _ => self.exit_expr(body),
        };
        self.in_callback -= 1;
        self.rets.pop();
        self.pop_scope();
        let binds = self.lambda_binds();
        let mut code = value.at(TERNARY);
        // ADLC B3 (#27), R2.14: the rest parameter is the tuple `*_js_rest` caught; the body sees
        // it as a fresh list, bound by a lambda around it.
        if let Some((_, py)) = &rest {
            code = format!("(lambda {py}: {code})(list(_js_rest))");
        }
        for (arg, names) in unpack.iter().rev() {
            code = format!(
                "(lambda {}: {code})(*_js_destructure({arg}, {}))",
                names.join(", "),
                names.len()
            );
        }
        // G7-1 (J95-3): a parameter spelled `_` (`rows.map((_, i) => i)`) takes the name the
        // extra arguments are caught in, so they go to `*_js_extra`; Python refuses a repeated
        // parameter name, so `lambda _, i, *_:` would not even import.
        if rest.is_some() {
            params.push("*_js_rest".to_string());
        } else if params.iter().any(|p| p == "_") || self.is_local("_") {
            // J105-SCX (EXR B2): or a source binding spelled `_` the body may read.
            params.push("*_js_extra".to_string());
        } else {
            params.push("*_".to_string());
        }
        // J93-PF: after `*_`, keyword-only, so no element, index or array reaches them.
        params.extend(binds);
        Py::new(format!("lambda {}: {code}", params.join(", ")), LAMBDA)
    }

    /// J90-P2: an expression that cannot change any array's length or run code that could: names,
    /// literals, member reads (a getter is assumed to have no effect, as the key sorts assume),
    /// `typeof`, `!`, `-`, comparisons, arithmetic, `&&` / `||` / `??`, `?:`, and calls of
    /// `Number.isInteger`, `Number.isNaN` and `Array.isArray` on such expressions.
    fn pure_test(&self, e: &Expression<'_>) -> bool {
        match strip(e) {
            Expression::Identifier(_)
            | Expression::NumericLiteral(_)
            | Expression::StringLiteral(_)
            | Expression::BooleanLiteral(_)
            | Expression::NullLiteral(_) => true,
            Expression::StaticMemberExpression(m) => self.pure_test(&m.object),
            Expression::ComputedMemberExpression(m) => {
                self.pure_test(&m.object) && self.pure_test(&m.expression)
            }
            Expression::UnaryExpression(u) => {
                matches!(
                    u.operator,
                    UnaryOperator::Typeof
                        | UnaryOperator::LogicalNot
                        | UnaryOperator::UnaryNegation
                ) && self.pure_test(&u.argument)
            }
            Expression::BinaryExpression(b) => {
                !matches!(b.operator, BinaryOperator::In | BinaryOperator::Instanceof)
                    && self.pure_test(&b.left)
                    && self.pure_test(&b.right)
            }
            Expression::LogicalExpression(l) => self.pure_test(&l.left) && self.pure_test(&l.right),
            Expression::ConditionalExpression(c) => {
                self.pure_test(&c.test)
                    && self.pure_test(&c.consequent)
                    && self.pure_test(&c.alternate)
            }
            Expression::CallExpression(c) => {
                let known = matches!(strip(&c.callee), Expression::StaticMemberExpression(m)
                    if !m.optional
                        && matches!(strip(&m.object), Expression::Identifier(o)
                            if (o.name == "Number" && matches!(m.property.name.as_str(), "isInteger" | "isNaN"))
                                || (o.name == "Array" && m.property.name == "isArray")));
                known
                    && !self.is_local("Number")
                    && !self.is_local("Array")
                    && !c.optional
                    && c.arguments
                        .iter()
                        .all(|a| a.as_expression().is_some_and(|e| self.pure_test(e)))
            }
            _ => false,
        }
    }

    /// J90-P2: an arrow `(x) => e` whose body a comprehension may hold in place of the lambda
    /// `callback` makes: one plain parameter (no default, no pattern, no rest), an expression body,
    /// and no function in `e` (one could outlive its element, and a comprehension's variable is
    /// one binding for every element, a lambda's parameter one per call).
    fn inlinable_callback(&self, a: &ArrowFunctionExpression<'_>) -> bool {
        let Some(body) = a.body.as_expression() else {
            return false;
        };
        let text = self.text(body.span());
        !a.r#async
            && a.params.rest.is_none()
            && a.params.items.len() == 1
            && a.params.items[0].initializer.is_none()
            && matches!(
                a.params.items[0].pattern,
                BindingPattern::BindingIdentifier(_)
            )
            && !text.contains("=>")
            && !text.contains("function")
            && !text.contains("class")
    }

    /// J90-P2: the parameter's Python name and the body of an `inlinable_callback`, lowered as
    /// `callback` lowers it (the parameter a `const` a guard may narrow). J93-PF: `genexp` when
    /// the body is a generator expression's element (`every`, `some`), whose variable a lambda in
    /// it then binds as a default (`open_lambda`).
    fn inline_callback(
        &mut self,
        a: &ArrowFunctionExpression<'_>,
        genexp: bool,
        element: Fact,
    ) -> (String, Py) {
        let BindingPattern::BindingIdentifier(id) = &a.params.items[0].pattern else {
            unreachable!("inlinable_callback checked a plain parameter")
        };
        let body = a
            .body
            .as_expression()
            .expect("inlinable_callback checked an expression body");
        let py = self.claim_local(id.name.as_str(), id.span);
        let mut scope = HashSet::new();
        scope.insert(id.name.to_string());
        self.push_scope(scope, a.span.start);
        if genexp {
            self.genexp_scopes.push(self.scopes.len() - 1);
        }
        // J103-U3: an element of the receiver (`element_param`).
        self.bind(id.name.as_str(), element);
        if let Some(key) = self.var_key(id.name.as_str()) {
            self.consts.insert(key);
        }
        self.declare_annotation(
            id.name.as_str(),
            a.params.items[0].type_annotation.as_deref(),
        );
        self.rets.push(None);
        self.in_callback += 1;
        let value = self.expr(body);
        self.in_callback -= 1;
        self.rets.pop();
        if genexp {
            self.genexp_scopes.pop();
        }
        self.pop_scope();
        (py, value)
    }

    /// J87: a direct call of a module function: its typed body when every guarded parameter's
    /// argument is proven, else its guarded entry (which the call makes it need). The result
    /// carries what the body (or both bodies) proved of its returns.
    fn module_call(&mut self, name: &str, sig: &Sig, c: &CallExpression<'_>) -> Py {
        self.spread_call = true;
        let Some(args) = self.args_py(&c.arguments, None, false) else {
            return Py::atom("None");
        };
        let mut codes: Vec<String> = args.iter().map(|a| a.code.clone()).collect();
        // ADLC B3 (#27), R2.14: after a spread, an argument's position is not its parameter's.
        let spread = codes.iter().any(|c| c.starts_with('*'));
        // J105-FM2 (CM1's arity finding): JS reads a missing argument as `undefined` and ignores
        // an extra one (evaluated all the same, in order); a `def` that has no default for it, or
        // no `*` parameter for them, is called with what JS's call means.
        if !spread {
            while codes.len() < sig.required {
                codes.push("_JS_UNDEFINED".to_string());
            }
            let declared = sig.params.len();
            if !sig.extra_ok && args.len() > declared {
                let extra = codes.split_off(declared);
                if !args[declared..].iter().all(|a| a.pure) {
                    codes.push(format!("*({},)[:0]", extra.join(", ")));
                }
            }
        }
        let proven = !spread
            && sig.params.iter().enumerate().all(|(i, need)| match need {
                None => true,
                Some(need) => args.get(i).is_some_and(|a| a.fact().covers(need)),
            });
        let ret = |typed: bool| Key::Ret {
            name: name.to_string(),
            typed,
        };
        if self.ctx.rebound.contains(&sig.py) {
            // G8-2: the name, read at call time, and nothing proven of its answer (a `None` fact
            // is the fixpoint's optimistic top, so the atom carries no fact at all).
            if sig.typed() {
                self.observed.wrapped.insert(name.to_string());
            }
            return Py::atom(format!("{}({})", sig.py, codes.join(", ")));
        }
        let (callee, fact) = if !sig.typed() {
            (sig.py.clone(), self.lookup(&ret(false)))
        } else if proven {
            let callee = if self.is_wrapped(name) {
                sig.typed_py.clone()
            } else {
                sig.py.clone()
            };
            let fact = self.lookup(&ret(true));
            // J105-FX2 row 3: the typed twin's answer, which a body a Python caller runs hands
            // on int-when-exact when it returns it (`ret_out`), as the guarded entry does.
            if !self.typed
                && callee == sig.typed_py
                && fact.as_ref().is_some_and(|f| {
                    !f.top
                        && !f.int_
                        && !f.is_canon()
                        && (f.num || sig.declared_number && !f.str_ && !f.bool_ && !f.list)
                })
            {
                let code = format!("{callee}({})", codes.join(", "));
                self.twin_float_calls.insert(code);
            }
            (callee, fact)
        } else {
            self.observed.wrapped.insert(name.to_string());
            let typed = self.lookup(&ret(true));
            let untyped = self.lookup(&ret(false));
            let fact = match (typed, untyped) {
                (Some(a), Some(b)) => Some(a.meet(&b)),
                (Some(only), None) | (None, Some(only)) => Some(only),
                (None, None) => None,
            };
            (sig.py.clone(), fact)
        };
        // J87-3: what the call proves is what every return of the body proved (the fixpoint's
        // return facts); the `: boolean` annotation the J85 rule trusted is not proof.
        Py::atom(format!("{callee}({})", codes.join(", "))).with_fact(fact.as_ref())
    }

    /// J87: a builtin method on a receiver PROVEN to be a list, a string or a regex, lowered to the
    /// helper (or Python operation) that answers as the general one does for that receiver. None
    /// when no fast path covers the call; the caller lowers it the general way.
    fn fast_method(
        &mut self,
        method: &str,
        receiver: &Py,
        args: &[Py],
        as_statement: bool,
        call: &CallExpression<'_>,
        object: &Expression<'_>,
    ) -> Option<Py> {
        let spread = args.iter().any(|a| a.code.starts_with('*'));
        if spread {
            return None;
        }
        let all = |extra: &[Py]| -> String {
            let mut codes = vec![receiver.code.clone()];
            codes.extend(extra.iter().map(|a| a.code.clone()));
            codes.join(", ")
        };
        let one_str = args.len() == 1 && args[0].is_str;
        match method {
            "push" if receiver.is_list && !args.is_empty() => {
                if as_statement && args.len() == 1 {
                    // The new length is discarded, so appending is the whole effect. ADLC B3
                    // (#27): a frozen receiver raises Node's TypeError first (`_js_frozen_write`
                    // answers `False` otherwise); a receiver that
                    // reading twice could change goes through the helper, which checks it.
                    if !receiver.pure {
                        return Some(Py::atom(format!(
                            "_js_m_push({}, {})",
                            receiver.code, args[0].code
                        )));
                    }
                    return Some(Py::atom(format!(
                        "_JS_FROZEN and _js_frozen_write({}, len({})); {}.append({})",
                        receiver.code,
                        receiver.code,
                        receiver.at(ATOM),
                        args[0].code
                    )));
                }
                if as_statement {
                    // J90-PF: several items: `_js_m_push`'s own `extend` of them, in order (the
                    // receiver is read first, then each item, as JS reads them).
                    let items: Vec<String> = args.iter().map(|a| a.code.clone()).collect();
                    if !receiver.pure {
                        return Some(Py::atom(format!(
                            "_js_m_push({}, {})",
                            receiver.code,
                            items.join(", ")
                        )));
                    }
                    return Some(Py::atom(format!(
                        "_JS_FROZEN and _js_frozen_write({}, len({})); {}.extend(({},))",
                        receiver.code,
                        receiver.code,
                        receiver.at(ATOM),
                        items.join(", ")
                    )));
                }
                // J91-1: a list's push answers its new length, an index (`len_idx`).
                Some(len_idx(returned(
                    Ret::Num,
                    format!("_js_m_push({})", all(args)),
                )))
            }
            "includes" if receiver.is_list && one_str && (receiver.pure || args[0].pure) => {
                // SameValueZero against a `str` holds for an equal `str` element and nothing else,
                // which is what `in` tests (no runtime value but a `str` compares equal to one).
                Some(Py::boolean(
                    format!("{} in {}", args[0].at(CMP + 1), receiver.at(CMP + 1)),
                    CMP,
                ))
            }
            "includes" if receiver.is_str && one_str => Some(returned(
                Ret::Bool,
                format!("_js_str_includes({})", all(args)),
            )),
            // J87: a hoisted UTF-16 view answers an ASCII literal needle without a lookup.
            // The helpers take any position (and any slice bound) the general way, so only the
            // receiver (and the needle) need the proof.
            "indexOf"
                if receiver.is_str
                    && !args.is_empty()
                    && args.len() <= 2
                    && matches!(call.arguments.first().and_then(|a| a.as_expression()).map(strip),
                        Some(Expression::StringLiteral(l)) if l.value.as_str().is_some_and(str::is_ascii))
                    && let Some(units) = self.units_of(object, true) =>
            {
                let mut codes = vec![units];
                codes.extend(args.iter().map(|a| a.code.clone()));
                Some(returned(
                    Ret::Num,
                    format!("_js_units_index_of({})", codes.join(", ")),
                ))
            }
            "slice"
                if receiver.is_str
                    && args.len() <= 2
                    && let Some(units) = self.units_of(object, true) =>
            {
                let mut codes = vec![units];
                codes.extend(args.iter().map(|a| a.code.clone()));
                Some(returned(
                    Ret::Str,
                    format!("_js_units_slice({})", codes.join(", ")),
                ))
            }
            "join" if receiver.is_list && args.len() <= 1 && args.iter().all(|a| a.is_str) => {
                let separator = args.first().map_or("\",\"".to_string(), |a| a.code.clone());
                Some(returned(
                    Ret::Str,
                    format!("_js_list_join({}, {separator})", receiver.code),
                ))
            }
            // J94-4P: `s.replace(/^[C]+/, '')` / `s.replace(/[C]+$/, '')`, `s` a proven `str`, no
            // flag, `C` a class of ASCII characters listed one by one (`strip_class`): the run of
            // them that starts (ends) the string removed, which is `str.lstrip(C)` (`rstrip`). `C`
            // is ASCII, so each unit it matches is its own code point, and taking units off an end
            // leaves no new surrogate pair, so the answer is canonical as it stands.
            //
            // J94-7P (G6-16): the alternation `^[C]+|[C]+$` with the `g` flag, the same class on both sides, is
            // `str.strip(C)`: the first branch takes the leading run, the second the trailing run
            // (the leftmost position whose rest is all `C`), and a string all of `C` is taken
            // whole by the first.
            "replace"
                if receiver.is_str
                    && args.len() == 2
                    && let Some((pattern, global)) = self.regex_pattern(call.arguments.first())
                    && matches!(call.arguments.get(1).and_then(|a| a.as_expression()).map(strip),
                        Some(Expression::StringLiteral(l)) if l.value.is_empty())
                    && let Some((side, chars)) = strip_class(pattern.as_str(), global) =>
            {
                Some(returned(
                    Ret::Str,
                    format!("{}.{side}({})", receiver.at(ATOM), py_str(&chars)),
                ))
            }
            // J90-PF: `s.endsWith(lit)` / `s.startsWith(lit)`, `lit` an ASCII string literal and
            // the one argument: Python's own `endswith` / `startswith` on a `str` (an ASCII unit
            // is its own code point, and no surrogate unit equals one, so comparing the last or
            // first code units is comparing those code points), else the helper. A receiver that
            // is not a proven `str` must be a name, read twice.
            "endsWith" | "startsWith"
                if args.len() == 1
                    && matches!(call.arguments.first().and_then(|a| a.as_expression()).map(strip),
                        Some(Expression::StringLiteral(l)) if l.value.as_str().is_some_and(str::is_ascii))
                    && (receiver.is_str || is_name(&receiver.code)) =>
            {
                let py = if method == "endsWith" {
                    "endswith"
                } else {
                    "startswith"
                };
                let lit = &args[0].code;
                if receiver.is_str {
                    Some(Py::boolean(
                        format!("{}.{py}({lit})", receiver.at(ATOM)),
                        ATOM,
                    ))
                } else {
                    let r = &receiver.code;
                    Some(Py::boolean(
                        format!(
                            "({r}.{py}({lit}) if type({r}) is str else _js_m_{method}({r}, {lit}))"
                        ),
                        ATOM,
                    ))
                }
            }
            // J94-4P: `n.toString(R)`, `n` a proven index (an int in `[0, 2**52]`) and `R` the
            // literal 2, 8, 10 or 16: Python's `format` of the int in that base, lower-case and
            // unprefixed, the digits `Number.prototype.toString(R)` writes for a whole number
            // (`_js_int_to_radix`'s own answer for one). J105-FX2: through the runtime's alias
            // `_js_b_format`, so a source `format` (a parameter, an export) shadows nothing.
            "toString"
                if receiver.is_idx
                    && !receiver.top
                    && args.len() == 1
                    && let Some(Expression::NumericLiteral(n)) = call
                        .arguments
                        .first()
                        .and_then(|a| a.as_expression())
                        .map(strip)
                    && let Some(spec) = match n.value {
                        2.0 => Some("b"),
                        8.0 => Some("o"),
                        10.0 => Some("d"),
                        16.0 => Some("x"),
                        _ => None,
                    } =>
            {
                Some(returned(
                    Ret::Str,
                    format!("_js_b_format({}, \"{spec}\")", receiver.code),
                ))
            }
            // J94-3P: `ch.codePointAt(0)`, `ch` the `const` of a for-of over a proven `str`
            // (`code_points`): one code point, which `codePointAt(0)` answers in JS whether it
            // is one UTF-16 unit or two. `ord(ch)`, an int in [0, 0x10FFFF] (an index).
            "codePointAt"
                if args.len() == 1
                    && matches!(call.arguments.first().and_then(|a| a.as_expression()).map(strip),
                        Some(Expression::NumericLiteral(n)) if n.value == 0.0)
                    && matches!(strip_parens(object), Expression::Identifier(id)
                        if self.var_key(id.name.as_str()).is_some_and(|k| self.code_points.contains(&k))) =>
            {
                Some(len_idx(returned(
                    Ret::Num,
                    format!("ord({})", receiver.code),
                )))
            }
            // J94-3P: `s.codePointAt(0)`, `s` a proven `str` held in a name (read twice): a
            // one-code-point `s` (each for-of element of a string) is its own code point, which
            // `codePointAt(0)` answers in JS for every such `s` (an astral one, two units, is its
            // pair combined; a lone surrogate, one unit, is that unit). Any other `s` (empty, or
            // longer) goes to the helper, as before.
            "codePointAt"
                if receiver.is_str
                    && is_name(&receiver.code)
                    && args.len() == 1
                    && matches!(call.arguments.first().and_then(|a| a.as_expression()).map(strip),
                        Some(Expression::NumericLiteral(n)) if n.value == 0.0) =>
            {
                let r = &receiver.code;
                Some(Py::atom(format!(
                    "(ord({r}) if len({r}) == 1 else _js_m_codePointAt({r}, 0))"
                )))
            }
            "startsWith" if receiver.is_str && one_str => Some(returned(
                Ret::Bool,
                format!("_js_str_starts_with({})", all(args)),
            )),
            "indexOf"
                if receiver.is_str && !args.is_empty() && args.len() <= 2 && args[0].is_str =>
            {
                Some(returned(
                    Ret::Num,
                    format!("_js_str_index_of({})", all(args)),
                ))
            }
            "slice" if receiver.is_str && args.len() <= 2 => {
                Some(returned(Ret::Str, format!("_js_str_slice({})", all(args))))
            }
            _ => None,
        }
    }

    /// J103-C1: calling `callee` is an async call: a module-level async function or Promise
    /// adapter not shadowed, a binding annotated with a function type answering a `Promise`, a
    /// Promise adapter of a namespace-imported module, or a member any compiled module declares
    /// async (`ModuleCtx::async_members`, by name whatever the receiver: the subset has no type
    /// checker to tell receivers apart, so a same-named member elsewhere is checked too).
    fn is_async_callee(&self, callee: &Expression<'_>) -> bool {
        match strip(callee) {
            Expression::Identifier(id) => {
                let name = id.name.as_str();
                if self.async_locals.contains(name) {
                    return true;
                }
                // J103-UM2: an async arrow a kept function holds in a const.
                if self.is_scoped(name) && self.kept_locals.contains(&self.local_base(name)) {
                    return true;
                }
                if self.is_scoped(name) {
                    return false;
                }
                self.async_fns.contains(name)
                    || (!self.globals.contains_key(name)
                        && self.ctx.adapters.global(name).is_some_and(|a| a.promise))
            }
            Expression::StaticMemberExpression(m) => {
                let name = m.property.name.as_str();
                if let Expression::Identifier(ns) = strip(&m.object)
                    && !self.is_scoped(ns.name.as_str())
                    && let Some(module) = self.namespaces.get(ns.name.as_str())
                    && self
                        .ctx
                        .adapters
                        .import(module, name)
                        .is_some_and(|a| a.promise)
                {
                    return true;
                }
                (self.ctx.async_members.contains(name)
                    && !self.declared_sync(&m.object, name, false)
                    // J103-U5 (row 5): a receiver declared a nominal class whose `name` is sync.
                    && !self.sync_receiver(&m.object, name))
                    // J103-UM4: a kept method (an adapter class's too).
                    || !matches!(self.method_dispatch(m), Dispatch::Plain)
            }
            _ => false,
        }
    }

    /// J103-UM1: calling `callee` runs a kept function: a name of `kept_callees` not shadowed, or
    /// a kept adapter of a namespace-imported module.
    fn is_kept_callee(&self, callee: &Expression<'_>) -> bool {
        match strip(callee) {
            Expression::Identifier(id) => {
                let name = id.name.as_str();
                // J103-UM2: an async arrow a kept function holds in a const.
                if self.is_scoped(name) && self.kept_locals.contains(&self.local_base(name)) {
                    return true;
                }
                !self.is_scoped(name) && self.kept_callees.contains(name)
            }
            Expression::StaticMemberExpression(m) => {
                if let Expression::Identifier(ns) = strip(&m.object)
                    && !self.is_scoped(ns.name.as_str())
                    && let Some(module) = self.namespaces.get(ns.name.as_str())
                {
                    return self
                        .ctx
                        .kept_adapters
                        .contains(&(module.clone(), m.property.name.to_string()));
                }
                // J103-UM4: a method every implementation of which is kept.
                matches!(self.method_dispatch(m), Dispatch::Kept)
            }
            _ => false,
        }
    }

    /// J103-UM4: how `m(...)` dispatches. The implementations that may answer it: on `this`, the
    /// class's own (or its base's) and its subclasses'; on a receiver TypeScript declares a
    /// NOMINAL class (J103-U5's `sync_receiver`), those classes' and their subclasses'; on any
    /// other receiver (an interface, a union, an alias, anything undeclared: TypeScript is
    /// structural, so any class with such a method may stand there) every class of the call and of
    /// the adapter rows that declares `name` as a method outside calls may reach (not `private`).
    fn method_dispatch(&self, m: &StaticMemberExpression<'_>) -> Dispatch {
        let name = m.property.name.as_str();
        if !self.ctx.kept_methods.iter().any(|(_, n)| n == name) {
            return Dispatch::Plain;
        }
        if let Expression::Identifier(ns) = strip(&m.object)
            && !self.is_scoped(ns.name.as_str())
            && self.namespaces.contains_key(ns.name.as_str())
        {
            return Dispatch::Plain;
        }
        let declares = |key: &str| {
            self.ctx
                .class_infos
                .get(key)
                .is_some_and(|i| i.async_methods.contains(name) || i.sync_methods.contains(name))
        };
        let mut by_name = false;
        let roots: Vec<String> = if self.class_this(&m.object) {
            match &self.cur_class {
                Some(key) => vec![key.clone()],
                None => return Dispatch::Plain,
            }
        } else {
            match self.decl_of(&m.object).classes {
                Some(classes)
                    if !classes.is_empty()
                        && classes
                            .iter()
                            .all(|k| self.ctx.class_infos.get(k).is_some_and(|i| i.nominal)) =>
                {
                    classes.into_iter().collect()
                }
                _ => {
                    by_name = true;
                    self.ctx
                        .class_infos
                        .iter()
                        .filter(|(k, i)| declares(k) && !i.private_methods.contains(name))
                        .map(|(k, _)| k.clone())
                        .collect()
                }
            }
        };
        // Every subclass of a root, by base name, directly or not.
        let mut candidates: BTreeSet<String> = roots.into_iter().collect();
        loop {
            let before = candidates.len();
            let names: BTreeSet<String> = candidates
                .iter()
                .filter_map(|k| k.rsplit('#').next().map(str::to_string))
                .collect();
            for (key, info) in &self.ctx.class_infos {
                if info.base.as_ref().is_some_and(|b| names.contains(b)) {
                    candidates.insert(key.clone());
                }
            }
            if candidates.len() == before {
                break;
            }
        }
        // Each candidate answers with its own method, else its nearest base's that declares it.
        let mut implementations: BTreeSet<String> = BTreeSet::new();
        for key in &candidates {
            let mut at = vec![key.clone()];
            let mut seen: HashSet<String> = HashSet::new();
            while let Some(k) = at.pop() {
                if !seen.insert(k.clone()) {
                    continue;
                }
                if declares(&k) {
                    implementations.insert(k);
                    continue;
                }
                if let Some(base) = self.ctx.class_infos.get(&k).and_then(|i| i.base.clone()) {
                    at.extend(
                        self.ctx
                            .class_infos
                            .keys()
                            .filter(|o| o.rsplit('#').next() == Some(base.as_str()))
                            .cloned(),
                    );
                }
            }
        }
        // An adapter class row's methods count whether or not its module could be read (a kept
        // row's class too): on a receiver of no declared type, by the names its row lists.
        if !self.class_this(&m.object) && by_name {
            for row in &self.ctx.adapters.rows {
                if let AdapterKind::Class(methods) | AdapterKind::ImportedClass(methods) = &row.kind
                    && methods.iter().any(|x| x == name)
                {
                    implementations.insert(format!(
                        "{}#{}",
                        row.module.as_deref().unwrap_or(""),
                        row.name
                    ));
                }
            }
            implementations.extend(
                self.ctx
                    .kept_methods
                    .iter()
                    .filter(|(_, n)| n == name)
                    .map(|(k, _)| k.clone()),
            );
        }
        let kept = |k: &String| {
            self.ctx
                .kept_methods
                .contains(&(k.clone(), name.to_string()))
        };
        let others: Vec<&String> = implementations.iter().filter(|k| !kept(k)).collect();
        if others.len() == implementations.len() {
            return Dispatch::Plain;
        }
        if others.is_empty() {
            return Dispatch::Kept;
        }
        let adapter = others.iter().any(|k| {
            let module = k.rsplit_once('#').map_or("", |(m, _)| m);
            !self.ctx.modules.contains_key(module)
        });
        Dispatch::Mixed(if adapter {
            format!(
                "call of method .{name} that an adapter class answers with no async_kept row while another class keeps it (its Python method is a def: give it the row, and an async def in the adapter module)"
            )
        } else {
            format!(
                "call of async method .{name} that some classes keep and others do not (any of them may be the receiver here: give every implementation an async_kept row, or none)"
            )
        })
    }

    /// J103-UM4: `m` reads a held field (`ModuleCtx::held_fields`): allowed on `this` in a kept
    /// method of a class that holds it, refused anywhere else.
    fn held_read(&mut self, m: &StaticMemberExpression<'_>) -> Option<Py> {
        let holders = self.ctx.held_fields.get(m.property.name.as_str())?;
        let ok = self.in_kept_method
            && matches!(strip(&m.object), Expression::ThisExpression(_))
            && self.cur_class.as_ref().is_some_and(|k| holders.contains(k));
        if ok {
            None
        } else {
            Some(self.refuse(m.span, HELD_FIELD_REFUSAL))
        }
    }

    /// J103-UM4: the Python name of the method `name` of the class being lowered: a kept method
    /// declared `private` is `_js_kept_<name>` (no Python public name becomes async).
    fn method_py(&self, name: &str) -> String {
        match &self.cur_class {
            Some(key)
                if self
                    .ctx
                    .private_kept
                    .contains(&(key.clone(), name.to_string()))
                    || self
                        .ctx
                        .public_kept
                        .contains_key(&(key.clone(), name.to_string())) =>
            {
                kept_py_name(name)
            }
            _ => name.to_string(),
        }
    }

    /// J103-UM5: some class of the call emits its kept method `name` under the private name
    /// (a public method of an exported class): a kept call of `.name` goes through
    /// `_js_invoke_kept`, which finds the body under either name on the receiver's class.
    fn kept_by_private_name(&self, name: &str) -> bool {
        self.ctx.public_kept.keys().any(|(_, n)| n == name)
    }

    /// J103-UM4: the class key (`<module>#<Class>`) of a class name in scope here.
    fn class_key(&self, name: &str) -> Option<String> {
        if self.is_scoped(name) {
            return None;
        }
        if let Some((module, exported)) = self.imported_from.get(name) {
            return Some(format!("{module}#{exported}"));
        }
        self.classes
            .contains_key(name)
            .then(|| format!("{}#{name}", self.ctx.path))
    }

    /// J103-UM2: lexically inside a kept function (its body, or a callback nested in it).
    fn in_kept(&self) -> bool {
        matches!(self.async_fn, Some((AsyncMode::Kept, ..)))
    }

    /// J103-UM2: the body being lowered uses a concurrent form: observed for the fixpoint, and it
    /// needs an event loop.
    fn note_concurrent(&mut self) {
        if let Some((f, _)) = &self.cur_fn {
            self.observed.concurrent.insert(f.clone());
        }
        if let Some((_, _, _, n)) = &mut self.async_fn {
            *n += 1;
        }
    }

    /// J103-UM2: the module function being lowered calls the module's kept function `callee`.
    fn note_kept_edge(&mut self, callee: &Expression<'_>) {
        // J103-UM4: a kept method runs work at once (`in_kept_method`), so does a kept body that
        // awaits one.
        if matches!(strip(callee), Expression::StaticMemberExpression(_)) && self.in_kept() {
            self.note_concurrent();
            return;
        }
        // J103-UM5: a kept export of another module runs work at once (as a kept method), so
        // does a kept body that awaits one.
        if let Expression::Identifier(id) = strip(callee)
            && !self.is_scoped(id.name.as_str())
            && self.kept_imports.contains_key(id.name.as_str())
            && self.in_kept()
        {
            self.note_concurrent();
            return;
        }
        if let Expression::Identifier(id) = strip(callee)
            && !self.is_scoped(id.name.as_str())
            && self.ctx.kept_fns.contains(id.name.as_str())
            && let Some((f, _)) = &self.cur_fn
        {
            self.observed
                .kept_edges
                .insert((f.clone(), id.name.to_string()));
        }
    }

    /// J103-UM2: a concurrent form refused in an async function with no kept row names the row
    /// that would run it at once.
    fn keep_hint(&self, base: &str) -> String {
        match (&self.cur_fn, self.async_fn) {
            (Some((f, true)), None | Some((AsyncMode::Boundary, ..))) => format!(
                "{base}; to run work at once, give {f} and the async functions it starts async_kept rows"
            ),
            _ => base.to_string(),
        }
    }

    /// J103-UM2: `e` answers a promise in a kept function: a kept call, a promise held in a
    /// `const`, `Promise.all` / `allSettled` / `race` / `any`, or a `.then` / `.catch` /
    /// `.finally` chain on one.
    fn is_promise_expr(&self, e: &Expression<'_>) -> bool {
        match strip(e) {
            Expression::CallExpression(c) => {
                if self.is_kept_callee(&c.callee) {
                    return true;
                }
                let Expression::StaticMemberExpression(m) = strip(&c.callee) else {
                    return false;
                };
                let name = m.property.name.as_str();
                if matches!(strip(&m.object), Expression::Identifier(id) if id.name == "Promise" && !self.is_local("Promise"))
                {
                    return matches!(name, "all" | "allSettled" | "race" | "any");
                }
                matches!(name, "then" | "catch" | "finally") && self.is_promise_expr(&m.object)
            }
            Expression::Identifier(id) => {
                self.is_scoped(id.name.as_str())
                    && self
                        .promise_locals
                        .contains(&self.local_base(id.name.as_str()))
            }
            _ => false,
        }
    }

    /// J103-UM2: calling `callee` runs an erased async function of this module whose body holds
    /// no `await` (nor a crossing): it settles at the call on Node as in Python.
    fn erased_quiet(&self, callee: &Expression<'_>) -> bool {
        let Expression::Identifier(id) = strip(callee) else {
            return false;
        };
        let name = id.name.as_str();
        !self.is_scoped(name)
            && self.sigs.contains_key(name)
            && !self.ctx.boundary_fns.contains(name)
            && !self.assume.awaiting.contains(name)
    }

    /// J103-UM2: `await e` in a kept function that runs work at once: `(await _js_await(e))`, one
    /// loop turn after `e` settles as in JS; a kept call awaited at once is started first.
    fn concurrent_await(&mut self, a: &AwaitExpression<'_>) -> Py {
        let open = match self.async_fn {
            Some((_, _, open, _)) => open,
            None => 0,
        };
        if self.lambda_caps.len() > open {
            return self.refuse(a.span, CONCURRENT_IN_LAMBDA_REFUSAL);
        }
        let operand = strip(&a.argument);
        let mut kept = false;
        let mut binding = false;
        if let Expression::CallExpression(c) = operand
            && self.is_async_callee(&c.callee)
        {
            kept = self.is_kept_callee(&c.callee);
            binding = !kept && self.is_promise_binding(&c.callee);
            if !kept && !binding && !self.erased_quiet(&c.callee) {
                return self.refuse(a.span, CONCURRENT_ERASED_AWAIT_REFUSAL);
            }
        }
        let saved = self.awaited_call.take();
        if let Expression::CallExpression(c) = operand {
            self.awaited_call = Some(c.span);
            if kept {
                self.note_kept_edge(&c.callee);
            }
        }
        let value = self.expr(&a.argument);
        self.awaited_call = saved;
        self.unobserved_before(a.span);
        if let Some((_, _, _, n)) = &mut self.async_fn {
            *n += 1;
        }
        // J103-UM3: a Promise-callable binding may hold an `async def` (a host's, or one held for
        // a host callback) or a sync function a boundary's caller handed in: its call is started
        // when it answers a coroutine and awaited either way.
        let code = if kept {
            format!("_js_start({})", value.code)
        } else if binding {
            format!("_js_started({})", value.code)
        } else {
            value.code
        };
        Py::atom(format!("(await _js_await({code}))"))
    }

    /// J105-AS1: a `yield` the lowering wrote inside a `lambda` would make that lambda a
    /// generator, silently: the await is refused loudly instead (a safety net behind the
    /// `lambda_caps` check of `pm_await`).
    fn pm_check_lambdas(&mut self, lines: &[String], span: Span) {
        let bad = lines.iter().any(|l| {
            l.find("lambda")
                .is_some_and(|at| l[at..].contains("(yield "))
        });
        if bad {
            self.refuse(span, PM_AWAIT_IN_LAMBDA_REFUSAL);
        }
    }

    /// J105-ASX: `await e` at module level. In package mode the module, from the first statement
    /// that awaits on, is one async evaluation (Node runs an ES module's body so): the first round
    /// notes the statement and refuses (`Assume::tla_from`), the next lowers it as a `yield` of
    /// the evaluation's generator that records where it waits (`_JS_TLA.at`). A module of an
    /// import cycle stays refused: Node's evaluation order for a cycle that awaits is not modelled.
    fn top_level_await(&mut self, a: &AwaitExpression<'_>) -> Py {
        if !self.ctx.promise_model {
            return self.refuse(a.span, "await outside an async function");
        }
        if self.ctx.ordered_cycle || !self.ctx.cyclic_imports.is_empty() {
            return self.refuse(a.span, "top-level await in a module of an import cycle");
        }
        if !self.tla_active {
            return self.top_level_await_refusal(a.span);
        }
        let open = self
            .pm_async
            .map_or(self.lambda_caps.len(), |(_, open)| open);
        if self.lambda_caps.len() > open {
            return self.refuse(a.span, PM_AWAIT_IN_LAMBDA_REFUSAL);
        }
        let value = self.expr(&a.argument);
        self.pm_yields += 1;
        self.pm_used = true;
        self.tla_used = true;
        let k = self.tla_site(a.span);
        Py::atom(format!("(yield _JS_TLA.at({k}, {}))", value.code))
    }

    /// J105-ASX: lowering is at module level (outside every function): a module-level item, or
    /// the body of a module-level statement (`_js_top<n>`).
    fn module_level_await(&self) -> bool {
        self.rets.is_empty() || self.top_statement_rets == self.rets.len()
    }

    /// J105-ASX: the first round's top-level `await` (or `for await`): noted, so that the next
    /// round lowers the module from this statement on as its async evaluation; refused here.
    fn top_level_await_refusal(&mut self, span: Span) -> Py {
        if self.ctx.ordered_cycle || !self.ctx.cyclic_imports.is_empty() {
            return self.refuse(span, "top-level await in a module of an import cycle");
        }
        let at = self.cur_top_start;
        self.observed.tla_seen = Some(self.observed.tla_seen.map_or(at, |s| s.min(at)));
        self.refuse(span, "await outside an async function")
    }

    /// J105-ASX: a top-level await site's index in `_JS_TLA`: its line, column and source line.
    fn tla_site(&mut self, span: Span) -> usize {
        let start = span.start as usize;
        let line_start = self.src[..start].rfind('\n').map_or(0, |i| i + 1);
        let line_end = self.src[start..]
            .find('\n')
            .map_or(self.src.len(), |i| start + i);
        let line = self.src[..start].matches('\n').count() + 1;
        let col = self.src[line_start..start].chars().count();
        let text = self.src[line_start..line_end]
            .trim_end_matches('\r')
            .to_string();
        self.tla_sites.push((line, col, text));
        self.tla_sites.len() - 1
    }

    /// J105-ASX: the module's async evaluation: `tail`'s items, in order, as the body of the
    /// generator `_js_tla_body` (every module name they bind declared `global`), started by
    /// `_js_p_tla_start` where they stood. Run as a program, the module hands its evaluation to
    /// `_js_p_main`; imported, its import waits for the evaluation (Node's importer waits too).
    fn tla_block(&mut self, tail: Vec<Vec<String>>) -> Vec<String> {
        let lines: Vec<String> = tail.join(&String::new());
        let names = tla_binds(&lines);
        let sites: Vec<String> = self
            .tla_sites
            .iter()
            .map(|(line, col, text)| format!("({line}, {col}, {})", py_str(text)))
            .collect();
        let mut out = vec![format!(
            "_JS_TLA = _js_p_tla_record({}, ({}{}))",
            py_str(&self.ctx.path),
            sites.join(", "),
            if sites.len() == 1 { "," } else { "" }
        )];
        out.push(String::new());
        out.push(String::new());
        out.push("def _js_tla_body():".to_string());
        if !names.is_empty() {
            out.push(format!("    global {}", names.join(", ")));
        }
        let ident = |c: char| c.is_ascii_alphanumeric() || c == '_';
        for line in lines {
            if line.is_empty() {
                out.push(line);
                continue;
            }
            // A global cannot be annotated: `x: T = v` is `x = v` here.
            let name: String = line.chars().take_while(|&c| ident(c)).collect();
            if !name.is_empty() && line[name.len()..].starts_with(": ") {
                match line.find(" = ") {
                    Some(eq) => out.push(format!("    {name}{}", &line[eq..])),
                    None => out.push("    pass".to_string()),
                }
                continue;
            }
            out.push(format!("    {line}"));
        }
        out.push(String::new());
        out.push(String::new());
        out.push("_js_tla = _js_p_tla_start(_js_tla_body, _JS_TLA, __name__)".to_string());
        out
    }

    /// J105-AS1 (async-model.md 3.2): `await e` in a package-mode async body: `(yield e)`, which
    /// `_js_step` resumes one job after `e` settles (ECMA-262 Await). `None` outside such a body.
    fn pm_await(&mut self, a: &AwaitExpression<'_>) -> Option<Py> {
        let (depth, open) = self.pm_async?;
        if depth != self.rets.len() {
            return None;
        }
        if self.lambda_caps.len() > open {
            return Some(self.refuse(a.span, PM_AWAIT_IN_LAMBDA_REFUSAL));
        }
        let value = self.expr(&a.argument);
        self.pm_yields += 1;
        Some(Py::atom(format!("(yield {})", value.code)))
    }

    /// J105-AS2 (async-model.md 6): `yield v` in a package-mode async generator: `v` awaited, then
    /// yielded (`_JsAsyncYield`); what the expression answers is what the next `next(x)` sends.
    /// `yield* e` delegates to `e`'s async iterator (`_js_p_ag_delegate`).
    fn pm_agen_yield(&mut self, y: &YieldExpression<'_>) -> Py {
        let open = self.pm_async.map_or(0, |(_, open)| open);
        if self.lambda_caps.len() > open {
            return self.refuse(y.span, PM_AWAIT_IN_LAMBDA_REFUSAL);
        }
        self.pm_yields += 1;
        if y.delegate {
            let Some(arg) = &y.argument else {
                return self.refuse(y.span, "yield* without an operand");
            };
            let value = self.expr(arg);
            let (text, call) = iter_operand_text(arg);
            return Py::atom(format!(
                "(yield from _js_p_ag_delegate({}, {text}, {call}))",
                value.code
            ));
        }
        let value = match &y.argument {
            Some(arg) => self.expr(arg).code,
            None => "_JS_UNDEFINED".to_string(),
        };
        Py::atom(format!("(yield _JsAsyncYield((yield {value})))"))
    }

    /// J105-AS1 (async-model.md 2.5): `Promise.<name>(...)` in package mode, a static of
    /// `_async.py`.
    fn pm_static(&mut self, c: &CallExpression<'_>, name: &str) -> Py {
        let helper = match name {
            "resolve" => "_js_p_resolve",
            "reject" => "_js_p_reject",
            "all" => "_js_p_all",
            "allSettled" => "_js_p_all_settled",
            "race" => "_js_p_race",
            "any" => "_js_p_any",
            "withResolvers" => "_js_p_with_resolvers",
            "try" => "_js_p_try",
            _ => return self.refuse(c.span, format!("Promise.{name}")),
        };
        if c.optional {
            return self.refuse(c.span, format!("Promise.{name}?.()"));
        }
        self.pm_used = true;
        // `Promise.try`'s callback runs inside the promise's own job.
        self.next_pm_handler = name == "try";
        let callback = (name == "try" && expr_arrow_first(&c.arguments)).then_some(0);
        let args = self.args(&c.arguments, callback, false);
        self.next_pm_handler = false;
        let Some(args) = args else {
            return Py::atom("None");
        };
        Py::atom(format!("{helper}({})", args.join(", ")))
    }

    /// J105-AS1 (async-model.md 2.4): `x.then(...)` / `.catch(...)` / `.finally(...)` in package
    /// mode: a promise's own method, any other receiver's member of that name (a user thenable),
    /// decided at run time. An inline handler that runs after its loop iteration binds the
    /// iteration's values (`handler`).
    fn pm_method(
        &mut self,
        c: &CallExpression<'_>,
        m: &StaticMemberExpression<'_>,
        name: &str,
    ) -> Py {
        // A receiver V8 words in a form the subset does not model (`new Promise(...).then`):
        // `None`, a run-time refusal unless it is a promise (whose `then` always exists).
        let text = callee_text(&c.callee).map_or_else(|| "None".to_string(), |t| py_str(&t));
        self.pm_used = true;
        let receiver = self.expr(&m.object);
        let mut args = Vec::new();
        for arg in &c.arguments {
            match arg.as_expression().map(strip) {
                Some(Expression::ArrowFunctionExpression(a)) if !a.r#async => {
                    self.next_pm_handler = true;
                    args.push(self.handler(a).code);
                    self.next_pm_handler = false;
                }
                Some(_) => {
                    let Some(mut one) = self.args(std::slice::from_ref(arg), None, false) else {
                        return Py::atom("None");
                    };
                    args.append(&mut one);
                }
                None => {
                    let construct = format!("spread argument of .{name}");
                    return self.refuse(arg.span(), construct);
                }
            }
        }
        let mut all = vec![receiver.code, text];
        all.extend(args);
        Py::atom(format!("_js_p_{name}({})", all.join(", ")))
    }

    /// J103-UM2: the function waits or leaves at `span`: every promise held in a const must have
    /// been observed in its own block by now.
    fn unobserved_before(&mut self, span: Span) {
        if !self.unconsumed.is_empty() {
            self.unconsumed.clear();
            self.refuse(span, PROMISE_LOCAL_LATE_REFUSAL);
        }
    }

    /// J103-UM2: a promise held in a const observed here: it counts only in the block that
    /// declares it and outside any lambda (a branch, a loop or a handler may not run).
    fn consume_local(&mut self, name: &str) {
        let open = match self.async_fn {
            Some((_, _, open, _)) => open,
            None => 0,
        };
        if self.lambda_caps.len() > open {
            return;
        }
        let indent = self.cur_indent;
        let py = self.local_base(name);
        self.unconsumed
            .retain(|(n, at, _)| !(*n == py && *at == indent));
    }

    /// J103-UM2: the end of a kept body: a promise held in a const and not observed.
    fn unobserved_at_end(&mut self) {
        if let Some((_, _, span)) = self.unconsumed.first().cloned() {
            self.unconsumed.clear();
            self.refuse(span, PROMISE_LOCAL_LATE_REFUSAL);
        }
    }

    /// J103-UM2: `Promise.all` / `allSettled` / `race` (`any` refused) in a kept function, over
    /// an array literal (its members observed) or, for `all` / `allSettled`, the `.map` of a
    /// receiver with an inline arrow (its answers observed): `_js_promise_all(...)` and kin.
    fn combinator(&mut self, c: &CallExpression<'_>, name: &str) -> Py {
        self.note_concurrent();
        if name == "any" {
            return self.refuse(c.span, PROMISE_ANY_REFUSAL);
        }
        if !self.promise_slots.contains(&c.span) {
            return self.refuse(c.span, PROMISE_UNOBSERVED_REFUSAL);
        }
        let helper = match name {
            "all" => "_js_promise_all",
            "allSettled" => "_js_promise_all_settled",
            _ => "_js_promise_race",
        };
        let shape = if name == "race" {
            PROMISE_RACE_REFUSAL.to_string()
        } else {
            format!(
                "Promise.{name} over anything but an array literal or the .map of one with an inline arrow"
            )
        };
        let arg = match c.arguments.as_slice() {
            [arg] => arg.as_expression(),
            _ => None,
        };
        let Some(arg) = arg else {
            return self.refuse(c.span, shape);
        };
        match strip(arg) {
            Expression::ArrayExpression(array) => {
                if name == "race" && array.elements.is_empty() {
                    return self.refuse(c.span, shape);
                }
                for element in &array.elements {
                    if let Some(e) = element.as_expression() {
                        self.promise_slots.insert(strip(e).span());
                    }
                }
            }
            Expression::CallExpression(map) if name != "race" => {
                let arrow = match (strip(&map.callee), map.arguments.as_slice()) {
                    (Expression::StaticMemberExpression(m), [only]) if m.property.name == "map" => {
                        match only.as_expression().map(strip) {
                            Some(Expression::ArrowFunctionExpression(a)) => Some(a),
                            _ => None,
                        }
                    }
                    _ => None,
                };
                let Some(arrow) = arrow else {
                    return self.refuse(c.span, shape);
                };
                if arrow.r#async {
                    self.promise_slots.insert(arrow.span);
                } else if let Some(body) = arrow.body.as_expression() {
                    self.promise_slots.insert(strip(body).span());
                }
            }
            _ => return self.refuse(c.span, shape),
        }
        let members = self.expr(arg);
        Py::atom(format!("{helper}({})", members.code))
    }

    /// ADLC B3 (#27): a promise handler (`.then(v => v + x)`) runs when the promise settles, which
    /// may be after the iteration that made it ends: a `lambda` would read the loop binding's
    /// last value. Inside a loop it is a `def` with the keyword-only defaults of R2.9 (what
    /// `hoisted_arrow` writes), as a stored arrow is; where that cannot be (a handler nested in
    /// a callback) it is refused.
    fn handler(&mut self, a: &ArrowFunctionExpression<'_>) -> Py {
        let in_loop = self.breaks.contains(&BreakTarget::Loop);
        if a.r#async || !in_loop || a.body.as_expression().is_none() {
            return self.callback(a);
        }
        if self.in_callback > 0 || self.scopes.is_empty() {
            return self.refuse(
                a.span,
                "promise handler in a callback inside a loop (it may run after the iteration)",
            );
        }
        self.hoisted_arrow(a)
    }

    /// J103-UM2: `p.then(f, g)`, `p.catch(g)`, `p.finally(h)` on a promise of a kept function:
    /// `_js_then(p, f, g)` / `_js_then(p, None, g)` / `_js_finally(p, h)`, each handler an inline
    /// arrow (an async one an `async def`, started where JS calls it), `then`'s first `undefined`.
    fn promise_method(
        &mut self,
        c: &CallExpression<'_>,
        m: &StaticMemberExpression<'_>,
        name: &str,
    ) -> Py {
        self.note_concurrent();
        if !self.promise_slots.contains(&c.span) {
            return self.refuse(c.span, PROMISE_UNOBSERVED_REFUSAL);
        }
        let arity = if name == "then" { 1..=2 } else { 1..=1 };
        if !arity.contains(&c.arguments.len()) {
            let construct = format!(
                "promise method .{name} with {} arguments",
                c.arguments.len()
            );
            return self.refuse(c.span, construct);
        }
        self.promise_slots.insert(strip(&m.object).span());
        let receiver = self.expr(&m.object);
        let mut handlers = Vec::new();
        for (at, arg) in c.arguments.iter().enumerate() {
            match arg.as_expression().map(strip) {
                Some(Expression::ArrowFunctionExpression(a)) => {
                    if a.r#async {
                        self.promise_slots.insert(a.span);
                    } else if let Some(body) = a.body.as_expression() {
                        self.promise_slots.insert(strip(body).span());
                    }
                    handlers.push(self.handler(a).code);
                }
                Some(Expression::Identifier(id))
                    if id.name == "undefined" && at == 0 && name == "then" =>
                {
                    handlers.push("None".to_string());
                }
                _ => {
                    let construct =
                        format!("promise method .{name} handler that is not an inline arrow");
                    return self.refuse(arg.span(), construct);
                }
            }
        }
        let code = match (name, handlers.as_slice()) {
            ("then", [f]) => format!("_js_then({}, {f}, None)", receiver.code),
            ("then", [f, g]) => format!("_js_then({}, {f}, {g})", receiver.code),
            ("catch", [g]) => format!("_js_then({}, None, {g})", receiver.code),
            (_, [h]) => format!("_js_finally({}, {h})", receiver.code),
            _ => unreachable!("the arity was checked"),
        };
        Py::atom(code)
    }

    /// J103-UM2: an async arrow a kept function hands to a combinator's `.map` or as a promise
    /// handler: a nested `async def` before the statement, called through a lambda that starts it
    /// at once (JS runs it to its first `await` where it is called).
    fn async_callback(&mut self, a: &ArrowFunctionExpression<'_>) -> Py {
        if self.in_callback > 0 || self.scopes.is_empty() {
            return self.refuse(a.span, KEPT_ASYNC_ARROW_REFUSAL);
        }
        self.note_concurrent();
        let name = format!("_js_fn{}", self.tmp);
        self.tmp += 1;
        let mut lines = Vec::new();
        let indent = self.cur_indent;
        self.nested_def_with(&name, a, indent, &mut lines, true);
        self.pre.extend(lines);
        // ADLC B3 (#27): in a loop the `def` is rebound each iteration, and the lambda runs when
        // the promise settles: it binds this iteration's function (keyword-only, after `*_js_a`).
        let bound = if self.breaks.contains(&BreakTarget::Loop) {
            format!(", _js_f={name}")
        } else {
            String::new()
        };
        let call = if bound.is_empty() { &name } else { "_js_f" };
        Py::new(
            format!("lambda *_js_a{bound}: _js_start({call}(*_js_a))"),
            LAMBDA,
        )
    }

    /// J103-UM3: the host-callback parameters of a registration adapter `callee` (an imported name,
    /// or a member of a namespace import).
    fn callback_params_of(&self, callee: &Expression<'_>) -> Option<BTreeSet<usize>> {
        match strip(callee) {
            Expression::Identifier(id) if !self.is_scoped(id.name.as_str()) => {
                self.callback_locals.get(id.name.as_str()).cloned()
            }
            Expression::StaticMemberExpression(m) => {
                let Expression::Identifier(ns) = strip(&m.object) else {
                    return None;
                };
                if self.is_scoped(ns.name.as_str()) {
                    return None;
                }
                let module = self.namespaces.get(ns.name.as_str())?;
                self.ctx
                    .callback_adapters
                    .get(&(module.clone(), m.property.name.to_string()))
                    .cloned()
            }
            _ => None,
        }
    }

    /// J103-UM3: a registration adapter's arguments: each host-callback parameter takes an async
    /// arrow, an async arrow a `const` holds for one, or a kept function (`callback_slots`); an
    /// async arrow at any other parameter is refused where it is lowered (`wrong_slots`).
    fn callback_args(&mut self, params: &BTreeSet<usize>, args: &[Argument<'_>]) {
        for (i, arg) in args.iter().enumerate() {
            let Some(e) = arg.as_expression() else {
                continue;
            };
            let e = strip(e);
            if params.contains(&i) {
                let ok = match e {
                    Expression::ArrowFunctionExpression(a) => a.r#async,
                    Expression::Identifier(id) => {
                        let name = id.name.as_str();
                        if self.is_scoped(name) {
                            self.host_arrows.contains(&self.local_base(name))
                        } else {
                            self.ctx.kept_fns.contains(name)
                        }
                    }
                    _ => false,
                };
                if !ok {
                    self.refuse(e.span(), HOST_CALLBACK_VALUE_REFUSAL);
                    continue;
                }
                self.callback_slots.insert(e.span());
                // A kept function the host awaits beside its other work: its awaits are real.
                if let Expression::Identifier(id) = e
                    && !self.is_scoped(id.name.as_str())
                {
                    self.note_host_concurrent(Some(id.name.to_string()));
                }
            } else if matches!(e, Expression::ArrowFunctionExpression(a) if a.r#async) {
                self.wrong_slots.insert(e.span());
            }
        }
    }

    /// J103-UM3: an async arrow handed to a host-callback parameter: a nested `async def` before
    /// the statement, handed over unstarted (the host calls it and awaits it on its own loop).
    /// Its body is a kept body that runs work at once: every `await` a real one.
    fn host_callback(&mut self, a: &ArrowFunctionExpression<'_>) -> Py {
        // J105-MS1: a module-level statement's body (`module_statement`) is outside a function.
        if self.in_callback > 0 || self.scopes.is_empty() || self.in_top_statement {
            return self.refuse(a.span, HOST_CALLBACK_PLACE_REFUSAL);
        }
        self.note_host_concurrent(None);
        let name = format!("_js_fn{}", self.tmp);
        self.tmp += 1;
        let mut lines = Vec::new();
        let indent = self.cur_indent;
        self.host_async = true;
        self.nested_def_with(&name, a, indent, &mut lines, true);
        self.pre.extend(lines);
        Py::atom(name)
    }

    /// J103-UM3: what a host runs beside its other work runs work at once (`Assume::concurrent`):
    /// the named kept function, or (for an arrow) the module function lowered, so that the kept
    /// functions its callbacks await (`kept_edges`) are concurrent too.
    fn note_host_concurrent(&mut self, kept: Option<String>) {
        if let Some(f) = kept.or_else(|| self.cur_fn.as_ref().map(|(f, _)| f.clone())) {
            self.observed.concurrent.insert(f);
        }
    }

    /// J103-UX3 (M2): calling `callee` calls a value the compiler does not know the function of:
    /// a Promise-callable binding, any other local or parameter, a field (a member no class
    /// declares as a method), an element, the answer of another call. A module function, an
    /// import, an adapter or a class's method is not one.
    fn calls_a_value(&self, callee: &Expression<'_>) -> bool {
        match strip(callee) {
            Expression::Identifier(id) => {
                let name = id.name.as_str();
                self.async_locals.contains(name)
                    || (self.is_scoped(name) && !self.kept_locals.contains(&self.local_base(name)))
            }
            Expression::StaticMemberExpression(m) => {
                if let Expression::Identifier(ns) = strip(&m.object)
                    && !self.is_scoped(ns.name.as_str())
                    && self.namespaces.contains_key(ns.name.as_str())
                {
                    return false;
                }
                !self.ctx.class_methods.contains(m.property.name.as_str())
            }
            Expression::Super(_) => false,
            _ => true,
        }
    }

    /// J103-UM3: `callee` is a binding annotated Promise-callable (`async_locals`).
    fn is_promise_binding(&self, callee: &Expression<'_>) -> bool {
        match strip(callee) {
            Expression::Identifier(id) => self.async_locals.contains(id.name.as_str()),
            // J103-UM4: a held field, in a kept method of a class that holds it.
            Expression::StaticMemberExpression(m) => {
                self.in_kept_method
                    && matches!(strip(&m.object), Expression::ThisExpression(_))
                    && self
                        .ctx
                        .held_fields
                        .get(m.property.name.as_str())
                        .is_some_and(|h| self.cur_class.as_ref().is_some_and(|k| h.contains(k)))
            }
            _ => false,
        }
    }

    /// ADLC B3 (#27), R2.6: the optional call `callee?.(args)` inside its chain's `_js_opt_then`
    /// lambda (`chain_general`), where the lambda's parameter stands for the callee's value, which
    /// is neither null nor undefined: it is called when it is a function, else Node's
    /// `<text> is not a function` (V8's text, `?.` included, as `callee_text_opt` renders it).
    fn optional_call(&mut self, c: &CallExpression<'_>) -> Py {
        let Some(name) = self.substituted(&c.callee) else {
            return self.refuse(c.span, "optional call");
        };
        if self.is_promise_binding(&c.callee) {
            return self.refuse(c.span, "optional call of a Promise-returning function");
        }
        // A method read as a value (`xs.join?.(",")`) is no property: it stays refused.
        let method = match strip(&c.callee) {
            Expression::StaticMemberExpression(m) => Some((&m.object, m.property.name.as_str())),
            Expression::ComputedMemberExpression(m) => match strip(&m.expression) {
                Expression::StringLiteral(key) => key.value.as_str().map(|k| (&m.object, k)),
                _ => None,
            },
            _ => None,
        };
        if let Some((object, name)) = method
            && self.is_method_name(object, name)
            && !self.declared_data(object, name)
            && self.method_value_refused(object, name)
        {
            let construct = method_as_value(name);
            return self.refuse(c.span, construct);
        }
        let Some(text) = callee_text_opt(&c.callee) else {
            return self.refuse(
                c.span,
                "a call whose callee V8 words differently in `is not a function`",
            );
        };
        self.spread_call = true;
        let Some(args) = self.args(&c.arguments, None, false) else {
            return Py::atom("None");
        };
        let mut all = vec![name, py_str(&text)];
        all.extend(args);
        Py::atom(format!("_js_call_value({})", all.join(", ")))
    }

    /// J105-FX4: `xs.reduce(cb, init)` / `reduceRight`, `cb` an inline arrow whose answer may be an
    /// integral float (`(a, b) => a + b`): the call's answer int-when-exact (`_js_double_out(...)`),
    /// once, where its accumulator stays the native float the arrow answers, so `_js_add`'s
    /// float+float fast path keeps every step (the wrap of each step would hand it an int and a
    /// float instead).
    fn call(&mut self, c: &CallExpression<'_>) -> Py {
        // J105-AS2: the arrows a timer global of package mode is handed.
        if self.ctx.promise_model
            && let Expression::Identifier(id) = strip(&c.callee)
            && pm_timer_global(id.name.as_str()).is_some()
            && !self.is_local(id.name.as_str())
            && !self.globals.contains_key(id.name.as_str())
        {
            for arg in &c.arguments {
                if let Some(Expression::ArrowFunctionExpression(a)) = arg.as_expression().map(strip)
                {
                    self.timer_args.insert(a.span);
                }
            }
        }
        let reduce_cb = match strip(&c.callee) {
            Expression::StaticMemberExpression(m)
                if matches!(m.property.name.as_str(), "reduce" | "reduceRight") =>
            {
                match c
                    .arguments
                    .first()
                    .and_then(Argument::as_expression)
                    .map(strip)
                {
                    Some(Expression::ArrowFunctionExpression(a))
                        if !matches!(a.body, ArrowFunctionBody::FunctionBody(_)) =>
                    {
                        Some(a.span)
                    }
                    _ => None,
                }
            }
            _ => None,
        };
        let Some(span) = reduce_cb else {
            return self.call_inner(c);
        };
        let outer = self.reduce_cb.replace((span, false));
        let value = self.call_inner(c);
        let float = std::mem::replace(&mut self.reduce_cb, outer).is_some_and(|(_, f)| f);
        if !float || value.top || value.code == "None" {
            return value;
        }
        Py {
            code: format!("_js_double_out({})", value.code),
            prec: ATOM,
            ..value
        }
    }

    fn call_inner(&mut self, c: &CallExpression<'_>) -> Py {
        // J105-SY1 (rows 3-4): `o.#m(...)` / `o.#f(...)`.
        if let Expression::PrivateFieldExpression(p) = strip(&c.callee) {
            return self.private_call(c, p);
        }
        // J87: the call is a whole expression statement (its value is discarded).
        let as_statement = std::mem::take(&mut self.statement_call);
        let generator_ok = std::mem::take(&mut self.generator_call_ok);
        // J105-SY1 (row 5): a generator method's object is iterated where it is made, as a
        // generator function's is (a JS `break` closes it; a Python one leaves it open).
        // J105-SYX (M3): decided by the receiver at run time, not by the name: a call of a name
        // some class declares `*name()` for answers as it does unless the value it answers is a
        // generator (`_js_no_generator`), so `m.entries()` of a Map stays exact. A call whose
        // value is discarded makes nothing run, in JS as in Python.
        if !generator_ok
            && !as_statement
            && let Expression::StaticMemberExpression(m) = strip(&c.callee)
            && self
                .ctx
                .generator_methods
                .contains(m.property.name.as_str())
        {
            let text = self.text(strip(&c.callee).span()).to_string();
            self.generator_call_ok = true;
            let inner = self.call_inner(c);
            if inner.code == "None" {
                return inner;
            }
            return Py::atom(format!(
                "_js_no_generator({}, {})",
                inner.code,
                py_str(&text)
            ));
        }
        if as_statement {
            self.rows.statements.insert(c.span.start);
        }
        if c.optional {
            return self.optional_call(c);
        }
        // J105-NGX (NGR L1): `process.stdout.write(chunk)` / `process.stderr.write(chunk)` as a whole statement:
        // the chunk's bytes on the stream (`_js_node_stream_write`). Its answer (whether the data was flushed) is
        // never read here; read as a value the call stays a run-time refusal (the answer depends on the reader).
        if as_statement
            && let Expression::StaticMemberExpression(m) = strip(&c.callee)
            && m.property.name == "write"
            && !m.optional
            && let Expression::StaticMemberExpression(s) = strip(&m.object)
            && !s.optional
            && let Some(fd) = match s.property.name.as_str() {
                "stdout" => Some(1),
                "stderr" => Some(2),
                _ => None,
            }
            && let Expression::Identifier(p) = strip(&s.object)
            && p.name == "process"
            && self.is_host_global("process")
            && self.ctx.adapters.global("process.stdout").is_none()
        {
            let Some(args) = self.args_py(&c.arguments, None, false) else {
                return Py::atom("None");
            };
            let mut all = vec![fd.to_string()];
            all.extend(args.into_iter().map(|a| a.code));
            return Py::atom(format!("_js_node_stream_write({})", all.join(", ")));
        }
        if let Some(lowered) = self.arguments_call(c) {
            return lowered;
        }
        // J103-U4: the `super(...)` an Error subclass's constructor opens with is its base's
        // `__init__`; `this` is not bound while its arguments are evaluated.
        if let Expression::Super(_) = &c.callee {
            let Some(base) = self.super_base.take() else {
                return self.refuse(
                    c.span,
                    "super(...) anywhere but as the first statement of a constructor",
                );
            };
            let saved = std::mem::replace(&mut self.before_super, true);
            let lowered = self.args_py(&c.arguments, None, false);
            self.before_super = saved;
            let Some(lowered) = lowered else {
                return Py::atom("None");
            };
            let mut args = vec!["self".to_string()];
            args.extend(lowered.iter().map(|a| a.code.clone()));
            return Py::atom(format!("{base}.__init__({})", args.join(", ")));
        }
        // J103-UM4: a held field called anywhere but in its class's kept methods; a method some
        // implementations of which are kept and others not.
        if let Expression::StaticMemberExpression(m) = strip(&c.callee) {
            if let Some(refused) = self.held_read(m) {
                return refused;
            }
            if let Dispatch::Mixed(construct) = self.method_dispatch(m) {
                return self.refuse(c.span, construct);
            }
        }
        // J103-UM3: the arguments a registration adapter takes as host callbacks.
        if let Some(params) = self.callback_params_of(&c.callee) {
            self.callback_args(&params, &c.arguments);
        }
        // J103-C1: an async call is the operand of `await`, nowhere else. J105-AS1: in package
        // mode it answers a promise, a value like any other.
        if !self.ctx.promise_model
            && self.awaited_call != Some(c.span)
            && self.is_async_callee(&c.callee)
        {
            if self.is_kept_callee(&c.callee) {
                // J103-UM2: in a kept function, a kept call whose promise is combined, chained or
                // held in a const: an eager task, started at the call as JS starts it.
                if self.in_kept() && self.promise_slots.contains(&c.span) {
                    self.note_concurrent();
                    self.note_kept_edge(&c.callee);
                    let saved = self.awaited_call.replace(c.span);
                    let value = self.call(c);
                    self.awaited_call = saved;
                    return Py::atom(format!("_js_start({})", value.code));
                }
                // J103-UM1: a kept function's call held, returned or made from sync code.
                return self.refuse(c.span, KEPT_UNAWAITED_REFUSAL);
            }
            return self.refuse(c.span, "async call anywhere but as the operand of await");
        }
        // J105-AS1: `Promise(...)` called without `new`: V8's TypeError, after its arguments.
        if self.ctx.promise_model
            && matches!(strip(&c.callee), Expression::Identifier(id)
                if id.name == "Promise" && !self.is_local("Promise") && !self.is_scoped("Promise"))
        {
            self.pm_used = true;
            let Some(args) = self.args(&c.arguments, None, false) else {
                return Py::atom("None");
            };
            return Py::atom(format!("_js_p_no_new({})", args.join(", ")));
        }
        if let Expression::Identifier(id) = strip(&c.callee)
            && !self.is_scoped(id.name.as_str())
        {
            let kept = self.is_kept_callee(&c.callee);
            self.allow_promise_args(id.name.as_str(), &c.arguments, kept, None);
        }
        if let Expression::StaticMemberExpression(m) = strip(&c.callee) {
            let name = m.property.name.as_str();
            if matches!(strip(&m.object), Expression::Identifier(id) if id.name == "Promise" && !self.is_local("Promise"))
            {
                // J105-AS1: package mode: the statics of `_async.py`.
                if self.ctx.promise_model {
                    return self.pm_static(c, name);
                }
                // J103-UM2: the combinators, in a kept function.
                if self.in_kept() && matches!(name, "all" | "allSettled" | "race" | "any") {
                    return self.combinator(c, name);
                }
                let construct = self.keep_hint(PROMISE_REFUSAL);
                return self.refuse(c.span, construct);
            }
            // J105-AS1: package mode: `.then` / `.catch` / `.finally` on any receiver, a promise's
            // own method or the receiver's member (a user thenable), decided at run time.
            if self.ctx.promise_model
                && matches!(name, "then" | "catch" | "finally")
                && !c.optional
                && !m.optional
            {
                return self.pm_method(c, m, name);
            }
            // J103-UM2: a promise of a kept function, chained.
            if matches!(name, "then" | "catch" | "finally")
                && self.in_kept()
                && self.is_promise_expr(&m.object)
            {
                return self.promise_method(c, m, name);
            }
            if matches!(name, "then" | "catch" | "finally")
                && !self.ctx.class_methods.contains(name)
            {
                let construct = self.keep_hint(&format!(
                    "promise method .{name} (await the async call instead)"
                ));
                return self.refuse(c.span, construct);
            }
        }
        if let Some(filled) = self.array_filled(c) {
            return filled;
        }
        if let Some(own) = self.has_own_property_call(c) {
            return own;
        }
        if !c.optional
            && let Some(holey) = self.array_holey(&c.callee, &c.arguments)
        {
            return holey;
        }
        match strip(&c.callee) {
            Expression::Identifier(id) => {
                let name = id.name.as_str();
                // J89-4a: a generator's object is iterated where it is made, so it is never held
                // (a JS `break` closes it; a Python one leaves it open to be iterated again).
                if !generator_ok && !self.is_scoped(name) && self.generator_fns.contains(name) {
                    return self.refuse(
                        c.span,
                        "generator function called anywhere but as a for-of's iterable or an array spread",
                    );
                }
                // J91-2 (#341): `parseInt(<hash chain>.slice(0, N), 16)`, the hash chain J90-P2's
                // (`createHash(alg).update(x, 'utf8').digest('hex')`) and N a whole literal in
                // `[1, 13]`: `hash_hex_int(alg, x, N)`, the int of the digest's first N hex digits
                // (below 16**13 = 2**52, an index). `x` is evaluated first and nothing else can
                // throw before the hash reads it, as in JS.
                if name == "parseInt"
                    && !self.is_local(name)
                    && let Some((alg, data, digits)) = self.hash_int_chain(c)
                {
                    self.imports
                        .entry(self.ctx.adapter_module.clone())
                        .or_default()
                        .insert("hash_hex_int".to_string());
                    let value = self.expr(data);
                    return len_idx(returned(
                        Ret::Num,
                        format!("hash_hex_int({}, {}, {digits})", py_str(alg), value.code),
                    ));
                }
                // J105-MO1 (C02): an export of a `node:` builtin module, called: its row.
                if !self.is_scoped(name)
                    && let Some((module, export)) = self.node_imports.get(name).cloned()
                {
                    let call = rows::RowCall {
                        phrase: rows::Phrase::Node(&module, &export),
                        position: self.call_position(c.span),
                        receiver: None,
                        args: &c.arguments,
                        span: c.span,
                        callee: None,
                    };
                    return match self.pick(&call) {
                        rows::Pick::Done(py) => py,
                        rows::Pick::Base(_) | rows::Pick::None => {
                            let construct = format!(
                                "import of {export} from node:{module} (no dictionary row's guard holds here)"
                            );
                            self.refuse(c.span, construct)
                        }
                    };
                }
                // J105-GE1: the global's rows (`rows.rs`); its unguarded row is written below.
                let call = rows::RowCall {
                    phrase: rows::Phrase::Global(name),
                    position: self.call_position(c.span),
                    receiver: None,
                    args: &c.arguments,
                    span: c.span,
                    callee: None,
                };
                if !self.is_local(name)
                    && let Some(row) = match self.pick(&call) {
                        rows::Pick::Done(py) => return py,
                        rows::Pick::Base(row) => Some(row),
                        rows::Pick::None => None,
                    }
                {
                    let (helper, (min, max), ret) =
                        (row.helper(), row.min_max(), ret_of(row.returns));
                    if c.arguments.len() < min || c.arguments.len() > max {
                        let construct = format!("argument count for {name}()");
                        return self.refuse(c.span, construct);
                    }
                    // J103-U3 (J103-D9 design (d)): `BigInt(Math.trunc(y))`, `y` a name proven a
                    // finite float (`types::Fact::{f64, finite}`): `int(y)`, Python's exact
                    // truncation toward zero, is the integer `Math.trunc` keeps and `BigInt` takes
                    // (a `-0` truncation is `0n`, as `int(-0.5)` is `0`), so `_JsBigInt(int(y))`.
                    if helper == "_js_bigint"
                        && let Some(y) = self.finite_float_trunc(&c.arguments)
                    {
                        return Py {
                            is_big: true,
                            is_bigint: true,
                            ..Py::atom(format!("_JsBigInt(int({y}))"))
                        };
                    }
                    let Some(args) = self.args_py(&c.arguments, None, false) else {
                        return Py::atom("None");
                    };
                    // J103-U2: `BigInt(x)`, `x` a proven number: `_js_bigint` answers a fresh
                    // `_JsBigInt` itself (or raises RangeError), so the value is `big`; `x` a safe
                    // int: `_JsBigInt(x)`, the helper's J103-D7 first branch, inline.
                    if helper == "_js_bigint"
                        && let [x] = args.as_slice()
                        && x.is_num
                        && x.is_double
                        && !x.top
                        && !x.code.starts_with('*')
                    {
                        let code = if x.is_int {
                            format!("_JsBigInt({})", x.code)
                        } else {
                            format!("_js_bigint({})", x.code)
                        };
                        return Py {
                            is_big: true,
                            is_bigint: true,
                            ..Py::atom(code)
                        };
                    }
                    let args: Vec<String> = args.into_iter().map(|a| a.code).collect();
                    return returned(ret, format!("{helper}({})", args.join(", ")));
                }
                if self.classes.contains_key(name) && !self.scopes.iter().any(|s| s.contains(name))
                {
                    return self.refuse(c.span, "calling a class without new");
                }
                // J105-FM4 (FM1 spec 7.1): `Object(v)`, `Array(a, b)`, `RegExp(p)`, `Map()`, `Set()`
                // (no call row): the builtin's value, called with JS's arguments (`Map()` is V8's
                // TypeError). The binary constructors keep their refusal (VR3's proofs).
                if matches!(name, "Object" | "Array" | "RegExp" | "Map" | "Set")
                    && self.is_host_global(name)
                    && self.builtin_value(name)
                    && let Some(value) = self.pick_global_value(name, id.span)
                {
                    let Some(args) = self.args(&c.arguments, None, false) else {
                        return Py::atom("None");
                    };
                    return Py::atom(format!("{}({})", value.code, args.join(", ")));
                }
                if !self.is_scoped(name)
                    && let Some(sig) = self.sigs.get(name).cloned()
                {
                    return self.module_call(name, &sig, c);
                }
                // J91-3 (#341): a direct call of a local function (`Seal::Call`).
                if self.is_scoped(name) {
                    self.seal = Some(Seal::Call);
                }
                let callee = self.resolve(name, id.span);
                // J88-2: an adapter function called with `...xs` of an array PROVEN a list.
                if self.adapter_fns.contains(name)
                    && !self.is_scoped(name)
                    && c.arguments
                        .iter()
                        .any(|a| matches!(a, Argument::SpreadElement(_)))
                {
                    let mut codes = Vec::new();
                    for arg in &c.arguments {
                        match arg {
                            Argument::SpreadElement(spread) => {
                                let value = self.spread_value(&spread.argument);
                                if !value.is_list {
                                    return self.refuse(
                                        spread.span,
                                        "spread of a value not proven an array",
                                    );
                                }
                                codes.push(format!("*_js_spread_args({}, None, True)", value.code));
                            }
                            other => {
                                let e = other.as_expression().expect("not a spread");
                                codes.push(self.expr(e).code);
                            }
                        }
                    }
                    return Py::atom(format!("{}({})", callee.code, codes.join(", ")));
                }
                self.spread_call = true;
                let Some(lowered) = self.args_py(&c.arguments, None, false) else {
                    return Py::atom("None");
                };
                let args: Vec<String> = lowered.iter().map(|a| a.code.clone()).collect();
                let called = Py::atom(format!("{}({})", callee.code, args.join(", ")));
                // J91-3 (#341): an adapter whose row promises a `str` (`Contract::Str`): its answer.
                if self.str_fns.contains(name) && !self.is_scoped(name) {
                    return Py {
                        is_str: true,
                        ..called
                    };
                }
                // J94-3P: an adapter whose row promises a `bool` (`Contract::Bool`): its answer.
                if self.bool_fns.contains(name) && !self.is_scoped(name) {
                    return Py {
                        is_bool: true,
                        ..called
                    };
                }
                // J91-3 (#341): a function of another compiled module proves of its answer what
                // its returns proved there (`ModuleExports::rets`).
                match self
                    .imported_rets
                    .get(name)
                    .filter(|_| !self.is_scoped(name))
                {
                    Some(fact) => {
                        let fact = fact.clone();
                        called.with_fact(Some(&fact))
                    }
                    None => called,
                }
            }
            Expression::StaticMemberExpression(m) => {
                if m.optional && self.substituted(&m.object).is_none() {
                    return self.refuse(m.span, "optional chaining");
                }
                let method = m.property.name.as_str();
                // J105-SY2: `super.m(...)` in an instance member of a derived class: a method of
                // the base chain, called on `this` (Python's `super(C, self)` walks the same MRO
                // JS walks from the base's prototype); any other member is read, then called.
                if let Expression::Super(_) = &m.object
                    && let Some(class) = self.instance_super.clone()
                {
                    let known = self.class_ctx.as_ref().is_some_and(|ctx| {
                        ctx.methods.contains(method) && !ctx.bag.contains(method)
                    });
                    let inherited = self.cur_class.as_ref().is_some_and(|key| {
                        self.class_base_key(key)
                            .is_some_and(|base| self.chain_has_method(&base, method))
                    });
                    self.spread_call = true;
                    let Some(args) = self.args(&c.arguments, None, false) else {
                        return Py::atom("None");
                    };
                    if known && inherited {
                        return Py::atom(format!(
                            "super({class}, self).{method}({})",
                            args.join(", ")
                        ));
                    }
                    let mut all = vec![
                        format!("_js_cls_super_get({class}, self, {})", py_str(method)),
                        py_str(&format!("(intermediate value).{method}")),
                    ];
                    all.extend(args);
                    return Py::atom(format!("_js_call_value({})", all.join(", ")));
                }
                // J105-SY2: `super.m(...)` in a static method of a derived class: a static method
                // of the base chain, called with the class as `this`; any other member is read
                // from the base, then called.
                if let Expression::Super(_) = &m.object
                    && let Some((class, _)) = self.static_method_super.clone()
                {
                    let known = self.base_static_method(method);
                    self.spread_call = true;
                    let Some(args) = self.args(&c.arguments, None, false) else {
                        return Py::atom("None");
                    };
                    if known {
                        return Py::atom(format!(
                            "super({class}, {class}).{method}({})",
                            args.join(", ")
                        ));
                    }
                    let mut all = vec![
                        format!("_js_cls_super_static({class}, {})", py_str(method)),
                        py_str(&format!("(intermediate value).{method}")),
                    ];
                    all.extend(args);
                    return Py::atom(format!("_js_call_value({})", all.join(", ")));
                }
                // J105-FM3 (FM1 spec 3.2): `f.call(t, ...)`, `f.apply(t, a)`, `f.bind(t, ...)` of
                // a function value (no compiled class declares a method of that name).
                // J105-RF2: `Reflect.apply(f, t, args)` is the dictionary's static row, not
                // `Function.prototype.apply` of a value named `Reflect`.
                let reflect_apply = method == "apply"
                    && matches!(strip(&m.object), Expression::Identifier(id)
                        if id.name == "Reflect" && self.is_host_global("Reflect"));
                if matches!(method, "call" | "apply" | "bind")
                    && !reflect_apply
                    && !self.class_this(&m.object)
                    && !matches!(strip(&m.object), Expression::Super(_))
                    && !self.is_class_method_name(method)
                {
                    return self.function_method(c, m, method);
                }
                // J86: `this.m(...)` calls a method the class declares, directly.
                if self.class_this(&m.object) {
                    let declared = self
                        .class_ctx
                        .as_ref()
                        .is_some_and(|class| class.methods.contains(method));
                    // J88-2: `this.f(...)` where `f` is a FIELD holding a function (a clock the
                    // constructor was given). J105-FMX (B2): JS passes `this`, and since FM3 a
                    // compiled function may read it, so the call is `_js_call_member`'s (the
                    // instance its `this`, JS's arity), as the bag's below is.
                    let field = self
                        .class_ctx
                        .as_ref()
                        .is_some_and(|class| class.members.contains(method));
                    // J105-CM1 (C05, row 3): a member of the attribute bag (no declaration types
                    // it), or one that shadows a method of the same name: its value is read
                    // first (`undefined` before its assignment, the method while none shadows
                    // it), then called, or Node's `this.f is not a function`.
                    let bag = self.class_ctx.as_ref().is_some_and(|class| {
                        class.bag.contains(method) || class.shadow.contains(method)
                    });
                    // A held field (J103-UM4: a Promise-callable binding a kept method awaits) is
                    // the attribute called, as before: reading it as a value is refused at run
                    // time, and the host's callable reads no `this`.
                    if !bag && !declared && field && self.is_promise_binding(&c.callee) {
                        self.spread_call = true;
                        let Some(args) = self.args(&c.arguments, None, false) else {
                            return Py::atom("None");
                        };
                        return Py::atom(format!("self.{method}({})", args.join(", ")));
                    }
                    let open = !declared
                        && !field
                        && bag_name_ok(method, false)
                        && self.class_ctx.as_ref().is_some_and(|class| class.open_base);
                    if bag || (!declared && field) || open {
                        self.spread_call = true;
                        let Some(args) = self.args(&c.arguments, None, false) else {
                            return Py::atom("None");
                        };
                        // A bag or shadowing member is read as its attribute (the method until
                        // shadowed, which `_js_get` refuses to read as a value).
                        return Py::atom(format!(
                            "_js_call_member(self, {}, {}, {}{})({})",
                            py_str(method),
                            py_str(&format!("this.{method}")),
                            arg_count(&c.arguments),
                            if bag || open { ", getattr" } else { "" },
                            args.join(", ")
                        ));
                    }
                    if !declared {
                        let construct =
                            format!("this.{method}() for a method the class does not declare");
                        return self.refuse(c.span, construct);
                    }
                    self.spread_call = true;
                    let Some(args) = self.args(&c.arguments, None, false) else {
                        return Py::atom("None");
                    };
                    // J103-UM5: a kept public method of an exported class (a subclass may keep
                    // its own under either name): the receiver's class decides at the call.
                    if self.kept_by_private_name(method)
                        && self.cur_class.as_ref().is_some_and(|key| {
                            !self
                                .ctx
                                .private_kept
                                .contains(&(key.clone(), method.to_string()))
                        })
                        && self.is_kept_callee(&c.callee)
                    {
                        let mut all = vec!["self".to_string(), py_str(method)];
                        all.extend(args);
                        return Py::atom(format!("_js_invoke_kept({})", all.join(", ")));
                    }
                    let py = self.method_py(method);
                    return Py::atom(format!("self.{py}({})", args.join(", ")));
                }
                // J88-2: `new Date(ms).toISOString()`.
                if method == "toISOString"
                    && c.arguments.is_empty()
                    && let Expression::NewExpression(n) = strip(&m.object)
                    && matches!(strip(&n.callee), Expression::Identifier(d) if d.name == "Date")
                    && !self.is_local("Date")
                    && n.arguments.is_empty()
                {
                    // J89-4a: `new Date().toISOString()` is the clock now: `new Date(Date.now())`.
                    return returned(Ret::Str, "_js_date_to_iso(_js_now())".to_string());
                }
                if method == "toISOString"
                    && c.arguments.is_empty()
                    && let Expression::NewExpression(n) = strip(&m.object)
                    && matches!(strip(&n.callee), Expression::Identifier(d) if d.name == "Date")
                    && !self.is_local("Date")
                    && n.arguments.len() == 1
                {
                    let Some(args) = self.args(&n.arguments, None, false) else {
                        return Py::atom("None");
                    };
                    return returned(Ret::Str, format!("_js_date_to_iso({})", args[0]));
                }
                // J93-3 (#316 G5): `new Date(ms).getUTC<Field>()` for the six calendar and clock
                // fields: `_js_date_utc(ms, "<Field>")`, the field of TimeClip(ms) or NaN.
                if let Some(part) = method.strip_prefix("getUTC")
                    && matches!(
                        part,
                        "FullYear"
                            | "Month"
                            | "Date"
                            | "Hours"
                            | "Minutes"
                            | "Seconds"
                            | "Milliseconds"
                    )
                    && c.arguments.is_empty()
                    && let Expression::NewExpression(n) = strip(&m.object)
                    && matches!(strip(&n.callee), Expression::Identifier(d) if d.name == "Date")
                    && !self.is_local("Date")
                    && n.arguments.len() == 1
                {
                    let Some(args) = self.args(&n.arguments, None, false) else {
                        return Py::atom("None");
                    };
                    return returned(
                        Ret::Num,
                        format!("_js_date_utc({}, {})", args[0], py_str(part)),
                    );
                }
                // J90-P2: `createHash('sha256' | 'sha1').update(x, 'utf8').digest('hex')` (the
                // node:crypto adapter): `hash_hex(alg, x)`, the three calls' checks and bytes at
                // once. The algorithm is a literal the adapter takes, so no call can throw before
                // `x` is evaluated, as in JS.
                if method == "digest"
                    && let Some((alg, data)) = self.hash_chain(c, m)
                {
                    self.imports
                        .entry(self.ctx.adapter_module.clone())
                        .or_default()
                        .insert("hash_hex".to_string());
                    let value = self.expr(data);
                    return returned(
                        Ret::Str,
                        format!("hash_hex({}, {})", py_str(alg), value.code),
                    );
                }
                // J94-4 (#316 G6): `o.f(...)` for `o` a module `const` bound to an object literal
                // of module functions (`fn_objects`, a seam table) and `f` one of its keys that
                // names a function declaration: `o["f"](...)`, the function the key holds when
                // the call runs (a test may have replaced it). JS also passes `o` as `this`, which
                // no compiled function declaration reads.
                if let Expression::Identifier(object) = strip(&m.object)
                    && !self.is_scoped(object.name.as_str())
                    && let Some(func) = self
                        .fn_objects
                        .get(object.name.as_str())
                        .and_then(|table| table.get(method))
                    && self.sigs.get(func.as_str()).is_some_and(|sig| !sig.this)
                    && !self.generator_fns.contains(func.as_str())
                    && !self.is_scoped(func.as_str())
                {
                    let receiver = self.expr(&m.object);
                    self.spread_call = true;
                    let Some(args) = self.args(&c.arguments, None, false) else {
                        return Py::atom("None");
                    };
                    return Py::atom(format!(
                        "{}[{}]({})",
                        receiver.at(ATOM),
                        py_str(method),
                        args.join(", ")
                    ));
                }
                if let Expression::Identifier(object) = strip(&m.object)
                    && !self.is_local(object.name.as_str())
                    && !self.classes.contains_key(object.name.as_str())
                {
                    return self.static_call(object.name.as_str(), method, c);
                }
                // J105-FM4 (FM1 spec 7.1): `O.keys(x)`, `const O = Object`: the builtin's own static.
                if let Expression::Identifier(object) = strip(&m.object)
                    && let Some(builtin) = self.builtin_alias(object.name.as_str())
                {
                    return self.static_call(&builtin, method, c);
                }
                // J94-5 (#316 G6): `ns.f.g(...)`, `ns` a namespace-imported Node module
                // (`fs.realpathSync.native(p)`): the module's adapter row named `f.g`, called
                // with the arguments as given; no row is a refusal, as for `ns.f(...)`.
                if let Expression::StaticMemberExpression(inner) = strip(&m.object)
                    && let Expression::Identifier(ns) = strip(&inner.object)
                    && !self.is_local(ns.name.as_str())
                    && self.namespaces.contains_key(ns.name.as_str())
                {
                    let dotted = format!("{}.{method}", inner.property.name);
                    return self.static_call(ns.name.as_str(), &dotted, c);
                }
                // J88-2: `C.m(...)`, a static method a compiled class declares.
                if let Expression::Identifier(object) = strip(&m.object)
                    && !self.is_scoped(object.name.as_str())
                    && let Some(py) = self.classes.get(object.name.as_str()).cloned()
                {
                    self.spread_call = true;
                    let Some(args) = self.args(&c.arguments, None, false) else {
                        return Py::atom("None");
                    };
                    // J105-FMX (FM4 leftover 1): a cast callee (`(C.s as any)()`) escaped the type
                    // checker's arity check: called as JS calls it (`_js_call_value`).
                    if is_cast(&c.callee) {
                        let mut all = vec![
                            format!("{py}.{method}"),
                            py_str(&format!("{}.{method}", object.name)),
                        ];
                        all.extend(args);
                        return Py::atom(format!("_js_call_value({})", all.join(", ")));
                    }
                    return Py::atom(format!("{py}.{method}({})", args.join(", ")));
                }
                // J105-G1A (row 1): `C.m(...)`, a static method of a function-local class `C`.
                if let Expression::Identifier(object) = strip(&m.object)
                    && !is_cast(&c.callee)
                    && self
                        .local_static(object.name.as_str(), object.span.start, method)
                        .is_some()
                {
                    // J105-G1X (G1R B1): read as an identifier is (`local_ctor`'s note).
                    let py = self.resolve(object.name.as_str(), object.span).code;
                    self.spread_call = true;
                    let Some(args) = self.args(&c.arguments, None, false) else {
                        return Py::atom("None");
                    };
                    return Py::atom(format!("{py}.{method}({})", args.join(", ")));
                }
                // J105-PM1 (object model 6.7): `f.k(...)` of a module function is its expando
                // `k` (`picomatch.test = ...`), never a builtin row of the same name; the
                // `Function.prototype` / `Object.prototype` names stay where they are.
                if let Expression::Identifier(object) = strip(&m.object)
                    && !self.is_scoped(object.name.as_str())
                    && self.sigs.contains_key(object.name.as_str())
                    && !self.classes.contains_key(object.name.as_str())
                    && !matches!(
                        method,
                        "call"
                            | "apply"
                            | "bind"
                            | "toString"
                            | "toLocaleString"
                            | "valueOf"
                            | "hasOwnProperty"
                            | "isPrototypeOf"
                            | "propertyIsEnumerable"
                    )
                    && let Some(text) = callee_text(&c.callee)
                {
                    let receiver = self.expr(&m.object);
                    self.spread_call = true;
                    let Some(args) = self.args(&c.arguments, None, false) else {
                        return Py::atom("None");
                    };
                    return Py::atom(format!(
                        "_js_call_member({}, {}, {})({})",
                        receiver.code,
                        py_str(method),
                        py_str(&text),
                        args.join(", ")
                    ));
                }
                let class_method = self.ctx.class_methods.contains(method)
                    || self.imported_methods.contains(method);
                // J105-GE1: the method's rows (`rows.rs`); its unguarded row is written below.
                let call = rows::RowCall {
                    phrase: rows::Phrase::Method(method, class_method),
                    position: self.call_position(c.span),
                    receiver: Some(&m.object),
                    args: &c.arguments,
                    span: c.span,
                    callee: Some(&c.callee),
                };
                let builtin = match self.pick(&call) {
                    rows::Pick::Done(py) => return py,
                    rows::Pick::Base(row) => Some(row),
                    rows::Pick::None => None,
                };
                // ADLC B3 (#27): `d.getTime()` / `d.toISOString()` of any other receiver (exsorted's
                // `if (a instanceof Date) { a.getTime() ... }`): J105-DT1: a Date's own method
                // (`_js_date_method`); any other receiver is refused at run time. When a compiled
                // class declares the name, the call is `_js_invoke` below, which runs a Date's own
                // method too (J105-DTX, DTR m1).
                if !class_method
                    && c.arguments.is_empty()
                    && matches!(method, "getTime" | "toISOString")
                {
                    let receiver = self.expr(&m.object);
                    let code = format!("_js_date_method({}, {})", receiver.code, py_str(method));
                    let ret = if method == "getTime" {
                        Ret::Num
                    } else {
                        Ret::Str
                    };
                    return returned(ret, code);
                }
                let Some(row) = builtin else {
                    if class_method {
                        // J86: a method a compiled class (or an adapter class) declares.
                        let receiver = self.expr(&m.object);
                        self.spread_call = true;
                        let Some(args) = self.args(&c.arguments, None, false) else {
                            return Py::atom("None");
                        };
                        let mut all = vec![receiver.code, py_str(method)];
                        all.extend(args);
                        // J103-UM5: a kept call some class answers under its private name.
                        let helper = if self.kept_by_private_name(method)
                            && self.is_kept_callee(&c.callee)
                        {
                            "_js_invoke_kept"
                        } else {
                            "_js_invoke"
                        };
                        return Py::atom(format!("{helper}({})", all.join(", ")));
                    }
                    // ADLC B3 (#27), R2.5: a name no builtin, class or method list knows is a
                    // property holding a function, checked when the call runs. J105-FM3: so is a
                    // legacy HTML method of strings (`bold`, ...) on a receiver not proven a string:
                    // no other builtin has one, and a string receiver stops loudly at the read.
                    if !is_js_method_name(method)
                        || (is_legacy_html_method(method)
                            && !is_method_row(method)
                            && !self.py_of_proven_string(&m.object))
                    {
                        // J105-FM2b (FM1 spec 9.3): in a chain, V8 prints the callee's `?.` as
                        // written (`memo?.attach is not a function`).
                        let Some(text) =
                            callee_text(&c.callee).or_else(|| callee_text_opt(&c.callee))
                        else {
                            return self.refuse(
                                c.span,
                                "a call whose callee V8 words differently in `is not a function`",
                            );
                        };
                        let receiver = self.expr(&m.object);
                        self.spread_call = true;
                        let Some(args) = self.args(&c.arguments, None, false) else {
                            return Py::atom("None");
                        };
                        // The receiver is read before the arguments run, as in JS. J105-FMX
                        // (B1): with the number of arguments passed, for JS's arity rule.
                        return Py::atom(format!(
                            "_js_call_member({}, {}, {}, {})({})",
                            receiver.code,
                            py_str(method),
                            py_str(&text),
                            arg_count(&c.arguments),
                            args.join(", ")
                        ));
                    }
                    let construct = format!("builtin method .{method}");
                    return self.refuse(c.span, construct);
                };
                let ((min, max), callback, ret) = (row.min_max(), row.callback, row_ret(row));
                // A name a class shares with a builtin is dispatched at run time, so the builtin's
                // arity is checked only when no class could be the receiver.
                // J105-FM3 (FM1 spec 3.2): a callback method's `thisArg` (`xs.forEach(fn, t)`): the
                // callback's `this` (`callback_this`). It is lowered before the callback, so it is
                // a name or a literal, or any expression when the callback is a name or a function
                // literal (whose evaluation observes nothing).
                let quiet_callback = c
                    .arguments
                    .first()
                    .and_then(Argument::as_expression)
                    .is_some_and(|f| {
                        matches!(
                            strip(f),
                            Expression::Identifier(_)
                                | Expression::FunctionExpression(_)
                                | Expression::ArrowFunctionExpression(_)
                        )
                    });
                let this_arg = (!class_method
                    && callback == Some(0)
                    && c.arguments.len() == max + 1
                    && takes_this_arg(method))
                .then(|| c.arguments.last().and_then(Argument::as_expression))
                .flatten()
                .filter(|t| {
                    quiet_callback
                        || matches!(
                            strip(t),
                            Expression::Identifier(_)
                                | Expression::ThisExpression(_)
                                | Expression::NullLiteral(_)
                                | Expression::NumericLiteral(_)
                                | Expression::StringLiteral(_)
                                | Expression::BooleanLiteral(_)
                        )
                });
                let call_args = &c.arguments[..c.arguments.len() - usize::from(this_arg.is_some())];
                if !class_method && (call_args.len() < min || call_args.len() > max) {
                    // J105-G1A (row 2): no builtin of the name takes this many arguments, so on a
                    // receiver nothing proves a builtin's (a name bound to anything, as an
                    // imported function with properties: `picomatch.test(s, re)`) the call is
                    // JS's: the property's value, called with JS's arity rule (FM,
                    // `_js_call_member`); a builtin's method read so stops loudly at run time.
                    if this_arg.is_none()
                        && self.receiver_unproven(&m.object)
                        && let Some(text) = callee_text(&c.callee)
                    {
                        let receiver = self.expr(&m.object);
                        self.spread_call = true;
                        let Some(args) = self.args(&c.arguments, None, false) else {
                            return Py::atom("None");
                        };
                        // J105-G1X (G1R m1): a builtin receiver at run time runs the row's
                        // helper with the arguments it reads (`_js_member_extra`); a callback
                        // method keeps the property call (its `thisArg` is not dropped).
                        let (helper, most) = if callback.is_none() && call_args.len() > max {
                            ("_js_member_extra", format!(", {max}"))
                        } else {
                            ("_js_call_member", String::new())
                        };
                        return Py::atom(format!(
                            "{helper}({}, {}, {}, {}{most})({})",
                            receiver.code,
                            py_str(method),
                            py_str(&text),
                            arg_count(&c.arguments),
                            args.join(", ")
                        ));
                    }
                    let construct = format!("argument count for .{method}");
                    return self.refuse(c.span, construct);
                }
                // J103-U6 (B3): `s.matchAll(re)` is an iterator in JS. DR-TX1: it is a lazy one
                // here too (`_JsLiveIter`: the clone is made at the call, each match found when
                // the loop asks for it). DR-TX1F1: it may be stored, read with `.next()`, spread,
                // looped over or handed to `Array.from`; what is not modelled (`.length`, `[i]`,
                // the iterator helpers) is a loud run-time refusal. Only a call that is iterated
                // at once keeps the list fact of its elements.
                // J105-DXX (DXR B1): `keys()`, `values()` and `entries()` answer a live iterator
                // (`_JsLiveIter`) for an array too; their rows say `array` for the call iterated
                // at once, which keeps its list fact, as `matchAll`'s does.
                let ret = if matches!(method, "matchAll" | "keys" | "values" | "entries")
                    && !class_method
                    && !generator_ok
                {
                    Ret::Any
                } else {
                    ret
                };
                // J87-3: an adapter function may be `.sort`'s comparator (`xs.sort(cmpCodepoint)`):
                // `_js_m_sort` calls it with exactly the two values JS passes.
                let callback = match c.arguments.first().and_then(Argument::as_expression) {
                    Some(Expression::Identifier(id))
                        if method == "sort"
                            && self.adapter_fns.contains(id.name.as_str())
                            && !self.is_scoped(id.name.as_str()) =>
                    {
                        None
                    }
                    _ => callback,
                };
                // J89-3: `xs.sort((a, b) => t[b] - t[a] || a - b)` (or `t[a] - t[b]`) for `t` a
                // Float64Array: a key sort when the items allow it (`_js_sort_by_f64`), else the
                // general sort with the same comparator.
                let by_key = if method == "sort" && c.arguments.len() == 1 {
                    c.arguments[0]
                        .as_expression()
                        .and_then(|e| self.key_comparator(e))
                } else {
                    None
                };
                // J90-P: `xs.sort((a, b) => k(a) - k(b))` (or `k(b) - k(a)`) for a pure key `k`:
                // a stable sort by the keys when every key is a number and none is NaN
                // (`_js_sort_keyed`), else the general sort with the same comparator.
                let keyed = if method == "sort"
                    && !class_method
                    && by_key.is_none()
                    && c.arguments.len() == 1
                {
                    c.arguments[0]
                        .as_expression()
                        .and_then(|e| self.keyed_comparator(e))
                } else {
                    None
                };
                // J90-P2: `xs.sort((a, b) => k1(a) - k1(b) || cmpCodepoint(k2(a), k2(b)) || ...)`:
                // stable sorts by each key, last first, when every key is a number JS holds
                // exactly and none is NaN (a code-point key: a `str`), else the general sort.
                let lex = if method == "sort"
                    && !class_method
                    && by_key.is_none()
                    && keyed.is_none()
                    && c.arguments.len() == 1
                {
                    c.arguments[0]
                        .as_expression()
                        .and_then(|e| self.lex_comparator(e))
                } else {
                    None
                };
                // J90-2: `xs.every((x) => Number.isInteger(x))` / `xs.every((x) => typeof x ===
                // 'string')`, the hot index's shape checks over 5,000-element columns: one helper
                // per test, which answers at C speed for a list of exactly that Python type and
                // runs the same per-element test as the general lowering otherwise.
                if method == "every"
                    && !class_method
                    && c.arguments.len() == 1
                    && let Some(test) = c.arguments[0]
                        .as_expression()
                        .and_then(|e| self.every_test(e))
                {
                    let receiver = self.expr(&m.object);
                    let result =
                        returned(Ret::Bool, format!("_js_every_{test}({})", receiver.code));
                    return if receiver.top {
                        result.with_fact(None)
                    } else {
                        result
                    };
                }
                // J90-P2: `xs.every/some/map/filter((x) => e)` with one plain parameter and no
                // function inside `e`: the comprehension `_js_m_every` (...) runs, with `e` inline
                // instead of a lambda called per element.
                if matches!(method, "every" | "some" | "map" | "filter")
                    && !class_method
                    && c.arguments.len() == 1
                    && let Some(Expression::ArrowFunctionExpression(arrow)) =
                        c.arguments[0].as_expression().map(strip)
                    && self.inlinable_callback(arrow)
                {
                    // J90-P6: the comprehension's iterable, where `:=` is a SyntaxError.
                    // J103-U3: iterated where it is read, as a for-of's iterable (`Seal::Use`).
                    self.no_walrus += 1;
                    self.seal_next(&m.object, Seal::Use);
                    self.sealed_sort = matches!(strip(&m.object), Expression::CallExpression(s)
                        if matches!(strip(&s.callee), Expression::StaticMemberExpression(sm)
                            if sm.property.name == "sort"));
                    let receiver = self.expr(&m.object);
                    self.sealed_sort = false;
                    self.no_walrus -= 1;
                    let items = if receiver.is_list {
                        receiver.at(OR + 1)
                    } else {
                        format!("_js_array({}, {})", py_str(method), receiver.code)
                    };
                    // ADLC B3 (#27, B3-X1F1): always bounded: any callback may reach the receiver
                    // (a call, a getter), and Node reads the length once; `map` refuses a
                    // receiver that shrinks (its answer would have a hole).
                    let items = if method == "map" {
                        format!("_js_bounded_map({items})")
                    } else {
                        format!("_js_bounded({items})")
                    };
                    self.hot_comp += 1;
                    let (param, value) = self.inline_callback(
                        arrow,
                        matches!(method, "every" | "some"),
                        element_param(&receiver),
                    );
                    self.hot_comp -= 1;
                    // J105-FX2 row 3: a `map` element is an element of the array it answers, as
                    // an array literal's is: proven a float, it leaves int-when-exact (`k + v` of
                    // an int and a float, where the general twin's `_js_add` answers an int).
                    let value = if method == "map" {
                        let body = arrow
                            .body
                            .as_expression()
                            .expect("inlinable_callback checked an expression body");
                        self.f64_out(body, value)
                    } else {
                        value
                    };
                    // A comprehension's element may be a conditional expression; its `if` clause
                    // may not.
                    let test = |v: &Py, prec: u8| {
                        if v.is_bool {
                            v.at(prec)
                        } else {
                            format!("_js_truthy({})", v.code)
                        }
                    };
                    let (code, ret) = match method {
                        "every" => (
                            format!("all({} for {param} in {items})", test(&value, TERNARY)),
                            Ret::Bool,
                        ),
                        "some" => (
                            format!("any({} for {param} in {items})", test(&value, TERNARY)),
                            Ret::Bool,
                        ),
                        "map" => (
                            format!("[{} for {param} in {items}]", value.at(TERNARY)),
                            Ret::List,
                        ),
                        _ => (
                            format!("[{param} for {param} in {items} if {}]", test(&value, OR)),
                            Ret::List,
                        ),
                    };
                    let result = returned(ret, code);
                    if receiver.top || value.top {
                        return result.with_fact(None);
                    }
                    // J103-U3: `map`'s comprehension is a fresh list of what the body gave.
                    if method == "map" {
                        return result.with_fact(Some(&Fact {
                            list: true,
                            own: true,
                            elem: Some(Box::new(value.fact().shallow())),
                            ..Fact::default()
                        }));
                    }
                    return result;
                }
                // J91-3 (#341): these read or change the receiver in place (`Seal::Use`).
                // J103-U3: and `sort`, which reorders it in place (its comparator is handed
                // elements, never the array), where its answer (the array itself) is not held: a
                // statement, or the receiver an inline comprehension iterates (`sealed_sort`).
                let sealed_sort = std::mem::take(&mut self.sealed_sort);
                if matches!(method, "push" | "set" | "get" | "has" | "add")
                    || method == "sort" && (as_statement || sealed_sort)
                {
                    self.seal_next(&m.object, Seal::Use);
                }
                let receiver = self.expr(&m.object);
                // J89-4a: `a.splice(start, count, ...xs)`, `xs` proven a list.
                let splice_spread = method == "splice";
                self.spread_list = splice_spread;
                // J103-U3: a comparator's parameters are elements of the receiver.
                self.sort_elem = (method == "sort"
                    && !class_method
                    && c.arguments.len() == 1
                    && matches!(
                        c.arguments[0].as_expression().map(strip),
                        Some(Expression::ArrowFunctionExpression(a))
                            if !matches!(a.body, ArrowFunctionBody::FunctionBody(_))
                    ))
                .then(|| element_param(&receiver));
                self.slot_sync = !class_method;
                self.callback_sort = matches!(method, "sort" | "toSorted");
                if let Some(t) = this_arg {
                    let t = self.expr(t);
                    self.callback_this = Some(t.code);
                }
                // J105-FX4: what a container keeps (an array's new elements, a Map's key and
                // value, a Set's item) is an exit value (`exit_expr`), as an array literal's
                // element is.
                self.exit_args = match method {
                    "push" | "unshift" | "set" | "add" => Some(0),
                    "splice" => Some(2),
                    _ => None,
                };
                // J105-TF2X: a statement's store (`xs.push(v);`) binds its proven float inline.
                self.exit_walrus_args = as_statement && self.typed && self.exit_args.is_some();
                let lowered = self.args_py(call_args, callback, method == "push" || splice_spread);
                self.exit_args = None;
                self.callback_this = None;
                self.callback_sort = false;
                self.slot_sync = false;
                self.sort_elem = None;
                let Some(args) = lowered else {
                    return Py::atom("None");
                };
                let spread = c
                    .arguments
                    .iter()
                    .any(|a| matches!(a, Argument::SpreadElement(_)));
                // J91-3 (#341): what a `push` / `set` / `add` puts into a local `const` (`fill`).
                if let Some(fact) = fill_fact(method, &args, spread) {
                    self.fill(&m.object, fact);
                }
                if let Some((keys, descending)) = by_key {
                    let code = format!(
                        "_js_sort_by_f64({}, {}, {}, {})",
                        receiver.code,
                        self.local_py(&keys),
                        if descending { "True" } else { "False" },
                        args[0].code
                    );
                    let result = returned(Ret::List, code);
                    return if receiver.top {
                        result.with_fact(None)
                    } else {
                        result
                    };
                }
                if let Some((arrow, key, descending)) = keyed {
                    // J90-PF: `(a, b) => a - b` (or `b - a`): the item is its own key, so a list
                    // of safe ints sorts by value (`_js_sort_num`), else `_js_sort_keyed` as before.
                    let identity = matches!(
                        (strip(key), &arrow.params.items[0].pattern),
                        (Expression::Identifier(k), BindingPattern::BindingIdentifier(p))
                            if k.name == p.name
                    );
                    let flag = if descending { "True" } else { "False" };
                    let code = if identity {
                        format!(
                            "_js_sort_num({}, {}, {})",
                            receiver.code, flag, args[0].code
                        )
                    } else {
                        let key = self.key_lambda(arrow, key, element_param(&receiver));
                        format!(
                            "_js_sort_keyed({}, {}, {}, {})",
                            receiver.code, key, flag, args[0].code
                        )
                    };
                    let result = returned(Ret::List, code);
                    return if receiver.top {
                        result.with_fact(None)
                    } else {
                        sorted_in_place(&receiver, result)
                    };
                }
                if let Some((arrow, parts)) = lex {
                    let parts: Vec<String> = parts
                        .into_iter()
                        .map(|(key, descending, cp)| {
                            let key = self.key_lambda(arrow, key, element_param(&receiver));
                            let flag = |b: bool| if b { "True" } else { "False" };
                            format!("({key}, {}, {})", flag(descending), flag(cp))
                        })
                        .collect();
                    let code = format!(
                        "_js_sort_lex({}, ({},), {})",
                        receiver.code,
                        parts.join(", "),
                        args[0].code
                    );
                    let result = returned(Ret::List, code);
                    return if receiver.top {
                        result.with_fact(None)
                    } else {
                        sorted_in_place(&receiver, result)
                    };
                }
                // J90-PF: `[...new Set(xs)].sort(cmp)`, `cmp` an adapter whose row promises
                // code-point order (not a local) and `Set` the builtin: `_js_sort_unique(xs, cmp)`,
                // which answers `sorted(set(xs))` for a list of `str`s and the general lowering's
                // own `_js_m_sort([*_JsSet(xs)], cmp)` for anything else.
                if method == "sort"
                    && !class_method
                    && !spread
                    && args.len() == 1
                    && simple_operand(&args[0].code)
                    && matches!(c.arguments[0].as_expression().map(strip),
                        Some(Expression::Identifier(id))
                            if self.codepoint_fns.contains(id.name.as_str())
                                && !self.is_scoped(id.name.as_str()))
                    && let Some(inner) = self.set_spread(&m.object, &receiver.code)
                {
                    let code = format!("_js_sort_unique({inner}, {})", args[0].code);
                    let result = returned(Ret::List, code);
                    return if receiver.top {
                        result.with_fact(None)
                    } else {
                        result
                    };
                }
                // J94-4P: `Object.keys(o).sort(cmp)`, `cmp` an adapter whose row promises
                // code-point order (not a local) and `Object` the builtin: `_js_sorted_keys(o,
                // cmp)`, which answers `sorted(o)` for a dict whose keys are all `str`s (its own
                // keys, each a key `Object.keys` answers; code-point order is `str`'s own `<`,
                // and no two keys tie, so the order `Object.keys` gave them is gone) and the
                // general lowering's own `_js_m_sort(_js_object_keys(o), cmp)` for anything else.
                if method == "sort"
                    && !class_method
                    && !spread
                    && args.len() == 1
                    && simple_operand(&args[0].code)
                    && matches!(c.arguments[0].as_expression().map(strip),
                        Some(Expression::Identifier(id))
                            if self.codepoint_fns.contains(id.name.as_str())
                                && !self.is_scoped(id.name.as_str()))
                    && let Some(inner) = self.object_keys_of(&m.object, &receiver.code)
                {
                    let code = format!("_js_sorted_keys({inner}, {})", args[0].code);
                    let result = returned(Ret::List, code);
                    return if receiver.top {
                        result.with_fact(None)
                    } else {
                        result
                    };
                }
                let optimistic = receiver.top || args.iter().any(|a| a.top);
                if !optimistic
                    && !spread
                    && (class_method || (args.len() >= min && args.len() <= max))
                    && let Some(fast) =
                        self.fast_method(method, &receiver, &args, as_statement, c, &m.object)
                {
                    return fast;
                }
                // J105-TF2 row 2: a receiver proven an array (`rows::never_instance`: a fresh
                // array, a callee's proven answer, a narrowing), which no class instance is, takes
                // the builtin `_js_dispatch` would hand it to, directly; only where the arguments
                // fit the builtin's arity (the dispatch cuts extra ones, the helper would raise).
                let direct = class_method
                    && !optimistic
                    && !spread
                    && (min..=max).contains(&args.len())
                    && rows::never_instance(&receiver.fact());
                let class_method = class_method && !direct;
                let arg_facts: Vec<Fact> = args.iter().map(Py::fact).collect();
                // J103-U3: `xs.map(cb)`, `cb` a hoisted callback whose every return is proven
                // (`Py::returns`): `_js_m_map` answers a fresh list of what `cb` returned.
                let map_returns = match args.as_slice() {
                    [cb] if method == "map" => cb.returns.clone(),
                    _ => None,
                };
                let args: Vec<String> = args.into_iter().map(|a| a.code).collect();
                if class_method {
                    // J86: a compiled class also declares this name, so the receiver decides, as
                    // JS's prototype lookup does: the instance's method, else the builtin.
                    // J105-FX1 (GEX i2): `toString` too. `_js_m_toString` called an instance's own
                    // `toString` with no argument (`x.toString(16)` was `Kundefined`), and its
                    // answer is the method's, not always a string, so the site claims no `str`.
                    let mut all = vec![receiver.code, py_str(method), format!("_js_m_{method}")];
                    all.extend(args);
                    let dispatched = Py::atom(format!("_js_dispatch({})", all.join(", ")));
                    // J94-7P (G6-17): under an optimistic operand the answer is optimistic too, as the
                    // builtin's below is: a round that has not proven the operand yet must not
                    // pin "nothing proven" on the binding it initialises (facts only shrink).
                    return if optimistic {
                        dispatched.with_fact(None)
                    } else {
                        dispatched
                    };
                }
                // J91-3 (#341): what the call proves of its answer from the receiver's or the
                // argument's contents (`contents_fact`), taken before the codes are moved.
                let contents = if optimistic || class_method {
                    None
                } else if let Some(returns) = map_returns {
                    Some(Fact {
                        list: true,
                        own: true,
                        elem: Some(Box::new(returns.shallow())),
                        ..Fact::default()
                    })
                } else {
                    contents_fact(method, &receiver, &arg_facts)
                };
                let text = self.null_proto_text_arg(method, &receiver, &c.callee);
                // J105-NG2X (NG2R B1): a URLSearchParams' `sort()` and `delete()` answer
                // `undefined`, so `.sort`'s `array` and `.delete`'s `boolean` are claimed only for
                // a receiver proven an array (`sort`) or a Map, Set or array (`delete`: `own`).
                let ret = receiver_ret(method, &receiver, ret);
                let mut all = vec![receiver.code];
                all.extend(args);
                all.extend(text);
                let result = returned(ret, format!("_js_m_{method}({})", all.join(", ")));
                if optimistic {
                    return result.with_fact(None);
                }
                // J103-U6 (B3): `_js_m_matchAll` answers a lazy iterator of match arrays (each what
                // `exec` answers: `Fact::match_`) or raises; it is iterated at once (a for-of or
                // a spread), so the list fact stands for its elements only.
                if method == "matchAll" && generator_ok {
                    let each = Fact {
                        match_: true,
                        ..Fact::default()
                    };
                    let fact = Fact {
                        list: true,
                        own: true,
                        elem: Some(Box::new(each)),
                        ..Fact::default()
                    };
                    return result.with_fact(Some(&fact));
                }
                match contents {
                    Some(fact) => result.with_fact(Some(&fact)),
                    None => result,
                }
            }
            // J105-FM2 row 6 (FM1 spec 3.5): an IIFE, `(function () { ... })(args)`: the loose
            // `def` a function expression is (`function_value`), called at once (any argument
            // count: missing ones read `undefined`, extra ones are dropped).
            Expression::FunctionExpression(f) => {
                let callee = self.function_value(f);
                if callee.code == "None" {
                    return callee;
                }
                self.spread_call = true;
                let Some(args) = self.args(&c.arguments, None, true) else {
                    return Py::atom("None");
                };
                Py::atom(format!("{}({})", callee.code, args.join(", ")))
            }
            // J105-FM2 row 6: `(0, f)(args)` (a call with no receiver, as bundlers write it) is
            // `f(args)` when the comma's leading operands are literals with no effect.
            Expression::SequenceExpression(seq)
                if seq.expressions.len() >= 2
                    && seq.expressions[..seq.expressions.len() - 1]
                        .iter()
                        .all(|e| matches!(strip(e), Expression::NumericLiteral(_)))
                    && matches!(
                        strip(seq.expressions.last().expect("two or more")),
                        Expression::Identifier(_)
                            | Expression::StaticMemberExpression(_)
                            | Expression::ComputedMemberExpression(_)
                    ) =>
            {
                // V8 words the callee `(0 , f)` in `is not a function` (spec 9.3).
                let text = format!(
                    "({} , {})",
                    seq.expressions[..seq.expressions.len() - 1]
                        .iter()
                        .map(|e| self.code_text(e.span()))
                        .collect::<Vec<_>>()
                        .join(" , "),
                    self.code_text(seq.expressions.last().expect("two or more").span())
                );
                let callee = self.expr(seq.expressions.last().expect("two or more"));
                self.spread_call = true;
                let Some(args) = self.args(&c.arguments, None, true) else {
                    return Py::atom("None");
                };
                let mut all = vec![callee.code, py_str(&text)];
                all.extend(args);
                Py::atom(format!("_js_call_value({})", all.join(", ")))
            }
            // J105-FM2b (FM1 spec 6.1, row 6): `o['k'](args)` with a string-literal key is
            // `o.k(args)`: the receiver's method (a compiled class's, a Map's or Set's builtin) or
            // the property holding a function, read before the arguments run; V8 words the callee
            // `o.k` in `is not a function`.
            Expression::ComputedMemberExpression(m)
                if !m.optional
                    && matches!(strip(&m.expression), Expression::StringLiteral(k)
                        if k.value.as_str().is_some_and(|k| !k.is_empty()))
                    && !self.class_this(&m.object)
                    && !matches!(strip(&m.object), Expression::Super(_))
                    && !self.is_arguments(&m.object) =>
            {
                let Expression::StringLiteral(key) = strip(&m.expression) else {
                    unreachable!("matched above")
                };
                let key = key.value.as_str().expect("checked above").to_string();
                let Some(text) = callee_text(&c.callee) else {
                    return self.refuse(
                        c.span,
                        "a call whose callee V8 words differently in `is not a function`",
                    );
                };
                let receiver = self.expr(&m.object);
                self.spread_call = true;
                let Some(args) = self.args(&c.arguments, None, false) else {
                    return Py::atom("None");
                };
                Py::atom(format!(
                    "_js_call_key({}, {}, {}, {})({})",
                    receiver.code,
                    py_str(&key),
                    py_str(&text),
                    arg_count(&c.arguments),
                    args.join(", ")
                ))
            }
            // J105-FM3 (FM1 spec 3.2, 9.1): `o[k](args)`, any key: the receiver's method or the
            // property's function, called with the receiver as `this` (`_js_call_key`).
            Expression::ComputedMemberExpression(m)
                if !m.optional
                    && !self.class_this(&m.object)
                    && !matches!(strip(&m.object), Expression::Super(_))
                    && !self.is_arguments(&m.object)
                    && callee_text(&c.callee).is_some() =>
            {
                let text = callee_text(&c.callee).expect("checked above");
                let receiver = self.expr(&m.object);
                let key = self.expr(&m.expression);
                self.spread_call = true;
                let Some(args) = self.args(&c.arguments, None, false) else {
                    return Py::atom("None");
                };
                Py::atom(format!(
                    "_js_call_key({}, {}, {}, {})({})",
                    receiver.code,
                    key.code,
                    py_str(&text),
                    arg_count(&c.arguments),
                    args.join(", ")
                ))
            }
            // J105-FM3 (FM1 spec 9.1): a call's answer called (`f.bind(t)(x)`, `make()(x)`): its
            // value, with no `this`; V8 words the callee `f.bind(...)`.
            Expression::CallExpression(_) if callee_text(&c.callee).is_some() => {
                let text = callee_text(&c.callee).expect("checked above");
                let callee = self.expr(&c.callee);
                self.spread_call = true;
                let Some(args) = self.args(&c.arguments, None, true) else {
                    return Py::atom("None");
                };
                let mut all = vec![callee.code, py_str(&text)];
                all.extend(args);
                Py::atom(format!("_js_call_value({})", all.join(", ")))
            }
            // J105-AS2: an async arrow called where it is written (`(async () => { ... })()`), in
            // package mode: the function value it is, called at once (its promise the answer).
            Expression::ArrowFunctionExpression(a)
                if a.r#async && self.ctx.promise_model && !self.in_kept() =>
            {
                let saved = self.module_init;
                if self.scopes.is_empty() {
                    self.module_init = true;
                }
                let callee = self.expr(&c.callee);
                self.module_init = saved;
                self.spread_call = true;
                let Some(args) = self.args(&c.arguments, None, true) else {
                    return Py::atom("None");
                };
                Py::atom(format!("{}({})", callee.code, args.join(", ")))
            }
            // J105-FM4 (row 4, the G5 case `new Function('return ' + s)()`): a `new` expression's
            // answer called, with no `this`; V8 words the callee `(intermediate value)`.
            Expression::NewExpression(_) => {
                let callee = self.expr(&c.callee);
                if callee.code == "None" {
                    return callee;
                }
                self.spread_call = true;
                let Some(args) = self.args(&c.arguments, None, true) else {
                    return Py::atom("None");
                };
                let mut all = vec![callee.code, py_str("(intermediate value)")];
                all.extend(args);
                Py::atom(format!("_js_call_value({})", all.join(", ")))
            }
            other => self.refuse(other.span(), "call of a computed callee"),
        }
    }

    /// J90-2: `(x) => Number.isInteger(x)` is `"integer"`, `(x) => typeof x === 'string'` (or `==`)
    /// is `"string"`: a one-parameter arrow whose body is exactly that test of its parameter, with
    /// `Number` the global. Any other callback is the general `every`.
    fn every_test(&self, e: &Expression<'_>) -> Option<&'static str> {
        let Expression::ArrowFunctionExpression(arrow) = strip(e) else {
            return None;
        };
        if arrow.r#async || arrow.params.items.len() != 1 || arrow.params.rest.is_some() {
            return None;
        }
        let BindingPattern::BindingIdentifier(param) = &arrow.params.items[0].pattern else {
            return None;
        };
        let is_param = |e: &Expression<'_>| matches!(strip(e), Expression::Identifier(id) if id.name == param.name);
        let body = arrow.body.as_expression()?;
        match strip(body) {
            Expression::CallExpression(call)
                if call.arguments.len() == 1
                    && !call.optional
                    && call.arguments[0].as_expression().is_some_and(is_param) =>
            {
                let Expression::StaticMemberExpression(m) = strip(&call.callee) else {
                    return None;
                };
                let number =
                    matches!(strip(&m.object), Expression::Identifier(id) if id.name == "Number");
                (number && m.property.name == "isInteger" && !self.is_local("Number"))
                    .then_some("integer")
            }
            Expression::BinaryExpression(b)
                if matches!(
                    b.operator,
                    BinaryOperator::StrictEquality | BinaryOperator::Equality
                ) =>
            {
                let typeof_param = |e: &Expression<'_>| {
                    matches!(strip(e), Expression::UnaryExpression(u)
                        if u.operator == UnaryOperator::Typeof && is_param(&u.argument))
                };
                let string = |e: &Expression<'_>| matches!(strip(e), Expression::StringLiteral(s) if s.value == "string");
                ((typeof_param(&b.left) && string(&b.right))
                    || (string(&b.left) && typeof_param(&b.right)))
                .then_some("string")
            }
            _ => None,
        }
    }

    /// J89-3: `(a, b) => t[b] - t[a] || a - b` (descending, `true`) or `(a, b) => t[a] - t[b] ||
    /// a - b` for `t` a Float64Array in scope (non-null assertions and parentheses allowed): the
    /// array's name and the direction. Any other comparator is not a key sort.
    fn key_comparator(&self, e: &Expression<'_>) -> Option<(String, bool)> {
        let Expression::ArrowFunctionExpression(arrow) = strip(e) else {
            return None;
        };
        if arrow.r#async || arrow.params.items.len() != 2 || arrow.params.rest.is_some() {
            return None;
        }
        let param = |k: usize| match &arrow.params.items[k].pattern {
            BindingPattern::BindingIdentifier(id) => Some(id.name.to_string()),
            _ => None,
        };
        let (a, b) = (param(0)?, param(1)?);
        if a == b {
            return None;
        }
        let body = arrow.body.as_expression()?;
        let Expression::LogicalExpression(or) = strip(body) else {
            return None;
        };
        if or.operator != LogicalOperator::Or {
            return None;
        }
        let name = |e: &Expression<'_>| match strip(e) {
            Expression::Identifier(id) => Some(id.name.to_string()),
            _ => None,
        };
        fn difference<'b, 'a>(
            e: &'b Expression<'a>,
        ) -> Option<(&'b Expression<'a>, &'b Expression<'a>)> {
            match strip(e) {
                Expression::BinaryExpression(d) if d.operator == BinaryOperator::Subtraction => {
                    Some((&d.left, &d.right))
                }
                _ => None,
            }
        }
        // The tie-break: `a - b`.
        let (l, r) = difference(&or.right)?;
        if name(l)? != a || name(r)? != b {
            return None;
        }
        // The key: `t[x] - t[y]` with {x, y} = {a, b}.
        let (l, r) = difference(&or.left)?;
        let element = |e: &Expression<'_>| match strip(e) {
            Expression::ComputedMemberExpression(m) if !m.optional => {
                Some((self.typed_array(&m.object)?, name(&m.expression)?))
            }
            _ => None,
        };
        let ((t1, x), (t2, y)) = (element(l)?, element(r)?);
        if t1 != t2 || a == t1 || b == t1 {
            return None;
        }
        if x == b && y == a {
            Some((t1, true))
        } else if x == a && y == b {
            Some((t1, false))
        } else {
            None
        }
    }

    /// J90-P: `(a, b) => k(a) - k(b)` (ascending) or `(a, b) => k(b) - k(a)` (descending), where
    /// `k(x)` reads only `x`, other bindings, member reads and `.get(...)` (no compiled class
    /// declares `get`, so it is a Map's): an expression with no effect, whose value for an item is
    /// the same however often it is computed. The arrow, `k(a)` and whether it is descending.
    fn keyed_comparator<'b, 'a>(
        &self,
        e: &'b Expression<'a>,
    ) -> Option<(&'b ArrowFunctionExpression<'a>, &'b Expression<'a>, bool)> {
        let Expression::ArrowFunctionExpression(arrow) = strip(e) else {
            return None;
        };
        if arrow.r#async || arrow.params.items.len() != 2 || arrow.params.rest.is_some() {
            return None;
        }
        if arrow.params.items.iter().any(|p| p.initializer.is_some()) {
            return None;
        }
        let param = |k: usize| match &arrow.params.items[k].pattern {
            BindingPattern::BindingIdentifier(id) => Some(id.name.to_string()),
            _ => None,
        };
        let (a, b) = (param(0)?, param(1)?);
        if a == b || matches!(&arrow.body, ArrowFunctionBody::FunctionBody(_)) {
            return None;
        }
        let Expression::BinaryExpression(d) = strip(arrow.body.as_expression()?) else {
            return None;
        };
        if d.operator != BinaryOperator::Subtraction {
            return None;
        }
        // `l` is `k(b)` and `r` is `k(a)`: descending; the other way round: ascending.
        if self.swapped(&d.left, &d.right, &a, &b) {
            return Some((arrow, &d.right, true));
        }
        if self.swapped(&d.right, &d.left, &a, &b) {
            return Some((arrow, &d.left, false));
        }
        None
    }

    /// J90-P2: the `x` of `createHash(alg).update(x, 'utf8').digest('hex')`, `createHash` the
    /// node:crypto adapter (not a local) and `alg` the literal `'sha256'` or `'sha1'`: None for
    /// anything else (the calls are then lowered one by one).
    fn hash_chain<'b, 'a>(
        &self,
        c: &'b CallExpression<'a>,
        m: &'b StaticMemberExpression<'a>,
    ) -> Option<(&'static str, &'b Expression<'a>)> {
        let literal = |a: &Argument<'_>, want: &[&'static str]| -> Option<&'static str> {
            match a.as_expression().map(strip) {
                Some(Expression::StringLiteral(s)) => want.iter().copied().find(|w| s.value == *w),
                _ => None,
            }
        };
        if c.optional
            || m.optional
            || c.arguments.len() != 1
            || literal(&c.arguments[0], &["hex"]).is_none()
        {
            return None;
        }
        let Expression::CallExpression(update) = strip(&m.object) else {
            return None;
        };
        let Expression::StaticMemberExpression(um) = strip(&update.callee) else {
            return None;
        };
        if update.optional
            || um.optional
            || um.property.name != "update"
            || update.arguments.len() != 2
            || literal(&update.arguments[1], &["utf8"]).is_none()
        {
            return None;
        }
        let Expression::CallExpression(create) = strip(&um.object) else {
            return None;
        };
        let Expression::Identifier(f) = strip(&create.callee) else {
            return None;
        };
        let adapter = self.hash_fns.contains(f.name.as_str()) && !self.is_scoped(f.name.as_str());
        if !adapter || create.optional || create.arguments.len() != 1 {
            return None;
        }
        let alg = literal(&create.arguments[0], &["sha256", "sha1"])?;
        Some((alg, update.arguments[0].as_expression()?))
    }

    /// J91-2 (#341): the arguments of `parseInt(H.slice(0, N), 16)`, `H` a `hash_chain` and `N` a
    /// whole literal in `[1, 13]`: the algorithm, the hashed value and N. A sha1 hex digest has
    /// 40 digits and a sha256 one 64, so the slice is N digits, all `[0-9a-f]`, and `parseInt`
    /// reads every one of them: the int they spell, below 16**13 = 2**52.
    fn hash_int_chain<'b, 'a>(
        &self,
        c: &'b CallExpression<'a>,
    ) -> Option<(&'static str, &'b Expression<'a>, u32)> {
        let number = |a: &Argument<'_>| match a.as_expression().map(strip) {
            Some(Expression::NumericLiteral(n)) if n.value.fract() == 0.0 => Some(n.value),
            _ => None,
        };
        if c.optional || c.arguments.len() != 2 || number(&c.arguments[1]) != Some(16.0) {
            return None;
        }
        let Some(Expression::CallExpression(slice)) = c.arguments[0].as_expression().map(strip)
        else {
            return None;
        };
        let Expression::StaticMemberExpression(sm) = strip(&slice.callee) else {
            return None;
        };
        if slice.optional
            || sm.optional
            || sm.property.name != "slice"
            || slice.arguments.len() != 2
            || number(&slice.arguments[0]) != Some(0.0)
        {
            return None;
        }
        let digits = number(&slice.arguments[1]).filter(|n| (1.0..=13.0).contains(n))?;
        let Expression::CallExpression(digest) = strip(&sm.object) else {
            return None;
        };
        let Expression::StaticMemberExpression(dm) = strip(&digest.callee) else {
            return None;
        };
        if dm.property.name != "digest" {
            return None;
        }
        let (alg, data) = self.hash_chain(digest, dm)?;
        Some((alg, data, digits as u32))
    }

    /// J90-P2: `(a, b) => c1 || c2 || ... || cn`, each `ci` a key difference `k(a) - k(b)` /
    /// `k(b) - k(a)` or a code-point comparison `cmp(k(a), k(b))` / `cmp(k(b), k(a))` (`cmp` an
    /// adapter whose row promises `compare-codepoints`, not a local), every `k` pure as for
    /// `keyed_comparator`: the arrow and per part its `k(a)`, whether it is descending and whether
    /// it is a code-point part. Only a chain of two or more parts, or one code-point part (one
    /// difference alone is `keyed_comparator`'s).
    #[allow(clippy::type_complexity)]
    fn lex_comparator<'b, 'a>(
        &self,
        e: &'b Expression<'a>,
    ) -> Option<(
        &'b ArrowFunctionExpression<'a>,
        Vec<(&'b Expression<'a>, bool, bool)>,
    )> {
        let Expression::ArrowFunctionExpression(arrow) = strip(e) else {
            return None;
        };
        if arrow.r#async || arrow.params.items.len() != 2 || arrow.params.rest.is_some() {
            return None;
        }
        if arrow.params.items.iter().any(|p| p.initializer.is_some()) {
            return None;
        }
        let param = |k: usize| match &arrow.params.items[k].pattern {
            BindingPattern::BindingIdentifier(id) => Some(id.name.to_string()),
            _ => None,
        };
        let (a, b) = (param(0)?, param(1)?);
        if a == b || matches!(&arrow.body, ArrowFunctionBody::FunctionBody(_)) {
            return None;
        }
        fn chain<'b, 'a>(e: &'b Expression<'a>, out: &mut Vec<&'b Expression<'a>>) {
            match strip(e) {
                Expression::LogicalExpression(or) if or.operator == LogicalOperator::Or => {
                    chain(&or.left, out);
                    chain(&or.right, out);
                }
                other => out.push(other),
            }
        }
        let mut parts = Vec::new();
        chain(arrow.body.as_expression()?, &mut parts);
        let codepoint = |name: &str| self.codepoint_fns.contains(name) && !self.is_scoped(name);
        let mut keys = Vec::new();
        for part in parts {
            let (l, r, cp) = match part {
                Expression::BinaryExpression(d) if d.operator == BinaryOperator::Subtraction => {
                    (&d.left, &d.right, false)
                }
                Expression::CallExpression(c)
                    if !c.optional
                        && c.arguments.len() == 2
                        && matches!(strip(&c.callee), Expression::Identifier(id) if codepoint(id.name.as_str())) =>
                {
                    (
                        c.arguments[0].as_expression()?,
                        c.arguments[1].as_expression()?,
                        true,
                    )
                }
                _ => return None,
            };
            if self.swapped(l, r, &a, &b) {
                keys.push((r, true, cp));
            } else if self.swapped(r, l, &a, &b) {
                keys.push((l, false, cp));
            } else {
                return None;
            }
        }
        (keys.len() >= 2 || keys.first().is_some_and(|k| k.2)).then_some((arrow, keys))
    }

    /// J90-P: `l` is `r` with `a` read as `b`: the same pure expression of the other parameter.
    fn swapped(&self, l: &Expression<'_>, r: &Expression<'_>, a: &str, b: &str) -> bool {
        match (strip(l), strip(r)) {
            (Expression::Identifier(x), Expression::Identifier(y)) => {
                (x.name == b && y.name == a)
                    || (x.name == y.name && x.name != a && x.name != b && x.name != "undefined")
            }
            (Expression::NumericLiteral(x), Expression::NumericLiteral(y)) => {
                x.value.to_bits() == y.value.to_bits()
            }
            (Expression::StringLiteral(x), Expression::StringLiteral(y)) => x.value == y.value,
            (Expression::StaticMemberExpression(x), Expression::StaticMemberExpression(y)) => {
                !x.optional
                    && !y.optional
                    && x.property.name == y.property.name
                    && self.swapped(&x.object, &y.object, a, b)
            }
            // (A Float64Array's element is J89-3's key sort, `_js_sort_by_f64`, or the general one.)
            (Expression::ComputedMemberExpression(x), Expression::ComputedMemberExpression(y)) => {
                !x.optional
                    && !y.optional
                    && self.typed_array(&x.object).is_none()
                    && self.swapped(&x.object, &y.object, a, b)
                    && self.swapped(&x.expression, &y.expression, a, b)
            }
            (Expression::CallExpression(x), Expression::CallExpression(y)) => {
                fn get<'b, 'a>(
                    c: &'b CallExpression<'a>,
                ) -> Option<(&'b Expression<'a>, &'b Expression<'a>)> {
                    match strip(&c.callee) {
                        Expression::StaticMemberExpression(m)
                            if !c.optional && !m.optional && m.property.name == "get" =>
                        {
                            match c.arguments.as_slice() {
                                [arg] => arg.as_expression().map(|e| (&m.object, e)),
                                _ => None,
                            }
                        }
                        _ => None,
                    }
                }
                let (Some((xo, xa)), Some((yo, ya))) = (get(x), get(y)) else {
                    return false;
                };
                !self.ctx.class_methods.contains("get")
                    && !self.imported_methods.contains("get")
                    && self.swapped(xo, yo, a, b)
                    && self.swapped(xa, ya, a, b)
            }
            _ => false,
        }
    }

    /// J90-P: `lambda <a>, *_: <k(a)>`, `k(a)` lowered in a scope of the comparator's first
    /// parameter alone (as the comparator's own lowering binds it).
    /// J90-PF: the lowered `xs` of an array literal `[...new Set(xs)]` (one spread element, `Set`
    /// the builtin, one plain argument) whose lowering `code` is exactly `[*_JsSet(<xs>)]`; None
    /// for any other array or text.
    fn set_spread(&self, object: &Expression<'_>, code: &str) -> Option<String> {
        let Expression::ArrayExpression(array) = strip(object) else {
            return None;
        };
        let [ArrayExpressionElement::SpreadElement(spread)] = array.elements.as_slice() else {
            return None;
        };
        let Expression::NewExpression(n) = strip(&spread.argument) else {
            return None;
        };
        let builtin = matches!(strip(&n.callee), Expression::Identifier(id)
            if id.name == "Set" && !self.is_local("Set") && !self.classes.contains_key("Set"));
        if !builtin
            || n.arguments.len() != 1
            || matches!(n.arguments[0], Argument::SpreadElement(_))
        {
            return None;
        }
        let inner = code.strip_prefix("[*_JsSet(")?.strip_suffix(")]")?;
        one_expression(inner).then(|| inner.to_string())
    }

    /// J94-5P (G6-12): the `o` and `k` of `Object.hasOwn(o, k) ? o[k] : undefined`, `Object` and
    /// `undefined` the builtins (not a local, not a class), `o` the same name in the test and the
    /// read, and `k` the same name or the same string literal: nothing in the expression runs code
    /// between the test and the read, so reading `o` and `k` once each is the same.
    fn own_read<'b, 'c>(
        &self,
        c: &'b ConditionalExpression<'c>,
    ) -> Option<(&'b Expression<'c>, &'b Expression<'c>)> {
        let Expression::CallExpression(call) = strip(&c.test) else {
            return None;
        };
        let Expression::StaticMemberExpression(callee) = strip(&call.callee) else {
            return None;
        };
        let builtin = matches!(strip(&callee.object), Expression::Identifier(id)
            if id.name == "Object" && !self.is_local("Object") && !self.classes.contains_key("Object"));
        if !builtin
            || call.optional
            || callee.optional
            || callee.property.name != "hasOwn"
            || call.arguments.len() != 2
        {
            return None;
        }
        let object = call.arguments[0].as_expression()?;
        let key = call.arguments[1].as_expression()?;
        let Expression::ComputedMemberExpression(read) = strip(&c.consequent) else {
            return None;
        };
        let undefined = matches!(strip(&c.alternate), Expression::Identifier(u)
            if u.name == "undefined" && !self.is_local("undefined"));
        let same_name = |a: &Expression<'_>, b: &Expression<'_>| matches!((strip(a), strip(b)), (Expression::Identifier(x), Expression::Identifier(y)) if x.name == y.name);
        let same_key = same_name(key, &read.expression)
            || matches!((strip(key), strip(&read.expression)),
                (Expression::StringLiteral(x), Expression::StringLiteral(y)) if x.value == y.value);
        (undefined && !read.optional && same_name(object, &read.object) && same_key)
            .then_some((object, key))
    }

    /// J94-4P: `Object.keys(e)` of the builtin `Object` (not a local, not a class), one argument
    /// and no spread, lowered to `code`: the text of `e` (`_js_object_keys(<e>)`).
    fn object_keys_of(&self, object: &Expression<'_>, code: &str) -> Option<String> {
        let Expression::CallExpression(call) = strip(object) else {
            return None;
        };
        let Expression::StaticMemberExpression(callee) = strip(&call.callee) else {
            return None;
        };
        let builtin = matches!(strip(&callee.object), Expression::Identifier(id)
            if id.name == "Object" && !self.is_local("Object") && !self.classes.contains_key("Object"));
        if !builtin
            || callee.property.name != "keys"
            || call.arguments.len() != 1
            || matches!(call.arguments[0], Argument::SpreadElement(_))
        {
            return None;
        }
        let inner = code.strip_prefix("_js_object_keys(")?.strip_suffix(')')?;
        one_expression(inner).then(|| inner.to_string())
    }

    fn key_lambda(
        &mut self,
        arrow: &ArrowFunctionExpression<'_>,
        key: &Expression<'_>,
        element: Fact,
    ) -> String {
        let BindingPattern::BindingIdentifier(id) = &arrow.params.items[0].pattern else {
            unreachable!("keyed_comparator matched a plain parameter")
        };
        let py = self.claim_local(id.name.as_str(), id.span);
        let mut scope = HashSet::new();
        scope.insert(id.name.to_string());
        self.open_lambda(arrow.span.start);
        self.push_scope(scope, arrow.span.start);
        // J103-U3: an element of the receiver (`element_param`).
        self.bind(id.name.as_str(), element);
        self.rets.push(None);
        self.in_callback += 1;
        let value = self.expr(key);
        self.in_callback -= 1;
        self.rets.pop();
        self.pop_scope();
        // J93-PF: a generator expression's variable the key reads, keyword-only after `*_`.
        let binds: String = self
            .lambda_binds()
            .iter()
            .map(|b| format!(", {b}"))
            .collect();
        // J105-SCX (EXR B2): the extras never take a source binding's spelling `_`.
        let extra = if py == "_" || self.is_local("_") {
            "*_js_extra"
        } else {
            "*_"
        };
        format!("lambda {py}, {extra}{binds}: {}", value.at(TERNARY))
    }

    /// J105-RF1 (object model 2.3): `Object.defineProperty(o, k, { value: v, writable: true,
    /// enumerable: true, configurable: true })`, `k` a string or number literal (or proven one):
    /// `_js_define_data(o, k, v)`, exactly that descriptor on any receiver, never a promotion.
    fn define_data(&mut self, object: &str, method: &str, c: &CallExpression<'_>) -> Option<Py> {
        if object != "Object" || method != "defineProperty" || c.arguments.len() != 3 {
            return None;
        }
        let args: Vec<&Expression<'_>> = c
            .arguments
            .iter()
            .map(|a| a.as_expression())
            .collect::<Option<_>>()?;
        let Expression::ObjectExpression(d) = strip(args[2]) else {
            return None;
        };
        let mut value = None;
        let mut flags = 0;
        for p in &d.properties {
            let ObjectPropertyKind::ObjectProperty(p) = p else {
                return None;
            };
            if p.computed || p.method || p.kind != PropertyKind::Init {
                return None;
            }
            let PropertyKey::StaticIdentifier(k) = &p.key else {
                return None;
            };
            match k.name.as_str() {
                "value" if value.is_none() => value = Some(&p.value),
                "writable" | "enumerable" | "configurable" if matches!(strip(&p.value), Expression::BooleanLiteral(b) if b.value) =>
                {
                    flags += 1;
                }
                _ => return None,
            }
        }
        let value = value?;
        if flags != 3 {
            return None;
        }
        let literal_key = matches!(
            strip(args[1]),
            Expression::StringLiteral(_) | Expression::NumericLiteral(_)
        );
        let key_fact = self.peek(args[1]);
        if !(literal_key || key_fact.is_str || key_fact.is_num) {
            return None;
        }
        let o = self.expr(args[0]);
        let k = self.expr(args[1]);
        let v = self.exit_expr(value);
        Some(Py::atom(format!(
            "_js_define_data({}, {}, {})",
            o.code, k.code, v.code
        )))
    }

    fn static_call(&mut self, object: &str, method: &str, c: &CallExpression<'_>) -> Py {
        // J105-RF1 (object model 2.3): a reflective write's receiver noted for rule P; a
        // compile-time default descriptor is `_js_define_data`, which never promotes.
        if matches!(object, "Object" | "Reflect") && self.is_host_global(object) {
            if let Some(py) = self.define_data(object, method, c) {
                return py;
            }
            self.note_reflective_call(object, method, c);
            // J105-RF2 (object model 5.4): `Object.create(null)` is a null-prototype object, a
            // `_JsObj` with no prototype when rule P promotes the site. Any other prototype is
            // J105-PM1's (5.2) and stays the dictionary's refusal.
            if object == "Object" && method == "create" && self.is_object_create_null(c) {
                // J105-PMX: the `object.create` row's meaning for a `null` literal, written as this
                // allocation site (rule P); the row's proofs see it selected here.
                self.rows
                    .selected
                    .push((c.span, "object.create".to_string()));
                return Py::atom(if self.ctx.reflect.promotes(&self.ctx.path, c.span.start) {
                    "_js_ob_null_proto()".to_string()
                } else {
                    "_JsNullProto()".to_string()
                });
            }
        }
        // J105-RF2 (object model 7.1): `Proxy.revocable(target, handler)`.
        if object == "Proxy" && method == "revocable" && self.is_host_global(object) {
            if c.arguments.len() > 2 {
                return self.refuse(c.span, "argument count for Proxy.revocable");
            }
            if let Some(target) = c.arguments.first().and_then(|a| a.as_expression()) {
                let recv = self.reflect_recv(target);
                self.note_site(recv, c.span);
            }
            let Some(args) = self.args_py(&c.arguments, None, false) else {
                return Py::atom("None");
            };
            let args: Vec<String> = args.into_iter().map(|a| a.code).collect();
            return Py::atom(format!("_js_px_revocable({})", args.join(", ")));
        }
        // ADLC B3 (#27), R2.22: `globalThis.structuredClone(value)`, the bare call's other form.
        if object == "globalThis" && method == "structuredClone" && self.is_host_global(object) {
            if c.arguments.len() != 1 {
                return self.refuse(c.span, "argument count for structuredClone()");
            }
            let Some(args) = self.args_py(&c.arguments, None, false) else {
                return Py::atom("None");
            };
            let args: Vec<String> = args.into_iter().map(|a| a.code).collect();
            return returned(
                Ret::Any,
                format!("_js_structured_clone({})", args.join(", ")),
            );
        }
        // J88-2: a function of a namespace-imported Node module, or a Node global's static
        // (`Buffer.from`): its adapter row, called with the arguments as given.
        let adapter = match self.namespaces.get(object) {
            Some(module) => {
                let module = module.clone();
                match self.ctx.adapters.import(&module, method) {
                    Some(a) if a.kind == AdapterKind::Function => Some(a),
                    _ => {
                        let construct = format!("{module} function {method}: no declared adapter");
                        return self.refuse(c.span, construct);
                    }
                }
            }
            None => self
                .ctx
                .adapters
                .global(&format!("{object}.{method}"))
                .filter(|a| a.kind == AdapterKind::Function),
        };
        if let Some(adapter) = adapter {
            self.imports
                .entry(self.ctx.adapter_module.clone())
                .or_default()
                .insert(adapter.py_name.to_string());
            let Some(args) = self.args(&c.arguments, None, false) else {
                return Py::atom("None");
            };
            return Py::atom(format!("{}({})", adapter.py_name, args.join(", ")));
        }
        // J88-2: `Atomics.wait(new Int32Array(new SharedArrayBuffer(4)), 0, 0, ms)`, the one
        // spelling of a synchronous sleep: nothing can notify that fresh buffer.
        if object == "Atomics" && method == "wait" && !self.is_local("Atomics") {
            let fresh = c.arguments.len() == 4
                && matches!(c.arguments[0].as_expression().map(strip), Some(Expression::NewExpression(n))
                    if matches!(strip(&n.callee), Expression::Identifier(i) if i.name == "Int32Array")
                        && n.arguments.len() == 1
                        && matches!(n.arguments[0].as_expression().map(strip), Some(Expression::NewExpression(inner))
                            if matches!(strip(&inner.callee), Expression::Identifier(i) if i.name == "SharedArrayBuffer")))
                && matches!(c.arguments[1].as_expression().map(strip), Some(Expression::NumericLiteral(n)) if n.value == 0.0)
                && matches!(c.arguments[2].as_expression().map(strip), Some(Expression::NumericLiteral(n)) if n.value == 0.0);
            if !fresh {
                return self.refuse(c.span, "Atomics.wait other than a sleep on a fresh buffer");
            }
            let ms = self.expr(c.arguments[3].as_expression().expect("checked above"));
            return returned(Ret::Str, format!("_js_sleep_ms({})", ms.code));
        }
        // J88-2: `JSON.stringify(value, replacer, space)`.
        if object == "JSON" && method == "stringify" && (2..=3).contains(&c.arguments.len()) {
            let Some(args) = self.args(&c.arguments, None, false) else {
                return Py::atom("None");
            };
            return Py::atom(format!("_js_json_stringify_with({})", args.join(", ")));
        }
        // J105-GE1: the phrase's rows (`rows.rs`); its unguarded row is written below.
        let call = rows::RowCall {
            phrase: rows::Phrase::Static(object, method),
            position: self.call_position(c.span),
            receiver: None,
            args: &c.arguments,
            span: c.span,
            callee: None,
        };
        let picked = match self.pick(&call) {
            rows::Pick::Done(py) => return py,
            rows::Pick::Base(row) => Some(row),
            rows::Pick::None => None,
        };
        let Some(row) = picked else {
            let construct = format!("builtin call {object}.{method}");
            return self.refuse(c.span, construct);
        };
        let (helper, (min, max), ret) = (row.helper(), row.min_max(), ret_of(row.returns));
        if c.arguments.len() < min || c.arguments.len() > max {
            let construct = format!("argument count for {object}.{method}");
            return self.refuse(c.span, construct);
        }
        // J87-3: `Math.max(...xs)` / `Math.min(...xs)` spread an array PROVEN to be a list (a
        // Python `*` over anything else, a dict's keys say, is not JS's iterator).
        if object == "Math" && (method == "max" || method == "min") {
            let mut codes = Vec::new();
            // J105-TF2: every argument never a float `_js_double_out` would change, the answer is
            // one of them or `_js_extreme`'s (through `_js_num` and `_js_double_out`): no wrap
            // where it leaves (`maybe_float_out`). A spread may hold anything.
            let mut exact = true;
            for arg in &c.arguments {
                match arg {
                    Argument::SpreadElement(spread) => {
                        // ADLC B3 (#27), R2.14: any iterable, as `_js_spread_args` reads it.
                        self.generator_call_ok =
                            matches!(strip(&spread.argument), Expression::CallExpression(_));
                        let value = self.spread_value(&spread.argument);
                        self.generator_call_ok = false;
                        let text = callee_text(&spread.argument)
                            .map_or("None".to_string(), |t| py_str(&t));
                        let last = if std::ptr::eq(arg, c.arguments.last().expect("one")) {
                            "True"
                        } else {
                            "False"
                        };
                        codes.push(format!("*_js_spread_args({}, {text}, {last})", value.code));
                        exact = false;
                    }
                    other => {
                        let e = other.as_expression().expect("not a spread");
                        let value = self.expr(e);
                        exact &= value.exact();
                        codes.push(value.code);
                    }
                }
            }
            return Py {
                canon: exact,
                ..returned(ret, format!("{helper}({})", codes.join(", ")))
            };
        }
        // J103-UX3 (review 2, M3): `Array.from(items, mapFn)`'s mapFn is a callback as `.map`'s
        // is: an inline arrow or a module function by name, called with as many of (value,
        // index) as it declares (JS ignores the rest); any other value is refused, as there.
        // J105-DX2: the row's `callback` (`array.from`: 1).
        let callback = row.callback;
        // J105-NG1: a console row (any number of arguments: `console.error('X', ...args)`) takes a
        // spread one too, iterated as JS iterates it (`_js_spread_args`); its proofs hold spread
        // cases. Other rows of any arity keep refusing one until theirs do.
        let spread_ok = object == "console" && max == usize::MAX;
        let Some(args) = self.args_py(&c.arguments, callback, spread_ok) else {
            return Py::atom("None");
        };
        // J103-U2: under a fact the argument's type proves (a `typeof x === 'number'` split,
        // RULES.md *J103-U2*), the helper's own first answer: a safe int (`int_`) is finite,
        // integral and its own `Math.trunc`; a float (`f64`) is finite exactly when
        // `math.isfinite` says so. Not for an optimistic argument, nor a spread.
        if let [x] = args.as_slice()
            && !x.top
            && x.is_num
            && x.is_double
            && !x.code.starts_with('*')
        {
            match helper {
                "_js_number_is_finite" | "_js_number_is_integer" if x.is_int && x.pure => {
                    return Py::boolean("True", ATOM);
                }
                "_js_number_is_finite" if x.is_f64 => {
                    return Py::boolean(format!("_js_math.isfinite({})", x.code), ATOM);
                }
                "_js_trunc" if x.is_int => {
                    return Py {
                        is_num: true,
                        is_double: true,
                        is_int: true,
                        pure: x.pure,
                        ..Py::new(x.code.clone(), x.prec)
                    };
                }
                _ => {}
            }
        }
        let args: Vec<String> = args.into_iter().map(|a| a.code).collect();
        // J90-P3: `Array.isArray(x)` is `_js_is_array`'s own test, inline (no call).
        // J105-RFX (RFR B4): not in a module that names `Proxy`: a proxy is not a `list`, and a
        // revoked one throws (`_js_is_array`).
        if helper == "_js_is_array" && args.len() == 1 && !self.proxy_text {
            return Py::boolean(format!("isinstance({}, list)", args[0]), ATOM);
        }
        // J90-P3: `Number.isInteger(x)`, `x` a name or an element read (evaluated twice, no
        // effect): a plain int a double holds exactly is `_js_number_is_integer`'s first answer
        // (True), inline; anything else asks it.
        if helper == "_js_number_is_integer"
            && args.len() == 1
            && c.arguments[0]
                .as_expression()
                .is_some_and(|e| self.twice_safe(e))
        {
            let x = &args[0];
            return Py::boolean(
                format!(
                    "(type({x}) is int and -2**53 <= {x} <= 2**53 or _js_number_is_integer({x}))"
                ),
                ATOM,
            );
        }
        // J103-UX2 (row c): `Object.hasOwn(x, 'k')`, `x` a name (read twice, no effect), `'k'` a
        // string literal: a plain object (`dict`) owns exactly its keys, `_js_object_has_own`'s
        // own answer for a `dict` and a `str` key, inline; anything else asks it.
        if helper == "_js_object_has_own"
            && args.len() == 2
            && is_name(&args[0])
            && c.arguments[1]
                .as_expression()
                .is_some_and(|e| matches!(strip(e), Expression::StringLiteral(_)))
        {
            let (x, k) = (&args[0], &args[1]);
            return Py::boolean(
                format!("({k} in {x} if type({x}) is dict else _js_object_has_own({x}, {k}))"),
                ATOM,
            );
        }
        returned(ret, format!("{helper}({})", args.join(", ")))
    }

    /// J90-P: the `x` of `Object.entries(x)` (`Object` the global), or of `f(x)` where `f` is a
    /// module `const` arrow `(v) => Object.entries(v)` no scope shadows.
    fn entries_source<'b, 'a>(&self, e: &'b Expression<'a>) -> Option<&'b Expression<'a>> {
        let Expression::CallExpression(c) = strip(e) else {
            return None;
        };
        let [arg] = c.arguments.as_slice() else {
            return None;
        };
        let arg = arg.as_expression()?;
        if c.optional {
            return None;
        }
        let ok = match strip(&c.callee) {
            Expression::StaticMemberExpression(m) => {
                !m.optional
                    && m.property.name == "entries"
                    && matches!(strip(&m.object), Expression::Identifier(o)
                        if o.name == "Object" && !self.is_local("Object"))
            }
            Expression::Identifier(f) => {
                self.entries_aliases.contains(f.name.as_str()) && !self.is_scoped(f.name.as_str())
            }
            _ => false,
        };
        ok.then_some(arg)
    }

    fn new_expr(&mut self, n: &NewExpression<'_>) -> Py {
        if let Some(holey) = self.array_holey(&n.callee, &n.arguments) {
            return holey;
        }
        // J105-FM4 (FM1 spec 7.2): `new (x.constructor)(...)`: the constructor `x` answers
        // (`_js_constructor_of`: a builtin's value, a compiled class), constructed at run time.
        if let Expression::StaticMemberExpression(m) = strip(&n.callee)
            && m.property.name == "constructor"
            && !m.optional
            && !self.class_this(&m.object)
        {
            let object = self.expr(&m.object);
            let text = py_str(self.text(m.span));
            let Some(args) = self.args(&n.arguments, None, false) else {
                return Py::atom("None");
            };
            let mut all = vec![format!("_js_constructor_of({})", object.code), text];
            all.extend(args);
            return Py::atom(format!("_js_new({})", all.join(", ")));
        }
        let Expression::Identifier(id) = strip(&n.callee) else {
            // J105-PM1 (object model 6.5): `new (A || B)()`, `new x.constructor(...)`, `new
            // o.F()`: the callee evaluated, then `new` of that value.
            return self.construct_value(n);
        };
        // J105-FM4: `new A(...)`, `const A = Array`: the builtin's own `new`.
        let alias = self.builtin_alias(id.name.as_str());
        let name = alias.as_deref().unwrap_or(id.name.as_str());
        if name == "Promise" && !self.is_local(name) {
            // J105-AS1: package mode: `new Promise(executor)` (`_js_p_new`).
            if self.ctx.promise_model && !self.is_scoped(name) {
                self.pm_used = true;
                self.next_pm_handler = true;
                let callback = expr_arrow_first(&n.arguments).then_some(0);
                let args = self.args(&n.arguments, callback, false);
                self.next_pm_handler = false;
                let Some(args) = args else {
                    return Py::atom("None");
                };
                return Py::atom(format!("_js_p_new({})", args.join(", ")));
            }
            return self.refuse(n.span, PROMISE_REFUSAL);
        }
        if !self.is_scoped(name) {
            // J103-UM4: a class holding a parameter for its kept methods (`holder_params`).
            let held = self
                .class_key(name)
                .and_then(|k| self.ctx.holder_params.get(&k).cloned());
            self.allow_promise_args(name, &n.arguments, false, held.as_ref());
        }
        if name == "Float64Array" && !self.is_local(name) {
            return self.refuse(
                n.span,
                "new Float64Array anywhere but a const's initializer",
            );
        }
        let shadowed = self.scopes.iter().any(|s| s.contains(name));
        let class: Option<String> = if let Some(py) = self.classes.get(name).filter(|_| !shadowed) {
            Some(py.clone())
        } else if self.is_local(name) {
            None
        } else {
            match name {
                "Map" | "Set" => {
                    if n.arguments.len() > 1 {
                        return self.refuse(n.span, "argument count for new Map/Set");
                    }
                    // J90-P: `new Map(Object.entries(x))` (or through a module `const` arrow
                    // `(v) => Object.entries(v)`): the Map built from the object's own keys at
                    // once (`_js_map_entries`), not through the entries array it would discard.
                    if name == "Map"
                        && let Some(object) = n.arguments.first().and_then(|a| a.as_expression())
                        && let Some(source) = self.entries_source(object)
                    {
                        let source = self.expr(source);
                        // J91-1: `_js_map_entries` answers a `_JsMap` itself, or raises.
                        return Py {
                            is_map: true,
                            ..Py::atom(format!("_js_map_entries({})", source.code))
                        };
                    }
                    Some(if name == "Map" { "_JsMap" } else { "_JsSet" }.to_string())
                }
                // J86: the built-in Errors the codec throws.
                "Error" | "TypeError" | "RangeError" => {
                    if n.arguments.len() > 1 {
                        return self.refuse(n.span, "argument count for new Error");
                    }
                    Some(
                        match name {
                            "Error" => "_JsError",
                            "TypeError" => "_JsTypeError",
                            _ => "_JsRangeError",
                        }
                        .to_string(),
                    )
                }
                "RegExp" => return self.dynamic_regex(n),
                // J105-RF2 (object model 7.1): `new Proxy(target, handler)`. The target's
                // allocation site is a reflective receiver (rule P): a trap-less proxy forwards
                // descriptors and integrity levels to it.
                "Proxy" => {
                    if n.arguments.len() > 2 {
                        return self.refuse(n.span, "argument count for new Proxy");
                    }
                    if let Some(target) = n.arguments.first().and_then(|a| a.as_expression()) {
                        let recv = self.reflect_recv(target);
                        self.note_site(recv, n.span);
                    }
                    Some("_js_px_new".to_string())
                }
                // ADLC B3 (#27), R2.19: `WeakMap` / `WeakSet`, identity-keyed. J105-RF2 (object
                // model 7.3): built from an iterable too, and `WeakRef`.
                "WeakMap" | "WeakSet" | "WeakRef" => {
                    if n.arguments.len() > 1 {
                        return self.refuse(n.span, format!("argument count for new {name}"));
                    }
                    // J105-NG1: `new WeakSet(iterable)`, its `position = "new"` row (merged in
                    // J105-RFX: the row answers first, RF2's construction serves WeakMap / WeakRef).
                    if name == "WeakSet"
                        && n.arguments.len() == 1
                        && let Some(py) = self.pick_new(name, n)
                    {
                        return py;
                    }
                    Some(
                        match name {
                            "WeakMap" => "_JsWeakMap",
                            "WeakSet" => "_JsWeakSet",
                            _ => "_JsWeakRef",
                        }
                        .to_string(),
                    )
                }
                _ => match self.ctx.adapters.global(name) {
                    Some(adapter) if matches!(adapter.kind, AdapterKind::Class(_)) => {
                        self.imports
                            .entry(self.ctx.adapter_module.clone())
                            .or_default()
                            .insert(adapter.py_name.to_string());
                        Some(adapter.py_name.to_string())
                    }
                    _ => None,
                },
            }
        };
        let Some(class) = class else {
            // J105-G1A (row 1): `new C(...)` of a function-local class nothing reassigns: the
            // class itself, as a module class's `new` is.
            // J105-G1X (G1R B1): the name is read as an identifier is (`resolve`), so a closure's
            // reads, its loop's per-iteration binding and a block twin's check see it.
            if self.local_ctor(id.name.as_str(), id.span.start).is_some() {
                let py = self.resolve(id.name.as_str(), id.span).code;
                self.spread_call = true;
                let Some(args) = self.args(&n.arguments, None, false) else {
                    return Py::atom("None");
                };
                return Py::atom(format!("{py}({})", args.join(", ")));
            }
            // J105-PM1 (object model 6.1): a name of the program (a function constructor, a
            // parameter, an import): `new` of its value.
            if shadowed || !self.is_host_global(name) {
                return self.construct_value(n);
            }
            // J105-GE1: a `position = "new"` row of the global (`rows.rs`).
            if !shadowed
                && self.is_host_global(name)
                && let Some(py) = self.pick_new(name, n)
            {
                return py;
            }
            // J105-FM4 (FM1 spec 7.1): `new Object(v)` and `new Array(a, b, ...)` (or a `const`
            // alias): the builtin value's own `new` (`_js_new`).
            if matches!(name, "Object" | "Array")
                && !shadowed
                && self.is_host_global(name)
                && let Some(ctor) = self.pick_global_value(name, id.span)
            {
                let text = py_str(self.text(n.callee.span()));
                let Some(args) = self.args(&n.arguments, None, false) else {
                    return Py::atom("None");
                };
                let mut all = vec![ctor.code, text];
                all.extend(args);
                return Py::atom(format!("_js_new({})", all.join(", ")));
            }
            let construct = format!("new {}", self.text(n.callee.span()));
            return self.refuse(n.span, construct);
        };
        // ADLC B3 (#27), R2.14: `new C(...xs)` of a compiled class.
        self.spread_call = !shadowed && self.classes.contains_key(name);
        let Some(lowered) = self.args_py(&n.arguments, None, false) else {
            return Py::atom("None");
        };
        let args: Vec<String> = lowered.iter().map(|a| a.code.clone()).collect();
        // J91-1 (#341): the builtin `Map` (not a compiled class or a local of that name, both
        // handled above) constructs a `_JsMap` itself, or raises.
        let builtin_map = name == "Map" && !shadowed && !self.classes.contains_key(name);
        let builtin_set = name == "Set" && !shadowed && !self.classes.contains_key(name);
        // J91-3 (#341): a Map or Set just made is `own`. One made empty holds nothing yet, so what
        // its entries are is vacuous (`Fact::top`); a Set made from a list proven `own` or a frozen
        // constant's elements, every one a `str`, holds exactly those `str`s (`_JsSet` keeps a
        // `str` item as itself). Anything else proves nothing of its contents.
        let made = (builtin_map && class == "_JsMap") || (builtin_set && class == "_JsSet");
        let elem = if !made {
            None
        } else if lowered.is_empty() {
            Some(Box::new(Fact::top()))
        } else if builtin_set
            && let [items] = lowered.as_slice()
            && items.top
        {
            // Optimistic while the items are.
            Some(Box::new(Fact::top()))
        } else if builtin_set
            && let [items] = lowered.as_slice()
            && items.is_list
            && items.elem.as_ref().is_some_and(|e| e.top || e.str_)
        {
            Some(Box::new(Fact::str_()))
        } else {
            None
        };
        Py {
            is_map: builtin_map && class == "_JsMap",
            own: made,
            elem,
            ..Py::atom(format!("{class}({})", args.join(", ")))
        }
    }

    /// J105-PM2: a static method (not an accessor) whose body reads `this` and not `super`.
    fn static_reads_this(&self, m: &MethodDefinition<'_>) -> bool {
        if !m.r#static || m.kind != MethodDefinitionKind::Method {
            return false;
        }
        let body = m
            .value
            .body
            .as_ref()
            .map(|b| self.code_text(b.span))
            .unwrap_or_default();
        // `this` outside string and template text (G6: a word in a string is no read).
        names_this(&body) && word_count(&body, "super") == 0
    }

    /// J105-PM2 (object model 6.6): `class [Name] extends <expr> {}`, an empty body, as a value: the
    /// heritage is evaluated once and a subclass of it made at run time (`_js_ob_class_extends`):
    /// a compiled or Error class (anything else is V8's TypeError, or outside the subset). Its name
    /// is its own, or the one an assignment or declaration gives it (NamedEvaluation); any other
    /// class expression stays refused.
    fn class_value(&mut self, c: &Class<'_>) -> Py {
        let ctx = self.class_name_ctx.take();
        let before = self.code_text(Span::new(0, c.span.start));
        let name = match (&c.id, ctx.or_else(|| assigned_name(&before))) {
            (Some(id), _) => id.name.to_string(),
            (None, Some(n)) => n,
            (None, None) => return self.refuse(c.span, "class"),
        };
        let Some(base) = &c.heritage else {
            return self.refuse(c.span, "class");
        };
        if !c.body.body.is_empty() || !c.decorators.is_empty() || c.r#abstract {
            return self.refuse(c.span, "class");
        }
        let base = self.expr(&base.expression);
        Py::atom(format!(
            "_js_ob_class_extends({}, {})",
            base.code,
            py_str(&name)
        ))
    }

    /// J105-PM1 (object model 6.1, 6.5): `new <callee>(...args)` of a value the compiler does not
    /// know as a compiled class or a builtin: `_js_ob_construct`, which constructs a compiled
    /// class, a function constructor or a bound one, throws V8's `<text> is not a constructor`
    /// for a value that is not a function (`text` is V8's callee text where it is reproduced, else
    /// `None`: that error then stops loudly) and stops loudly for any other function.
    fn construct_value(&mut self, n: &NewExpression<'_>) -> Py {
        let callee = self.expr(&n.callee);
        let text = match callee_text(&n.callee) {
            Some(t) => py_str(&t),
            None => "None".to_string(),
        };
        self.spread_call = true;
        let Some(lowered) = self.args_py(&n.arguments, None, false) else {
            return Py::atom("None");
        };
        let mut all = vec![callee.code, text];
        all.extend(lowered.into_iter().map(|a| a.code));
        Py::atom(format!("_js_ob_construct({})", all.join(", ")))
    }
}

// -------------------------------------------------------------------- J86: modules and classes

impl<'s> Lowerer<'s> {
    /// ADLC B3 (#27): the module `spec` names from this one, extensionless specifiers resolved
    /// among the modules of the call (`resolve_module`).
    fn resolve_compiled(&self, spec: &str) -> Option<String> {
        let modules = &self.ctx.modules;
        resolve_module(&self.ctx.path, spec, &self.ctx.packages, &|m| {
            modules.contains_key(m)
        })
    }

    /// A value import: from a compiled module (`from .<module> import <names>`), or through the
    /// adapter seam (`adapters.rs`). Anything else is refused, naming the import.
    fn import(&mut self, i: &ImportDeclaration<'_>) {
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
    fn inplace_import(&mut self, at: u32, spec: &str, pairs: &[(&str, &str)], span: Span) {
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
                    if class_alias_shadows_builtin(imported, local, class) {
                        self.refuse(span, CLASS_BUILTIN_REFUSAL);
                    }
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
                        AdapterKind::ImportedClass(methods) => {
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
            (None, None) => {
                if class_alias_shadows_builtin(declared, local, is_class) {
                    self.refuse(span, CLASS_BUILTIN_REFUSAL);
                }
                renamed_py(declared, local, py, is_class)
            }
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
    fn re_export(&mut self, e: &ExportFromDeclaration<'_>) {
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
    fn export_star(&mut self, e: &ExportAllDeclaration<'_>) {
        // J105-MO1 (C02): `export * as ns` of a compiled module is rewritten into the namespace
        // import it exports (`esm::desugar`); what is left here is refused, saying why.
        if let Some(exported) = &e.exported {
            let name = exported.name();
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
    fn export_default(&mut self, e: &ExportDefaultDeclaration<'_>) {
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

    fn export_list(&mut self, e: &ExportNamedDeclaration<'_>) {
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

    /// A class: a Python class over `_JsObject` (or `_JsError` for `extends Error`). Fields are
    /// initialised in declaration order at the start of `__init__` (after the base's, as JS does
    /// for a derived class), then the constructor body runs.
    /// J105-G1A (row 1): `named` is the binding a function-local class expression is declared to
    /// (`const C = class { ... }`, NamedEvaluation: its name), else the class's own.
    fn class_decl<'a>(
        &mut self,
        c: &Class<'a>,
        named: Option<&BindingIdentifier<'a>>,
        out: &mut Vec<String>,
    ) {
        if self.refuse_decorators(c) {
            return;
        }
        let start = out.len();
        self.class_decl_body(c, named, out);
        let lines = out.split_off(start);
        out.extend(hoist_closure_methods(lines));
        let statics = std::mem::take(&mut self.static_lines);
        // J103-U4: a `[[python_args]]` row's docstring, set once the class exists: mypyc gives
        // every non-native class a filler `__doc__` after its body runs, so a docstring in the
        // body would hold only when interpreted.
        if let Some(id) = &c.id
            && let Some(Some(doc)) = self.ctx.python_args.get(id.name.as_str())
            && let Some(py) = self.classes.get(id.name.as_str())
        {
            out.push(String::new());
            out.push(String::new());
            out.push(format!("_js_class_doc({py}, {})", py_str(doc)));
        }
        // J105-SY1 (row 2): the static fields and blocks, after the class exists.
        out.extend(statics);
    }

    /// ADLC B3 (#27), X6: every decorator of a class, in any position (the class, a method, a
    /// getter or setter, a field, an `accessor`, a method or constructor parameter), is refused
    /// before anything of the class is lowered, naming it (`@d`, `@d.e(1)`): none could run.
    /// Answers whether one was found.
    fn refuse_decorators(&mut self, c: &Class<'_>) -> bool {
        let mut found: Vec<Span> = c.decorators.iter().map(|d| d.span).collect();
        for element in &c.body.body {
            match element {
                ClassElement::MethodDefinition(m) => {
                    found.extend(m.decorators.iter().map(|d| d.span));
                    for param in &m.value.params.items {
                        found.extend(param.decorators.iter().map(|d| d.span));
                    }
                    // oxc keeps a rest parameter's decorators on `params.rest`, not in `items`.
                    if let Some(rest) = &m.value.params.rest {
                        found.extend(rest.decorators.iter().map(|d| d.span));
                    }
                }
                ClassElement::PropertyDefinition(p) => {
                    found.extend(p.decorators.iter().map(|d| d.span));
                }
                ClassElement::AccessorProperty(p) => {
                    found.extend(p.decorators.iter().map(|d| d.span));
                }
                ClassElement::StaticBlock(_) | ClassElement::TSIndexSignature(_) => {}
            }
        }
        for span in &found {
            let name = self.text(*span).trim().to_string();
            self.refuse(
                *span,
                format!("decorator {name} (decorators are outside the subset)"),
            );
        }
        !found.is_empty()
    }

    fn class_decl_body<'a>(
        &mut self,
        c: &Class<'a>,
        named: Option<&BindingIdentifier<'a>>,
        out: &mut Vec<String>,
    ) {
        let Some(id) = named.or(c.id.as_ref()) else {
            self.refuse(c.span, "anonymous class");
            return;
        };
        let name = self.classes[id.name.as_str()].clone();
        if !c.decorators.is_empty() {
            self.refuse(c.span, "decorator");
        }
        // J105-MA3: an `abstract` class is an ordinary class at run time (TypeScript alone
        // forbids `new` of it); its abstract members are type-only and emit nothing.
        // J87-3: `extends` an Error class visible here (an adapter `ErrorClass` such as a host's
        // `AppError`, or one declared above) as well as `Error` itself.
        let mut compiled_base: Option<String> = None;
        // J105-SY2: a heritage the compiler does not know as a class (a call, a member, a local
        // holding a class): its Python, checked when the class statement runs.
        let mut dynamic_base: Option<String> = None;
        let mut null_base = false;
        let error_base: Option<String> = match &c.heritage {
            None => None,
            Some(h) => match strip(&h.expression) {
                Expression::Identifier(base) if base.name == "Error" && !self.is_local("Error") => {
                    Some("_JsError".to_string())
                }
                // J94-8: not one imported through an import cycle, which is bound only after the
                // body (J90-2's late import), so the class statement would run before it exists.
                Expression::Identifier(base)
                    if self.error_classes.contains(base.name.as_str())
                        && !self.is_scoped(base.name.as_str())
                        && !self
                            .classes
                            .get(base.name.as_str())
                            .is_some_and(|py| self.cyclic_py.contains(py)) =>
                {
                    Some(self.classes[base.name.as_str()].clone())
                }
                // J105-SY2: a class compiled from this program (declared above, or imported
                // outside a cycle), not an Error class: a Python subclass of it. Not one whose
                // chain has an async method (a kept method's dispatch is decided per class).
                Expression::Identifier(base)
                    if !self.is_scoped(base.name.as_str())
                        && self.class_key(base.name.as_str()).is_some_and(|k| {
                            let chain = self.class_chain(&k);
                            self.ctx.class_infos.contains_key(&k)
                                && chain.iter().all(|c| {
                                    self.ctx
                                        .class_infos
                                        .get(c)
                                        .is_some_and(|i| i.async_methods.is_empty())
                                })
                                // The chain ends at a class with no heritage of a name the
                                // program does not compile (`extends Array`, which is refused).
                                && chain.last().and_then(|c| self.ctx.class_infos.get(c)).is_some_and(
                                    |i| i.base.as_deref().is_none_or(|b| b.is_empty()),
                                )
                        })
                        && !self
                            .classes
                            .get(base.name.as_str())
                            .is_some_and(|py| self.cyclic_py.contains(py)) =>
                {
                    compiled_base = Some(self.classes[base.name.as_str()].clone());
                    None
                }
                // J105-SY2: `extends null`: a class whose instances cannot be built (its implicit
                // constructor's `super()` is Node's TypeError); its statics work.
                Expression::NullLiteral(_)
                    if c.body.body.iter().all(|e| {
                        !matches!(e, ClassElement::MethodDefinition(m)
                        if m.kind == MethodDefinitionKind::Constructor)
                    }) =>
                {
                    null_base = true;
                    compiled_base = Some(format!("{name}.__mro__[1]"));
                    None
                }
                // J105-SY2: any other heritage that is not a global name: evaluated once, as the
                // class statement runs, and checked to be a compiled class (V8's TypeError for a
                // value that is no constructor).
                other
                    if !matches!(other, Expression::NullLiteral(_))
                        && !matches!(other, Expression::Identifier(id)
                            if !self.is_scoped(id.name.as_str())
                                && !self.globals.contains_key(id.name.as_str()))
                        && !matches!(other, Expression::Identifier(id)
                            if !self.is_scoped(id.name.as_str())
                                && self.classes.contains_key(id.name.as_str())) =>
                {
                    let saved_pre = std::mem::take(&mut self.pre);
                    let value = self.expr(other);
                    let pre = std::mem::replace(&mut self.pre, saved_pre);
                    if !pre.is_empty() {
                        self.refuse(other.span(), "extends anything but an Error class");
                        return;
                    }
                    let text = self.text(other.span()).to_string();
                    dynamic_base = Some(format!(
                        "_js_cls_heritage({}, {})",
                        value.code,
                        py_str(&text)
                    ));
                    compiled_base = Some(format!("{name}.__mro__[1]"));
                    None
                }
                other => {
                    // J105-SY2: a base imported in an import cycle is read when the class
                    // statement runs: the cycle is ordered as Node evaluates it (`lib.rs` lowers
                    // it again), where the base is read through its module object (Node's
                    // ReferenceError while its module has not initialized it).
                    if let Expression::Identifier(base) = other
                        && !self.ctx.ordered_cycle
                        && self
                            .classes
                            .get(base.name.as_str())
                            .is_some_and(|py| self.cyclic_py.contains(py))
                    {
                        self.cycle_eval_use = true;
                    }
                    self.refuse(other.span(), "extends anything but an Error class");
                    return;
                }
            },
        };
        // J103-U4: a class a `[[python_args]]` row names extends `Error` itself and is built on
        // `_JsPyArgsError`: CPython's `args`, `str()`, `repr()` and pickling for Python callers,
        // JS's `message` and `name` for compiled code.
        let python_args = self.ctx.python_args.get(id.name.as_str()).cloned();
        let error_base = match (&python_args, error_base) {
            (Some(_), Some(b)) if b == "_JsError" => Some("_JsPyArgsError".to_string()),
            (Some(_), other) => {
                self.refuse(
                    id.span,
                    "[[python_args]] class that does not extend Error itself",
                );
                other
            }
            (None, other) => other,
        };
        let is_error = error_base.is_some();
        if is_error {
            self.error_classes.insert(id.name.to_string());
        }
        // J105-SY2: a derived class (of an Error class or of a compiled one): its constructor
        // calls `super(...)` before it reads `this`, and one it lacks forwards its arguments.
        let derived = is_error || compiled_base.is_some();
        let error_base = error_base.or(compiled_base.clone());
        let base = error_base.as_deref().unwrap_or("_JsObject");

        let mut fields: Vec<&PropertyDefinition<'_>> = Vec::new();
        let mut methods: Vec<&MethodDefinition<'_>> = Vec::new();
        let mut statics: Vec<&MethodDefinition<'_>> = Vec::new();
        let mut constructor: Option<&MethodDefinition<'_>> = None;
        let mut own: BTreeSet<String> = BTreeSet::new();
        let mut own_methods: BTreeSet<String> = BTreeSet::new();
        let mut own_getters: BTreeSet<String> = BTreeSet::new();
        let mut declared: BTreeSet<String> = BTreeSet::new();
        // J105-SY1 (row 2): the static fields and blocks, in source order, and the setters.
        let mut static_inits: Vec<StaticInit<'_, '_>> = Vec::new();
        let mut static_fields: BTreeSet<String> = BTreeSet::new();
        let mut setters: Vec<&MethodDefinition<'_>> = Vec::new();
        // J105-SY1 (rows 3-4): the class's private names, visible to everything lexically inside
        // it (a nested class too), each an attribute the compiler owns (`private_scope`).
        let scope = self.private_scope(c, id.name.as_str(), &name, error_base.as_deref());
        self.privates.push(scope);
        let mut private_setters: Vec<&MethodDefinition<'_>> = Vec::new();
        let mut iterable = false;
        for element in &c.body.body {
            match element {
                // J105-SY1 (row 3): `#x` / `#x = v` / `static #x = v`: a slot the class's own
                // code alone reaches (`_js_p_<hash>_x`, invisible to every reflective read).
                ClassElement::PropertyDefinition(p)
                    if matches!(p.key, PropertyKey::PrivateIdentifier(_)) =>
                {
                    let Some(attr) = self.element_key(&p.key) else {
                        continue;
                    };
                    if p.declare || !p.decorators.is_empty() {
                        self.refuse(p.span, "static, computed or declared class field");
                    } else if p.r#static {
                        static_inits.push(StaticInit::Field(p, attr));
                    } else {
                        fields.push(p);
                    }
                }
                // J105-SY1 (row 4): `#m() {}`, `get #x()`, `set #x(v)`, `static #m() {}`: a
                // method of the class under a name its own code alone reaches.
                ClassElement::MethodDefinition(m)
                    if matches!(m.key, PropertyKey::PrivateIdentifier(_))
                        && m.value.body.is_some() =>
                {
                    if self.element_key(&m.key).is_none() {
                        continue;
                    }
                    match (m.r#static, m.kind) {
                        (true, MethodDefinitionKind::Method) if !m.value.generator => {
                            statics.push(m)
                        }
                        (false, MethodDefinitionKind::Method | MethodDefinitionKind::Get) => {
                            methods.push(m)
                        }
                        (false, MethodDefinitionKind::Set) => private_setters.push(m),
                        _ => {
                            self.refuse(m.span, "static or computed method");
                        }
                    }
                }
                ClassElement::PropertyDefinition(p)
                    if p.r#type == PropertyDefinitionType::TSAbstractPropertyDefinition => {}
                ClassElement::MethodDefinition(m)
                    if m.r#type == MethodDefinitionType::TSAbstractMethodDefinition => {}
                // J105-SY1 (row 1): an overload signature (a method or constructor with no body)
                // is TypeScript only: erased; the implementation signature is the function.
                ClassElement::MethodDefinition(m)
                    if m.value.body.is_none() && m.decorators.is_empty() => {}
                // J105-SY1 (row 1): a `declare` field emits nothing (no own property until a
                // write makes one), but the member is declared: a member of the attribute bag,
                // `undefined` before its first write, `in` only after it. A static one is erased.
                ClassElement::PropertyDefinition(p)
                    if p.declare && !p.computed && p.decorators.is_empty() =>
                {
                    if p.r#static {
                        continue;
                    }
                    match property_key_name(&p.key) {
                        Some(key) if bag_name_ok(&key, is_error) => {
                            declared.insert(key);
                        }
                        _ => {
                            self.refuse(p.span, "static, computed or declared class field");
                        }
                    }
                }
                ClassElement::PropertyDefinition(p) => {
                    // J105-SY1 (row 2): a computed key the compiler proves (a string literal) is
                    // that name; a static field is a class attribute set after the class exists.
                    let proven_key = !p.computed || matches!(p.key, PropertyKey::StringLiteral(_));
                    if !proven_key || p.declare || !p.decorators.is_empty() {
                        self.refuse(p.span, "static, computed or declared class field");
                        continue;
                    }
                    let Some(key) = self.member_name(&p.key, p.span, is_error) else {
                        continue;
                    };
                    if p.r#static {
                        // J105-SYX (B4): stored under `_js_s_<name>`, apart from the instance
                        // members (and from `mro`, which every Python class has).
                        if !static_fields.insert(key.clone()) {
                            self.refuse(p.span, "static, computed or declared class field");
                            continue;
                        }
                        static_inits.push(StaticInit::Field(p, key));
                        continue;
                    }
                    own.insert(key);
                    fields.push(p);
                }
                ClassElement::StaticBlock(b) => static_inits.push(StaticInit::Block(b)),
                // J105-SY1 (row 5): `*[Symbol.iterator]() { ... }`: Python's `__iter__`, a
                // generator, so for-of, spread, `Array.from` and destructuring of an instance
                // iterate what it yields (the class is a `_JsIterable`).
                ClassElement::MethodDefinition(m)
                    if m.computed
                        && self.is_symbol_iterator_key(&m.key)
                        && !m.r#static
                        && m.kind == MethodDefinitionKind::Method
                        && m.value.generator
                        && !m.value.r#async
                        && m.decorators.is_empty() =>
                {
                    if iterable {
                        self.refuse(m.span, "duplicate class member");
                        continue;
                    }
                    iterable = true;
                    methods.push(m);
                }
                ClassElement::MethodDefinition(m) => {
                    let proven_key = !m.computed || matches!(m.key, PropertyKey::StringLiteral(_));
                    if !proven_key || !m.decorators.is_empty() {
                        self.refuse(m.span, "static or computed method");
                        continue;
                    }
                    // J88-2: a static METHOD (not a getter, not a field) is a `@staticmethod`
                    // whose body has no `this`; it is not an own member of an instance.
                    // J105-CM1 (row A): a static GETTER (`static get X() { ... }`, no parameter,
                    // not async) is a `_js_static_accessor`: `C.X` runs its body at each read.
                    // J105-SYX (M1): a static SETTER (one parameter, not async) with it: both are
                    // a `_js_static_accessor` stored under `_js_s_<name>`.
                    if m.r#static {
                        let getter = m.kind == MethodDefinitionKind::Get
                            && !m.value.r#async
                            && m.value.params.items.is_empty()
                            && m.value.params.rest.is_none();
                        let setter = m.kind == MethodDefinitionKind::Set
                            && !m.value.r#async
                            && m.value.params.items.len() == 1
                            && m.value.params.rest.is_none();
                        if !(m.kind == MethodDefinitionKind::Method || getter || setter)
                            || m.value.generator
                            || m.value.body.is_none()
                        {
                            self.refuse(m.span, "static or computed method");
                            continue;
                        }
                        statics.push(m);
                        continue;
                    }
                    // J103-C1: an async method is a plain method; its calls are awaited.
                    // J105-SY1 (row 5): a generator method is a Python generator method, called
                    // only where a generator function may be (`ctx.generator_methods`).
                    // J105-AS2: in package mode an `async *m()` is an async generator method.
                    if m.value.generator
                        && (m.kind != MethodDefinitionKind::Method
                            || (m.value.r#async && !self.ctx.promise_model))
                    {
                        self.refuse(m.span, "generator method");
                        continue;
                    }
                    if m.value.body.is_none() {
                        self.refuse(m.span, "method overload signature");
                        continue;
                    }
                    match m.kind {
                        // J103-U4: an Error subclass's constructor opens with `super(...)`.
                        MethodDefinitionKind::Constructor => {
                            // ADLC B3 (#27, B3-X4): a parameter property (`public` / `private` /
                            // `protected` / `readonly` / `override` on a constructor parameter)
                            // makes an own field tsc and Node set; the subset does not, so refuse.
                            if let Some(p) =
                                m.value.params.items.iter().find(|p| {
                                    p.accessibility.is_some() || p.readonly || p.r#override
                                })
                            {
                                self.refuse(
                                    p.span,
                                    "constructor parameter property (public/private/protected/readonly) is outside the subset",
                                );
                                continue;
                            }
                            constructor = Some(m);
                        }
                        MethodDefinitionKind::Method | MethodDefinitionKind::Get => {
                            let Some(key) = self.member_name(&m.key, m.span, is_error) else {
                                continue;
                            };
                            if !own.insert(key.clone()) {
                                self.refuse(m.span, "duplicate class member");
                                continue;
                            }
                            if m.kind == MethodDefinitionKind::Method {
                                own_methods.insert(key);
                            } else {
                                own_getters.insert(key);
                            }
                            methods.push(m);
                        }
                        // J105-SY1 (row 2): a setter, with the getter of its name (if any) one
                        // accessor property of the class (`property(fget, fset)`).
                        MethodDefinitionKind::Set => {
                            setters.push(m);
                        }
                    }
                }
                other => {
                    self.refuse(other.span(), "class member");
                }
            }
        }

        // J105-SY1 (row 2): each setter after every getter (its `@x.setter` needs the property);
        // a setter alone reads `undefined`, as a JS accessor without a getter does.
        let mut setter_only: BTreeSet<String> = BTreeSet::new();
        let mut setter_keys: BTreeSet<String> = BTreeSet::new();
        for m in std::mem::take(&mut setters) {
            let Some(key) = self.member_name(&m.key, m.span, is_error) else {
                continue;
            };
            if !setter_keys.insert(key.clone())
                || (own.contains(&key) && !own_getters.contains(&key))
            {
                self.refuse(m.span, "duplicate class member");
                continue;
            }
            if !own_getters.contains(&key) {
                setter_only.insert(key.clone());
            }
            own.insert(key);
            setters.push(m);
        }
        let mut real_getters = own_getters.clone();
        own_getters.extend(setter_only.iter().cloned());
        methods.extend(setters.iter().copied());
        // J105-SY1 (row 4): the private accessors: a getter alone writes Node's TypeError, a
        // setter alone reads it (`'#x' was defined without a setter / getter`).
        let mut private_getter_only: Vec<String> = Vec::new();
        for m in methods.iter() {
            if m.kind == MethodDefinitionKind::Get
                && let PropertyKey::PrivateIdentifier(id) = &m.key
            {
                let attr = self.element_key(&m.key).unwrap_or_default();
                real_getters.insert(attr.clone());
                if !private_setters.iter().any(
                    |s| matches!(&s.key, PropertyKey::PrivateIdentifier(k) if k.name == id.name),
                ) {
                    private_getter_only.push(id.name.to_string());
                }
            }
        }
        methods.extend(private_setters.iter().copied());
        // J105-SYX (B4): a static field is apart from the instance members (`_js_s_<name>`); it
        // still may not share a name with a static method or accessor of the class, nor be
        // `toString` / `valueOf`, which `String(C)` would call.
        for name in static_fields.iter() {
            if statics
                .iter()
                .any(|m| property_key_name(&m.key).as_deref() == Some(name.as_str()))
                || matches!(name.as_str(), "toString" | "valueOf")
            {
                self.refuse(c.span, "duplicate class member");
            }
        }
        // Two static members of one name (a getter and a setter pair excepted).
        let mut static_kinds: HashMap<String, Vec<MethodDefinitionKind>> = HashMap::new();
        for m in &statics {
            if let Some(k) = property_key_name(&m.key) {
                static_kinds.entry(k).or_default().push(m.kind);
            }
        }
        for kinds in static_kinds.values() {
            let pair = kinds.len() == 2
                && kinds.contains(&MethodDefinitionKind::Get)
                && kinds.contains(&MethodDefinitionKind::Set);
            if kinds.len() > 1 && !pair {
                self.refuse(c.span, "duplicate class member");
            }
        }
        let static_accessors: BTreeSet<String> = statics
            .iter()
            .filter(|m| m.kind != MethodDefinitionKind::Method)
            .filter_map(|m| property_key_name(&m.key))
            .collect();
        let mut ctx = ClassCtx::default();
        ctx.members.extend(own.iter().cloned());
        ctx.methods.extend(own_methods.iter().cloned());
        ctx.getters.extend(own_getters.iter().cloned());
        if is_error {
            for member in ["message", "name", "toString"] {
                ctx.members.insert(member.to_string());
            }
            ctx.methods.insert("toString".to_string());
        }
        // J105-CM1 (C05): the members the class's own code assigns (`this.x = ...`) and those a
        // compiled base class assigns or declares, none of them typed (`ClassInfo::assigned`).
        let (inherited, base_callables, base_accessors) = match (&c.heritage, &error_base) {
            (Some(h), Some(_)) => match strip(&h.expression) {
                Expression::Identifier(b) => self.inherited_members(b.name.as_str()),
                _ => Default::default(),
            },
            _ => Default::default(),
        };
        // J105-SYX (M4): a write to an inherited accessor goes through `_js_put` (V8's TypeError
        // for a getter alone), as one to an own getter does.
        ctx.getters
            .extend(base_accessors.iter().filter(|n| !own.contains(*n)).cloned());
        // J105-SY2: a compiled base's methods are callable as `this.m(...)` (Python's MRO finds
        // them as JS's prototype chain does), unless an own member of that name shadows them.
        for name in base_callables.iter().filter(|n| !own.contains(*n)) {
            ctx.methods.insert(name.clone());
            ctx.members.insert(name.clone());
        }
        // J105-SYX (B4): only a static METHOD lives under its own name on the class.
        let static_names: BTreeSet<String> = statics
            .iter()
            .filter(|m| m.kind == MethodDefinitionKind::Method)
            .filter_map(|m| property_key_name(&m.key))
            .collect();
        // J105-AS1 (FM3 leftover s10/s11): in package mode every adoption (an `await`, an async
        // function's `return`, `Promise.resolve`, a handler's return) reads a thenable's own
        // `then` (`_js_then_of`), so an assigned `then` is a member like any other there.
        let then_ok = self.ctx.promise_model;
        let usable = |name: &String| {
            (bag_name_ok(name, is_error) || (then_ok && name == "then"))
                && !static_names.contains(name)
                && !base_callables.contains(name)
                && !(is_error && matches!(name.as_str(), "message" | "name" | "toString"))
        };
        let assigned_here = types::assigned_this_members(self.text(c.span));
        ctx.constructor_assigned = assigned_here.contains("constructor");
        ctx.open_base = dynamic_base.is_some();
        let own_bag: BTreeSet<String> = assigned_here
            .into_iter()
            .filter(|name| usable(name) && !(own.contains(name) && !own_methods.contains(name)))
            .collect();
        for name in &own_bag {
            if own_methods.contains(name) {
                ctx.shadow.insert(name.clone());
            } else {
                ctx.bag.insert(name.clone());
            }
            ctx.members.insert(name.clone());
        }
        for name in inherited.iter().filter(|n| usable(n) && !own.contains(*n)) {
            ctx.bag.insert(name.clone());
            ctx.members.insert(name.clone());
        }
        // J105-SY1 (row 1): the `declare` fields, members of the bag as an assigned member is.
        let mut own_bag = own_bag;
        for name in &declared {
            if own.contains(name) || !usable(name) {
                self.refuse(c.span, "duplicate class member");
                continue;
            }
            ctx.bag.insert(name.clone());
            ctx.members.insert(name.clone());
            own_bag.insert(name.clone());
        }
        let own_listed: BTreeSet<String> = own.union(&own_bag).cloned().collect();
        self.strict_spans.push((c.span.start, c.span.end));
        let saved = self.class_ctx.replace(ctx);
        // J105-FM3: no `this` of an enclosing function reaches the class body.
        self.this_frames.push(None);
        // J103-UM4: the class's key, for its kept methods, its held fields and its dispatch.
        let class_key = match self.local_class.take() {
            // J105-G1A (row 1): a function-local class is no module class of its name.
            Some(at) => format!("{}#{}@{at}", self.ctx.path, id.name),
            None => format!("{}#{}", self.ctx.path, id.name),
        };
        // J105-SYX (B3): the names this class's fields must DEFINE (an accessor of that name
        // somewhere in the chain of an instance of it) and its accessors an own property of
        // that name may shadow (a field of that name in such a chain).
        let (define_fields, shadowed_accessors) = self.chain_clashes(&class_key);
        let saved_class = self.cur_class.replace(class_key.clone());
        // J105-SYX (m2): an enclosing class's `super` is not this class's.
        let outer_super = self.static_super.take();
        let outer_instance_super = self.instance_super.take();
        if derived {
            self.instance_super = Some(name.clone());
        }

        let set = |names: &BTreeSet<String>| -> String {
            if names.is_empty() {
                "frozenset()".to_string()
            } else {
                let items: Vec<String> = names.iter().map(|n| py_str(n)).collect();
                format!("frozenset({{{}}})", items.join(", "))
            }
        };
        // J90-P7: every class crabpot writes is an ordinary Python class under mypyc too (its base,
        // `_JsObject` or an Error, is one, and `_js_object_get` reads its `__dict__`); the three
        // reflective lists are class attributes, so they say so.
        out.push("@_mypyc_attr(native_class=False)".to_string());
        self.fn_sources.push(crate::fnsrc::FnRecord {
            leaf: name.clone(),
            span: c.span,
            kind: crate::fnsrc::FnKind::Class,
            module_level: self.scopes.is_empty() && saved.is_none(),
            length: None,
        });
        // J105-SY2: a heritage known only at run time is evaluated once, here; a null one is
        // no class at all (`_JsObject` stands for it: nothing reaches it).
        let header = if null_base {
            "_JsObject".to_string()
        } else {
            dynamic_base.clone().unwrap_or_else(|| base.to_string())
        };
        let head_at = out.len();
        let head_line = if iterable {
            format!("class {name}({header}, _JsIterable):")
        } else {
            format!("class {name}({header}):")
        };
        if iterable {
            out.push(format!("class {name}({header}, _JsIterable):"));
        } else {
            out.push(format!("class {name}({header}):"));
        }
        out.push(format!(
            "    _js_name: _ClassVar[str] = {}",
            py_str(id.name.as_str())
        ));
        out.push(format!(
            "    _js_own: _ClassVar[frozenset[str]] = {}",
            set(&own_listed)
        ));
        out.push(format!(
            "    _js_own_methods: _ClassVar[frozenset[str]] = {}",
            set(&own_methods)
        ));
        // J105-PMX: `extends null`: its prototype object's own prototype is `null` (object model 5.3).
        if null_base {
            out.push("    _js_null_heritage: _ClassVar[bool] = True".to_string());
        }
        // J105-SY1 (row 2): the static fields, which `_js_get` / `_js_put` answer on the class;
        // known from here on, so the class's own methods read and write them directly.
        // J105-SYX (m1): `C.length` is the constructor's parameters before a default or a rest;
        // the runtime reads it off the lowered `__init__`, where a TS-optional `x?` has a default
        // too: `_js_length` says it only when the two differ.
        if let Some(k) = constructor {
            let items = &k.value.params.items;
            let js = items.iter().take_while(|p| p.initializer.is_none()).count();
            let py = items
                .iter()
                .take_while(|p| p.initializer.is_none() && !p.optional)
                .count();
            if js != py {
                out.push(format!("    _js_length: _ClassVar[int] = {js}"));
            }
        }
        // J105-SYX (B4): with the data static fields a same-module base declares (or inherits),
        // less those the class makes an accessor or a method.
        let mut known_statics = static_fields.clone();
        if let Some(h) = &c.heritage
            && let Expression::Identifier(b) = strip(&h.expression)
            && !self.is_scoped(b.name.as_str())
            && let Some(base_known) = self.class_statics.get(b.name.as_str())
        {
            for k in base_known {
                if !static_accessors.contains(k) && !static_names.contains(k) {
                    known_statics.insert(k.clone());
                }
            }
        }
        if !known_statics.is_empty() {
            self.class_statics
                .insert(id.name.to_string(), known_statics.clone());
        }
        let mut static_methods = static_names.clone();
        if let Some(h) = &c.heritage
            && let Expression::Identifier(b) = strip(&h.expression)
            && !self.is_scoped(b.name.as_str())
            && let Some(base_methods) = self.class_static_methods.get(b.name.as_str())
        {
            for k in base_methods {
                if !static_accessors.contains(k) && !static_fields.contains(k) {
                    static_methods.insert(k.clone());
                }
            }
        }
        self.class_static_methods
            .insert(id.name.to_string(), static_methods);
        // J103-UX (F1): the held fields, so a read the compiler cannot see (a computed key, a
        // helper's `o[key]`, `Object.values` over the instance) is refused at run time.
        let held: BTreeSet<String> = self
            .ctx
            .held_fields
            .iter()
            .filter(|(_, holders)| holders.contains(&class_key))
            .map(|(field, _)| field.clone())
            .collect();
        if !held.is_empty() {
            out.push(format!(
                "    _js_held: _ClassVar[frozenset[str]] = {}",
                set(&held)
            ));
        }

        // __init__: base, then fields, then the constructor body.
        let brand = self
            .privates
            .last()
            .and_then(|scope| scope.values().find_map(|p| p.brand.clone()));
        if !fields.is_empty() || constructor.is_some() || !is_error || brand.is_some() {
            out.push(String::new());
            let (params, locals, body): (Vec<(String, String)>, HashSet<String>, &[Statement<'_>]) =
                match constructor {
                    Some(ctor) => {
                        let names = self.params(&ctor.value.params);
                        let mut locals = self.param_locals(&ctor.value.params, &names);
                        let statements: &[Statement<'_>] = ctor
                            .value
                            .body
                            .as_ref()
                            .map_or(&[], |b| b.statements.as_slice());
                        let mut stack = vec![locals.clone()];
                        self.collect_block(statements, &mut stack, &mut locals);
                        (names, locals, statements)
                    }
                    None => (Vec::new(), HashSet::new(), &[]),
                };
            // J103-U4: an Error subclass's constructor: `super(...)` is its first statement, and
            // the only `super` (ES2022 order: the base constructor, then the class's fields, then
            // the rest of the body). `opening` is that statement, `body` the rest.
            // ADLC B3 (#27), R2.18: statements before `super(...)` (the prologue) may compute its
            // arguments or throw (no instance then); they run first. Any that names `this`,
            // `super`, `new.target` or `return`s is refused, as is a second or nested `super`.
            let (prologue, opening, body): (&[Statement<'_>], &[Statement<'_>], &[Statement<'_>]) =
                match constructor {
                    Some(ctor) if derived => {
                        if let Some(at) = body.iter().position(opens_with_super) {
                            let before = &body[..at];
                            let bad = before.iter().any(|st| {
                                let text = self.text(st.span());
                                mentions(text, "this")
                                    || mentions(text, "super")
                                    || mentions(text, "return")
                                    || text.replace(' ', "").contains("new.target")
                            });
                            if bad {
                                self.refuse(
                                ctor.span,
                                "constructor in a class that extends Error whose statements before super(...) name this, super, new.target or return",
                            );
                            }
                            (before, &body[at..=at], &body[at + 1..])
                        } else {
                            self.refuse(
                            ctor.span,
                            "constructor in a class that extends Error whose first statement is not super(...)",
                        );
                            (&[], &[], body)
                        }
                    }
                    _ => (&[], &[], body),
                };
            // J103-U4: a `[[python_args]]` class's constructor passes its parameters to `super`
            // unchanged; Python's `__init__` takes any arguments, as `Exception`'s does.
            let forwards = match (constructor, &python_args) {
                (Some(ctor), Some(_)) => {
                    let ok = prologue.is_empty() && super_forwards(opening, &ctor.value.params);
                    if !ok && !opening.is_empty() {
                        self.refuse(
                            ctor.span,
                            "super(...) in a [[python_args]] class that does not pass the constructor's parameters on unchanged",
                        );
                    }
                    ok
                }
                _ => false,
            };
            // J105-SY3: the lines of a derived constructor's `super(...)` call (`out` indices), for the
            // branch that takes a base constructor's returned object as `this`.
            let mut super_lines: Option<(usize, usize)> = None;
            let mut rebound_fields: Vec<(String, String, bool)> = Vec::new();
            let mut signature = vec!["self".to_string()];
            signature.extend(params.iter().map(|(_, py)| py.clone()));
            // Extra constructor arguments are ignored in JS. G7-1 (J95-X): a parameter spelled `_`
            // (`constructor(_: number, b: number)`) takes the name they are caught in, so they go to
            // `*_js_extra`, as an arrow callback's do; `def __init__(self, _, b, *_)` would not import.
            if params.iter().any(|(_, py)| py.starts_with('*')) {
                // ADLC B3 (#27), R2.14: a rest parameter already catches the extra arguments.
            } else if params.iter().any(|(_, py)| py == "_") || self.is_local("_") {
                signature.push("*_js_extra".to_string());
            } else {
                signature.push("*_".to_string());
            }
            if null_base {
                out.push("    def __init__(self, *args):".to_string());
                out.push(format!(
                    "        raise _JsTypeError({})",
                    py_str(&format!(
                        "Super constructor null of {} is not a constructor",
                        id.name
                    ))
                ));
            } else if derived && constructor.is_none() {
                out.push("    def __init__(self, *args):".to_string());
                super_lines = Some((out.len(), out.len() + 1));
                out.push(format!("        {base}.__init__(self, *args)"));
            } else if forwards {
                out.push("    def __init__(self, *_js_args):".to_string());
                // J103-UX2 (row d): an instance built by a plain call (no attribute yet; `args`
                // are the call's, as `BaseException.__new__` stored them) of a COMPILED class
                // (listed in `_JS_PY_ARGS_NAMES` with its JS name: this class or a generated
                // subclass), or of a hand-written Python subclass none of whose own classes
                // defines a key written here (`_js_py_args_plain`, read live), takes one frame:
                // `message` and the body's `this.k = <new.target.name or a string>` written
                // straight into `__dict__`, in the order the steps below write them.
                // `_js_user_defines` is false for each key there, a new instance is never
                // frozen, and `Exception.__init__` would store the same `args` again.
                if fields.is_empty()
                    && let Some(writes) = python_args_fast_writes(body)
                {
                    let mut keys = vec![py_str("message")];
                    keys.extend(writes.iter().map(|(k, _)| py_str(k)));
                    out.push("        _js_d = self.__dict__".to_string());
                    out.push("        _js_t = type(self)".to_string());
                    out.push("        _js_n = _JS_PY_ARGS_NAMES.get(_js_t)".to_string());
                    out.push("        if _js_n is None:".to_string());
                    out.push(format!(
                        "            _js_n = _js_py_args_plain(_js_t, ({},))",
                        keys.join(", ")
                    ));
                    out.push(
                        "        if _js_n is not None and not _js_d and self.args == _js_args:"
                            .to_string(),
                    );
                    out.push("            if _js_args:".to_string());
                    out.push("                _js_m = _js_args[0]".to_string());
                    // J103-UX3 (B2): `_js_py_args_message` answers `None` for a first argument
                    // whose `String()` would walk it or call into it: no `message` is written
                    // (`_JsPyArgsMessage` makes it at its first read).
                    out.push("                if type(_js_m) is not str:".to_string());
                    out.push("                    _js_m = _js_py_args_message(_js_m)".to_string());
                    out.push("                if _js_m is not None:".to_string());
                    out.push("                    _js_d[\"message\"] = _js_m".to_string());
                    for (key, value) in writes {
                        out.push(format!("            _js_d[{}] = {value}", py_str(&key)));
                    }
                    out.push("            return".to_string());
                }
                out.push(format!("        {base}.__init__(self, *_js_args)"));
            } else {
                out.push(format!("    def __init__({}):", signature.join(", ")));
            }
            let owner = constructor.map_or(c.span.start, |ctor| ctor.span.start);
            let ctor_names: Vec<String> = locals.iter().cloned().collect();
            self.push_scope(locals, owner);
            self.rets.push(None);
            let saved_ctor = self.ctor.replace((self.rets.len(), derived));
            let saved_answers = std::mem::replace(
                &mut self.ctor_answers,
                (!derived).then(|| (name.clone(), false)),
            );
            let saved_python_args_ctor =
                std::mem::replace(&mut self.python_args_ctor, python_args.is_some());
            // J103-U4: where a forwarding constructor binds the parameters its body reads.
            let bind_at = out.len();
            if let Some(ctor) = constructor {
                self.bind_params(&ctor.value.params, &[]);
                if !forwards {
                    self.rest_param_line(&ctor.value.params, 2, out);
                    self.param_defaults(&ctor.value.params, &params, 2, out);
                    self.hoist_params(&ctor.value.params, 2, out);
                    self.block(prologue, 2, out);
                    self.super_base = Some(base.to_string());
                    let super_at = out.len();
                    self.block(opening, 2, out);
                    super_lines = Some((super_at, out.len()));
                    self.super_base = None;
                }
            }
            // J105-SY1 (row 4): the private methods' brand, before the fields, as JS adds it.
            if let Some(brand) = &brand {
                out.push(format!("        self.__dict__[{}] = True", py_str(brand)));
            }
            for field in &fields {
                let key = self
                    .element_key(&field.key)
                    .expect("checked by member_name");
                // ADLC B3 (#27): an arrow (or object method) a field initializer holds is a nested
                // `def` written inside `__init__`, just before the field's assignment: each
                // instance gets its own function, which closes over `self` as a constructor-body
                // arrow does.
                let saved_pre = std::mem::take(&mut self.pre);
                let saved_indent = std::mem::replace(&mut self.cur_indent, 2);
                let value = match &field.value {
                    Some(init) => self.expr(init).code,
                    // ES2022 class fields: a declared field is an own property holding undefined.
                    None => "_JS_UNDEFINED".to_string(),
                };
                self.cur_indent = saved_indent;
                let pre = std::mem::replace(&mut self.pre, saved_pre);
                // A field initializer does not see the constructor's parameters or locals, but
                // Python's `__init__` scope does: a bare name both declare would read the
                // constructor's, where JS reads the module's.
                if let Some(init) = &field.value {
                    let text = format!("{}\n{value}", pre.join("\n"));
                    let shadowed = ctor_names
                        .iter()
                        .chain(params.iter().map(|(_, py)| py))
                        .find(|name| reads_bare_name(&text, name));
                    if let Some(name) = shadowed {
                        let construct = format!(
                            "class field initializer that reads `{name}`, also declared by the constructor"
                        );
                        self.refuse(init.span(), construct);
                    }
                }
                // J105-SY3: the field again, for a `this` a base constructor's object return made:
                // only a public field whose initializer names no `this` and needs no lines before it.
                rebound_fields.push((
                    if matches!(field.key, PropertyKey::PrivateIdentifier(_)) {
                        String::new()
                    } else {
                        key.clone()
                    },
                    value.clone(),
                    pre.is_empty() && !mentions(&value, "self"),
                ));
                out.extend(pre);
                // J105-SYX (B3): a field is [[DefineOwnProperty]]: where some class has an
                // accessor of its name, the own dict, so no setter of the chain runs.
                if !matches!(field.key, PropertyKey::PrivateIdentifier(_))
                    && define_fields.contains(&key)
                {
                    out.push(format!(
                        "        _js_define_field(self, {}, {value})",
                        py_str(&key)
                    ));
                } else {
                    out.push(format!("        self.{key} = {value}"));
                }
            }
            self.block(body, 2, out);
            // J105-SY3 (driver note after SY2X): a base constructor that returns an object makes it
            // `this` of every class whose `super()` reaches it (`_JsClsAnswer`, raised by
            // `_js_cls_ctor_return`): this class's fields are then defined on that object, and the
            // object travels on to `new` (`_JsClsNew`). A field that needs `this`, a private member,
            // or statements after `super()` would run on an object that is no instance of the class:
            // refused at run time there (`_js_cls_rebound`), never dropped.
            if let Some((from, to)) = super_lines
                && derived
                && !is_error
                && from < to
                && !forwards
                && (!fields.is_empty() || !body.is_empty() || brand.is_some())
            {
                let simple = body.is_empty()
                    && brand.is_none()
                    && rebound_fields.iter().all(|(k, _, ok)| *ok && !k.is_empty());
                let pairs = if simple {
                    let items: Vec<String> = rebound_fields
                        .iter()
                        .map(|(k, v, _)| format!("({}, {v})", py_str(k)))
                        .collect();
                    format!(
                        "({}{})",
                        items.join(", "),
                        if items.len() == 1 { "," } else { "" }
                    )
                } else {
                    "None".to_string()
                };
                let mut wrapped = vec!["        try:".to_string()];
                wrapped.extend(out[from..to].iter().map(|line| format!("    {line}")));
                wrapped.push("        except _JsClsAnswer as _js_answer:".to_string());
                wrapped.push(format!(
                    "            _js_cls_rebound(_js_answer.value, {pairs})"
                ));
                wrapped.push("            raise".to_string());
                out.splice(from..to, wrapped);
            }
            if forwards {
                let after = out[bind_at..].join("\n");
                let reads: Vec<String> = params
                    .iter()
                    .enumerate()
                    .filter(|(_, (_, py))| mentions(&after, py))
                    .map(|(at, (_, py))| {
                        format!(
                            "        {py} = _js_args[{at}] if len(_js_args) > {at} else _JS_UNDEFINED"
                        )
                    })
                    .collect();
                out.splice(bind_at..bind_at, reads);
            }
            if fields.is_empty()
                && body.is_empty()
                && opening.is_empty()
                && !forwards
                && !(derived && constructor.is_none())
            {
                out.push("        pass".to_string());
            }
            self.ctor = saved_ctor;
            // J105-NGX: a base class whose constructor returns a value answers it from `new`.
            if let Some((_, true)) = std::mem::replace(&mut self.ctor_answers, saved_answers) {
                // The header written above (found by its text, should a line have gone in before it).
                let at = out
                    .iter()
                    .rposition(|line| *line == head_line)
                    .unwrap_or(head_at);
                out[at] = format!(
                    "{}, metaclass=_JsClsNew):",
                    &head_line[..head_line.len() - 2]
                );
            }
            self.python_args_ctor = saved_python_args_ctor;
            self.rets.pop();
            self.pop_scope();
        }

        let shadowable: BTreeSet<String> = methods
            .iter()
            .filter(|m| {
                matches!(
                    m.kind,
                    MethodDefinitionKind::Get | MethodDefinitionKind::Set
                ) && !matches!(m.key, PropertyKey::PrivateIdentifier(_))
            })
            .filter_map(|m| property_key_name(&m.key))
            .filter(|k| shadowed_accessors.contains(k))
            .collect();
        for m in methods {
            let key = self.element_key(&m.key).expect("checked by member_name");
            let f = &m.value;
            let statements: &[Statement<'_>] =
                f.body.as_ref().map_or(&[], |b| b.statements.as_slice());
            let names = self.params(&f.params);
            let mut locals = self.param_locals(&f.params, &names);
            let mut stack = vec![locals.clone()];
            self.collect_block(statements, &mut stack, &mut locals);
            self.push_scope(locals, m.span.start);
            self.rets.push(None);
            self.bind_params(&f.params, &[]);
            // J103-UM4: the mode a method row gives it. A kept method is an `async def` whose
            // every `await` is a real one (it runs work at once: a host or a kept function may
            // await it beside other work); a boundary method stays a `def` and crosses into a
            // kept one through `_js_run_sync`.
            let row = (class_key.clone(), key.clone());
            let mode = if m.kind != MethodDefinitionKind::Method || !f.r#async {
                AsyncMode::Erased
            } else if self.ctx.kept_methods.contains(&row) {
                AsyncMode::Kept
            } else if self.ctx.boundary_methods.contains(&row) {
                AsyncMode::Boundary
            } else {
                AsyncMode::Erased
            };
            let saved_fn = self
                .cur_fn
                .replace((format!("{}.{key}", id.name), f.r#async));
            let saved_async = (self.async_fn, self.async_concurrent, self.in_kept_method);
            self.promise_locals.clear();
            self.unconsumed.clear();
            self.kept_locals.clear();
            self.host_arrows.clear();
            if mode != AsyncMode::Erased {
                self.async_fn = Some((mode, self.rets.len(), self.lambda_caps.len(), 0));
            }
            self.async_concurrent = mode == AsyncMode::Kept;
            self.in_kept_method = mode == AsyncMode::Kept;
            // J105-AS1: a package-mode async method: its body a generator read through its class,
            // its name a method answering the promise (`pm_async_wrap`).
            let pm = self.ctx.promise_model && f.r#async && m.kind == MethodDefinitionKind::Method;
            // J105-AS2: an async generator method's body is an async generator's (`pm_agen`).
            let agen = pm && f.generator;
            // J105-FM3 (CMR M2): an async method's `return` adopts a thenable.
            let saved_async_ret = std::mem::replace(
                &mut self.async_ret_depth,
                (f.r#async && !pm).then_some((self.rets.len(), mode == AsyncMode::Kept)),
            );
            let saved_pm = std::mem::replace(
                &mut self.pm_async,
                pm.then_some((self.rets.len(), self.lambda_caps.len())),
            );
            let saved_pm_yields = std::mem::replace(&mut self.pm_yields, 0);
            let saved_agen = std::mem::replace(&mut self.pm_agen, agen.then_some(self.rets.len()));
            if pm {
                self.pm_used = true;
            }
            out.push(String::new());
            if m.kind == MethodDefinitionKind::Get {
                if !names.is_empty() {
                    self.refuse(m.span, "getter with parameters");
                }
                out.push("    @property".to_string());
            }
            if m.kind == MethodDefinitionKind::Set {
                if !real_getters.contains(&key) {
                    out.push("    @property".to_string());
                    out.push(format!("    def {key}(self) -> object:"));
                    match &m.key {
                        PropertyKey::PrivateIdentifier(id) => out.push(format!(
                            "        raise _JsTypeError({})",
                            py_str(&format!("'#{}' was defined without a getter", id.name))
                        )),
                        _ => out.push("        return _JS_UNDEFINED".to_string()),
                    }
                    out.push(String::new());
                }
                out.push(format!("    @{key}.setter"));
            }
            let mut signature = vec!["self".to_string()];
            // J105-FM2: a JavaScript method takes extra arguments (`extra_params`); a getter or
            // setter is called by a property access, never with any.
            let named = if m.kind == MethodDefinitionKind::Method {
                self.extra_params(&names)
            } else {
                names.clone()
            };
            signature.extend(named.iter().map(|(_, py)| py.clone()));
            // J90-P7: mypyc compiles a property only with a return annotation.
            let returns = if m.kind == MethodDefinitionKind::Get {
                " -> object"
            } else {
                ""
            };
            let (def, py) = if mode == AsyncMode::Kept {
                ("async def", self.method_py(&key))
            } else {
                ("def", key.clone())
            };
            out.push(format!(
                "    {def} {py}({}){returns}:",
                signature.join(", ")
            ));
            let method_def_at = out.len() - 1;
            // J105-SY1 (row 5): a generator method's body, as a module `function*`'s (J105-ASX: not
            // an async generator method of package mode, whose body `pm_agen` lowers).
            let saved_generator = std::mem::replace(&mut self.in_generator, f.generator && !agen);
            let saved_yields = std::mem::replace(&mut self.yields, 0);
            let saved_try = std::mem::replace(&mut self.try_depth, 0);
            self.rest_param_line(&f.params, 2, out);
            self.param_defaults(&f.params, &names, 2, out);
            self.hoist_params(&f.params, 2, out);
            self.block(statements, 2, out);
            if f.generator && !agen {
                if self.yields == 0 {
                    if !ends_in_exit(statements) {
                        out.push("        return".to_string());
                    }
                    out.push("        yield  # a generator method is a generator".to_string());
                }
            } else if !ends_in_exit(statements) {
                out.push("        return _JS_UNDEFINED".to_string());
            }
            if agen && self.pm_yields == 0 {
                out.push("        yield  # an async *method() is a generator".to_string());
            }
            if pm {
                self.pm_check_lambdas(&out[method_def_at..], m.span);
                let wrapper = if agen {
                    pm_agen_wrap(&mut out[method_def_at], &py, true)
                } else {
                    pm_async_wrap(&mut out[method_def_at], &py, self.pm_yields > 0, true)
                };
                out.extend(wrapper);
            }
            self.pm_async = saved_pm;
            self.pm_agen = saved_agen;
            self.pm_yields = saved_pm_yields;
            self.in_generator = saved_generator;
            self.yields = saved_yields;
            self.try_depth = saved_try;
            // J103-UM4: a row is held to what the body does, as a function's is.
            if let Some((_, _, _, 0)) = self.async_fn
                && mode != AsyncMode::Erased
            {
                let construct = if mode == AsyncMode::Kept {
                    "async_kept row for a method that needs no event loop"
                } else {
                    "async_boundary row for a method that awaits no kept function or method"
                };
                self.refuse(m.span, construct);
            }
            if mode == AsyncMode::Kept {
                self.unobserved_at_end();
            }
            // J103-UM5: the public name of a kept public method of an exported class, when its
            // row keeps one: a sync `def` crossing into the private kept body.
            if mode == AsyncMode::Kept && self.ctx.public_kept.get(&row) == Some(&true) {
                let wrapper = sync_wrapper(&out[method_def_at], &py, &key, "    ");
                out.extend(wrapper.into_iter().skip(1));
            }
            (self.async_fn, self.async_concurrent, self.in_kept_method) = saved_async;
            self.async_ret_depth = saved_async_ret;
            self.cur_fn = saved_fn;
            self.rets.pop();
            self.pop_scope();
        }
        for id in private_getter_only {
            let attr = self.private(&id).map(|p| p.attr).unwrap_or_default();
            out.push(String::new());
            out.push(format!("    @{attr}.setter"));
            out.push(format!("    def {attr}(self, _js_value):"));
            out.push(format!(
                "        raise _JsTypeError({})",
                py_str(&format!("'#{id}' was defined without a setter"))
            ));
        }
        // J105-SYX (B3): an accessor some class's field may shadow with an own property defers
        // to that own property (`_js_shadowable`), as JS's lookup finds it first.
        for key in &shadowable {
            out.push(String::new());
            out.push(format!(
                "    {key} = _js_shadowable({key}, {})",
                py_str(key)
            ));
        }
        // J88-2: static methods, lowered with no class context (so `this` is refused).
        let instance_ctx = self.class_ctx.take();
        self.instance_super = None;
        // J105-SY2: `super.x` in a static method of a derived class: the base class's `x`.
        let saved_static_super = std::mem::replace(
            &mut self.static_super,
            error_base.clone().filter(|_| derived),
        );
        let saved_method_super = std::mem::replace(
            &mut self.static_method_super,
            error_base
                .clone()
                .filter(|_| derived)
                .map(|b| (name.clone(), b)),
        );
        for m in statics {
            let key = match &m.key {
                PropertyKey::PrivateIdentifier(_) => self.element_key(&m.key),
                _ => self.member_name(&m.key, m.span, is_error),
            };
            let Some(key) = key else {
                continue;
            };
            let f = &m.value;
            let statements: &[Statement<'_>] =
                f.body.as_ref().map_or(&[], |b| b.statements.as_slice());
            let names = self.params(&f.params);
            let mut locals = self.param_locals(&f.params, &names);
            let mut stack = vec![locals.clone()];
            self.collect_block(statements, &mut stack, &mut locals);
            self.push_scope(locals, m.span.start);
            self.rets.push(None);
            self.bind_params(&f.params, &[]);
            // J105-AS1: a package-mode static async method: its body a generator read through
            // its class, its name a static method answering the promise (`pm_async_wrap`).
            let pm = self.ctx.promise_model
                && f.r#async
                && !f.generator
                && m.kind == MethodDefinitionKind::Method;
            let saved_pm = std::mem::replace(
                &mut self.pm_async,
                pm.then_some((self.rets.len(), self.lambda_caps.len())),
            );
            let saved_pm_yields = std::mem::replace(&mut self.pm_yields, 0);
            if pm {
                self.pm_used = true;
            }
            out.push(String::new());
            out.push(
                if m.kind == MethodDefinitionKind::Method && !pm && self.static_reads_this(m) {
                    "    @_JsObStaticThis".to_string()
                } else {
                    "    @staticmethod".to_string()
                },
            );
            // J105-SYX (M1): a static getter / setter is `_js_sg_<name>` / `_js_ss_<name>`, the
            // two halves of the `_js_static_accessor` set after the class (`static_lines`).
            let def = match m.kind {
                MethodDefinitionKind::Get => format!("_js_sg_{key}"),
                MethodDefinitionKind::Set => format!("_js_ss_{key}"),
                _ => key.clone(),
            };
            // J105-FMX (B1): a static method takes JS's arity (`*_js_extra`).
            let named = if m.kind == MethodDefinitionKind::Method {
                self.extra_params(&names)
            } else {
                names.clone()
            };
            // J105-PM2 (object model 6.5): a static method that reads `this` (no `super`, not
            // async) takes its receiver keyword-only, as a function does (FM3); `@_JsObStaticThis`
            // hands `C.m(...)` the class `C` (a subclass, `new this(...)` builds that one).
            let static_this = !pm && self.static_reads_this(m);
            if static_this {
                self.this_frames.push(Some(false));
            }
            let def_at = out.len();
            let head = format!("    def {def}({}):", join_params(&named));
            out.push(if static_this {
                with_this_param(&head)
            } else {
                head
            });
            self.rest_param_line(&f.params, 2, out);
            self.param_defaults(&f.params, &names, 2, out);
            self.hoist_params(&f.params, 2, out);
            self.block(statements, 2, out);
            if static_this {
                self.this_frames.pop();
            }
            if !ends_in_exit(statements) {
                out.push("        return _JS_UNDEFINED".to_string());
            }
            if pm {
                self.pm_check_lambdas(&out[def_at..], m.span);
                let mut wrapper = pm_async_wrap(&mut out[def_at], &def, self.pm_yields > 0, true);
                wrapper.insert(1, "    @staticmethod".to_string());
                out.extend(wrapper);
            }
            self.pm_async = saved_pm;
            self.pm_yields = saved_pm_yields;
            self.rets.pop();
            self.pop_scope();
        }
        self.static_super = saved_static_super;
        self.static_method_super = saved_method_super;
        // J105-SY1 (row 2): the static fields and blocks, in source order, once the class exists
        // (after its body, as JS runs them): `this` is the class. Written after the class
        // statement (`class_decl`).
        let saved_static = self
            .static_this
            .replace((name.clone(), known_statics.clone()));
        let base_py = match &c.heritage {
            Some(h) => match strip(&h.expression) {
                Expression::Identifier(b) if !self.is_scoped(b.name.as_str()) => {
                    self.classes.get(b.name.as_str()).cloned()
                }
                _ => None,
            },
            None => None,
        };
        self.static_super = base_py;
        let mut lines = Vec::new();
        for key in &static_accessors {
            let half = |kind: MethodDefinitionKind, prefix: &str| {
                if static_kinds.get(key).is_some_and(|k| k.contains(&kind)) {
                    format!("{name}.{prefix}{key}")
                } else {
                    "None".to_string()
                }
            };
            let accessor = format!(
                "_js_static_accessor({}, {})",
                half(MethodDefinitionKind::Get, "_js_sg_"),
                half(MethodDefinitionKind::Set, "_js_ss_")
            );
            lines.push(static_slot_write(&name, key, &accessor));
        }
        for init in &static_inits {
            match init {
                StaticInit::Field(p, key) => {
                    let saved_pre = std::mem::take(&mut self.pre);
                    let saved_indent = std::mem::replace(&mut self.cur_indent, 0);
                    let value = match &p.value {
                        Some(init) => self.expr(init).code,
                        None => "_JS_UNDEFINED".to_string(),
                    };
                    self.cur_indent = saved_indent;
                    let pre = std::mem::replace(&mut self.pre, saved_pre);
                    lines.extend(pre);
                    if matches!(p.key, PropertyKey::PrivateIdentifier(_)) {
                        lines.push(format!("{name}.{key} = {value}"));
                    } else {
                        lines.push(static_slot_write(&name, key, &value));
                    }
                }
                StaticInit::Block(b) => self.static_block(b, &mut lines),
            }
        }
        self.static_this = saved_static;
        self.static_lines = lines;
        self.static_super = outer_super;
        self.instance_super = outer_instance_super;
        self.privates.pop();
        drop(instance_ctx);
        self.this_frames.pop();
        self.class_ctx = saved;
        self.cur_class = saved_class;
    }

    /// J105-SY1 (row 2): `static { ... }`: the body of a `def _js_static<n>():` called at once,
    /// as a module-level statement is (`module_statement`): its declarations are that function's
    /// locals, and a module `let` it assigns is declared `global` there.
    fn static_block(&mut self, b: &StaticBlock<'_>, out: &mut Vec<String>) {
        let name = format!("_js_static{}", self.top_statements);
        self.top_statements += 1;
        let stmts = b.body.as_slice();
        let mut locals = HashSet::new();
        let mut stack = vec![locals.clone()];
        self.collect_block(stmts, &mut stack, &mut locals);
        self.push_scope(locals, b.span.start);
        self.rets.push(None);
        self.global_writes.push(BTreeSet::new());
        out.push(format!("def {name}():"));
        let def_at = out.len();
        self.block(stmts, 1, out);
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
        out.push(format!("{name}()"));
    }

    /// A class member's name, which is also its Python attribute: a plain identifier that is not a
    /// Python keyword, not one the runtime or Python reserves, and for an Error subclass not one of
    /// the attributes Python's exceptions already carry.
    ///
    /// J105-MA3: a `_`-prefixed member (`_meta`) is its own attribute too. The runtime's own
    /// attributes all start `_js` (any case: `_js_name`, `_js_own`, `_js_frozen`, ...), and the
    /// runtime shows a `_`-prefixed instance attribute to JS only when the class lists it in
    /// `_js_own` (`_js_object_get`, `_js_put`, `_js_own_property_names`, `_js_in`). A `__`-prefix
    /// stays refused: Python mangles `self.__x` inside a class body.
    ///
    /// J105-CMX (CMR m2): the attribute bag's own check (`bag_name_ok`) refuses more: `stack` on an
    /// Error subclass and `then` on any class. A declared field is an own, enumerable property
    /// from construction on in both: JS's class field redefines V8's non-enumerable `stack` as
    /// `undefined` (fixture `cmx/m2_declared_stack_field`). Only an undeclared member, absent until
    /// assigned, differs from JS there. Keep the two lists apart: a bag-only name goes in
    /// `bag_name_ok` alone.
    fn member_name(&mut self, key: &PropertyKey<'_>, span: Span, is_error: bool) -> Option<String> {
        let Some(name) = property_key_name(key) else {
            self.refuse(span, "class member key");
            return None;
        };
        if is_py_keyword(&name) && !name.starts_with("__") {
            // J105-SY3 (q14): kept, spelled through `kwattr` where Python syntax cannot.
            self.kw_members.push((name.clone(), span));
            return Some(name);
        }
        if is_py_keyword(&name)
            || name.starts_with("__")
            || name.to_ascii_lowercase().starts_with("_js")
            || (is_error && matches!(name.as_str(), "args" | "with_traceback" | "add_note"))
        {
            let construct = format!("class member named {name}");
            self.refuse(span, construct);
            return None;
        }
        Some(name)
    }

    /// J105-CM1 (C05): what the compiled base class `name` (and its compiled bases) give a
    /// subclass: the members they assign or declare as data, and the names they answer from the
    /// class (methods, getters), which a subclass's assigned member may not shadow.
    fn inherited_members(
        &self,
        name: &str,
    ) -> (BTreeSet<String>, BTreeSet<String>, BTreeSet<String>) {
        let mut members = BTreeSet::new();
        let mut callables = BTreeSet::new();
        let mut accessors = BTreeSet::new();
        let mut key = self.class_key(name);
        let mut depth = 0;
        while let Some(k) = key.take()
            && depth < 64
        {
            depth += 1;
            let Some(info) = self.ctx.class_infos.get(&k) else {
                break;
            };
            members.extend(info.assigned.iter().cloned());
            members.extend(info.fields.iter().cloned());
            // J105-SYX (M4): a base's getter / setter is a declared member (`this.v = x` runs
            // its setter); only its methods are callables.
            for name in info.declared.difference(&info.fields) {
                if info.sync_methods.contains(name) || info.async_methods.contains(name) {
                    callables.insert(name.clone());
                } else {
                    members.insert(name.clone());
                    accessors.insert(name.clone());
                }
            }
            if let Some(base) = info.base.as_deref().filter(|b| !b.is_empty())
                && let Some((module, _)) = k.rsplit_once('#')
            {
                key = Some(format!("{module}#{base}"));
            }
        }
        let members = members.difference(&callables).cloned().collect();
        (members, callables, accessors)
    }

    /// J105-SYX (B3): the base of compiled class `key`, resolved in its module.
    fn class_base_key(&self, key: &str) -> Option<String> {
        let info = self.ctx.class_infos.get(key)?;
        let base = info.base.as_deref().filter(|b| !b.is_empty())?;
        let (module, _) = key.rsplit_once('#')?;
        self.ctx
            .modules
            .get(module)
            .and_then(|m| m.class_keys.get(base).cloned())
            .or_else(|| {
                let local = format!("{module}#{base}");
                self.ctx.class_infos.contains_key(&local).then_some(local)
            })
    }

    /// J105-SY2: a static method `name` some class on the chain above the class being lowered
    /// declares (a compiled class of this module, as `class_static_methods` lists them).
    fn base_static_method(&self, name: &str) -> bool {
        let Some(key) = self.cur_class.as_ref() else {
            return false;
        };
        let chain = self.class_chain(key);
        chain.iter().skip(1).any(|k| {
            k.rsplit_once('#').is_some_and(|(module, class)| {
                module == self.ctx.path
                    && self
                        .class_static_methods
                        .get(class)
                        .is_some_and(|names| names.contains(name))
            })
        })
    }

    /// J105-SY2: the nearest class above the class being lowered (a compiled one) that names
    /// `key` declares it as a getter or a method (not a field, not a setter alone); a name Python
    /// would spell otherwise (a keyword, `_js` / `__` prefixed) is never one.
    fn base_member_is_getter_or_method(&self, key: &str) -> bool {
        let Some(cur) = self.cur_class.as_ref() else {
            return false;
        };
        for k in self.class_chain(cur).iter().skip(1) {
            let Some(info) = self.ctx.class_infos.get(k) else {
                return false;
            };
            if info.getter_names.contains(key) || info.sync_methods.contains(key) {
                return !info.fields.contains(key) && !info.field_names.contains(key);
            }
            if info.declared.contains(key) || info.field_names.contains(key) {
                return false;
            }
        }
        false
    }

    /// J105-SY2: some class on the chain from compiled class `key` up declares `method` as a
    /// method (not a getter, a setter or a field).
    fn chain_has_method(&self, key: &str, method: &str) -> bool {
        self.class_chain(key).iter().any(|k| {
            self.ctx.class_infos.get(k).is_some_and(|info| {
                info.sync_methods.contains(method) && !info.fields.contains(method)
            })
        })
    }

    /// J105-SYX (B3): the classes on the prototype chain of `key`, itself first.
    fn class_chain(&self, key: &str) -> Vec<String> {
        let mut chain = vec![key.to_string()];
        while chain.len() < 64
            && let Some(base) = self.class_base_key(chain.last().unwrap())
        {
            if chain.contains(&base) {
                break;
            }
            chain.push(base);
        }
        chain
    }

    /// J105-SYX (B3): over every chain an instance of class `key` may have (its own and its
    /// subclasses'), the names of `key`'s fields some class there has an accessor for, and the
    /// names of `key`'s accessors some class there has a field for.
    fn chain_clashes(&self, key: &str) -> (BTreeSet<String>, BTreeSet<String>) {
        let Some(own) = self.ctx.class_infos.get(key) else {
            return Default::default();
        };
        let mut fields = BTreeSet::new();
        let mut accessors = BTreeSet::new();
        for other in self.ctx.class_infos.keys() {
            let chain = self.class_chain(other);
            if !chain.iter().any(|k| k == key) {
                continue;
            }
            for k in &chain {
                if k == key {
                    continue;
                }
                if let Some(info) = self.ctx.class_infos.get(k) {
                    fields.extend(info.field_names.iter().cloned());
                    accessors.extend(info.accessor_names.iter().cloned());
                }
            }
        }
        let define = own.field_names.intersection(&accessors).cloned().collect();
        let shadowed = own.accessor_names.intersection(&fields).cloned().collect();
        (define, shadowed)
    }

    /// `this.<name>` inside a class: the attribute, which the class (or Error) must declare.
    /// Whether `object.name` names a method (J86-R finding 3). On `this` the class decides
    /// exactly; on any other receiver the name does (the dictionary's `builtin-methods` lists and
    /// method rows, every class).
    fn is_method_name(&self, object: &Expression<'_>, name: &str) -> bool {
        if self.class_this(object) {
            return self
                .class_ctx
                .as_ref()
                .is_some_and(|class| class.methods.contains(name));
        }
        is_js_method_name(name)
            || is_method_row(name)
            || match &self.ctx.read_methods {
                // J103-U5 (row 4): scoped to the classes that can reach this module by import.
                Some(names) => names.contains(name),
                None => self.ctx.class_methods.contains(name),
            }
    }

    /// J105-FM2b row 1 (FM1 spec 6.1): a member named like a method, read as a value, stays
    /// refused only where the method is certain: on `this` (FM3 owns `this`), on a name proven a
    /// string, an array, a Map, a number or a match array, and on a receiver whose declared type is
    /// compiled classes one of which has `name` as a method (or any member that is not a data
    /// field). A class itself reads through `_js_get` too (a static getter runs; a static method
    /// stops loudly at run time). Any other receiver reads through `_js_get`, which answers a field (an
    /// event's `at`, a token's `end`, a record's `split`, a tag's `test` holding a function) and
    /// stops loudly at run time on a class's or a builtin's method.
    fn method_value_refused(&mut self, object: &Expression<'_>, name: &str) -> bool {
        if self.class_this(object) {
            return true;
        }
        // A name proven a string, an array or a Map (a builtin's method value is not compiled).
        if let Expression::Identifier(id) = strip(object)
            && let Some(key) = self.var_key(id.name.as_str())
            && self
                .current(&key)
                .is_some_and(|f| !f.top && (f.str_ || f.list || f.map || f.num || f.match_))
            && (is_js_method_name(name) || is_method_row(name))
        {
            return true;
        }
        self.decl_of(object).classes.is_some_and(|keys| {
            keys.iter().any(|key| {
                self.ctx.class_infos.get(key).is_none_or(|info| {
                    info.sync_methods.contains(name)
                        || info.async_methods.contains(name)
                        || (info.declared.contains(name) && !info.fields.contains(name))
                })
            })
        })
    }

    /// Whether a compiled or adapter class defines `name` as a method.
    fn is_class_method_name(&self, name: &str) -> bool {
        self.imported_methods.contains(name)
            || match &self.ctx.read_methods {
                Some(names) => names.contains(name),
                None => self.ctx.class_methods.contains(name),
            }
    }

    /// J105-FM3 (FM1 spec 3.2): `f.call(...)`, `f.apply(...)`, `f.bind(...)`: the runtime's
    /// `_js_fn_call` / `_js_fn_apply` / `_js_fn_bind`, given V8's text of the callee (a value that
    /// is no function reads its own `call`, as a member call does).
    fn function_method(
        &mut self,
        c: &CallExpression<'_>,
        m: &StaticMemberExpression<'_>,
        method: &str,
    ) -> Py {
        // J105-FM3 (FM1 spec 7.3): `Object.prototype.toString.call(v)` (date-fns' `isDate`).
        if method == "call"
            && c.arguments.len() == 1
            && !matches!(c.arguments[0], Argument::SpreadElement(_))
            && matches!(strip(&m.object), Expression::StaticMemberExpression(t)
                if t.property.name == "toString" && self.is_object_prototype(&t.object))
        {
            let value = self.expr(c.arguments[0].as_expression().expect("not a spread"));
            return returned(Ret::Str, format!("_js_object_tag({})", value.code));
        }
        // J105-G1B (row 1): `[].slice.call(arguments)`, a new list of the function's arguments.
        if let Some(py) = self.array_slice_of_arguments(c, m) {
            return py;
        }
        // A function literal is a function: the text is never printed. J105-G1B (row 1): so is a
        // method of `Array.prototype` read through it, an alias of it or `[]` (`builtin_values.rs`).
        let literal = matches!(
            strip(&m.object),
            Expression::ArrowFunctionExpression(_) | Expression::FunctionExpression(_)
        ) || matches!(strip(&m.object), Expression::StaticMemberExpression(inner)
            if self.array_proto_method_read(inner));
        let text = callee_text(&c.callee).or_else(|| callee_text_opt(&c.callee));
        let Some(text) = text.or_else(|| literal.then(String::new)) else {
            return self.refuse(
                c.span,
                "a call whose callee V8 words differently in `is not a function`",
            );
        };
        // J105-FMX (gate: minimist `argv._.push.apply(argv._, xs)`): `o.k.call(...)` /
        // `o.k.apply(...)` whose callee is the general read `_js_get(o, "k")` reads it with
        // `_js_member_fn` instead (the same arguments), which answers a builtin method of a
        // builtin value (`_JsProtoMethod`) where the read alone stops.
        let mut receiver = self.expr(&m.object);
        if matches!(method, "call" | "apply")
            && let Expression::StaticMemberExpression(inner) = strip(&m.object)
            && !inner.optional
            && receiver.code.starts_with("_js_get(")
            && receiver
                .code
                .ends_with(&format!(", {})", py_str(inner.property.name.as_str())))
        {
            receiver = Py::atom(format!(
                "_js_member_fn({}",
                &receiver.code["_js_get(".len()..]
            ));
        }
        // J105-FM3 (FM1 spec 5.5): `f.apply(t, arguments)`, a function's own arguments: a new
        // list of them, as `Array.from(arguments)` is.
        if method == "apply"
            && c.arguments.len() == 2
            && c.arguments[1]
                .as_expression()
                .is_some_and(|e| self.is_arguments(e))
            && self.arguments_fn
            && let Some(this) = c.arguments[0].as_expression()
        {
            let this = self.expr(this);
            return Py::atom(format!(
                "_js_fn_apply({}, {}, {}, list({}))",
                receiver.code,
                py_str(&text),
                this.code,
                self.args_now()
            ));
        }
        self.spread_call = true;
        let Some(args) = self.args(&c.arguments, None, false) else {
            return Py::atom("None");
        };
        let mut all = vec![receiver.code, py_str(&text)];
        all.extend(args);
        Py::atom(format!("_js_fn_{method}({})", all.join(", ")))
    }

    /// J105-FM3 (FM1 spec 3.6, 6.3): `k.m` read as a value, `k` proven an instance of compiled
    /// classes each of which has `m` as a sync method that is not kept: the method value
    /// (`_js_method_of`), with the property of `this` every candidate's body reads first (its
    /// Python literal; `""` when no candidate names `this`; else `None`) and their `length`
    /// (`None` when they differ). `None` where the read stays refused.
    fn method_value_of(&self, object: &Expression<'_>, name: &str) -> Option<String> {
        if self.class_this(object) {
            return None;
        }
        let keys = self.decl_of(object).classes?;
        if keys.is_empty() {
            return None;
        }
        let mut firsts = BTreeSet::new();
        let mut lengths = BTreeSet::new();
        for key in &keys {
            let mut at = Some(key.clone());
            let mut depth = 0;
            let mut found = false;
            while let Some(k) = at.take()
                && depth < 64
            {
                depth += 1;
                let info = self.ctx.class_infos.get(&k)?;
                if info.sync_methods.contains(name) {
                    if self
                        .ctx
                        .kept_methods
                        .contains(&(k.clone(), name.to_string()))
                    {
                        return None;
                    }
                    firsts.insert(if info.this_free.contains(name) {
                        Some(String::new())
                    } else {
                        info.this_first.get(name).cloned()
                    });
                    lengths.insert(info.lengths.get(name).copied());
                    found = true;
                    break;
                }
                if info.declared.contains(name) || info.async_methods.contains(name) {
                    return None;
                }
                if let Some(base) = info.base.as_deref().filter(|b| !b.is_empty())
                    && let Some((module, _)) = k.rsplit_once('#')
                {
                    at = Some(format!("{module}#{base}"));
                }
            }
            if !found {
                return None;
            }
        }
        let first = match firsts.into_iter().collect::<Vec<_>>().as_slice() {
            [Some(first)] => py_str(first),
            _ => "None".to_string(),
        };
        let length = match lengths.into_iter().collect::<Vec<_>>().as_slice() {
            [Some(length)] => length.to_string(),
            _ => "None".to_string(),
        };
        Some(format!("{first}, {length}"))
    }

    /// J105-FM3: whether `e` is `Object.prototype` (the global `Object`).
    /// J105-RF2: `Function.prototype`, `Function` the host global.
    fn is_function_prototype(&self, e: &Expression<'_>) -> bool {
        matches!(strip(e), Expression::StaticMemberExpression(p)
            if p.property.name == "prototype"
                && matches!(strip(&p.object), Expression::Identifier(id)
                    if id.name == "Function" && self.is_host_global("Function")))
    }

    fn is_object_prototype(&self, e: &Expression<'_>) -> bool {
        matches!(strip(e), Expression::StaticMemberExpression(p)
            if p.property.name == "prototype"
                && matches!(strip(&p.object), Expression::Identifier(id)
                    if id.name == "Object" && !self.is_local("Object")))
    }

    /// J105-FM3: whether `e` is a name proven a string.
    /// J105-G1A (row 2): `e` is a name, not annotated (but `any` / `unknown`), nothing proves to
    /// be a string, number, boolean, array,
    /// `Map`, match or BigInt here (so a builtin method row's arity says nothing of its call; a
    /// plain object has no such method of its own).
    fn receiver_unproven(&mut self, e: &Expression<'_>) -> bool {
        // Not a cast, nor a binding TypeScript types (it checked the call's arity there).
        let Expression::Identifier(id) = strip_parens(e) else {
            return false;
        };
        if self
            .declared_key(e)
            .is_some_and(|key| self.annotated.contains(&key))
        {
            return false;
        }
        let Some(key) = self.var_key(id.name.as_str()) else {
            return true;
        };
        self.current(&key).is_none_or(|f| {
            f.top
                || !(f.str_
                    || f.num
                    || f.bool_
                    || f.list
                    || f.map
                    || f.match_
                    || f.bigint
                    || f.tuple.is_some())
        })
    }

    fn py_of_proven_string(&mut self, e: &Expression<'_>) -> bool {
        if matches!(
            strip(e),
            Expression::StringLiteral(_) | Expression::TemplateLiteral(_)
        ) {
            return true;
        }
        let Expression::Identifier(id) = strip(e) else {
            return false;
        };
        let Some(key) = self.var_key(id.name.as_str()) else {
            return false;
        };
        self.current(&key).is_some_and(|f| !f.top && f.str_)
    }

    /// J105-FM3: `this` that is a compiled class's `self` (in a class body, or an arrow in one),
    /// as opposed to a non-arrow function's own `this` (`_js_this`) or the module's: only this one
    /// takes the class's own paths (`self.x`, declared members, its methods).
    fn class_this(&self, e: &Expression<'_>) -> bool {
        matches!(strip(e), Expression::ThisExpression(_)) && self.class_ctx.is_some()
    }

    /// J105-FM3: the body of a non-arrow function begins: its `this` is its own, whatever class
    /// encloses it. Answers what `leave_this_fn` restores.
    fn enter_this_fn(&mut self) -> (Option<ClassCtx>, bool) {
        self.this_frames.push(Some(false));
        self.new_target_frames.push((self.this_frames.len(), false));
        (
            self.class_ctx.take(),
            std::mem::replace(&mut self.before_super, false),
        )
    }

    /// J105-FM3: the body of a non-arrow function ends: whether it read its own `this`.
    fn leave_this_fn(&mut self, saved: (Option<ClassCtx>, bool)) -> bool {
        (self.class_ctx, self.before_super) = saved;
        self.new_target_read = self.new_target_frames.pop().is_some_and(|(_, read)| read);
        self.this_frames.pop().flatten().unwrap_or(false)
    }

    /// J105-FM3 (FM1 spec 4.3): `this` at a module's top level (or in an arrow there): `undefined`
    /// in an ES module; in a CommonJS module of the dynamic form, the object `module.exports` and
    /// `exports` start as (`exports`' binding, where nothing assigns `exports` or
    /// `module.exports`). Anything else keeps its refusal.
    fn module_this(&mut self, span: Span) -> Py {
        match &self.ctx.esm.cjs {
            None => Py::atom("_JS_UNDEFINED"),
            Some(c)
                if c.dynamic
                    && !cjs_exports_rebound(
                        &self.code_text(Span::new(0, self.src.len() as u32)),
                    ) =>
            {
                self.resolve("exports", span)
            }
            Some(_) => self.refuse(span, "this outside a class"),
        }
    }

    /// J105-SY1 (rows 3-4): the private names class `c` declares, each with its attribute. A
    /// name outside the ASCII identifiers a member may have, or declared twice (a getter and a
    /// setter pair excepted), is refused.
    fn private_scope(
        &mut self,
        c: &Class<'_>,
        name: &str,
        class_py: &str,
        base: Option<&str>,
    ) -> HashMap<String, Private> {
        let derived = base.is_some_and(|b| b != "_JsError" && b != "_JsPyArgsError");
        let no_builtins = Builtins {
            number: false,
            math: false,
        };
        let checked = derived
            || c.body.body.iter().any(|element| {
                matches!(element, ClassElement::PropertyDefinition(p)
                    if !p.r#static && p.value.as_ref().is_some_and(|e| !pure_value(e, no_builtins)))
            });
        // FNV-1a over the class's module, name and position: stable from run to run.
        let mut hash: u32 = 0x811c_9dc5;
        for byte in format!("{}#{name}@{}", self.ctx.path, c.span.start).bytes() {
            hash ^= u32::from(byte);
            hash = hash.wrapping_mul(0x0100_0193);
        }
        let mut out: HashMap<String, Private> = HashMap::new();
        for element in &c.body.body {
            let (key, span, kind) = match element {
                ClassElement::PropertyDefinition(p) => {
                    let kind = if p.r#static {
                        PrivateKind::StaticField
                    } else {
                        PrivateKind::Field
                    };
                    (&p.key, p.span, kind)
                }
                ClassElement::MethodDefinition(m) if m.value.body.is_some() => {
                    let kind = match (m.r#static, m.kind) {
                        (true, _) => PrivateKind::StaticMethod,
                        (false, MethodDefinitionKind::Method) => PrivateKind::Method,
                        _ => PrivateKind::Accessor,
                    };
                    (&m.key, m.span, kind)
                }
                _ => continue,
            };
            let generator =
                matches!(element, ClassElement::MethodDefinition(m) if m.value.generator);
            let PropertyKey::PrivateIdentifier(id) = key else {
                continue;
            };
            let ok = {
                let mut chars = id.name.chars();
                chars
                    .next()
                    .is_some_and(|c| c.is_ascii_alphabetic() || c == '_')
                    && chars.all(|c| c.is_ascii_alphanumeric() || c == '_')
            };
            if !ok {
                self.refuse(span, "class member key");
                continue;
            }
            if let Some(seen) = out.get(id.name.as_str()) {
                if !(seen.kind == PrivateKind::Accessor && kind == PrivateKind::Accessor) {
                    self.refuse(span, "duplicate class member");
                }
                continue;
            }
            out.insert(
                id.name.to_string(),
                Private {
                    attr: format!("_js_p_{hash:08x}_{}", id.name),
                    kind,
                    class_py: class_py.to_string(),
                    derived,
                    checked,
                    generator,
                    brand: None,
                },
            );
        }
        let methods = out
            .values()
            .any(|p| matches!(p.kind, PrivateKind::Method | PrivateKind::Accessor));
        if derived && methods {
            for private in out.values_mut() {
                private.brand = Some(format!("_js_p_{hash:08x}_"));
            }
        }
        out
    }

    /// The private name `name` as the code at hand sees it (the innermost class declaring it).
    fn private(&self, name: &str) -> Option<Private> {
        self.privates
            .iter()
            .rev()
            .find_map(|scope| scope.get(name))
            .cloned()
    }

    /// A class element's Python name: its attribute for a private name, else its own name.
    fn element_key(&self, key: &PropertyKey<'_>) -> Option<String> {
        match key {
            PropertyKey::PrivateIdentifier(id) => self.private(id.name.as_str()).map(|p| p.attr),
            _ if self.is_symbol_iterator_key(key) => Some("__iter__".to_string()),
            _ => property_key_name(key),
        }
    }

    /// J105-SY1 (row 5): `[Symbol.iterator]`, the builtin `Symbol` (not a local of that name).
    fn is_symbol_iterator_key(&self, key: &PropertyKey<'_>) -> bool {
        matches!(key, PropertyKey::StaticMemberExpression(m)
            if m.property.name == "iterator"
                && matches!(&m.object, Expression::Identifier(s) if s.name == "Symbol")
                && !self.is_local("Symbol"))
    }

    /// Whether `object` is `this` in an instance method, constructor or field initializer.
    fn instance_this(&self, object: &Expression<'_>) -> bool {
        matches!(strip(object), Expression::ThisExpression(_))
            && self.static_this.is_none()
            && self.class_ctx.is_some()
            && !self.before_super
    }

    /// J105-SY1 (row 3): `o.#x` read as a value. A field of `this` is the attribute itself (a
    /// missing one is `_JsObject.__getattr__`'s brand TypeError); any other receiver is checked
    /// (`_js_private_get`: Node's TypeError for an object whose class did not declare `#x`). A
    /// private method read as a value is refused, as a method read as a value is.
    fn private_read(&mut self, p: &PrivateFieldExpression<'_>) -> Py {
        if p.optional {
            return self.refuse(p.span, "optional chaining");
        }
        let name = p.field.name.as_str();
        let Some(private) = self.private(name) else {
            return self.refuse(p.span, "expression");
        };
        let this = self.instance_this(&p.object);
        let attr = &private.attr;
        match private.kind {
            PrivateKind::Method | PrivateKind::StaticMethod => {
                let construct = method_as_value(&format!("#{name}"));
                self.refuse(p.span, construct)
            }
            PrivateKind::Field if this => Py::atom(format!("self.{attr}")),
            PrivateKind::Accessor if this && private.brand.is_none() => {
                Py::atom(format!("self.{attr}"))
            }
            PrivateKind::Accessor => {
                let object = if this {
                    "self".to_string()
                } else {
                    self.expr(&p.object).code
                };
                Py::atom(format!(
                    "_js_private_accessor(getattr, {object}, {}, {}, {})",
                    private.class_py,
                    py_str(attr),
                    private.brand_arg()
                ))
            }
            PrivateKind::Field | PrivateKind::StaticField => {
                let object = self.expr(&p.object);
                Py::atom(format!(
                    "_js_private_get({}, {})",
                    object.code,
                    py_str(attr)
                ))
            }
        }
    }

    /// J105-SY1 (row 3): the write of `value` to `o.#x` (`object` is `o` lowered, `None` for an
    /// instance's `this`). A statement form when `stmt`; else a value (the value written).
    fn private_write(
        &self,
        private: &Private,
        object: Option<&str>,
        value: &str,
        stmt: bool,
    ) -> String {
        let attr = &private.attr;
        match (private.kind, object) {
            (PrivateKind::Field, None) if stmt && !private.checked => {
                format!("self.{attr} = {value}")
            }
            (PrivateKind::Accessor, None) if stmt && private.brand.is_none() => {
                format!("self.{attr} = {value}")
            }
            (PrivateKind::Accessor, o) => format!(
                "_js_private_accessor(setattr, {}, {}, {}, {}, {value})",
                o.unwrap_or("self"),
                private.class_py,
                py_str(attr),
                private.brand_arg()
            ),
            (_, o) => format!(
                "_js_private_set({}, {}, {value})",
                o.unwrap_or("self"),
                py_str(attr)
            ),
        }
    }

    /// J105-SY1 (row 3): `o.#x = v`, `o.#x op= v`, `o.#x ??= v` (and `||=`, `&&=`) as a
    /// statement. The receiver is evaluated once (held in a temporary unless it is `this` or a
    /// name).
    fn private_assign_stmt(
        &mut self,
        a: &AssignmentExpression<'_>,
        p: &PrivateFieldExpression<'_>,
        indent: usize,
        out: &mut Vec<String>,
    ) {
        let pd = pad(indent);
        let name = p.field.name.as_str();
        let Some(private) = self.private(name) else {
            self.refuse(p.span, "assignment target");
            return;
        };
        if p.optional
            || matches!(
                private.kind,
                PrivateKind::Method | PrivateKind::StaticMethod
            )
        {
            self.refuse(p.span, "assignment target");
            return;
        }
        let object = if self.instance_this(&p.object) {
            None
        } else {
            let o = self.expr(&p.object);
            if a.operator == AssignmentOperator::Assign || is_name(&o.code) {
                Some(o.code)
            } else {
                self.tmp += 1;
                let t = format!("_js_t{}", self.tmp);
                out.push(format!("{pd}{t} = {}", o.code));
                Some(t)
            }
        };
        let read = match (&object, private.kind) {
            (None, PrivateKind::Accessor) if private.brand.is_some() => format!(
                "_js_private_accessor(getattr, self, {}, {}, {})",
                private.class_py,
                py_str(&private.attr),
                private.brand_arg()
            ),
            (None, _) => format!("self.{}", private.attr),
            (Some(o), PrivateKind::Accessor) => format!(
                "_js_private_accessor(getattr, {o}, {}, {}, {})",
                private.class_py,
                py_str(&private.attr),
                private.brand_arg()
            ),
            (Some(o), _) => format!("_js_private_get({o}, {})", py_str(&private.attr)),
        };
        if is_logical(a.operator) {
            let test = match a.operator {
                AssignmentOperator::LogicalNullish => format!("_js_is_nullish({read})"),
                AssignmentOperator::LogicalOr => format!("not _js_truthy({read})"),
                _ => format!("_js_truthy({read})"),
            };
            let right = self.expr(&a.right);
            out.push(format!("{pd}if {test}:"));
            let write = self.private_write(&private, object.as_deref(), &right.code, true);
            out.push(format!("{}{write}", pad(indent + 1)));
            return;
        }
        let value = match compound_op(a.operator) {
            None => self.expr(&a.right),
            op => self.assigned_value(op, Py::atom(read), &a.right),
        };
        let write = self.private_write(&private, object.as_deref(), &value.code, true);
        out.push(format!("{pd}{write}"));
    }

    /// J105-SY1 (row 3): an assignment to `o.#x` used as a value: the value written. A compound
    /// or logical form needs a receiver read twice without effect (`this` or a name).
    fn private_assign_value(
        &mut self,
        a: &AssignmentExpression<'_>,
        p: &PrivateFieldExpression<'_>,
    ) -> Py {
        const REFUSAL: &str = "assignment inside an expression";
        let Some(private) = self.private(p.field.name.as_str()) else {
            return self.refuse(p.span, "assignment target");
        };
        if p.optional
            || matches!(
                private.kind,
                PrivateKind::Method | PrivateKind::StaticMethod
            )
        {
            return self.refuse(p.span, "assignment target");
        }
        let object = if self.instance_this(&p.object) {
            None
        } else {
            Some(self.expr(&p.object).code)
        };
        if a.operator != AssignmentOperator::Assign
            && (object.as_deref().is_some_and(|o| !is_name(o))
                || private.kind == PrivateKind::Accessor)
        {
            return self.refuse(a.span, REFUSAL);
        }
        let read = match &object {
            None => format!("self.{}", private.attr),
            Some(o) => format!("_js_private_get({o}, {})", py_str(&private.attr)),
        };
        let code = if is_logical(a.operator) {
            let right = self.expr(&a.right);
            let write = self.private_write(&private, object.as_deref(), &right.code, false);
            match a.operator {
                AssignmentOperator::LogicalNullish => {
                    format!("({read} if not _js_is_nullish({read}) else {write})")
                }
                AssignmentOperator::LogicalOr => {
                    format!("({read} if _js_truthy({read}) else {write})")
                }
                _ => format!("({write} if _js_truthy({read}) else {read})"),
            }
        } else {
            let value = match compound_op(a.operator) {
                None => self.expr(&a.right),
                Some(op) => {
                    let right = self.expr(&a.right);
                    combine(op, Py::atom(read), right)
                }
            };
            self.private_write(&private, object.as_deref(), &value.code, false)
        };
        Py {
            code,
            prec: ATOM,
            pure: false,
            ..Py::default()
        }
    }

    /// J105-SY1 (row 3): `o.#x++` / `--o.#x` ...: a statement (`stmt`) writes ToNumeric plus or
    /// minus one back; a value answers the old value (postfix) or the new one (prefix), the
    /// receiver evaluated once (`_js_private_update`).
    fn private_update(&mut self, u: &UpdateExpression<'_>, stmt: bool) -> Option<Py> {
        let SimpleAssignmentTarget::PrivateFieldExpression(p) = &u.argument else {
            return None;
        };
        let Some(private) = self.private(p.field.name.as_str()) else {
            return Some(self.refuse(p.span, "assignment target"));
        };
        if p.optional || !matches!(private.kind, PrivateKind::Field | PrivateKind::StaticField) {
            return Some(self.refuse(p.span, "assignment target"));
        }
        let plus = u.operator == UpdateOperator::Increment;
        let attr = &private.attr;
        if stmt && self.instance_this(&p.object) && !private.derived {
            let helper = if plus { "_js_inc" } else { "_js_dec" };
            return Some(Py::atom(format!("self.{attr} = {helper}(self.{attr})")));
        }
        let object = if self.instance_this(&p.object) {
            "self".to_string()
        } else {
            self.expr(&p.object).code
        };
        let delta = if plus { "1" } else { "-1" };
        let prefix = if u.prefix { "True" } else { "False" };
        Some(Py {
            code: format!(
                "_js_private_update({object}, {}, {delta}, {prefix})",
                py_str(attr)
            ),
            prec: ATOM,
            is_num: true,
            pure: false,
            ..Py::default()
        })
    }

    /// J105-SY1 (rows 3-4): `#x in o`: whether `o` carries the class's brand for `#x` (a field's
    /// slot, an instance of the class for a method or accessor); Node's TypeError for a
    /// primitive `o`.
    fn private_in(&mut self, p: &PrivateInExpression<'_>) -> Py {
        let name = p.left.name.as_str();
        let Some(private) = self.private(name) else {
            return self.refuse(p.span, "expression");
        };
        let object = self.expr(&p.right);
        let class = match private.kind {
            PrivateKind::Method | PrivateKind::Accessor => private.class_py.clone(),
            _ => "None".to_string(),
        };
        Py {
            is_bool: true,
            ..Py::atom(format!(
                "_js_private_in({}, {}, {class}, {})",
                object.code,
                py_str(&private.attr),
                private.brand_arg()
            ))
        }
    }

    /// J105-SY1 (rows 3-4): `o.#m(...)`: a private method called directly (no dispatch: `this`'s
    /// is the method itself; any other receiver's brand is checked); a private field or accessor
    /// holding a function is read, then called (Node's `o[#f] is not a function` otherwise).
    fn private_call(&mut self, c: &CallExpression<'_>, p: &PrivateFieldExpression<'_>) -> Py {
        let generator_ok = std::mem::take(&mut self.generator_call_ok);
        let as_statement = std::mem::take(&mut self.statement_call);
        if c.optional || p.optional {
            return self.refuse(c.span, "optional chaining");
        }
        let name = p.field.name.as_str();
        let Some(private) = self.private(name) else {
            return self.refuse(c.span, "call of a computed callee");
        };
        // J105-SYX (B2): a private generator method's object, as a public one's (J89-4a).
        if private.generator && !generator_ok && !as_statement {
            return self.refuse(
                c.span,
                "generator function called anywhere but as a for-of's iterable or an array spread",
            );
        }
        let attr = private.attr.clone();
        let this = self.instance_this(&p.object);
        let callee = match private.kind {
            PrivateKind::Method if this && private.brand.is_none() => format!("self.{attr}"),
            PrivateKind::Method => {
                let object = if this {
                    "self".to_string()
                } else {
                    self.expr(&p.object).code
                };
                format!(
                    "_js_private_method({object}, {}, {}, {})",
                    private.class_py,
                    py_str(&attr),
                    private.brand_arg()
                )
            }
            PrivateKind::StaticMethod => {
                let object = self.expr(&p.object);
                if object.code == private.class_py {
                    format!("{}.{attr}", private.class_py)
                } else {
                    format!(
                        "_js_private_static_method({}, {}, {})",
                        object.code,
                        private.class_py,
                        py_str(&attr)
                    )
                }
            }
            _ => {
                let text = format!("{}[#{name}]", self.text(strip(&p.object).span()));
                let value = self.private_read(p);
                self.spread_call = true;
                let Some(args) = self.args(&c.arguments, None, false) else {
                    return Py::atom("None");
                };
                let mut all = vec![value.code, py_str(&text)];
                all.extend(args);
                return Py::atom(format!("_js_call_value({})", all.join(", ")));
            }
        };
        self.spread_call = true;
        let Some(args) = self.args(&c.arguments, None, false) else {
            return Py::atom("None");
        };
        Py::atom(format!("{callee}({})", args.join(", ")))
    }

    /// J105-SY1 (row 2): the class (its Python name and static fields) a member read names:
    /// `this` in a static initializer, or a class this module declares with static fields.
    fn static_receiver(&self, object: &Expression<'_>) -> Option<(String, BTreeSet<String>)> {
        match strip(object) {
            Expression::ThisExpression(_) => self.static_this.clone(),
            // J105-SYX (B4, M1): any class the module knows (its static fields known or not):
            // what is no known static field reads through `_js_get`, which answers a static
            // accessor, refuses a static method as a value and answers `undefined` for a name
            // only instances have.
            Expression::Identifier(id) if !self.is_scoped(id.name.as_str()) => {
                let py = self.classes.get(id.name.as_str())?;
                let known = self
                    .class_statics
                    .get(id.name.as_str())
                    .cloned()
                    .unwrap_or_default();
                Some((py.clone(), known))
            }
            _ => None,
        }
    }

    fn this_member(&mut self, name: &str, span: Span) -> Py {
        let declared = self
            .class_ctx
            .as_ref()
            .map(|class| class.members.contains(name));
        match declared {
            None => self.refuse(span, "this outside a class"),
            // J105-SY2: `this.constructor` of a class instance: the class that built it (what its
            // prototype's `constructor` answers; a class may not declare a field of that name).
            Some(false)
                if name == "constructor"
                    && self
                        .class_ctx
                        .as_ref()
                        .is_some_and(|class| !class.constructor_assigned) =>
            {
                Py::atom("type(self)")
            }
            Some(false)
                if bag_name_ok(name, false)
                    && self.class_ctx.as_ref().is_some_and(|class| class.open_base) =>
            {
                Py::atom(format!("_js_get(self, {})", py_str(name)))
            }
            Some(false) => {
                let construct = format!("this.{name} for a member the class does not declare");
                self.refuse(span, construct)
            }
            Some(true) => Py::atom(format!("self.{name}")),
        }
    }

    /// The Python class an `instanceof` right-hand side names, if it is a compiled class or one of
    /// the built-in Errors.
    fn class_ref(&mut self, e: &Expression<'_>) -> Option<String> {
        let Expression::Identifier(id) = strip(e) else {
            return None;
        };
        let name = id.name.as_str();
        // J105-FM4: `const E = TypeError`: the builtin Error class it is bound to.
        let alias = self.builtin_alias(name);
        if alias.is_none() && self.scopes.iter().any(|s| s.contains(name)) {
            return None;
        }
        if let Some(py) = self.classes.get(name).filter(|_| alias.is_none()) {
            return Some(py.clone());
        }
        let name = alias.as_deref().unwrap_or(name);
        match name {
            "Error" if !self.is_local(name) => Some("_JsError".to_string()),
            "TypeError" if !self.is_local(name) => Some("_JsTypeError".to_string()),
            "RangeError" if !self.is_local(name) => Some("_JsRangeError".to_string()),
            // DR-T4: the SyntaxError `new RegExp` throws (`_JsRegExpSyntaxError` is a subclass).
            "SyntaxError" if !self.is_local(name) => Some("_JsSyntaxError".to_string()),
            // DR-T12F1: `x instanceof RegExp`; every RegExp the subset makes is a `_JsRegExp`.
            "RegExp" if !self.is_local(name) => Some("_JsRegExp".to_string()),
            // J105-FM4 (driver note): the other three builtin Errors (VR2's rows make them).
            "EvalError" if !self.is_local(name) => Some("_JsEvalError".to_string()),
            "ReferenceError" if !self.is_local(name) => Some("_JsReferenceError".to_string()),
            "URIError" if !self.is_local(name) => Some("_JsUriError".to_string()),
            // J105-FM4 (driver note 3): `AggregateError` (its rows make one).
            "AggregateError" if !self.is_local(name) => Some("_JsAggregateError".to_string()),
            _ => None,
        }
    }

    /// `throw new X(...)` with X a class or a built-in Error: raised as itself.
    fn is_error_construction(&mut self, e: &Expression<'_>) -> bool {
        match strip(e) {
            Expression::NewExpression(n) => {
                let class = self.class_ref(&n.callee);
                class.is_some()
            }
            _ => false,
        }
    }

    // ---------------------------------------------------------------- J86: closures

    /// J88-2: an arrow used as a value: a loose nested `def` emitted before the statement.
    fn hoisted_arrow(&mut self, a: &ArrowFunctionExpression<'_>) -> Py {
        // J103-UM2: an async arrow is a value only where `callback` takes it.
        // J103-UM3: or where a registration adapter takes a host callback.
        if a.r#async && self.callback_slots.contains(&a.span) {
            return self.host_callback(a);
        }
        if a.r#async && self.wrong_slots.contains(&a.span) {
            return self.refuse(a.span, HOST_CALLBACK_SLOT_REFUSAL);
        }
        // J105-AS2: in package mode an async arrow is a function value (`nested_def_closure`).
        if a.r#async && !(self.ctx.promise_model && !self.in_kept()) {
            let construct = if self.in_kept() {
                KEPT_ASYNC_ARROW_REFUSAL.to_string()
            } else {
                self.keep_hint(ASYNC_ARROW_REFUSAL)
            };
            return self.refuse(a.span, construct);
        }
        // ADLC B3 (#27): a module-level initializer's arrow is a module-level `def` emitted before
        // the binding (`module_init`).
        if self.in_callback > self.chain_lambdas || (self.scopes.is_empty() && !self.module_init) {
            return self.refuse(a.span, "arrow function outside a callback argument");
        }
        let name = format!("_js_fn{}", self.tmp);
        self.tmp += 1;
        let mut lines = Vec::new();
        let indent = self.cur_indent;
        let returns = self.nested_def_with(&name, a, indent, &mut lines, true);
        self.pre.extend(lines);
        // J103-U3: what its calls return, for the `.map` it is the callback of.
        Py {
            returns: returns.map(Box::new),
            ..Py::atom(name)
        }
    }

    /// J105-FM2 (FM1 spec 8.1): a nested function declaration (`nested_fn_ok`) as the `def` of its
    /// own name, a local of the enclosing function, as a loose arrow value's is.
    fn nested_fn_decl(&mut self, f: &Function<'_>, indent: usize, out: &mut Vec<String>) {
        let (Some(id), Some(body)) = (&f.id, f.body.as_ref()) else {
            return;
        };
        let py = self.local_py(id.name.as_str());
        let closure = Closure {
            span: f.span,
            is_async: false,
            params: &f.params,
            body: ClosureBody::Block(body),
        };
        self.fn_sources.push(crate::fnsrc::FnRecord {
            leaf: py.clone(),
            span: f.span,
            kind: crate::fnsrc::FnKind::Function,
            module_level: false,
            length: Some(js_length(&f.params)),
        });
        let saved_pre = std::mem::take(&mut self.pre);
        let saved_indent = std::mem::replace(&mut self.cur_indent, indent);
        let mut lines = Vec::new();
        self.next_arguments = Some(own_arguments(&self.code_text(f.span)));
        self.next_this_fn = true;
        // J105-AS1: a package-mode async declaration answers a promise (`pm_async_wrap`).
        self.next_pm_async = f.r#async;
        self.next_pm_agen = f.r#async && f.generator && self.ctx.promise_model;
        self.next_ctor = Some(id.name.to_string());
        self.nested_def_closure(&py, &closure, indent, &mut lines, true);
        self.cur_indent = saved_indent;
        let pre = std::mem::replace(&mut self.pre, saved_pre);
        out.extend(pre);
        out.extend(lines);
        self.bind(id.name.as_str(), Fact::default());
    }

    /// J105-FM2: the `def` a named function expression's own name reads, where `name` is that
    /// name and no binding inside the function shadows it.
    fn self_name(&self, name: &str) -> Option<String> {
        let (_, py, own) = self.self_names.iter().rev().find(|(n, _, _)| n == name)?;
        let inner = self.scopes.iter().rposition(|s| s.contains(name));
        inner.is_none_or(|at| at < *own).then(|| py.clone())
    }

    /// J105-FM2 (FM1 spec sections 1, 8): a function expression that reads no `this`, `super`,
    /// `arguments` or `new.target` is, as a value, the nested `def` an arrow used as a value is
    /// (`hoisted_arrow`): every parameter defaults to `undefined` and extra arguments are taken by
    /// `*_js_extra`. A named one's name is bound inside it to the function itself (`self_name`).
    /// One that reads `this` is FM3's, an async or generator one stays refused.
    fn function_value(&mut self, f: &Function<'_>) -> Py {
        let Some(body) = f.body.as_ref() else {
            return self.refuse(f.span, "function expression");
        };
        // J105-FM3: a TypeScript `this` parameter is a type only.
        // J105-ASX: in package mode an `async function` or `async function*` expression is an
        // async function value (`pm_async_wrap`) or an async generator function value.
        if (f.r#async && !self.ctx.promise_model) || (f.generator && !f.r#async) {
            return self.refuse(f.span, "function expression");
        }
        let text = self.code_text(f.span);
        // J105-FM3: one that reads `this` takes it (`_js_this`); `super`, and `arguments` it does
        // not own (or beside `this`), stay refused.
        if word_count(&text, "super") > 0
            || word_count(&text, "arguments") > 0 && !arguments_attributed(&text)
        {
            return self.refuse(f.span, "function expression");
        }
        if self.in_callback > self.chain_lambdas || (self.scopes.is_empty() && !self.module_init) {
            return self.refuse(f.span, "function expression");
        }
        let name = format!("_js_fn{}", self.tmp);
        self.tmp += 1;
        // A `def` made again on each iteration is rebound each time: its own name read inside it
        // at call time would read a later iteration's function.
        if let Some(id) = &f.id
            && self.breaks.contains(&BreakTarget::Loop)
            && word_count(&text, id.name.as_str()) > 1
        {
            self.refuse_loop_def(f.span, "it reads its own name");
            return Py::atom(name);
        }
        let closure = Closure {
            span: f.span,
            is_async: false,
            params: &f.params,
            body: ClosureBody::Block(body),
        };
        self.fn_sources.push(crate::fnsrc::FnRecord {
            leaf: name.clone(),
            span: f.span,
            kind: crate::fnsrc::FnKind::Function,
            // J105-FM2b: a module initializer's function value is a module-level `def`.
            module_level: self.scopes.is_empty(),
            length: Some(js_length(&f.params)),
        });
        let named = f.id.is_some();
        if let Some(id) = &f.id {
            self.self_names
                .push((id.name.to_string(), name.clone(), self.scopes.len()));
        }
        let mut lines = Vec::new();
        let indent = self.cur_indent;
        self.next_arguments = Some(own_arguments(&text));
        self.next_this_fn = true;
        self.next_pm_async = f.r#async;
        self.next_pm_agen = f.r#async && f.generator;
        self.next_ctor = Some(
            f.id.as_ref()
                .map(|id| id.name.to_string())
                .unwrap_or_default(),
        );
        let returns = self.nested_def_closure(&name, &closure, indent, &mut lines, true);
        if named {
            self.self_names.pop();
        }
        self.pre.extend(lines);
        Py {
            returns: returns.map(Box::new),
            ..Py::atom(name)
        }
    }

    /// ADLC B3 (#27), R2.7: an object-literal method shorthand (checked by `object`) as the nested
    /// `def` an arrow used as a value is.
    fn hoisted_method(&mut self, f: &Function<'_>) -> Py {
        if self.in_callback > 0 || (self.scopes.is_empty() && !self.module_init) {
            return self.refuse(
                f.span,
                "object method inside a callback or outside a function",
            );
        }
        let body = f.body.as_ref().expect("checked by `object`");
        let closure = Closure {
            span: f.span,
            is_async: false,
            params: &f.params,
            body: ClosureBody::Block(body),
        };
        let name = format!("_js_fn{}", self.tmp);
        self.tmp += 1;
        // J105-FM2b: its face (`name` from its key, `length`) for the sidecar.
        self.fn_sources.push(crate::fnsrc::FnRecord {
            leaf: name.clone(),
            span: f.span,
            kind: crate::fnsrc::FnKind::Function,
            module_level: self.scopes.is_empty(),
            length: Some(js_length(&f.params)),
        });
        let mut lines = Vec::new();
        let indent = self.cur_indent;
        self.next_arguments = Some(false);
        self.next_this_fn = true;
        // J105-AS2: a package-mode async method answers a promise (`pm_async_wrap`).
        self.next_pm_async = f.r#async;
        // J105-ASX: an `async *m()` answers its async generator object.
        self.next_pm_agen = f.r#async && f.generator && self.ctx.promise_model;
        let returns = self.nested_def_closure(&name, &closure, indent, &mut lines, true);
        self.pre.extend(lines);
        Py {
            returns: returns.map(Box::new),
            ..Py::atom(name)
        }
    }

    /// `const f = (...) => ...` inside a function: a nested `def`, which closes over the enclosing
    /// function's locals as the arrow does; one it assigns is declared `nonlocal`. Refused inside
    /// a loop, where JS gives each iteration its own binding and Python would share one.
    fn nested_def(
        &mut self,
        name: &str,
        a: &ArrowFunctionExpression<'_>,
        indent: usize,
        out: &mut Vec<String>,
    ) {
        self.nested_def_with(name, a, indent, out, false);
    }

    /// `loose` (J88-2, an arrow used as a value): every parameter defaults to `undefined`.
    /// All arrows swallow extra arguments, including those bound to a local `const`.
    fn nested_def_with(
        &mut self,
        name: &str,
        a: &ArrowFunctionExpression<'_>,
        indent: usize,
        out: &mut Vec<String>,
        loose: bool,
    ) -> Option<Fact> {
        let body = match &a.body {
            ArrowFunctionBody::FunctionBody(body) => ClosureBody::Block(body),
            other => ClosureBody::Expr(
                other
                    .as_expression()
                    .expect("an arrow body is a block or an expression"),
            ),
        };
        let closure = Closure {
            span: a.span,
            is_async: a.r#async,
            params: &a.params,
            body,
        };
        self.fn_sources.push(crate::fnsrc::FnRecord {
            leaf: name.to_string(),
            span: a.span,
            kind: crate::fnsrc::FnKind::Arrow,
            // J105-FM2b: a module initializer's arrow value is a module-level `def`.
            module_level: self.scopes.is_empty(),
            length: Some(js_length(&a.params)),
        });
        self.nested_def_closure(name, &closure, indent, out, loose)
    }

    /// ADLC B3 (#27), R2.7: the shared body of `nested_def_with` (an arrow) and an object-literal
    /// method shorthand, which lowers as the arrow `name: (params) => { body }` would.
    fn nested_def_closure(
        &mut self,
        name: &str,
        a: &Closure<'_, '_>,
        indent: usize,
        out: &mut Vec<String>,
        loose: bool,
    ) -> Option<Fact> {
        // J103-UM2: an async arrow is an `async def` only in a kept function.
        // J103-UM3: or as a host callback, or held in a const for one.
        let host = std::mem::take(&mut self.host_async);
        let sync = std::mem::take(&mut self.sync_slot);
        let own_args = self.next_arguments.take();
        let this_fn = std::mem::take(&mut self.next_this_fn);
        let pm = std::mem::take(&mut self.next_pm_async);
        let agen = std::mem::take(&mut self.next_pm_agen);
        let pm_handler = std::mem::take(&mut self.next_pm_handler);
        let ctor = self.next_ctor.take();
        let saved_arguments = self.arguments_fn;
        let saved_argval = self.arguments_value;
        if let Some(own) = own_args {
            self.arguments_fn = own;
            self.arguments_value = false;
        }
        // J105-AS2: in package mode an async arrow is an async function value: a generator body
        // behind the function answering its promise, as a nested async declaration is.
        let pm_arrow = a.is_async && self.ctx.promise_model && !self.in_kept() && !host;
        let pm = pm || pm_arrow;
        let is_async = a.is_async && !pm_arrow;
        if is_async && !self.in_kept() && !host {
            self.arguments_fn = saved_arguments;
            let construct = self.keep_hint(ASYNC_ARROW_REFUSAL);
            self.refuse(a.span, construct);
            return None;
        }
        // J105-SC1: or in the head of a `for (let ...;;)` (its init, test or update), where a
        // function reading the head's binding is refused (`loop_binds`).
        let in_loop = self.breaks.contains(&BreakTarget::Loop)
            || self
                .loops
                .iter()
                .any(|l| l.decls.values().flatten().any(|d| d.head));
        let mut names = self.params(a.params);
        // J105-FM4 (driver note 3, MOR f14): every arrow, as a module-level one (`default_all`);
        // `loose` (J88-2) arrows had it already.
        let _ = loose;
        default_all(&mut names);
        // J105-G1X (G1R B2): a non-arrow function's own mapped arguments; an arrow reads its
        // enclosing function's.
        let saved_mapped = self.arguments_mapped.clone();
        if let Some(own) = own_args {
            let body = match &a.body {
                ClosureBody::Block(body) => Some(*body),
                ClosureBody::Expr(_) => None,
            };
            self.arguments_mapped = if own {
                self.mapped_params(a.span, a.params, body, &names)
            } else {
                None
            };
        }
        let mut locals = self.param_locals(a.params, &names);
        if let ClosureBody::Block(body) = &a.body {
            let mut stack = vec![locals.clone()];
            // J105-SCX (SCR B1): what the enclosing functions bind here, a parameter of this
            // function excepted (it hides the enclosing binding over the whole function).
            // A block-only binding out of reach where the function is made is none of them
            // (`scope_of`): the function cannot name it.
            let mut outer: HashSet<String> = self
                .scopes
                .iter()
                .flatten()
                .filter(|n| self.scope_of(n, a.span.start).is_some())
                .cloned()
                .collect();
            outer.extend(self.renames.iter().map(|(n, _)| n.clone()));
            outer.extend(self.catch_params.iter().map(|(n, _)| n.clone()));
            for local in &locals {
                outer.remove(local);
            }
            let saved = (
                std::mem::replace(&mut self.collect_outer, outer),
                self.collect_fn.replace(a.span),
            );
            self.collect_block(&body.statements, &mut stack, &mut locals);
            (self.collect_outer, self.collect_fn) = saved;
        }
        self.push_scope(locals, a.span.start);
        let saved_this = this_fn.then(|| self.enter_this_fn());
        self.def_frames.push(DefFrame {
            scope: self.scopes.len() - 1,
            catches: self.catch_params.len(),
            reads: BTreeSet::new(),
            assigns: BTreeSet::new(),
            catch_read: false,
            start: a.span.start,
            binds: BTreeSet::new(),
        });
        // ADLC B3 (#27), R2.9: its own loops are its own.
        let saved_loops = std::mem::take(&mut self.loops);
        self.rets.push(None);
        self.ret_facts.push((self.rets.len(), None));
        let saved_pm = std::mem::replace(
            &mut self.pm_async,
            pm.then_some((self.rets.len(), self.lambda_caps.len())),
        );
        let saved_pm_yields = std::mem::replace(&mut self.pm_yields, 0);
        let saved_agen = std::mem::replace(&mut self.pm_agen, agen.then_some(self.rets.len()));
        if pm {
            self.pm_used = true;
        }
        let saved_pm_throw = std::mem::replace(
            &mut self.pm_throw_depth,
            pm_handler.then_some(self.rets.len()),
        );
        // J103-UM2: an async arrow's body is a kept body that runs work at once, with its own
        // promise locals.
        let saved_async = (self.async_fn, self.async_concurrent);
        let saved_unconsumed = std::mem::take(&mut self.unconsumed);
        if is_async {
            self.async_fn = Some((AsyncMode::Kept, self.rets.len(), self.lambda_caps.len(), 0));
            self.async_concurrent = true;
        }
        self.bind_params(a.params, &[]);
        self.defs.push((self.scopes.len() - 1, BTreeSet::new()));
        self.def_globals.push(BTreeSet::new());
        let saved_breaks = std::mem::take(&mut self.breaks);
        let saved_generator = std::mem::replace(&mut self.in_generator, false);
        let mut body_out = Vec::new();
        self.rest_param_line(a.params, indent + 1, &mut body_out);
        self.param_defaults(a.params, &names, indent + 1, &mut body_out);
        self.hoist_params(a.params, indent + 1, &mut body_out);
        match &a.body {
            ClosureBody::Block(body) => {
                self.block(&body.statements, indent + 1, &mut body_out);
                if !ends_in_exit(&body.statements) {
                    body_out.push(format!("{}return _JS_UNDEFINED", pad(indent + 1)));
                    self.observe_return(Fact {
                        is_undef: true,
                        ..Fact::default()
                    });
                }
            }
            ClosureBody::Expr(expr) => {
                // A `def` the expression needs (a callback with a pattern parameter, an arrow
                // value) is written inside this one, where the names it reads are bound.
                let mark = self.pre.len();
                let own = self.own_typed_ret();
                self.exit_wrap = true;
                self.exit_typed = own;
                let value = self.expr(expr);
                let value = self.ret_out(expr, value, own);
                body_out.extend(self.take_pre(mark, indent + 1));
                self.observe_return(value.fact());
                body_out.push(format!("{}return {}", pad(indent + 1), value.code));
            }
        }
        if is_async {
            self.unobserved_at_end();
        }
        let pm_yields = std::mem::replace(&mut self.pm_yields, saved_pm_yields);
        self.pm_async = saved_pm;
        self.pm_agen = saved_agen;
        self.pm_throw_depth = saved_pm_throw;
        if agen && pm_yields == 0 {
            body_out.push(format!(
                "{}yield  # an async function* is a generator",
                pad(indent + 1)
            ));
        }
        self.unconsumed = saved_unconsumed;
        (self.async_fn, self.async_concurrent) = saved_async;
        // J103-U3: the meet of its returns (a body that only throws returns nothing: no fact).
        let (_, returns) = self.ret_facts.pop().expect("pushed above");
        self.breaks = saved_breaks;
        self.in_generator = saved_generator;
        let (_, nonlocals) = self.defs.pop().expect("pushed above");
        let globals = self.def_globals.pop().expect("pushed with defs");
        self.new_target_read = false;
        let reads_this = saved_this.is_some_and(|saved| self.leave_this_fn(saved));
        let reads_nt = std::mem::take(&mut self.new_target_read);
        self.rets.pop();
        self.pop_scope();
        self.loops = saved_loops;
        let frame = self.def_frames.pop().expect("pushed above");
        // J105-FM2 (FM1 spec 8.2): a callback a builtin method runs before it returns and does
        // not keep (`sync_slot`) runs inside the iteration that made it, where the iteration's
        // binding and the function's one Python local hold the same value: one that reads or
        // assigns what a kept closure could not (`loop_def_hazard`) closes over the local itself.
        let mut binds = if in_loop && !(sync && self.loop_def_hazard(a.span, &frame)) {
            self.loop_binds(a.span, &frame)
        } else {
            Vec::new()
        };
        // J105-CP1: the block `const`s it binds (`check_block_capture`), once each.
        for py in &frame.binds {
            let bind = format!("{py}={py}");
            if !binds.contains(&bind) {
                binds.push(bind);
            }
        }
        let params = join_params(&names);
        let takes_args = own_args == Some(true);
        self.arguments_fn = saved_arguments;
        self.arguments_mapped = saved_mapped;
        // J105-PM2: a non-arrow function's own arguments object; an arrow's read is its
        // enclosing function's (the flag goes on up).
        let argobj =
            own_args.is_some() && std::mem::replace(&mut self.arguments_value, saved_argval);
        // Use the reserved prefix so a source parameter named `_` cannot collide. ADLC B3 (#27),
        // R2.14: a rest parameter (`*name`) is the catch-all itself; the loop bindings follow it
        // as keyword-only parameters, as they follow `*_js_extra`.
        // J105-FM2b: a function that reads `arguments` takes them all as `*_js_args`, and binds
        // its parameters from the tuple first (`arguments_unpack`).
        let mut signature = if takes_args {
            let mut lines = arguments_unpack(&names, indent + 1);
            if argobj {
                lines.push(format!(
                    "{}_js_argobj = _js_ob_arguments(_js_args)",
                    pad(indent + 1)
                ));
            }
            body_out.splice(0..0, lines);
            "*_js_args".to_string()
        } else if names.iter().any(|(_, py)| py.starts_with('*')) {
            params
        } else if params.is_empty() {
            "*_js_extra".to_string()
        } else {
            format!("{params}, *_js_extra")
        };
        // ADLC B3 (#27), R2.9: after `*_js_extra`, keyword-only, so no argument reaches them.
        for bind in &binds {
            signature.push_str(", ");
            signature.push_str(bind);
        }
        // J105-FM3 (FM1 spec 2.1): a function that reads its own `this` takes it keyword-only.
        if reads_this {
            signature.push_str(", _js_this=_JS_UNDEFINED");
        }
        // J105-PMX (PMR B1): and `new.target`, keyword-only too.
        if reads_nt {
            signature.push_str(", _js_new_target=_JS_UNDEFINED");
        }
        let def = if is_async { "async def" } else { "def" };
        let def_at = out.len();
        out.push(format!("{}{def} {name}({signature}):", pad(indent)));
        if !nonlocals.is_empty() {
            // J105-SCX (SCR M2): a per-iteration cell is bound (`loop_binds`), never `nonlocal`.
            let names: Vec<String> = nonlocals
                .iter()
                .map(|n| self.local_py(n))
                .filter(|py| !py.ends_with("[0]"))
                .collect();
            if !names.is_empty() {
                out.push(format!("{}nonlocal {}", pad(indent + 1), names.join(", ")));
            }
        }
        if !globals.is_empty() {
            let names: Vec<String> = globals.iter().map(|n| self.globals[n].clone()).collect();
            out.push(format!("{}global {}", pad(indent + 1), names.join(", ")));
        }
        out.extend(body_out);
        if pm {
            self.pm_check_lambdas(&out[def_at..], a.span);
            let wrapper = if agen {
                pm_agen_wrap(&mut out[def_at], name, false)
            } else {
                pm_async_wrap(&mut out[def_at], name, pm_yields > 0, false)
            };
            out.extend(wrapper.into_iter().skip(1));
        }
        if reads_this {
            out.push(format!("{}_js_this_fn({name})", pad(indent)));
        }
        if reads_nt {
            out.push(format!("{}_js_ob_new_target_fn({name})", pad(indent)));
        }
        // J105-PM1 (object model 6.1): a function declaration or expression `new` may construct.
        if let Some(js) = ctor
            && !a.is_async
            && (reads_this
                || reads_nt
                || !js.is_empty()
                    && named_ctor(&self.code_text(Span::new(0, self.src.len() as u32)), &js))
        {
            out.push(format!("{}_js_ob_ctor_fn({name})", pad(indent)));
        }
        if pm {
            // Its call answers a promise, of which nothing is proven.
            return Some(Fact::default());
        }
        returns.filter(|f| !f.top)
    }

    /// ADLC B3 (#27), R2.9: a function defined inside a loop is refused with its reason.
    fn refuse_loop_def(&mut self, span: Span, why: &str) {
        let construct = format!("function defined inside a loop: {why}");
        self.refuse(span, construct);
    }

    /// ADLC B3 (#27), R2.9: the keyword-only defaults (`id=id`) a function defined inside a loop
    /// binds, one per loop-scoped binding it reads. A Python `def` closes over a variable, shared
    /// by every iteration; JS closes over the iteration's own binding, which a `const` (or a `let`
    /// nothing assigns) holds unchanged from its declaration to the end of the iteration, so the
    /// value at `def` time is the value the closure reads. What cannot be that is refused.
    fn loop_binds(&mut self, span: Span, frame: &DefFrame) -> Vec<String> {
        let mut binds = Vec::new();
        // J105-SCX (SCR M2, e17): a catch binding is never assigned (that is refused), so the
        // value it holds when the function is made is the one the function reads: bound.
        if frame.catch_read {
            let caught: Vec<String> = self.catch_params
                [..frame.catches.min(self.catch_params.len())]
                .iter()
                .map(|(_, py)| py.clone())
                .collect();
            // J105-SCX (SCR m4): one the catch block assigns may change after the function is
            // made (a round found it written, `Assume::catch_writes`).
            if caught
                .iter()
                .any(|py| self.assume.catch_writes.contains(py))
            {
                self.refuse_loop_def(span, "it reads a catch binding the catch block assigns");
            }
            for py in caught {
                let bind = format!("{py}={py}");
                if !binds.contains(&bind) {
                    binds.push(bind);
                }
            }
        }
        // ADLC B3 (#27) X6: a binding the function only writes is as shared as one it reads.
        for name in frame.reads.union(&frame.assigns) {
            // J105-MA2 (CPR F1): the declaration the function's reads reach (they all reach the
            // same one: the function starts inside every block that holds it).
            let Some(decl) = self
                .loops
                .iter()
                .find_map(|l| {
                    l.decls
                        .get(name.as_str())
                        .and_then(|d| LoopDecl::resolve(d, span.start))
                })
                .cloned()
            else {
                continue;
            };
            // J105-SCX (SCR M2): a declaration with a per-iteration cell: the function binds it.
            // Only made after the declaration is complete (a function in a `for` head, or made
            // before the declaration, keeps its refusal below).
            let py = self.local_base(name);
            if self.cell_py.contains(&py) && decl.end <= span.start {
                binds.push(format!("{py}={py}"));
                continue;
            }
            if frame.assigns.contains(name) {
                self.ask_cell(name, decl.end);
                self.refuse_loop_def(span, &format!("it assigns `{name}`, declared in the loop"));
            } else if decl.head {
                // J105-SC1: JS gives each iteration its own copy of the head binding, made before
                // the update runs: a function defined in the body reads that copy, which holds the
                // value it has when the function is made unless the body assigns it afterwards
                // (checked when the loop is done). One defined in the head stays refused.
                let in_body = self.loops.iter().position(|l| {
                    l.body.is_some_and(|(s, e)| {
                        s <= span.start
                            && span.start < e
                            && l.span.0 < decl.end
                            && decl.end <= l.span.1
                    }) && l.decls.get(name.as_str()).is_some_and(|d| {
                        d.iter()
                            .any(|d| d.end == decl.end && d.head && d.depth == 1)
                    })
                });
                match in_body {
                    Some(at) => {
                        let inner: Vec<(u32, u32)> =
                            self.loops[at + 1..].iter().map(|l| l.span).collect();
                        self.loops[at]
                            .head_captures
                            .push((name.clone(), decl.end, span, inner));
                        let py = self.local_py(name);
                        binds.push(format!("{py}={py}"));
                        continue;
                    }
                    None => {
                        let why = format!("it reads `{name}`, a binding of a `for (;;)` head");
                        self.refuse_loop_def(span, &why);
                    }
                }
            } else if decl.end > span.start {
                let why = format!("it reads `{name}` before its declaration is complete");
                self.refuse_loop_def(span, &why);
            }
            for l in &mut self.loops {
                if l.decls
                    .get(name.as_str())
                    .is_some_and(|d| d.iter().any(|d| d.end == decl.end))
                {
                    l.captures.push((name.clone(), decl.end, span));
                }
            }
            let py = self.local_py(name);
            binds.push(format!("{py}={py}"));
        }
        binds
    }

    /// J105-FM2: whether `loop_binds` would refuse the function made at `span` (read without
    /// refusing anything).
    fn loop_def_hazard(&self, span: Span, frame: &DefFrame) -> bool {
        if frame.catch_read {
            return true;
        }
        frame.reads.union(&frame.assigns).any(|name| {
            self.loops
                .iter()
                .find_map(|l| {
                    l.decls
                        .get(name.as_str())
                        .and_then(|d| LoopDecl::resolve(d, span.start))
                })
                .is_some_and(|decl| {
                    frame.assigns.contains(name) || decl.head || decl.end > span.start
                })
        })
    }
}

/// A relative import specifier resolved against the importing module's path, `.js` read as the
/// `.ts` it is compiled from (`src/memory/pyyaml.ts`). None for a bare specifier.
/// J90-2: the compiled modules of the call `program` imports a value from (a type-only import
/// binds nothing at run time and is no edge of an import cycle).
/// J103-U5: each name `program` binds to a class, by key (`<module>#<Class>`): its own top-level
/// classes, and the names it imports (value or type) that a compiled module of the call exports
/// as a class or that a class adapter row declares.
pub fn class_keys(
    program: &Program<'_>,
    path: &str,
    modules: &HashMap<String, ModuleExports>,
    packages: &[Package],
    adapters: &AdapterTable,
) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    for stmt in &program.body {
        if let Statement::ImportDeclaration(i) = stmt {
            let (Some(spec), Some(specifiers)) = (i.source.value.as_str(), &i.specifiers) else {
                continue;
            };
            let Some(target) = resolve_module(path, spec, packages, &|m| modules.contains_key(m))
            else {
                continue;
            };
            // J105-DX4 (K2a patch `lower.rs` hunk 2): a facade's class is the class of the module
            // it stands for.
            let target = adapters
                .facade(&target)
                .map_or(target.clone(), str::to_string);
            for specifier in specifiers {
                // ADLC B3 (#27): a default import is the class the module declares under its name.
                let (imported, local) = match specifier {
                    ImportDeclarationSpecifier::ImportSpecifier(s) => {
                        (s.imported.name().to_string(), s.local.name.as_str())
                    }
                    ImportDeclarationSpecifier::ImportDefaultSpecifier(d) => {
                        ("default".to_string(), d.local.name.as_str())
                    }
                    ImportDeclarationSpecifier::ImportNamespaceSpecifier(_) => continue,
                };
                let is_class = match modules.get(&target) {
                    Some(m) => m.names.get(&imported).is_some_and(|(_, c)| *c),
                    None => adapters.import(&target, &imported).is_some_and(|a| {
                        matches!(
                            a.kind,
                            AdapterKind::Class(_) | AdapterKind::ImportedClass(_)
                        )
                    }),
                };
                if is_class {
                    // ADLC B3 (#27): a class is keyed by the module that declares it, through
                    // any chain of re-exports.
                    let (at, name) = origin_of(modules, &target, &imported);
                    let declared = modules
                        .get(&at)
                        .map_or(name.as_str(), |m| m.declared(&name))
                        .to_string();
                    out.insert(local.to_string(), format!("{at}#{declared}"));
                }
            }
            continue;
        }
        let decl = match stmt {
            Statement::ExportDeclaration(e) => Some(&e.declaration),
            _ => stmt.as_declaration(),
        };
        if let Some(Declaration::ClassDeclaration(c)) = decl
            && let Some(id) = &c.id
        {
            out.insert(id.name.to_string(), format!("{path}#{}", id.name));
        }
    }
    out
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
fn note_order(order: &mut Vec<(String, Option<String>)>, module: &str, entry: Option<&str>) {
    if !order
        .iter()
        .any(|(m, e)| m == module && e.as_deref() == entry)
    {
        order.push((module.to_string(), entry.map(str::to_string)));
    }
}

fn module_ref(ctx: &ModuleCtx, target: &ModuleExports) -> String {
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
                if let BindingPattern::BindingIdentifier(id) = &d.id {
                    out.insert(id.name.to_string());
                }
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
                    if let BindingPattern::BindingIdentifier(id) = &d.id {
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
            _ => {}
        }
    }
    out
}

pub fn generator_names(program: &Program<'_>) -> HashSet<String> {
    let mut out = HashSet::new();
    for stmt in &program.body {
        let decl = match stmt {
            Statement::ExportDeclaration(e) => Some(&e.declaration),
            _ => stmt.as_declaration(),
        };
        if let Some(Declaration::FunctionDeclaration(f)) = decl
            && f.generator
            && let Some(id) = &f.id
        {
            out.insert(id.name.to_string());
        }
    }
    out
}

/// J103-UM1: a top-level function declaration of a module, for the `[[async_kept]]` /
/// `[[async_boundary]]` row checks (`lib.rs`, `check_async_rows`).
pub struct TopFunction {
    pub span: Span,
    pub is_async: bool,
    /// `export function`, or named in an `export { ... }` list.
    pub exported: bool,
    /// J103-UM5: exported only through an `export { ... }` list.
    pub listed: bool,
}

/// J103-UM1: the module's top-level function declarations, by source name.
pub fn top_functions(program: &Program<'_>) -> HashMap<String, TopFunction> {
    let mut listed: HashSet<String> = HashSet::new();
    for stmt in &program.body {
        if let Statement::ExportNamedDeclaration(e) = stmt {
            for specifier in &e.specifiers {
                listed.insert(specifier.local.name().to_string());
            }
        }
    }
    let mut out = HashMap::new();
    for stmt in &program.body {
        let (decl, exported) = match stmt {
            Statement::ExportDeclaration(e) => (Some(&e.declaration), true),
            _ => (stmt.as_declaration(), false),
        };
        if let Some(Declaration::FunctionDeclaration(f)) = decl
            && f.body.is_some()
            && let Some(id) = &f.id
        {
            out.insert(
                id.name.to_string(),
                TopFunction {
                    span: f.span,
                    is_async: f.r#async,
                    exported: exported || listed.contains(id.name.as_str()),
                    listed: !exported && listed.contains(id.name.as_str()),
                },
            );
        }
    }
    out
}

/// J103-UM5: the sync `def` that keeps a kept export's public name: `def_line` is the kept body's
/// `async def` line (`<indent>async def <kept>(<params>):`), `public` the name, and the lines
/// answered follow the kept body (two blank lines first; a method's caller skips one). A method
/// (`indent` four spaces) reaches its kept body through `self`.
fn sync_wrapper(def_line: &str, kept: &str, public: &str, indent: &str) -> Vec<String> {
    let open = def_line.find('(').map_or(0, |i| i + 1);
    let close = def_line.rfind("):").unwrap_or(def_line.len());
    let params = &def_line[open..close];
    let method = !indent.is_empty();
    let bare: Vec<&str> = params
        .split(", ")
        .filter(|p| !p.is_empty())
        .map(|p| p.split('=').next().unwrap_or(p))
        .skip(usize::from(method))
        .collect();
    let target = if method {
        format!("self.{kept}")
    } else {
        kept.to_string()
    };
    vec![
        String::new(),
        String::new(),
        format!("{indent}def {public}({params}):"),
        format!(
            "{indent}    return _js_run_sync({target}({}))",
            bare.join(", ")
        ),
    ]
}

/// J103-UM4: a builtin (an array's, a string's, a Map's, ...) declares a method `name`, so a call
/// `x.name(...)` on a receiver the compiler cannot type may be the builtin's.
pub fn is_builtin_method(name: &str) -> bool {
    is_js_method_name(name) || is_method_row(name)
}

/// J103-UM4: a method of a top-level class of a module, for the method rows of `[[async_kept]]` /
/// `[[async_boundary]]` (`lib.rs`, `check_async_rows`).
pub struct TopMethod {
    pub span: Span,
    pub is_async: bool,
    /// A plain instance method (not static, not a getter, setter or constructor).
    pub instance: bool,
    /// Declared `private` (or `protected`): TypeScript lets only the class itself call it.
    pub private: bool,
    /// Its class is `export class`, or named in an `export { ... }` list.
    pub class_exported: bool,
    /// J103-UM5: its class is exported only through an `export { ... }` list.
    pub class_listed: bool,
}

/// J103-UM4: the methods of the module's top-level classes, by `Class.method`.
pub fn top_methods(program: &Program<'_>) -> HashMap<String, TopMethod> {
    let mut listed: HashSet<String> = HashSet::new();
    for stmt in &program.body {
        if let Statement::ExportNamedDeclaration(e) = stmt {
            for specifier in &e.specifiers {
                listed.insert(specifier.local.name().to_string());
            }
        }
    }
    let mut out = HashMap::new();
    for stmt in &program.body {
        let (decl, exported) = match stmt {
            Statement::ExportDeclaration(e) => (Some(&e.declaration), true),
            _ => (stmt.as_declaration(), false),
        };
        let Some(Declaration::ClassDeclaration(c)) = decl else {
            continue;
        };
        let Some(id) = &c.id else { continue };
        let class_exported = exported || listed.contains(id.name.as_str());
        for element in &c.body.body {
            let ClassElement::MethodDefinition(m) = element else {
                continue;
            };
            let Some(name) = property_key_name(&m.key) else {
                continue;
            };
            out.insert(
                format!("{}.{name}", id.name),
                TopMethod {
                    span: m.span,
                    is_async: m.value.r#async,
                    instance: !m.r#static && m.kind == MethodDefinitionKind::Method,
                    private: m
                        .accessibility
                        .is_some_and(|a| a != TSAccessibility::Public),
                    class_exported,
                    class_listed: !exported && class_exported,
                },
            );
        }
    }
    out
}

/// J103-UM4: the fields a top-level class's constructor stores a parameter annotated
/// Promise-callable into, at its top level (`this.<field> = <param>;`): (class, field, the
/// parameter's index). `lib.rs` keeps those of the classes with kept methods (*held* fields).
pub fn held_stores(
    program: &Program<'_>,
    promise_fn: &dyn Fn(&str) -> bool,
) -> Vec<(String, String, usize)> {
    let mut out = Vec::new();
    for stmt in &program.body {
        let decl = match stmt {
            Statement::ExportDeclaration(e) => Some(&e.declaration),
            _ => stmt.as_declaration(),
        };
        let Some(Declaration::ClassDeclaration(c)) = decl else {
            continue;
        };
        let Some(id) = &c.id else { continue };
        for element in &c.body.body {
            let ClassElement::MethodDefinition(m) = element else {
                continue;
            };
            if m.kind != MethodDefinitionKind::Constructor {
                continue;
            }
            let params: Vec<Option<&str>> = m
                .value
                .params
                .items
                .iter()
                .map(|p| match &p.pattern {
                    BindingPattern::BindingIdentifier(b)
                        if p.type_annotation.as_ref().is_some_and(|a| {
                            types::returns_promise(&a.type_annotation, promise_fn)
                        }) =>
                    {
                        Some(b.name.as_str())
                    }
                    _ => None,
                })
                .collect();
            let statements = m.value.body.as_ref().map_or(&[][..], |b| &b.statements);
            for s in statements {
                let Statement::ExpressionStatement(e) = s else {
                    continue;
                };
                let Expression::AssignmentExpression(a) = strip(&e.expression) else {
                    continue;
                };
                let (AssignmentTarget::StaticMemberExpression(target), Expression::Identifier(v)) =
                    (&a.left, strip(&a.right))
                else {
                    continue;
                };
                if a.operator != AssignmentOperator::Assign
                    || !matches!(strip(&target.object), Expression::ThisExpression(_))
                {
                    continue;
                }
                if let Some(at) = params.iter().position(|p| *p == Some(v.name.as_str())) {
                    out.push((id.name.to_string(), target.property.name.to_string(), at));
                }
            }
        }
    }
    out
}

/// J103-C1: the module's top-level `async function`s, by source name (`ModuleExports::asyncs`).
pub fn async_names(program: &Program<'_>) -> HashSet<String> {
    let mut out = HashSet::new();
    for stmt in &program.body {
        let decl = match stmt {
            Statement::ExportDeclaration(e) => Some(&e.declaration),
            _ => stmt.as_declaration(),
        };
        if let Some(Declaration::FunctionDeclaration(f)) = decl
            && f.r#async
            && let Some(id) = &f.id
        {
            out.insert(id.name.to_string());
        }
    }
    out
}

/// J103-C1: member names whose call is an async call, declared by the module's top-level classes
/// (an async method; a field or parameter property typed as a function answering a `Promise`),
/// interfaces and type-literal aliases (a method signature answering a `Promise`; a property
/// signature of such a function type). `promise_fn` names the aliases of such function types.
/// J103-CX: and every object type written at any depth in a module-level declaration's types (an
/// alias, an interface, a class member's, a function's or arrow's parameters and return, a
/// variable's annotation): `types::promise_members`.
pub fn async_members(program: &Program<'_>, promise_fn: &dyn Fn(&str) -> bool) -> HashSet<String> {
    let mut out = BTreeSet::new();
    let walk = |a: Option<&TSTypeAnnotation<'_>>, out: &mut BTreeSet<String>| {
        if let Some(a) = a {
            types::promise_members(&a.type_annotation, promise_fn, out);
        }
    };
    let promise_typed = |a: Option<&TSTypeAnnotation<'_>>| {
        a.is_some_and(|a| types::returns_promise(&a.type_annotation, promise_fn))
    };
    for stmt in &program.body {
        let decl = match stmt {
            Statement::ExportDeclaration(e) => Some(&e.declaration),
            _ => stmt.as_declaration(),
        };
        match decl {
            Some(Declaration::ClassDeclaration(c)) => {
                for element in &c.body.body {
                    match element {
                        ClassElement::MethodDefinition(m) => {
                            if m.value.r#async {
                                out.extend(property_key_name(&m.key));
                            }
                            for p in &m.value.params.items {
                                if m.kind == MethodDefinitionKind::Constructor
                                    && (p.accessibility.is_some() || p.readonly)
                                    && let BindingPattern::BindingIdentifier(id) = &p.pattern
                                    && promise_typed(p.type_annotation.as_deref())
                                {
                                    out.insert(id.name.to_string());
                                }
                                walk(p.type_annotation.as_deref(), &mut out);
                            }
                            walk(m.value.return_type.as_deref(), &mut out);
                        }
                        ClassElement::PropertyDefinition(p) => {
                            if promise_typed(p.type_annotation.as_deref()) {
                                out.extend(property_key_name(&p.key));
                            }
                            walk(p.type_annotation.as_deref(), &mut out);
                        }
                        _ => {}
                    }
                }
            }
            Some(Declaration::TSInterfaceDeclaration(i)) => {
                types::promise_signatures(&i.body.body, promise_fn, &mut out);
            }
            Some(Declaration::TSTypeAliasDeclaration(a)) => {
                types::promise_members(&a.type_annotation, promise_fn, &mut out);
            }
            Some(Declaration::FunctionDeclaration(f)) => {
                types::promise_params(&f.params, promise_fn, &mut out);
                walk(f.return_type.as_deref(), &mut out);
            }
            Some(Declaration::VariableDeclaration(v)) => {
                for d in &v.declarations {
                    walk(d.type_annotation.as_deref(), &mut out);
                    if let Some(Expression::ArrowFunctionExpression(a)) = &d.init {
                        types::promise_params(&a.params, promise_fn, &mut out);
                        walk(a.return_type.as_deref(), &mut out);
                    }
                }
            }
            _ => {}
        }
    }
    out.into_iter().collect()
}

/// J103-CX (review F2): whether the module's export `name` answers a `Promise` (an `async`
/// function or arrow; a declared `Promise` return; a `const` annotated with a function type
/// answering one), and where it is named. `None` when the export is not found or its answer
/// cannot be read from the module alone (an initializer that is not a function).
pub fn export_answers_promise(
    program: &Program<'_>,
    name: &str,
    promise_fn: &dyn Fn(&str) -> bool,
) -> Option<(bool, Span)> {
    let returns = |r: &Option<oxc_allocator::Box<'_, TSTypeAnnotation<'_>>>| {
        r.as_ref()
            .is_some_and(|r| types::is_promise(&r.type_annotation))
    };
    for stmt in &program.body {
        let Statement::ExportDeclaration(e) = stmt else {
            continue;
        };
        match &e.declaration {
            Declaration::FunctionDeclaration(f) => {
                if let Some(id) = &f.id
                    && id.name == name
                {
                    return Some((f.r#async || returns(&f.return_type), id.span));
                }
            }
            Declaration::VariableDeclaration(v) => {
                for d in &v.declarations {
                    let BindingPattern::BindingIdentifier(id) = &d.id else {
                        continue;
                    };
                    if id.name != name {
                        continue;
                    }
                    if let Some(a) = &d.type_annotation {
                        return match &a.type_annotation {
                            t if types::returns_promise(t, promise_fn) => Some((true, id.span)),
                            TSType::TSFunctionType(_) => Some((false, id.span)),
                            _ => None,
                        };
                    }
                    return match &d.init {
                        Some(Expression::ArrowFunctionExpression(f)) => {
                            Some((f.r#async || returns(&f.return_type), id.span))
                        }
                        Some(Expression::FunctionExpression(f)) => {
                            Some((f.r#async || returns(&f.return_type), id.span))
                        }
                        _ => None,
                    };
                }
            }
            _ => {}
        }
    }
    None
}

/// J103-CX (review F6): the names of the module's top-level classes' sync methods.
pub fn sync_methods(program: &Program<'_>) -> Vec<String> {
    let mut out = Vec::new();
    for stmt in &program.body {
        let decl = match stmt {
            Statement::ExportDeclaration(e) => Some(&e.declaration),
            _ => stmt.as_declaration(),
        };
        if let Some(Declaration::ClassDeclaration(c)) = decl {
            for element in &c.body.body {
                if let ClassElement::MethodDefinition(m) = element
                    && m.kind == MethodDefinitionKind::Method
                    && !m.value.r#async
                {
                    out.extend(property_key_name(&m.key));
                }
            }
        }
    }
    out
}

/// J103-CX: per module-level function and class (its constructor), which parameters are annotated
/// Promise-callable (`types::returns_promise`): `ModuleCtx::promise_params`.
pub fn promise_params(
    program: &Program<'_>,
    promise_fn: &dyn Fn(&str) -> bool,
) -> Vec<(String, Vec<bool>)> {
    let flags = |params: &FormalParameters<'_>| -> Vec<bool> {
        let typed = |p: &FormalParameter<'_>| {
            p.type_annotation
                .as_ref()
                .is_some_and(|a| types::returns_promise(&a.type_annotation, promise_fn))
        };
        params.items.iter().map(typed).collect()
    };
    let mut out = Vec::new();
    for stmt in &program.body {
        let decl = match stmt {
            Statement::ExportDeclaration(e) => Some(&e.declaration),
            _ => stmt.as_declaration(),
        };
        match decl {
            Some(Declaration::FunctionDeclaration(f)) => {
                if let Some(id) = &f.id {
                    out.push((id.name.to_string(), flags(&f.params)));
                }
            }
            Some(Declaration::ClassDeclaration(c)) => {
                let ctor = c.body.body.iter().find_map(|e| match e {
                    ClassElement::MethodDefinition(m)
                        if m.kind == MethodDefinitionKind::Constructor =>
                    {
                        Some(flags(&m.value.params))
                    }
                    _ => None,
                });
                if let (Some(id), Some(ctor)) = (&c.id, ctor) {
                    out.push((id.name.to_string(), ctor));
                }
            }
            _ => {}
        }
    }
    out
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
                    let imported = imported_locals(program);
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
                    if let BindingPattern::BindingIdentifier(id) = &d.id {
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

/// J105-SY1 (rows 3-4): a private name of a class: the attribute that holds it and what it is.
#[derive(Clone)]
struct Private {
    /// `_js_p_<hash>_<name>`: the hash (of the class's module, name and position) keeps two
    /// classes' `#x` apart; the runtime reads the JS name back after the hash for its messages.
    attr: String,
    kind: PrivateKind,
    /// The class's Python name (a method's brand check, `in`).
    class_py: String,
    /// The class extends a compiled class, whose constructor may run the class's code on an
    /// instance its fields are not on yet: a write to `this.#x` checks the brand there.
    derived: bool,
    /// J105-SYX (B1): a plain write `this.#x = v` checks the slot exists: the class is derived,
    /// or one of its instance field initializers runs code (a call, a `new`, a getter read) that
    /// may write a later field before its initializer defined it (V8's TypeError).
    checked: bool,
    /// J105-SYX (B2): a generator method (`*#m() {}`).
    generator: bool,
    /// For such a class with private methods or accessors: the slot (`_js_p_<hash>_`) its
    /// constructor writes where JS adds the methods' brand (before the fields), which a call
    /// or an accessor checks (`None`: being an instance of the class is the brand).
    brand: Option<String>,
}

impl Private {
    fn brand_arg(&self) -> String {
        self.brand.as_deref().map_or("None".to_string(), py_str)
    }
}

#[derive(Clone, Copy, PartialEq)]
enum PrivateKind {
    Field,
    StaticField,
    Method,
    StaticMethod,
    /// `get #x()` and / or `set #x(v)`.
    Accessor,
}

/// J105-SY1 (row 5): the names of the generator methods (`*m() {}`, not static, not private,
/// not computed) of the classes `program` declares at its top level.
pub fn generator_methods(program: &Program<'_>) -> HashSet<String> {
    let mut out = HashSet::new();
    for stmt in &program.body {
        let decl = match stmt {
            Statement::ExportDeclaration(e) => Some(&e.declaration),
            Statement::ExportDefaultDeclaration(e) => {
                if let ExportDefaultDeclarationKind::ClassDeclaration(c) = &e.declaration {
                    collect_generator_methods(c, &mut out);
                }
                None
            }
            _ => stmt.as_declaration(),
        };
        if let Some(Declaration::ClassDeclaration(c)) = decl {
            collect_generator_methods(c, &mut out);
        }
    }
    out
}

fn collect_generator_methods(c: &Class<'_>, out: &mut HashSet<String>) {
    for element in &c.body.body {
        // J105-SYX (B2): a string-literal computed key (`*['walk']()`) names one too.
        if let ClassElement::MethodDefinition(m) = element
            && m.value.generator
            && !m.r#static
            && (!m.computed || matches!(m.key, PropertyKey::StringLiteral(_)))
            && let Some(name) = property_key_name(&m.key)
        {
            out.insert(name);
        }
    }
}

/// J105-SYX (B4): the class attribute a static field `key` of class `class` lives in.
fn static_slot_read(class: &str, key: &str) -> String {
    format!(
        "getattr({class}, {}, _JS_UNDEFINED)",
        py_str(&format!("_js_s_{key}"))
    )
}

/// J105-SYX (B4): the statement writing `value` to the static field `key` of class `class`.
fn static_slot_write(class: &str, key: &str, value: &str) -> String {
    if is_name(key) {
        format!("{class}._js_s_{key} = {value}")
    } else {
        format!(
            "setattr({class}, {}, {value})",
            py_str(&format!("_js_s_{key}"))
        )
    }
}

/// J105-SY1 (row 2): a static element run once the class exists, in source order.
enum StaticInit<'b, 'a> {
    /// `static x = v` (or `static x;`), with its name.
    Field(&'b PropertyDefinition<'a>, String),
    /// `static { ... }`.
    Block(&'b StaticBlock<'a>),
}

/// J105-SY1 (row 1): a namespace TypeScript emits nothing for: each member a type, an
/// interface, an ambient (`declare`) declaration or such a namespace, exported or not.
fn type_only_namespace(n: &TSNamespaceDeclaration<'_>) -> bool {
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

fn pure_value(e: &Expression<'_>, b: Builtins) -> bool {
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
            Expression::Identifier(o) if o.name == "Number" && b.number => matches!(
                m.property.name.as_str(),
                "MAX_SAFE_INTEGER"
                    | "MIN_SAFE_INTEGER"
                    | "EPSILON"
                    | "MAX_VALUE"
                    | "MIN_VALUE"
                    | "POSITIVE_INFINITY"
                    | "NEGATIVE_INFINITY"
                    | "NaN"
            ),
            Expression::Identifier(o) if o.name == "Math" && b.math => matches!(
                m.property.name.as_str(),
                "PI" | "E" | "LN2" | "LN10" | "LOG2E" | "LOG10E" | "SQRT1_2" | "SQRT2"
            ),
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

/// Which builtins a load-pure module may read a constant of (`load_pure`).
#[derive(Clone, Copy)]
struct Builtins {
    number: bool,
    math: bool,
}

/// The names `program` binds at its top level: declarations and imports.
fn top_level_bindings(program: &Program<'_>) -> HashSet<String> {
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

// -------------------------------------------------------------------- helpers

/// J87: the Python name of the hoisted UTF-16 view of local `name` (its Python spelling, J105-MA2:
/// a block twin's own local has its own view). `_jsu_` is neither a runtime name, which all
/// start `_js_`, `_Js` or `_JS_`, nor a source one, which may not start `_js`.
/// J105-MA2: where each name a binding pattern declares starts, and the name.
fn binding_ids(p: &BindingPattern<'_>, out: &mut Vec<(u32, String)>) {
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
fn tla_binds(lines: &[String]) -> Vec<String> {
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
            continue;
        }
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

fn item_binds(lines: &[String]) -> Vec<String> {
    let ident = |c: char| c.is_ascii_alphanumeric() || c == '_';
    let mut names = Vec::new();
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
        if !name.is_empty() && !names.contains(&name) {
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
    // Where each item stands: a function item at the first place an item standing before it
    // needs it, until nothing moves.
    let mut at: Vec<usize> = (0..items.len()).collect();
    loop {
        let mut moved = false;
        for j in 0..items.len() {
            if !fn_items[j] {
                continue;
            }
            let first = (0..items.len())
                .filter(|&k| k != j && at[k] < at[j])
                .filter(|&k| binds[j].iter().any(|n| needs[k].contains(n)))
                .map(|k| at[k])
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

/// J105-MA2 (#52): an item's lines split by when Python runs them: at module time (a statement,
/// a `def` or `class` header, a class body's own statements) or when a function is called (the
/// body of each module-level `def`, by name; every method of each class, by the class's name).
#[derive(Default)]
struct ItemParts {
    now: String,
    bodies: Vec<(String, String)>,
}

fn item_parts(lines: &[String]) -> ItemParts {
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
    if let Some(at) = parts.bodies.iter().position(|(name, _)| {
        lines.iter().any(|l| {
            l.strip_prefix("class ")
                .is_some_and(|r| r.starts_with(name.as_str()))
        })
    }) {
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
fn module_needs(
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

/// J105-FM2b (FM1 spec 5.5): the lines that bind a `*_js_args` function's parameters from the
/// tuple, in order: a missing one is `undefined`, a rest parameter the tuple's tail (its existing
/// `r = list(r)` line follows). The default and destructuring lines follow them, as after a header.
fn arguments_unpack(names: &[(String, String)], indent: usize) -> Vec<String> {
    names
        .iter()
        .enumerate()
        .map(|(i, (_, py))| match py.strip_prefix('*') {
            Some(rest) => format!("{}{rest} = _js_args[{i}:]", pad(indent)),
            None => {
                let bare = py.split('=').next().unwrap_or(py);
                format!(
                    "{}{bare} = _js_args[{i}] if len(_js_args) > {i} else _JS_UNDEFINED",
                    pad(indent)
                )
            }
        })
        .collect()
}

/// J105-FM2b (FM1 spec 5.5): a non-arrow function whose every `arguments` is its own: its text
/// names `arguments` and holds no other non-arrow function (its own `function` keyword aside) or
/// class, whose `arguments` would be theirs. An arrow in it reads its `arguments`. J105-FM3: it
/// may read its `this` (`_js_this`, keyword-only after `*_js_args`).
fn own_arguments(text: &str) -> bool {
    (word_count(text, "arguments") > 0
        && word_count(text, "function") <= 1
        && word_count(text, "class") == 0
        && word_count(text, "super") == 0)
        // J105-G1B (row 2): or, read as tokens, it reads `arguments` outside every nested function
        // (a `'function'` string, a nested `function` with reads of its own).
        || fn_arguments::own_reads(text).is_some_and(|n| n > 0)
}

/// J105-G1B (row 2): every `arguments` read in `text` (a function's source) is known to be its own
/// or a nested function's, which lowers it in its own body (`fn_arguments::own_reads`).
fn arguments_attributed(text: &str) -> bool {
    own_arguments(text) || fn_arguments::own_reads(text).is_some()
}

/// J105-FM2b (FM1 spec 2.2, 5.2): a function's JS `length`: its parameters before the first one with a
/// default (a destructured one counts, the rest parameter does not; TypeScript's `x?` is an
/// ordinary one, and a `this` parameter is not one).
fn js_length(params: &FormalParameters<'_>) -> u32 {
    params
        .items
        .iter()
        .take_while(|p| p.initializer.is_none())
        .count() as u32
}

fn method_as_value(name: &str) -> String {
    format!("method .{name} read as a value (a method may only be called directly)")
}

fn pad(indent: usize) -> String {
    "    ".repeat(indent)
}

/// J105-ASX (ASR M1): whether a host may hand this parameter a callback that answers a promise:
/// no annotation (a JavaScript source, an untyped parameter), or a function type answering `void`,
/// `unknown` or a `Promise` / `PromiseLike` (also inside a union or parentheses). A callback typed
/// to answer anything else (`number`, an object, `any`) is not checked: a hot callback pays
/// nothing, and the output of typed code is unchanged.
fn may_answer_promise(annotation: Option<&TSTypeAnnotation<'_>>) -> bool {
    fn fits(t: &TSType<'_>) -> bool {
        match t {
            TSType::TSFunctionType(f) => {
                matches!(
                    &f.return_type.type_annotation,
                    TSType::TSVoidKeyword(_) | TSType::TSUnknownKeyword(_)
                ) || types::is_promise(&f.return_type.type_annotation)
            }
            TSType::TSUnionType(u) => u.types.iter().any(fits),
            TSType::TSParenthesizedType(p) => fits(&p.type_annotation),
            _ => false,
        }
    }
    annotation.is_none_or(|a| fits(&a.type_annotation))
}

/// J105-FM2 (FM1 spec 8.1): a nested function declaration FM2 hoists: a plain (not async, not
/// generator) function with a body that names no `this`, `super`, `arguments` or `new.target`.
/// J105-PM2 (object model 6.1): a nested function declaration's text may read `this` (the `def`
/// takes `_js_this`, as a module-level one does since FM3); `super` stays refused, and `arguments`
/// only where the function owns it (`own_arguments`).
fn nested_receiver_ok(text: &str) -> bool {
    if !names_receiver_fm2(text) {
        return true;
    }
    word_count(text, "super") == 0
        && (word_count(text, "arguments") == 0 || arguments_attributed(text))
}

/// J105-PM2 (NamedEvaluation): the name `x = <here>` / `const x = <here>` gives the expression
/// that starts right after `before`: the identifier before a plain `=` (not `==`, `=>`, a compound
/// or a member target). `None` for any other position.
fn assigned_name(before: &str) -> Option<String> {
    let t = before.trim_end();
    let rest = t.strip_suffix('=')?;
    if rest.ends_with([
        '=', '!', '<', '>', '+', '-', '*', '/', '%', '&', '|', '^', '?',
    ]) {
        return None;
    }
    let rest = rest.trim_end();
    let ident = |c: char| c.is_alphanumeric() || c == '_' || c == '$';
    let start = rest.rfind(|c: char| !ident(c)).map_or(0, |i| {
        i + rest[i..].chars().next().map_or(1, char::len_utf8)
    });
    let name = &rest[start..];
    if name.is_empty() || name.starts_with(|c: char| c.is_ascii_digit()) {
        return None;
    }
    let lead = rest[..start].trim_end();
    if lead.ends_with(['.', '#', ')', ']']) {
        return None;
    }
    Some(name.to_string())
}

fn nested_fn_ok(f: &Function<'_>) -> bool {
    f.id.is_some() && !f.r#async && !f.generator && f.body.is_some()
}

/// J105-FM2: whether parameter `p` is spelled with `=_JS_UNDEFINED`: JS passes `undefined` for a
/// missing argument, so every parameter may be missing. A JavaScript source (`js`, no type
/// checker) and an unannotated TypeScript parameter get the default; an annotated TypeScript one
/// keeps today's spelling (its callers are checked to pass it; a direct call that does not pads
/// the call, `module_call`), as do the optional (`x?`), defaulted and after-a-default ones, which
/// always had it.
fn param_defaulted(p: &FormalParameter<'_>, js: bool, after_default: bool) -> bool {
    p.optional || p.initializer.is_some() || after_default || js || p.type_annotation.is_none()
}

/// J105-FM4 (driver note 3): every parameter spelled with `=_JS_UNDEFINED` (a rest parameter is
/// already the catch-all): JS passes `undefined` for each missing argument.
fn default_all(names: &mut [(String, String)]) {
    for (_, py) in names.iter_mut() {
        if !py.ends_with("=_JS_UNDEFINED") && !py.starts_with('*') && !py.contains('=') {
            py.push_str("=_JS_UNDEFINED");
        }
    }
}

fn join_params(names: &[(String, String)]) -> String {
    names
        .iter()
        .map(|(_, py)| py.as_str())
        .collect::<Vec<_>>()
        .join(", ")
}

/// J103-U4: the `this` a member chain (`this.a.b`, `this.m()`, `this[k]`) starts from.
fn this_root(e: &Expression<'_>) -> Option<Span> {
    match strip(e) {
        Expression::ThisExpression(t) => Some(t.span),
        Expression::StaticMemberExpression(m) => this_root(&m.object),
        Expression::ComputedMemberExpression(m) => this_root(&m.object),
        Expression::CallExpression(c) => this_root(&c.callee),
        _ => None,
    }
}

/// J103-U4: whether `s` is a `super(...)` call statement (an Error subclass's constructor opens
/// with one).
fn opens_with_super(s: &Statement<'_>) -> bool {
    matches!(s, Statement::ExpressionStatement(e)
        if matches!(strip(&e.expression), Expression::CallExpression(c)
            if matches!(c.callee, Expression::Super(_))))
}

/// J103-U4: whether `opening` (a constructor's `super(...)` statement) passes the constructor's
/// parameters on unchanged: plain names, no default, no rest, in order, all of them.
fn super_forwards(opening: &[Statement<'_>], params: &FormalParameters<'_>) -> bool {
    let Some(Statement::ExpressionStatement(e)) = opening.first() else {
        return false;
    };
    let Expression::CallExpression(c) = strip(&e.expression) else {
        return false;
    };
    if params.rest.is_some() || params.items.len() != c.arguments.len() {
        return false;
    }
    params.items.iter().zip(&c.arguments).all(|(p, a)| {
        let BindingPattern::BindingIdentifier(name) = &p.pattern else {
            return false;
        };
        p.initializer.is_none()
            && matches!(a.as_expression().map(strip), Some(Expression::Identifier(id)) if id.name == name.name)
    })
}

/// J105-CFX: `strip` without the parentheses (`as`, `satisfies`, `!`, `<T>`).
fn strip_ts<'b, 'a>(e: &'b Expression<'a>) -> &'b Expression<'a> {
    match e {
        Expression::TSAsExpression(x) => strip_ts(&x.expression),
        Expression::TSSatisfiesExpression(x) => strip_ts(&x.expression),
        Expression::TSNonNullExpression(x) => strip_ts(&x.expression),
        Expression::TSTypeAssertion(x) => strip_ts(&x.expression),
        other => other,
    }
}

/// J105-NKX (NKR B2): a class binding whose Python name, as Python reads it (`py_key`), is a name of
/// Python's `builtins` in 3.10 to 3.15 (`pyfmt::is_py_builtin`, the list J105-MSX's dead-zone
/// refusal reads): an exported or default class (it keeps its spelling) or a class imported under
/// another name (`import { Box as len }`, which keeps the class spelling too). It would shadow the
/// builtin in its module, where the generated code calls `len(...)`, `format(...)`, ...
const CLASS_BUILTIN_REFUSAL: &str = "class name that shadows a Python builtin";

/// A class import bound under another name, `local`, takes `local` as its Python name (`renamed_py`):
/// it would shadow a builtin there (`CLASS_BUILTIN_REFUSAL`).
fn class_alias_shadows_builtin(imported: &str, local: &str, class: bool) -> bool {
    class && imported != local && !is_py_keyword(local) && is_py_builtin(local)
}

/// A class's Python name: as written when exported, `_` + name otherwise (J86).
pub fn class_py_name(name: &str, exported: bool) -> String {
    if exported {
        name.to_string()
    } else {
        format!("_{name}")
    }
}

/// J103-U6 (B5): the Python name a value import binds, and its `from ... import` entry: `py` itself
/// when not renamed (`import { a }`), else `local` in Python spelling (a class keeps its own, as a
/// class declaration does), imported `py as <that>`.
fn renamed_py(imported: &str, local: &str, py: String, class: bool) -> (String, String) {
    if imported == local {
        return (py.clone(), py);
    }
    let alias = if class && !is_py_keyword(local) {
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

/// J103-UX2 (row d): a `[[python_args]]` constructor body after `super(...)` that only writes
/// `this.k = new.target.name` or `this.k = '<string>'`: each (key, Python value), `new.target.name`
/// being the compiled class's own JS name (`_js_n`, read from `_JS_PY_ARGS_NAMES`; the fast path
/// runs only for a compiled class). `None` for any other body.
fn python_args_fast_writes(body: &[Statement<'_>]) -> Option<Vec<(String, String)>> {
    let mut writes = Vec::new();
    for stmt in body {
        let Statement::ExpressionStatement(e) = stmt else {
            return None;
        };
        let Expression::AssignmentExpression(a) = strip(&e.expression) else {
            return None;
        };
        if a.operator != AssignmentOperator::Assign {
            return None;
        }
        let AssignmentTarget::StaticMemberExpression(target) = &a.left else {
            return None;
        };
        if !matches!(strip(&target.object), Expression::ThisExpression(_)) {
            return None;
        }
        let key = target.property.name.to_string();
        if key == "message" || writes.iter().any(|(k, _)| *k == key) {
            return None;
        }
        let value = match strip(&a.right) {
            Expression::StaticMemberExpression(m)
                if matches!(strip(&m.object), Expression::NewTarget(_))
                    && m.property.name == "name" =>
            {
                "_js_n".to_string()
            }
            Expression::StringLiteral(l) => py_str(l.value.as_str()?),
            _ => return None,
        };
        writes.push((key, value));
    }
    Some(writes)
}

/// J87: look through parentheses only (a type assertion or `!` proves nothing).
fn strip_parens<'b, 'a>(e: &'b Expression<'a>) -> &'b Expression<'a> {
    match e {
        Expression::ParenthesizedExpression(p) => strip_parens(&p.expression),
        other => other,
    }
}

/// `exits` for `types::completes` (J87).
pub(crate) fn exits_pub(s: &Statement<'_>) -> bool {
    exits(s)
}

/// Look through parentheses and type-only wrappers.
fn strip<'b, 'a>(e: &'b Expression<'a>) -> &'b Expression<'a> {
    match e {
        Expression::ParenthesizedExpression(p) => strip(&p.expression),
        Expression::TSAsExpression(x) => strip(&x.expression),
        Expression::TSSatisfiesExpression(x) => strip(&x.expression),
        Expression::TSNonNullExpression(x) => strip(&x.expression),
        Expression::TSTypeAssertion(x) => strip(&x.expression),
        other => other,
    }
}

/// J105-FMX (FM4 leftover 1): `e` holds a type assertion (`as`, `<T>`, `satisfies`, `!`) around
/// its value, through parentheses: what it calls escaped the type checker's arity check.
fn is_cast(e: &Expression<'_>) -> bool {
    match e {
        Expression::ParenthesizedExpression(p) => is_cast(&p.expression),
        Expression::TSAsExpression(_)
        | Expression::TSSatisfiesExpression(_)
        | Expression::TSNonNullExpression(_)
        | Expression::TSTypeAssertion(_) => true,
        _ => false,
    }
}

/// J105-FMX (B1): the number of arguments a call passes, for the runtime's arity rule
/// (`_js_call_member`): `-1` when a spread makes it known only at run time.
fn arg_count(args: &[Argument]) -> i64 {
    if args.iter().any(|a| matches!(a, Argument::SpreadElement(_))) {
        -1
    } else {
        args.len() as i64
    }
}

/// ADLC B3 (#27): V8's rendering of a callee in `<text> is not a function`, for the forms whose
/// text is reproduced exactly: identifiers, `this`, `.name`, a computed string-literal key (V8
/// prints `.key`), an integer literal or identifier key (`[0]`, `[k]`) and a call (`callee(...)`).
/// `None` for every other form (literals, `||`, `?.`, ...): V8's text for those is not reproduced,
/// so the call is refused.
impl Lowerer<'_> {
    /// J105-RFX (RFR B6): `_js_text="<callee>"` for a call of an `Object.prototype` method name in
    /// a module that can make a null-prototype object, when the receiver is not proven a value
    /// whose prototype chain has the method (a primitive, an array, a Map, a plain dict).
    fn null_proto_text_arg(
        &self,
        method: &str,
        receiver: &Py,
        callee: &Expression<'_>,
    ) -> Option<String> {
        if !self.null_proto_text
            || !matches!(
                method,
                "toString"
                    | "valueOf"
                    | "toLocaleString"
                    | "hasOwnProperty"
                    | "propertyIsEnumerable"
            )
        {
            return None;
        }
        let fact = receiver.fact();
        if fact.str_ || fact.num || fact.bool_ || fact.list || fact.map || fact.dict_ {
            return None;
        }
        callee_text(callee).map(|text| format!("_js_text={}", py_str(&text)))
    }
}

fn callee_text(e: &Expression<'_>) -> Option<String> {
    match strip(e) {
        Expression::Identifier(id) => Some(id.name.to_string()),
        Expression::ThisExpression(_) => Some("this".to_string()),
        // V8 words the `?.` of a chain differently (`o?.a.z()` ...), so a chain is refused.
        Expression::StaticMemberExpression(m) if !m.optional => {
            Some(format!("{}.{}", callee_text(&m.object)?, m.property.name))
        }
        Expression::ComputedMemberExpression(m) if !m.optional => {
            let object = callee_text(&m.object)?;
            match strip(&m.expression) {
                Expression::StringLiteral(key) => {
                    let name = key.value.as_str()?;
                    let word = !name.is_empty()
                        && !name.starts_with(|c: char| c.is_ascii_digit())
                        && name
                            .chars()
                            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '$');
                    word.then(|| format!("{object}.{name}"))
                }
                Expression::NumericLiteral(n)
                    if n.value.fract() == 0.0 && (0.0..1e15).contains(&n.value) =>
                {
                    Some(format!("{object}[{}]", n.value as u64))
                }
                Expression::Identifier(id) => Some(format!("{object}[{}]", id.name)),
                // J105-FM2b (spec 9.3): a member key prints as a callee does (`a[b.c]`, and
                // `a[b['c']]` as `a[b.c]`); one holding a call is not proven.
                key @ (Expression::StaticMemberExpression(_)
                | Expression::ComputedMemberExpression(_)) => callee_text(key)
                    .filter(|t| !t.contains("(...)"))
                    .map(|t| format!("{object}[{t}]")),
                _ => None,
            }
        }
        Expression::CallExpression(c) if !c.optional => {
            Some(format!("{}(...)", callee_text(&c.callee)?))
        }
        _ => None,
    }
}

/// ADLC B3 (#27), R2.6: `callee_text` for the callee of an optional call, where V8 prints the `?.`
/// of an optional link as written (`o?.a.z`, `o.a?.z`, `o?.[k]`) and a call as `callee(...)`. A
/// parenthesized or cast part that holds an optional link prints `(intermediate value)`: `None`.
fn callee_text_opt(e: &Expression<'_>) -> Option<String> {
    let dot = |optional: bool| if optional { "?." } else { "." };
    let bracket = |optional: bool| if optional { "?." } else { "" };
    match e {
        Expression::Identifier(id) => Some(id.name.to_string()),
        Expression::ThisExpression(_) => Some("this".to_string()),
        Expression::StaticMemberExpression(m) => Some(format!(
            "{}{}{}",
            callee_text_opt(&m.object)?,
            dot(m.optional),
            m.property.name
        )),
        Expression::ComputedMemberExpression(m) => {
            let object = callee_text_opt(&m.object)?;
            match strip(&m.expression) {
                Expression::StringLiteral(key) => {
                    let name = key.value.as_str()?;
                    let word = !name.is_empty()
                        && !name.starts_with(|c: char| c.is_ascii_digit())
                        && name
                            .chars()
                            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '$');
                    word.then(|| format!("{object}{}{name}", dot(m.optional)))
                }
                Expression::NumericLiteral(n)
                    if n.value.fract() == 0.0 && (0.0..1e15).contains(&n.value) =>
                {
                    Some(format!(
                        "{object}{}[{}]",
                        bracket(m.optional),
                        n.value as u64
                    ))
                }
                Expression::Identifier(id) => {
                    Some(format!("{object}{}[{}]", bracket(m.optional), id.name))
                }
                // J105-FM2b (spec 9.3): `contributors[ch.def.check]?.(...)`.
                key @ (Expression::StaticMemberExpression(_)
                | Expression::ComputedMemberExpression(_)) => callee_text(key)
                    .filter(|t| !t.contains("(...)"))
                    .map(|t| format!("{object}{}[{t}]", bracket(m.optional))),
                _ => None,
            }
        }
        Expression::CallExpression(c) => Some(format!("{}(...)", callee_text_opt(&c.callee)?)),
        other => (!has_optional(other)).then(|| callee_text(other)).flatten(),
    }
}

fn is_nullish_literal(e: &Expression<'_>) -> bool {
    match strip(e) {
        Expression::NullLiteral(_) => true,
        Expression::Identifier(id) => id.name == "undefined",
        _ => false,
    }
}

/// J90-P: `(v) => Object.entries(v)` (casts allowed): one plain parameter, an expression body
/// that is exactly that call of it.
fn is_entries_alias(a: &ArrowFunctionExpression<'_>) -> bool {
    if a.params.items.len() != 1 || a.params.rest.is_some() {
        return false;
    }
    let BindingPattern::BindingIdentifier(param) = &a.params.items[0].pattern else {
        return false;
    };
    if matches!(&a.body, ArrowFunctionBody::FunctionBody(_)) {
        return false;
    }
    let Some(body) = a.body.as_expression() else {
        return false;
    };
    let Expression::CallExpression(c) = strip(body) else {
        return false;
    };
    !c.optional
        && matches!(strip(&c.callee), Expression::StaticMemberExpression(m)
            if !m.optional && m.property.name == "entries"
                && matches!(strip(&m.object), Expression::Identifier(o) if o.name == "Object"))
        && matches!(c.arguments.as_slice(), [arg]
            if matches!(arg.as_expression().map(strip), Some(Expression::Identifier(x)) if x.name == param.name))
}

fn is_entries_call(e: &Expression<'_>) -> bool {
    matches!(strip(e), Expression::CallExpression(c)
        if c.arguments.is_empty()
            && matches!(strip(&c.callee), Expression::StaticMemberExpression(m) if m.property.name == "entries"))
}

fn is_array_index(key: &str) -> bool {
    !key.is_empty()
        && key.bytes().all(|b| b.is_ascii_digit())
        && (key == "0" || !key.starts_with('0'))
}

/// ADLC B3 (#27), R2.9: every name `let` / `const` (or a `catch` parameter) declares inside the
/// loop statement `s`, nested blocks and loops included, function bodies not (they are their own).
/// J105-MA2 (CPR F1): one entry per declaration, with the block it is scoped to, so a read or a
/// write is checked against the declaration it reaches in JS (`LoopDecl::resolve`).
fn loop_decls(s: &Statement<'_>, out: &mut HashMap<String, Vec<LoopDecl>>) {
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
fn statement_vars<'b, 'a>(s: &'b Statement<'a>, out: &mut Vec<&'b BindingIdentifier<'a>>) {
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

fn statement_kind(s: &Statement<'_>) -> &'static str {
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

/// J90-P7 (#316 G4): mypyc 2.4.1 cannot compile a method of a non-native class whose body holds a
/// nested function or lambda that captures a variable (an internal error, mypyc/mypyc#1205; fixed
/// by python/mypy#22237, not in a release). Every class crabpot writes is non-native under mypyc, so a
/// method holding a `def` or a `lambda` is written as a module-level function
/// `_js_method_<Class>_<name>` right after the class, and the method forwards to it with the same
/// parameters: the same body, the same `self`, run in the same order. crabpot emits no `super()`
/// (whose `__class__` cell would not survive the move), and refuses a TypeScript name with a
/// `_js_` prefix, so the new name cannot meet one from the source. A class written inside a
/// function (indented) is left as it is.
fn hoist_closure_methods(lines: Vec<String>) -> Vec<String> {
    let Some(at) = lines.iter().position(|l| l.starts_with("class ")) else {
        return lines;
    };
    let class = lines[at]["class ".len()..]
        .split(['(', ':'])
        .next()
        .unwrap_or("")
        .to_string();
    // Split the class body into member chunks: each starts at a `    def` (with the decorator line
    // before it, when there is one).
    // J103-UM4: a kept method is an `async def` member.
    let is_def = |l: &str| l.starts_with("    def ") || l.starts_with("    async def ");
    let mut head: Vec<String> = lines[..=at].to_vec();
    let mut chunks: Vec<Vec<String>> = Vec::new();
    let mut i = at + 1;
    while i < lines.len() {
        let line = &lines[i];
        let starts = is_def(line)
            || (line.starts_with("    @") && lines.get(i + 1).is_some_and(|n| is_def(n)));
        if starts {
            let mut chunk = vec![line.clone()];
            if line.starts_with("    @") {
                i += 1;
                chunk.push(lines[i].clone());
            }
            i += 1;
            while i < lines.len() && (lines[i].is_empty() || lines[i].starts_with("        ")) {
                chunk.push(lines[i].clone());
                i += 1;
            }
            chunks.push(chunk);
        } else if chunks.is_empty() {
            head.push(line.clone());
            i += 1;
        } else {
            // Anything else after the first member: keep the class as written.
            return lines;
        }
    }
    let nested = |chunk: &[String]| {
        chunk.iter().skip_while(|l| !is_def(l)).skip(1).any(|l| {
            let t = l.trim_start();
            t.starts_with("def ") || has_word(l, "lambda")
        })
    };
    let mut body: Vec<String> = head;
    let mut after: Vec<String> = Vec::new();
    for chunk in chunks {
        if !nested(&chunk) {
            body.extend(chunk);
            continue;
        }
        let d = chunk.iter().position(|l| is_def(l)).expect("a def");
        let header = &chunk[d];
        // J103-UM4: an `async def` member forwards to an `async def` function it awaits (a
        // coroutine awaited at once runs in the caller's turn: no loop turn is added).
        let is_async = header.starts_with("    async def ");
        let prefix = if is_async {
            "    async def "
        } else {
            "    def "
        };
        let key = header[prefix.len()..]
            .split('(')
            .next()
            .unwrap_or("")
            .to_string();
        let open = header.find('(').expect("(");
        let close = header.rfind(')').expect(")");
        let params = &header[open + 1..close];
        let tail = &header[close..];
        let fname = format!("_js_method_{class}_{key}");
        // J105-PMX: a parameter after `*args` is keyword-only (a static method's `_js_this`), so it
        // is forwarded by name.
        let mut keyword = false;
        let forward: Vec<String> = split_params(params)
            .into_iter()
            .filter(|p| *p != "*_")
            .map(|p| {
                let name = p.split('=').next().unwrap_or("").trim().to_string();
                let by_name = keyword && !name.starts_with('*');
                keyword |= name.starts_with('*');
                if by_name {
                    format!("{name}={name}")
                } else {
                    name
                }
            })
            .collect();
        // The method: its decorator and header as written, one forwarding line.
        body.extend(chunk[..=d].iter().cloned());
        let awaited = if is_async { "await " } else { "" };
        body.push(format!(
            "        return {awaited}{fname}({})",
            forward.join(", ")
        ));
        // The function: the same header under the new name, the body one level out.
        let trailing: Vec<&String> = chunk[d + 1..].iter().collect();
        let blank = trailing.iter().rev().take_while(|l| l.is_empty()).count();
        after.push(String::new());
        after.push(String::new());
        let returns = tail.trim_start_matches(')').trim_end_matches(':');
        let def = if is_async { "async def" } else { "def" };
        after.push(format!("{def} {fname}({params}){returns}:"));
        for l in &trailing[..trailing.len() - blank] {
            after.push(if l.is_empty() {
                String::new()
            } else {
                l[4..].to_string()
            });
        }
        for _ in 0..blank {
            body.push(String::new());
        }
    }
    // Keep the blank lines that separated members in the class as the source had them.
    let mut out = body;
    while out.last().is_some_and(String::is_empty) {
        out.pop();
    }
    out.extend(after);
    out
}

/// A parameter list split at its top-level commas.
fn split_params(params: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut depth = 0i32;
    let mut from = 0;
    for (i, c) in params.char_indices() {
        match c {
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' => depth -= 1,
            ',' if depth == 0 => {
                out.push(params[from..i].trim());
                from = i + 1;
            }
            _ => {}
        }
    }
    if !params[from..].trim().is_empty() {
        out.push(params[from..].trim());
    }
    out
}

/// ADLC B3 (#27), R2.13: every name a binding pattern binds.
fn binding_names(pattern: &BindingPattern<'_>, out: &mut Vec<String>) {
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
fn tdz_target(name: &str) -> String {
    format!("_JS_TDZ[{}]", py_str(name))
}

/// J105-PM1 (object model 6.1): `name` is used as a constructor in `text` (a module's code): `new
/// name` or `name.prototype` appears.
fn named_ctor(text: &str, name: &str) -> bool {
    let ident = |c: char| c.is_alphanumeric() || c == '_' || c == '$';
    text.match_indices(name).any(|(at, _)| {
        let before = &text[..at];
        let after = &text[at + name.len()..];
        if before.chars().next_back().is_some_and(ident) || after.chars().next().is_some_and(ident)
        {
            return false;
        }
        let head = before.trim_end();
        let is_new = head.ends_with("new")
            && !head[..head.len() - 3]
                .chars()
                .next_back()
                .is_some_and(ident);
        is_new || after.trim_start().starts_with(".prototype")
    })
}

/// J94-4P: `^[C]+` as `("lstrip", C)` and `[C]+$` as `("rstrip", C)`, for a class `C` that lists
/// characters one by one: a space, a printable ASCII character other than `\\ ] [ ^ -`, or one of
/// the escapes `\\t \\n \\r \\f \\v`. Anything else (a range, a negation, a class escape, an empty
/// class, another quantifier) is None.
/// J94-7P (G6-16): with the `g` flag, only `^[C]+|[C]+$` (the same `C` twice) is taken, as
/// `("strip", C)`; a one-sided form keeps G6-5's no-flag condition.
fn strip_class(pattern: &str, global: bool) -> Option<(&'static str, String)> {
    let (side, class) = if global {
        let (left, right) = pattern.split_once("]+|[")?;
        let class = left.strip_prefix("^[")?;
        (class == right.strip_suffix("]+$")?).then_some(())?;
        ("strip", class)
    } else if let Some(rest) = pattern.strip_prefix("^[") {
        ("lstrip", rest.strip_suffix("]+")?)
    } else {
        ("rstrip", pattern.strip_prefix('[')?.strip_suffix("]+$")?)
    };
    let mut chars = String::new();
    let mut it = class.chars();
    while let Some(c) = it.next() {
        let ch = match c {
            '\\' => match it.next()? {
                't' => '\t',
                'n' => '\n',
                'r' => '\r',
                'f' => '\u{0c}',
                'v' => '\u{0b}',
                _ => return None,
            },
            ' ' => ' ',
            c if c.is_ascii_graphic() && !"\\][^-".contains(c) => c,
            _ => return None,
        };
        chars.push(ch);
    }
    (!chars.is_empty()).then_some((side, chars))
}

/// The text between a call's parentheses is one balanced expression (no `), (` splitting it
/// into two), and not empty.
fn one_expression(inner: &str) -> bool {
    let mut depth = 0i32;
    let mut quote: Option<char> = None;
    let mut escaped = false;
    for ch in inner.chars() {
        if let Some(q) = quote {
            if escaped {
                escaped = false;
            } else if ch == '\\' {
                escaped = true;
            } else if ch == q {
                quote = None;
            }
            continue;
        }
        match ch {
            '"' | '\'' => quote = Some(ch),
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' => {
                depth -= 1;
                if depth < 0 {
                    return false;
                }
            }
            _ => {}
        }
    }
    depth == 0 && quote.is_none() && !inner.is_empty()
}

/// J94-4P: an object literal whose every property is `key: value` (or the shorthand) for an
/// identifier or string key other than `__proto__`: no spread, method, accessor or computed key,
/// so it builds a plain object whose prototype is `Object.prototype`, a `dict` in Python.
fn plain_object(o: &ObjectExpression<'_>) -> bool {
    o.properties.iter().all(|p| {
        let ObjectPropertyKind::ObjectProperty(p) = p else {
            return false;
        };
        if p.computed || p.method || p.kind != PropertyKind::Init {
            return false;
        }
        match &p.key {
            PropertyKey::StaticIdentifier(key) => key.name != "__proto__",
            PropertyKey::StringLiteral(key) => key.value != "__proto__",
            _ => false,
        }
    })
}

/// J94-4 (#316 G6): an object literal whose every property is `key: name` (or the shorthand
/// `name`) for an identifier key other than `__proto__` and an identifier value: each key and the
/// name it holds. `None` for anything else (a spread, a computed or quoted key, a method, any
/// other value), so only a plain table of functions is a `fn_objects` entry.
fn fn_table(o: &ObjectExpression<'_>) -> Option<HashMap<String, String>> {
    let mut table = HashMap::new();
    for p in &o.properties {
        let ObjectPropertyKind::ObjectProperty(p) = p else {
            return None;
        };
        if p.computed || p.method || p.kind != PropertyKind::Init {
            return None;
        }
        let PropertyKey::StaticIdentifier(key) = &p.key else {
            return None;
        };
        if key.name == "__proto__" {
            return None;
        }
        let Expression::Identifier(value) = &p.value else {
            return None;
        };
        table.insert(key.name.to_string(), value.name.to_string());
    }
    if table.is_empty() { None } else { Some(table) }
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

/// J105-FM3 (CMR M2): whether `e`, lowered to `value`, may be an object with a `then`: not proven
/// a string, a number, a boolean, an array, `undefined` or `null`, and not an expression whose
/// value is never such an object (an operator's answer, a literal, a function, an object literal
/// without a `then` key, an awaited value).
fn may_be_thenable(e: &Expression<'_>, value: &Py) -> bool {
    let f = value.fact();
    if value.code == "_JS_UNDEFINED"
        || value.code == "None"
        || !f.top && (f.str_ || f.num || f.int_ || f.bool_ || f.list || f.is_undef)
    {
        return false;
    }
    syntax_may_be_thenable(e)
}

fn syntax_may_be_thenable(e: &Expression<'_>) -> bool {
    match strip(e) {
        Expression::BinaryExpression(_)
        | Expression::UnaryExpression(_)
        | Expression::UpdateExpression(_)
        | Expression::TemplateLiteral(_)
        | Expression::StringLiteral(_)
        | Expression::NumericLiteral(_)
        | Expression::BooleanLiteral(_)
        | Expression::NullLiteral(_)
        | Expression::BigIntLiteral(_)
        | Expression::RegExpLiteral(_)
        | Expression::ArrayExpression(_)
        | Expression::ArrowFunctionExpression(_)
        | Expression::FunctionExpression(_)
        | Expression::ClassExpression(_)
        // An awaited value is settled: what a thenable settles with was adopted.
        | Expression::AwaitExpression(_) => false,
        Expression::ObjectExpression(o) => o.properties.iter().any(|p| match p {
            ObjectPropertyKind::SpreadProperty(_) => true,
            ObjectPropertyKind::ObjectProperty(p) => {
                p.computed || p.key.static_name().is_none_or(|k| k == "then")
            }
        }),
        Expression::LogicalExpression(l) => {
            syntax_may_be_thenable(&l.left) || syntax_may_be_thenable(&l.right)
        }
        Expression::ConditionalExpression(c) => {
            syntax_may_be_thenable(&c.consequent) || syntax_may_be_thenable(&c.alternate)
        }
        _ => true,
    }
}

/// J105-FM3 (FM1 spec 3.2): the callback methods whose last argument is the callback's `this`.
fn takes_this_arg(method: &str) -> bool {
    matches!(
        method,
        "every"
            | "filter"
            | "find"
            | "findIndex"
            | "findLast"
            | "findLastIndex"
            | "flatMap"
            | "forEach"
            | "map"
            | "some"
    )
}

/// J105-FM3: `String.prototype`'s legacy HTML methods (Annex B), which no other builtin
/// prototype of the subset has.
fn is_legacy_html_method(name: &str) -> bool {
    matches!(
        name,
        "anchor"
            | "big"
            | "blink"
            | "bold"
            | "fixed"
            | "fontcolor"
            | "fontsize"
            | "italics"
            | "link"
            | "small"
            | "strike"
            | "sub"
            | "sup"
    )
}

/// J105-FM3: whether a function's text (comments blanked) names `this` outside its string and
/// template-literal text: it may read its own `this` (one in a nested function or class counts).
fn names_this(text: &str) -> bool {
    let bytes = text.as_bytes();
    let word = |c: u8| c.is_ascii_alphanumeric() || c == b'_' || c == b'$' || c >= 0x80;
    // The brace depth of each `${` open: its `}` returns to the template's text.
    let mut holes: Vec<usize> = Vec::new();
    let mut depth = 0usize;
    let mut i = 0;
    // Skips a template's text from `i` (just after a backtick or a hole's `}`): to the closing
    // backtick, or into the next `${` (pushed).
    let template = |mut i: usize, holes: &mut Vec<usize>, depth: usize| -> usize {
        while i < bytes.len() {
            match bytes[i] {
                b'\\' => i += 2,
                b'`' => return i + 1,
                b'$' if bytes.get(i + 1) == Some(&b'{') => {
                    holes.push(depth);
                    return i + 2;
                }
                _ => i += 1,
            }
        }
        i
    };
    while i < bytes.len() {
        match bytes[i] {
            q @ (b'"' | b'\'') => {
                i += 1;
                while i < bytes.len() && bytes[i] != q && bytes[i] != b'\n' {
                    i += if bytes[i] == b'\\' { 2 } else { 1 };
                }
            }
            b'`' => {
                i = template(i + 1, &mut holes, depth);
                continue;
            }
            b'{' => depth += 1,
            b'}' if holes.last() == Some(&depth) => {
                holes.pop();
                i = template(i + 1, &mut holes, depth);
                continue;
            }
            b'}' => depth = depth.saturating_sub(1),
            b't' if bytes[i..].starts_with(b"this")
                && (i == 0 || !word(bytes[i - 1]))
                && bytes.get(i + 4).is_none_or(|&c| !word(c)) =>
            {
                return true;
            }
            _ => {}
        }
        i += 1;
    }
    false
}

/// J105-FM3: a `def` line with the keyword-only `_js_this=_JS_UNDEFINED` added after its
/// parameters (after a `*` parameter when there is one).
fn with_this_param(line: &str) -> String {
    with_keyword_param(line, "_js_this=_JS_UNDEFINED")
}

/// J105-PMX: the `def` line with the keyword-only parameter `param` (`name=default`) added.
fn with_keyword_param(line: &str, param: &str) -> String {
    let open = line.find('(').expect("a def line");
    let close = balanced_close(line, open).expect("a def line closes its parameters");
    let params = &line[open + 1..close];
    let add = if params.trim().is_empty() {
        format!("*, {param}")
    } else if params.split(", ").any(|p| p.starts_with('*')) {
        format!(", {param}")
    } else {
        format!(", *, {param}")
    };
    format!("{}{add}{}", &line[..close], &line[close..])
}

/// J105-FM3: whether a CommonJS source assigns `exports` or `module.exports` (rewritten
/// `module$exports`) itself, so that neither is still the object the module's `this` is.
fn cjs_exports_rebound(text: &str) -> bool {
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

/// ADLC B3 (#27), R2.7: whether the text of an object method names `this`, `super`, `arguments`
/// or `new.target` (a word in a string or comment counts: the method is refused, never mis-bound).
/// J105-FM2: `names_receiver` without `new.target` (a function's is `undefined`, FM1 spec 5.6):
/// whether a function expression or a nested declaration names `this`, `super` or `arguments`.
fn names_receiver_fm2(text: &str) -> bool {
    let bytes = text.as_bytes();
    let word = |c: u8| c.is_ascii_alphanumeric() || c == b'_' || c == b'$' || c >= 0x80;
    ["this", "super", "arguments"].iter().any(|name| {
        let mut from = 0;
        while let Some(at) = text[from..].find(name) {
            let start = from + at;
            let end = start + name.len();
            if (start == 0 || !word(bytes[start - 1])) && (end == bytes.len() || !word(bytes[end]))
            {
                return true;
            }
            from = end;
        }
        false
    })
}

fn names_receiver(text: &str) -> bool {
    let bytes = text.as_bytes();
    let word = |c: u8| c.is_ascii_alphanumeric() || c == b'_' || c == b'$' || c >= 0x80;
    for name in ["this", "super", "arguments"] {
        let mut from = 0;
        while let Some(at) = text[from..].find(name) {
            let start = from + at;
            let end = start + name.len();
            if (start == 0 || !word(bytes[start - 1])) && (end == bytes.len() || !word(bytes[end]))
            {
                return true;
            }
            from = end;
        }
    }
    let mut from = 0;
    while let Some(at) = text[from..].find("new") {
        let start = from + at;
        let end = start + 3;
        if (start == 0 || !word(bytes[start - 1])) && text[end..].trim_start().starts_with('.') {
            return true;
        }
        from = end;
    }
    false
}

/// J105-AS1: the top-level parameters of a `def` line's parameter text, split at the commas no
/// bracket or string holds.
fn pm_split_params(params: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut depth = 0i32;
    let mut quote: Option<char> = None;
    let mut escaped = false;
    let mut cur = String::new();
    for c in params.chars() {
        if let Some(q) = quote {
            cur.push(c);
            if escaped {
                escaped = false;
            } else if c == '\\' {
                escaped = true;
            } else if c == q {
                quote = None;
            }
            continue;
        }
        match c {
            '\'' | '"' => {
                quote = Some(c);
                cur.push(c);
            }
            '(' | '[' | '{' => {
                depth += 1;
                cur.push(c);
            }
            ')' | ']' | '}' => {
                depth -= 1;
                cur.push(c);
            }
            ',' if depth == 0 => {
                out.push(cur.trim().to_string());
                cur.clear();
            }
            _ => cur.push(c),
        }
    }
    if !cur.trim().is_empty() {
        out.push(cur.trim().to_string());
    }
    out
}

/// J105-AS1: the arguments that hand a `def`'s parameters on, as they came, to a function of the
/// same parameters: `a, *rest, k=k` for `a=_JS_UNDEFINED, *rest, k=v`.
fn pass_params(params: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut keyword = false;
    for p in pm_split_params(params) {
        if p == "*" {
            keyword = true;
            continue;
        }
        if p.starts_with("**") {
            out.push(p);
            continue;
        }
        if let Some(rest) = p.strip_prefix('*') {
            out.push(format!(
                "*{}",
                rest.split([':', '=']).next().unwrap_or(rest).trim()
            ));
            keyword = true;
            continue;
        }
        let name = p.split([':', '=']).next().unwrap_or(&p).trim().to_string();
        if keyword {
            out.push(format!("{name}={name}"));
        } else {
            out.push(name);
        }
    }
    out
}

/// J105-AS1 (async-model.md 3.2): an async function of package mode. Its lowered `def` (at `head`)
/// becomes the body `_js_ab_<name>`, a generator when it awaits; the returned lines are the
/// function itself, under the same parameters, answering the promise `_js_async` (or, with no
/// `await`, `_js_async_sync`) makes. `method`: a class method's body is read through the class
/// that defines it (`__class__`), never a subclass's override.
/// J105-AS2: the runtime function of a timer global of package mode (`_async`).
fn pm_timer_global(name: &str) -> Option<&'static str> {
    Some(match name {
        "setTimeout" => "_js_p_set_timeout",
        "setInterval" => "_js_p_set_interval",
        "clearTimeout" | "clearInterval" => "_js_p_clear_timeout",
        "setImmediate" => "_js_p_set_immediate",
        "clearImmediate" => "_js_p_clear_immediate",
        "queueMicrotask" => "_js_p_queue_microtask",
        _ => return None,
    })
}

fn pm_async_wrap(head: &mut String, name: &str, yields: bool, method: bool) -> Vec<String> {
    let indent: String = head.chars().take_while(|c| *c == ' ').collect();
    let open = head.find('(').expect("a def line");
    let close = balanced_close(head, open).expect("a def line closes its parameters");
    let params = head[open + 1..close].to_string();
    let wrapper = head.clone();
    let body = format!("_js_ab_{name}");
    *head = head.replacen(&format!("def {name}("), &format!("def {body}("), 1);
    let args = pass_params(&params).join(", ");
    let callee = if method {
        format!("__class__.{body}")
    } else {
        body
    };
    let call = if yields {
        format!("_js_async({callee}({args}))")
    } else if args.is_empty() {
        format!("_js_async_sync({callee})")
    } else {
        format!("_js_async_sync({callee}, {args})")
    };
    vec![String::new(), wrapper, format!("{indent}    return {call}")]
}

/// J105-AS2 (async-model.md 6): an `async function*`'s `def` becomes its body `_js_ab_<name>`, a
/// generator, and `<name>` a `def` of the same parameters answering the async generator object
/// (`_js_p_agen`); the body starts at the first `next()`.
fn pm_agen_wrap(head: &mut String, name: &str, method: bool) -> Vec<String> {
    let indent: String = head.chars().take_while(|c| *c == ' ').collect();
    let open = head.find('(').expect("a def line");
    let close = balanced_close(head, open).expect("a def line closes its parameters");
    let params = head[open + 1..close].to_string();
    let wrapper = head.clone();
    let body = format!("_js_ab_{name}");
    *head = head.replacen(&format!("def {name}("), &format!("def {body}("), 1);
    let args = pass_params(&params).join(", ");
    vec![
        String::new(),
        wrapper,
        if method {
            format!("{indent}    return _js_p_agen(__class__.{body}({args}))")
        } else {
            format!("{indent}    return _js_p_agen({body}({args}))")
        },
    ]
}

/// J105-AS1: the first argument is an expression-bodied, non-async arrow: a callback lambda
/// (`callback`) where it is written. A block-bodied one is the `def` an arrow value is.
fn expr_arrow_first(args: &[Argument<'_>]) -> bool {
    matches!(
        args.first().and_then(|a| a.as_expression()).map(strip),
        Some(Expression::ArrowFunctionExpression(a)) if !a.r#async && a.body.as_expression().is_some()
    )
}
