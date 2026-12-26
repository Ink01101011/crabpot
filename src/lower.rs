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
use crate::dictionary;
use crate::pyfmt::{
    class_py_name, is_py_builtin, is_py_keyword, py_key, py_name, py_number, py_str, py_str_utf16,
};
use crate::types::{self, Assume, ClassInfo, DeclTy, Fact, Key, MODULE, Observed, TypeDecls};

// J105-GE1: the dictionary call sites (choosing and writing a row).
pub(crate) mod cjs_names;
pub(crate) mod kwattr;
mod local_class;
use local_class::local_class_binding;
mod accessor_pairs;
// J105-G1B (row 3): an array literal with a hole.
mod array_holes;
// J105-LMF4: a module-level `const` alias of a builtin, read in its dead zone.
mod alias_tdz;
mod dead_zone;
// J105-G1B (row 1): `Array.prototype`'s methods read as values.
mod builtin_values;
// J105-G1B (row 2): whose `arguments` a read is, from a function's tokens.
mod answers;
mod assign;
mod asyncs;
mod builtins;
mod calls;
mod classes;
mod code_words;
mod control;
mod decimals;
mod destructure;
mod early_reads;
mod facts;
mod field_names;
mod fn_arguments;
mod functions;
mod globals;
mod guarded_methods;
mod held;
mod hoisted_reads;
mod imports;
mod inline;
mod literals;
mod loops;
mod member_writes;
mod members;
mod module;
mod object_methods;
mod object_names;
mod operators;
mod order;
mod own_answers;
mod own_arrays;
mod patterns;
mod receiver;
mod receiver_flow;
mod reflect;
pub mod reflect_flow;
mod reflect_values;
mod regex;
mod regex_direct;
mod regex_properties;
mod rows;
mod scope;
mod static_methods;
mod temps;
mod tested;
mod text;
mod text_arrays;
use answers::*;
use assign::*;
use asyncs::*;
pub use asyncs::{
    async_members, async_names, export_answers_promise, held_stores, kept_py_name, promise_params,
    sync_methods,
};
use builtins::*;
use calls::*;
use classes::*;
pub use classes::{
    TopMethod, class_keys, constructors, generator_methods, imported_values, is_builtin_method,
    top_methods,
};
use control::*;
use facts::*;
use functions::*;
pub use functions::{TopFunction, generator_names, top_functions};
use globals::*;
use imports::*;
pub use imports::{
    ClassBase, ESM_DEFAULT_PY, IMPORTS_MARK, MODULE_EXPORTS_PY, ModuleExports, ModuleScan, Package,
    barrel_skips, class_bases, class_bases_in, close_re_exports, compiled_imports,
    default_export_name, export_aliases, exported_type_names, fn_decls, imported_modules,
    load_pure, origin_of, resolve_module, resolve_specifier, scan_module,
};
use inline::*;
use literals::*;
use loops::*;
use members::*;
use module::*;
pub use module::{import_lines, module_lets};
use operators::*;
use order::*;
pub use regex::translate_regex;
pub(crate) use regex::{ascii_pattern, group_depth, has_bad_control_escape};
pub(crate) use scope::pattern_names;
use scope::*;
use text::*;

use temps::{LogicalRight, Place, compound_op, is_logical, place, simple_place};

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
/// parameter's positional temporary (an array pattern's `true`: an object pattern parameter comes before it; an
/// object pattern's `true`: it has a default).
#[derive(Clone, Copy)]
enum PatternSource<'a, 'b> {
    Init(Option<&'a Expression<'b>>),
    /// The last: whom V8 names when it does not iterate (`param_said`).
    Param(&'a str, bool, Option<&'a str>),
    /// J105-MA2 (C09): a for-of item's temporary (V8 words its `null` / `undefined` as `.for`).
    /// J105-GY5: or the value a `catch` pattern takes apart (`.catch`).
    ForOf(&'a str, &'a str),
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

/// J105-GY5: when a pattern writes a binding that has a default.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Hold {
    /// At once, then the default over it: nothing else can read a function's `let` or `const` there.
    No,
    /// Once its value is whole: a function the default calls may read it (its dead zone).
    Module,
    /// The same, and a default may read any name of the pattern: a `var` has no dead zone.
    Var,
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
    /// J105-LM8b: always a `_JsSet` itself (`types::Fact::set`).
    is_set: bool,
    /// J105-LM8b: what the call answers unless its receiver has an own method of the name (`own_answers.rs`):
    /// proves nothing, and never part of the value's own fact.
    usual: Ret,
    /// J91-1: always a safe int (`types::Fact::int_`); set only with `is_num` and `is_double`.
    is_int: bool,
    /// J91-1: always an index (`types::Fact::idx`); set only with `is_int`.
    is_idx: bool,
    /// J105-PT98: made by counting (`types::Fact::count`); set only with `is_int`.
    is_count: bool,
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
    /// J105-PT94: an instance of an adapter row's class (`types::Fact::host`).
    host: Option<u32>,
    /// J105-PT94: a host's `walk`: a for-of iterates it as it stands. Never part of the value's own fact.
    walks: bool,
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
            set: self.is_set,
            int_: self.is_int && self.is_num && self.is_double,
            idx: self.is_idx && self.is_int && self.is_num && self.is_double,
            count: self.is_count && self.is_int && self.is_num && self.is_double,
            dec: false,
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
            host: self.host,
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
                || self.is_set
                || self.is_dict
                || self.is_bigint
                || self.host.is_some()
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
                self.is_set = true;
                self.is_int = true;
                self.is_idx = true;
                self.is_count = true;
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
                self.is_set |= f.set;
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
                self.is_count |= f.count;
                self.is_big |= f.big;
                self.is_bigint |= f.bigint || f.big;
                self.is_dict |= f.dict_;
                self.is_finite |= f.finite;
                self.canon |= f.canon;
                self.host = self.host.or(f.host);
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
            is_set: both.set,
            is_int: both.int_,
            is_idx: both.idx,
            is_count: both.count,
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
            host: both.host,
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
#[derive(Clone, Copy, Default, PartialEq)]
enum Ret {
    Bool,
    Str,
    /// Always a number (never `undefined`).
    Num,
    /// J87: always a `list` (the helper raises on any receiver it would not return one for).
    List,
    /// J87: `None` or a match array (`_js_m_exec`).
    Match,
    #[default]
    Any,
}

/// J105-NGX (NGR M1): a block binding named like an NG1 global: name, its scope's range, its function's range, span.
type BlockShadow = (String, (u32, u32), (u32, u32), Span);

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
    /// J105-LM8b: a file of the compile can make a Proxy (`proxies.rs`), so `Array.isArray(x)` is a call of
    /// `_js_is_array` (a proxy's IsArray, V8's TypeError for a revoked one) that proves no list, not the inline
    /// `isinstance(x, list)`. J105-RFX (RFR B4) asked it of the module's own text.
    pub proxies: bool,
    /// J105-GF2: a file of the compile can make an object with its own `Symbol.split` or one of its family
    /// (`symbols.rs`), which answers for `s.split(o)`.
    pub symbol_methods: bool,
    /// Method names declared by any class in any compiled module, and by the adapter classes.
    pub class_methods: HashSet<String>,
    /// J105-LM7c: builtin method names an object of some compiled module declares itself (a
    /// literal's property, `o.m = f`; `object_names.rs`), and whether some module writes one through
    /// a key not known, so that it may be any name. Filled by the lowering passes; only grows.
    pub object_methods: HashSet<(object_names::Owner, String)>,
    pub any_object_method: bool,
    /// J105-SY1 (row 5): the generator methods (`*m() {}`) of any class in any compiled module,
    /// by name: a call of one stands only where a generator function's may (a for-of's iterable,
    /// an array spread), whatever its receiver.
    pub generator_methods: HashSet<String>,
    /// GY1: the names of the generator methods some module holds a call of (`#m` a private one).
    pub held_methods: HashSet<String>,
    /// GY1: a generator of the unit yields inside `try ... finally`: every generator answers a generator
    /// object, and every loop closes the one it leaves early.
    pub gen_closes: bool,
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
    /// J105-OC3: by class key, the static methods kept apart from an instance member of the name, and
    /// every name an instance of some class has (`static_methods.rs`).
    pub apart_statics: BTreeMap<String, BTreeSet<String>>,
    pub instance_names: BTreeSet<String>,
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
    /// J105-G1CXd: the classes, by key, whose constructor may be called with a required argument
    /// missing (a class read as a value and constructed by code no type checker held to it): each
    /// parameter reads `undefined` then, as a function read as a value does (`Assume::fn_values`).
    pub short_ctors: HashSet<String>,
    /// J105-G1CXe: the functions, as (module path, name), another module of the unit hands on as a value a
    /// caller may call with fewer arguments than they declare.
    pub value_fns: HashSet<(String, String)>,
    /// J105-G1CXe: per module path, the span starts of the calls of a name whose value may be a class,
    /// which JS does not call without `new`.
    pub class_calls: HashMap<String, HashSet<u32>>,
    /// J105-RF1 (object model 2.3): the unit's rule-P plan, from the last lowering pass.
    pub reflect: std::sync::Arc<crate::reflect::Plan>,
    /// J105-AS1 (async-model.md 1.2): package mode, a compile with no host file: promises are
    /// `_JsPromise` values and every async function answers one (`_async.py`).
    pub promise_model: bool,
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
    /// J105-OC9: the class extends `Error` (through any compiled class): its `cause` is what the
    /// constructor's options gave, a member no class declares.
    error: bool,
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
    /// J105-PT2: the code of this function a returned async call may not stand in, and why
    /// (`Lowerer::open_guard`).
    guards: Vec<(Span, &'static str)>,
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
    /// ADLC B3 (#27), R2.24: the spans of the module's comments, delimiters included, in source
    /// order (`program.comments`), so a textual check can read code without them.
    comments: Vec<Span>,
    /// The words of the code, gathered when first asked for (`code_words.rs`).
    code_words: std::cell::OnceCell<code_words::CodeWords>,
    /// Where the lines of `src` start (`Lowerer::line_col`).
    lines: std::cell::OnceCell<crate::lines::Lines<'s>>,
    /// Each compiled class with the classes whose chain holds it (`Lowerer::chain_clashes`).
    chain_members: std::cell::OnceCell<HashMap<String, Vec<String>>>,
    pub refusals: Vec<Refusal>,
    /// Hoisted regex constants: translated pattern and whether it has the `g` flag, in first-use order.
    /// ADLC DR (#48, DR8.2): the literals that take the run-time RegExp path, `(source, flags)` in
    /// `dgimsuvy` order, hoisted as `_JS_REP_<n>` and deduplicated; J105-GY3: with the pattern whose
    /// properties are written out (`regex_properties`), if it has one.
    regex_programs: Vec<(String, String, Option<String>)>,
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
    /// J105-PT97: the `catch` handlers open here: what each caught, and the function (`rets`' depth) it is in.
    handlers: Vec<(String, usize)>,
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
    /// J105-NGX (NGR M1): block-scoped bindings named like a global J105-NG1 mapped (the `scoped-globals` list): the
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
    /// J105-GF7: the length of `renames` where each scope was entered (`mask_renames`).
    rename_depths: Vec<usize>,
    /// J105-FM2 (FM1 spec 8.3): the name of each named function expression being lowered, the
    /// Python name of its `def`, and the index its own scope has in `scopes`: inside it (and not
    /// shadowed there), the name is the function itself.
    self_names: Vec<(String, String, usize)>,
    /// J105-FM2 (FM1 spec 8.1): where each nested function declaration this lowering hoists
    /// starts (one at the top level of a function body, collected by `collect_stmt`).
    hoisted_fns: HashSet<u32>,
    /// J105-MYC2: the calls whose answer is only tested (`only_tested`).
    tested_calls: HashSet<Span>,
    /// J105-MYC2: the operands a compiled module would read too late (`note_late`).
    held: HashSet<Span>,
    /// J105-G1A (row 1): the function-local class declarations `collect_stmt` declared (by span
    /// start), and the one being lowered (`local_class`).
    local_classes: HashSet<u32>,
    local_class: Option<u32>,
    /// J105-G1A (row 2): the bindings an annotation types (but `any` / `unknown`), by scope owner.
    annotated: HashSet<DeclKey>,
    /// J105-G1A (row 1): each function-local class nothing reassigns, by its binding's scope
    /// owner, Python name and declaration (`site_at`), with its static methods (`local_ctor`,
    /// `local_static`).
    local_statics: HashMap<DeclKey, BTreeSet<String>>,
    /// J105-FM2 (FM1 spec 8.2): the function about to be made is a callback a builtin method
    /// calls before it returns and does not keep (`args_py`'s callback slot).
    sync_slot: bool,
    /// J105-FM2: the call whose arguments are being lowered is a builtin method's (no compiled
    /// class declares a method of its name), so its callback slot is a `sync_slot`.
    slot_sync: bool,
    rename_count: usize,
    /// J105-CP1: the end of the declaration `declare_pattern` is collecting.
    collect_decl_end: u32,
    /// J105-LMX1: the range of the value the declaration being read binds (`DeclSite::value`).
    collect_value: (u32, u32),
    /// J105-MYC2: and it is a function.
    collect_def: bool,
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
    /// J105-PT98: the module `const`s bound to a regex literal (`regex_direct.rs`, `decimals.rs`).
    regex_consts: HashMap<String, decimals::RegexConst>,
    /// J105-PT103: the locals `const m = P.exec(s)` read by literal index only, and their `P`.
    exec_consts: HashMap<Binding, String>,
    direct_tests: HashSet<Span>,
    /// J90-P: module-level `const` arrows `(v) => Object.entries(v)`, which `new Map(f(x))`
    /// reads as `new Map(Object.entries(x))`.
    entries_aliases: HashSet<String>,
    /// J105-FM4 (FM1 spec 7.1): `const` bindings of a builtin read as a value (`const O = Object`),
    /// by binding key: the builtin's name, whose facts (statics, `new`, `instanceof`) they carry.
    builtin_aliases: HashMap<Binding, String>,
    /// J105-FM4: module-level `const` names bound to a bare name (`const O = Object`).
    module_builtin_inits: HashMap<String, String>,
    /// J105-LMF4: which code may run before each module-level name is bound (`dead_zone.rs`).
    run_times: dead_zone::RunTimes,
    /// J105-LMX2: the blocks and the parameter lists being lowered whose names a function may read early.
    early_blocks: Vec<dead_zone::EarlyBlock>,
    early_params: Vec<dead_zone::EarlyParams>,
    /// J105-LMF4: the module-level `const` and class names some site reads there (for `_JS_TDZ_NAMES`).
    early_reads: BTreeSet<String>,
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
    /// J105-LM7c (`object_methods.rs`): the builtin method names an object of this module declares
    /// itself, and those a call here would answer differently for such an object.
    object_names: HashSet<(object_names::Owner, String)>,
    /// J105-LMF6 (`object_names.rs`): a key not known names a property of an object.
    any_object_name: bool,
    /// J105-LMF6 (`object_names.rs`): the bindings an object's computed key reads, and what each
    /// `const` of this module spells as a key, where its initializer says.
    key_reads: BTreeSet<Key>,
    const_keys: HashMap<Key, object_names::KeyText>,
    /// (each with how many kinds of owner it was known to have, `ModuleCtx::owners_of`).
    pub object_asks: HashMap<(String, bool), usize>,
    /// J105-LM7c: the parameters whose defaults are being lowered: their UTF-16 views are not
    /// written yet (`param_defaults`, `units_of`).
    viewless: Vec<Binding>,
    /// J105-MA3: each module-level `let` of another compiled module this one imports: (the
    /// declaring module's path, its source name, the import's span).
    pub let_imports: Vec<(String, String, Span)>,
    /// J87: non-exported module `const`s bound to an array literal: frozen unless a use escapes.
    frozen: HashSet<String>,
    /// J87: the module's interfaces and type aliases.
    types: TypeDecls,
    /// J87: the data fields a binding's annotation declares.
    declared: HashMap<DeclKey, BTreeSet<String>>,
    /// J103-CX: the sync-function properties a binding's annotation declares (`declared_sync`).
    declared_sync: HashMap<DeclKey, BTreeSet<String>>,
    /// J103-U5: a binding's declared type (its annotation, or what its initializer declares:
    /// `decl_of`).
    decl_tys: HashMap<DeclKey, DeclTy>,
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
    /// GY1: the `finally` blocks being lowered whose `try` yields: their function (its depth in `rets`) and
    /// how many jump frames stood open at their start.
    gen_finally: Vec<(usize, usize)>,
    /// GY1: what this lowering asks of every module of the unit (`ModuleCtx::note_generators`).
    pub gen_notes: GenNotes,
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
    static_method_super: Option<(String, bool)>,
    /// J105-OC8: that static method is a getter or a setter.
    static_accessor: bool,
    /// J105-OC8: the call `read_before` lowers as if no argument wrote the member.
    read_after: Option<Span>,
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
    /// J105-EV2: the next nested `def` is a `function*` expression (`gen_wrap`).
    next_gen: bool,
    /// J103-C1: the module-level names a call of which is an async call: the `async function`s
    /// this module declares or imports from a compiled module, and the adapter functions whose
    /// row says `promise = true`. Each may only be called, as the operand of `await`.
    async_fns: HashSet<String>,
    /// J103-C1: bindings (parameters, `const`s, `let`s) annotated with a function type answering
    /// a `Promise`: a call through one must be the operand of `await`; the value may be passed on.
    async_locals: HashSet<DeclKey>,
    /// J105-PT101: bindings annotated `string` (`string_receiver`).
    declared_strings: HashSet<DeclKey>,
    /// J103-C1: the call that is the operand of the `await` being lowered.
    awaited_call: Option<Span>,
    /// J105-PT101: the calls whose answer is iterated where it is made (`iterates`), and what iterates it.
    iterated: HashMap<Span, Iterated>,
    /// J105-PT105: the call that is the operand of a `yield*` whose value nothing reads.
    yielded: Option<Span>,
    /// J105-PT104: the Python names the module calls that nothing proves to hold a function, and the JavaScript
    /// name of each (`checked_callee`), for `_JS_CALLED`.
    called_names: BTreeMap<String, String>,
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
    promise_locals: HashSet<Binding>,
    /// J103-UM2: promise locals not yet observed in the block that declares them (name, indent,
    /// declaration).
    unconsumed: Vec<(Binding, usize, Span)>,
    /// J103-UM2: the kept function's `const f = async (...) => ...` locals (`async def`).
    kept_locals: HashSet<Binding>,
    /// J103-UX (F3, UM2 residual 3): the live-promise lists of the blocks being lowered (a block
    /// of a kept body that holds a promise in a `const`), innermost last; each promise local's
    /// list; and the next list's number.
    live_lists: Vec<String>,
    live_of: HashMap<Binding, String>,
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
    host_arrows: HashSet<Binding>,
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
    /// J105-LMF5: the receivers the program's own order proves defined (`lower/receiver_flow.rs`).
    solid_receivers: HashMap<u32, receiver_flow::Proof>,
    /// J105-LMF5b: the number of receivers bound where they are tested (`_js_o1`, ...).
    receiver_tmp: usize,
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
    /// J105-PT101: the arguments an adapter function takes (`AdapterTable::arities`), by its name here.
    host_arities: HashMap<String, Option<usize>>,
    /// J94-3P: the `const` bindings of a for-of over a proven `str`, each element one code point
    /// (Python iterates a `str` by code point, as a JS for-of does), so `ch.codePointAt(0)` is
    /// `ord(ch)`.
    code_points: HashSet<Binding>,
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
    /// J105-AS2: arrows handed to a timer global of package mode (`setTimeout(() => ..., d)`):
    /// each runs later, as a promise handler does (`handler`).
    timer_args: HashSet<Span>,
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
    typed_arrays: HashSet<Binding>,
    /// J89-3: `const` bindings of an array literal: a fresh array no parameter can alias.
    fresh_arrays: HashSet<Binding>,
    /// J105-LMX3 (`own_arrays.rs`): the blocks being lowered, and the fresh arrays nothing but their function's own
    /// code reaches.
    open_blocks: Vec<own_arrays::OpenBlock>,
    own_arrays: HashSet<Binding>,
    /// J105-PT103 (`text_arrays.rs`): the locals that hold an array nothing else reaches, and the parameters of module
    /// functions that are only read.
    text_arrays: HashSet<Key>,
    array_readers: HashSet<(String, usize)>,
    /// J105-PT103 (`guarded_methods.rs`): the `const x = this.f` a method's second body starts under proofs of.
    guarded_fields: HashMap<u32, Fact>,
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
    /// J105-LM8b: the temporaries of `own_answers.rs` (`_js_usual1`, ...), counted apart so that no other text moves.
    usual_tmp: usize,
    /// J105-LMF2: the same for the values a statement binds before its fast form (`bound_item`).
    item_tmp: usize,
    /// J105-LMF2: the name a `push` template's items are bound to and their text, evaluated before the
    /// template's: the statement takes it (`expr_statement`) and writes the binding first.
    item_first: Option<(String, String)>,
    /// J105-CFX2: each declaration-head for-of line written with `_js_for_of`, mapped to the same
    /// line without it. A guarded entry whose body differs from its typed body only there (the
    /// typed body proves the operand iterates) is still one body (J90-P2): the wrapped one, right
    /// for every value.
    for_of_raw: HashMap<String, String>,
    /// ADLC B3 (#27): the statements being lowered, innermost last: the span of each, and whether
    /// it may hold an update expression whose value is used (`update_expr`).
    stmt_spans: Vec<(Span, bool)>,
    /// J105-GF5: where the statement starts before which `pre` is written: a `def` made in it binds its defaults
    /// there, before anything the statement does (`loop_binds`).
    pre_from: u32,
    /// ADLC B3 (#27): lowering a module-level initializer (`module_init_expr`).
    module_init: bool,
    /// J105-OC1: the callback slot of the call being lowered belongs to a name some class declares too, whose own
    /// method takes any value there (`args_py`), and the code of the value it was given (`calls.rs`).
    slot_class: bool,
    slot_raw: Option<String>,
    /// J105-OC3: the callback being lowered may be kept by a method of the program and called with no argument
    /// (`Lowerer::own_may_keep`); taken by `args_py`, then by the arrow.
    slot_kept: bool,
    /// J105-OC3: the function-local class being lowered, and its static methods kept apart.
    local_apart: Option<(String, BTreeSet<String>)>,
    /// J105-OC1: something refused in a callback's lambda that the `def` of the same arrow can hold (`callback`).
    wants_def: bool,
    /// J105-GF4: while a concise arrow a method of the program's own may keep (`slot_kept`) is lowered as a lambda,
    /// how many scopes stood around it and whether it reads a binding of a loop, which only a `def` can bind.
    kept_open: Option<usize>,
    kept_loop: bool,
    /// J105-PF1: the bindings `kept_loop` found, and the call whose fused form is being lowered beside the call of an
    /// object's own method (`own_or_fused`).
    kept_names: BTreeSet<String>,
    fused_twin: Option<Span>,
    /// J105-OC1: in a class field's initializer, every place that spells a name the constructor binds too, and
    /// whether a function of the initializer binds it there (`field_names.rs`).
    field_tokens: Vec<field_names::Token>,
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
    /// J105-GY5: when the pattern being lowered writes its bindings.
    pattern_hold: Hold,
    /// J105-SC1: the declarations `declare_pattern` found shadowing an enclosing block's binding
    /// or a module-level name in the function being collected (`push_scope` renames them).
    shadow_sites: Vec<ShadowSite>,
    /// J105-SC1: the catch bindings of the handlers being collected (a block declaration of one's
    /// name shadows it).
    collect_catches: Vec<String>,
    /// J105-SCX (SCR B1): while a function made inside another is collected, the names its
    /// enclosing functions bind where it is made, and its source range: a declaration of such a
    /// name the function also reads outside the declaration's reach is a shadowing one.
    collect_params: HashSet<String>,
    /// J105-G1F: the text of the parameter defaults of the function being collected (`default_texts`).
    /// JS reads their names outside the body, so a binding the body makes of one is another.
    collect_defaults: String,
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
    captures: Vec<HeadCapture>,
    /// J105-SC1: the loop statement's source range, and a C-style `for`'s body's.
    span: (u32, u32),
    body: Option<(u32, u32)>,
    /// J105-SC1: where each write to a declaration of the loop stands (name, declaration end,
    /// position), and per capture of a `for (let ...;;)` head binding (name, declaration end, the
    /// function's span) the ranges of the loops between the head's loop and the function.
    assigned_at: Vec<(String, u32, u32)>,
    /// J105-GF4: the same for a write a callback called at once makes (`callback_writes`): the callback's start.
    callback_at: Vec<(String, u32, u32)>,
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
    /// J105-LMX1: the source range of the value it is bound to, where the name is not bound yet.
    value: (u32, u32),
    /// J105-MYC2: that value is a function, so the binding is a `def`.
    def: bool,
    /// Where the last block ends of this site and those before it (`DeclSite::order`).
    reach: u32,
}

impl DeclSite {
    /// `pos` stands in the declaration's own value (`const q = f(q)`).
    fn holds(&self, pos: u32) -> bool {
        self.value.0 <= pos && pos < self.value.1
    }

    /// The declaration a reference at `at` reaches: the innermost whose block holds it. Blocks
    /// nest or are disjoint and a name is never declared again in a block nested inside one that
    /// declares it (`shadowed binding`), so at most one per depth holds `at`.
    ///
    /// `sites` are in `order`, so those before `at` are read backwards, up to where none reaches `at`: what starts
    /// last of those that hold it is innermost.
    fn resolve(sites: &[DeclSite], at: u32) -> Option<&DeclSite> {
        let started = &sites[..sites.partition_point(|site| site.start <= at)];
        let mut found: Option<&DeclSite> = None;
        for site in started.iter().rev().take_while(|site| at < site.reach) {
            if found.is_some_and(|f| f.start != site.start) {
                break;
            }
            if at < site.end && found.is_none_or(|f| f.depth < site.depth) {
                found = Some(site);
            }
        }
        found
    }

    /// Puts the sites of a name in the order `resolve` reads.
    fn order(sites: &mut [DeclSite]) {
        sites.sort_by_key(|site| site.start);
        let mut reach = 0;
        for site in sites {
            reach = reach.max(site.end);
            site.reach = reach;
        }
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
    /// J105-GF4: which of them (and whether the catch binding) a function made in it that may outlive
    /// it reads or assigns (`note_kept`).
    kept: BTreeSet<String>,
    kept_catch: bool,
}

/// J105-LM7b: one binding, not every binding of its name: the key its facts are met under and where
/// its declaration's name starts (`Lowerer::binding_at`).
type Binding = (Key, u32);

/// J105-LM7b: the same for what a declaration's annotation or class says, whichever body (typed or
/// guarded) is lowered: the scope's owner, the name and where the declaration's name starts
/// (`Lowerer::declared_key`).
type DeclKey = (u32, String, u32);

/// J87: which function body a lowering is emitting.
#[derive(Clone, Copy)]
enum FnSource<'b, 'a> {
    Decl(&'b Function<'a>),
    Arrow(&'b ArrowFunctionExpression<'a>),
}

/// GY1: what a lowering finds out about the generators of the unit.
#[derive(Default)]
pub struct GenNotes {
    /// The functions of other modules, as (module path, name), whose generator it holds.
    functions: HashSet<(String, String)>,
    methods: HashSet<String>,
    closes: bool,
}

impl ModuleCtx {
    /// GY1: takes in what a module's lowering found; `true` when the unit must be lowered again with
    /// it. The sets only grow, so this ends.
    pub fn note_generators(&mut self, notes: &GenNotes) -> bool {
        let known = |ctx: &Self| (ctx.value_fns.len(), ctx.held_methods.len(), ctx.gen_closes);
        let before = known(self);
        self.value_fns.extend(notes.functions.iter().cloned());
        self.held_methods.extend(notes.methods.iter().cloned());
        self.gen_closes |= notes.closes;
        known(self) != before
    }
}

impl<'s> Lowerer<'s> {
    pub fn new(src: &'s str) -> Self {
        Self::with_ctx(src, ModuleCtx::default())
    }

    pub fn with_ctx(src: &'s str, ctx: ModuleCtx) -> Self {
        Self::with_assume(src, ctx, Assume::default())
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
        let first = self.comments.partition_point(|c| c.start < span.start);
        for c in self.comments[first..]
            .iter()
            .take_while(|c| c.start < span.end)
        {
            if c.end <= span.end {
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
        let saved_from = std::mem::replace(&mut self.pre_from, s.span().start);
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
                callback_at: Vec::new(),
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
            for (name, end, span, inner) in &frame.captures {
                let konst = frame.decls[name]
                    .iter()
                    .find(|d| d.end == *end)
                    .is_some_and(|d| d.is_const);
                let late = frame.callback_at.iter().any(|(n, e, at)| {
                    n == name
                        && e == end
                        && (*at > span.start || inner.iter().any(|(s, e)| s <= at && at < e))
                });
                if konst || !late && !frame.assigned.contains(&(name.clone(), *end)) {
                    continue;
                }
                self.ask_cell(name, *end);
                let why = format!("it reads `{name}`, a `let` the loop assigns after declaring it");
                self.refuse_loop_def(*span, &why);
            }
        }
        self.stmt_spans.pop();
        self.cur_indent = saved_indent;
        self.pre_from = saved_from;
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
            // J89-4a: in a generator, `return;` ends it. GY1: `return v` is `(v,)`, so that a
            // `null` is no `undefined` (`_js_gen_value`).
            Statement::ReturnStatement(r) if self.in_generator => {
                if self.leaves_gen_finally(None) {
                    self.refuse(r.span, GEN_FINALLY_REFUSAL);
                } else if let Some(arg) = &r.argument {
                    self.exit_wrap = true;
                    let value = self.expr(arg);
                    let value = self.ret_out(arg, value, false);
                    out.push(format!("{p}return ({},)", value.code));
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
                    self.note_tail_calls(arg);
                    self.exit_wrap = true;
                    self.exit_typed = own;
                    let value = self.expr(arg);
                    let value = self.ret_out(arg, value, own);
                    self.observe_return(value.fact());
                    self.unobserved_before(r.span);
                    let code = self.async_answer(arg, value);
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
            Statement::TryStatement(t) => {
                self.breaks.guards.push(guarded_by_try(t));
                self.try_stmt(t, indent, out);
                self.breaks.guards.pop();
            }
            Statement::SwitchStatement(sw) => self.switch(sw, indent, out),
            Statement::ThrowStatement(t) => {
                let value = self.expr(&t.argument);
                self.unobserved_before(t.span);
                if let Some((caught, depth)) = self.handlers.last()
                    && *depth == self.rets.len()
                {
                    out.push(format!("{p}raise _js_over({caught}, {})", value.code));
                } else if self.is_error_construction(&t.argument) {
                    out.push(format!("{p}raise {}", value.code));
                } else {
                    out.push(format!("{p}raise _js_throw({})", value.code));
                }
            }
            Statement::ForOfStatement(f) => {
                if self.ctx.gen_closes {
                    self.breaks.guards.push(guarded_by_loop(f));
                }
                self.for_of(f, indent, out);
                if self.ctx.gen_closes {
                    self.breaks.guards.pop();
                }
            }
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

    /// An expression in a condition slot: a Python bool, through `_js_truthy` unless it already is.
    fn condition(&mut self, e: &Expression<'_>) -> String {
        self.allow_async_read(e);
        self.only_tested(e);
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
        self.note_late(e);
        let value = self.expr_inner(e);
        let value = self.in_register(e.span(), value);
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
                        is_count: is_int && n.value <= crate::types::COUNT_START as f64,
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
                if self.holds(&self.host_arrows, id) {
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
                if self.is_async_local(id) && self.kept_escape.contains(&id.span) {
                    return self.refuse(id.span, KEPT_BINDING_ESCAPE_REFUSAL);
                }
                // J103-UM2: a kept function's async arrow is only ever called; its promise held in
                // a const is read only where it is observed.
                if self.holds(&self.kept_locals, id) {
                    return self.refuse(id.span, "async function used as a value (it may only be called, as the operand of await)");
                }
                if self.holds(&self.promise_locals, id) {
                    if !self.promise_slots.contains(&id.span) {
                        return self.refuse(id.span, PROMISE_LOCAL_READ_REFUSAL);
                    }
                    self.consume_local(id);
                    // J103-UX (F3): observed here, so out of its block's live list.
                    let binding = self.binding_at(name, id.span.start);
                    if let Some(list) = binding.and_then(|b| self.live_of.get(&b)).cloned() {
                        let held = self.resolve(name, id.span);
                        return Py::atom(format!("_js_seen({list}, {})", held.code));
                    }
                }
                // J103-C1: an async function (or a Promise adapter) is only ever called, so every
                // call of it is seen and awaited; `Promise` itself is not in the subset.
                // J105-PT3: or, erased, handed to a Promise-callable binding, member or parameter.
                if !self.is_scoped(name)
                    && self.async_fns.contains(name)
                    && !self.ctx.promise_model
                    && !(self.erases_values() && self.async_read_ok.contains(&id.span))
                {
                    return self.refuse(id.span, "async function used as a value (it may only be called, as the operand of await)");
                }
                // J103-CX: a Promise-callable binding is not aliased, stored or handed on unseen.
                // J105-AS2: in package mode it is an ordinary function value.
                if !self.ctx.promise_model
                    && self.is_async_local(id)
                    && !self.async_read_ok.contains(&id.span)
                {
                    return self.refuse(id.span, ASYNC_BINDING_REFUSAL);
                }
                if name == "Promise" && self.names_global(name) {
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
                self.only_tested(&c.test);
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
            Expression::StaticMemberExpression(m)
                if !m.optional
                    && m.property.name == "url"
                    && matches!(strip(&m.object), Expression::ImportMeta(_)) =>
            {
                self.import_meta_url(m.span)
            }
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
                    if let Expression::CallExpression(c) = strip(&a.argument)
                        && let Some(crossed) = self.value_call(&c.callee, &value)
                    {
                        return crossed;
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
                        Py::atom(format!("(await {})", value.at(ATOM)))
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
            Expression::YieldExpression(y) if self.in_generator && y.delegate => {
                match self.yield_all(y, true) {
                    Some(code) => Py::atom(format!("_js_gen_value((yield from {code}))")),
                    None => Py::atom("None"),
                }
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
            Expression::ImportMeta(m) => self.refuse(m.span, IMPORT_META_REFUSAL),
            other => self.refuse(other.span(), "expression"),
        }
    }

    /// J105-PT6: `import.meta.url` is what the host's row of that name answers for this module's source path (as
    /// the generated header prints it): where a module's file stands is a fact of the host's package, not of the
    /// TypeScript. No row, no answer.
    fn import_meta_url(&mut self, span: Span) -> Py {
        let row = self.ctx.adapters.global("import.meta.url");
        let Some(row) = row.filter(|a| a.kind == AdapterKind::Function) else {
            return self.refuse(span, IMPORT_META_REFUSAL);
        };
        self.imports
            .entry(self.ctx.adapter_module.clone())
            .or_default()
            // Under a name of the compiler's own: a parameter or a local may be called what the row's is.
            .insert(format!("{} as _js_import_meta_url", row.py_name));
        Py {
            is_str: row.contract == Some(Contract::Str),
            ..Py::atom(format!("_js_import_meta_url({})", py_str(&self.ctx.path)))
        }
    }
}

/// J105-PT6: `import.meta` in any other use, or with no row for it.
const IMPORT_META_REFUSAL: &str =
    "import.meta (only a read of import.meta.url, through the host's [[adapter]] row of that name)";

// -------------------------------------------------------------------- J86: modules and classes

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
    /// J105-PT104: how many parameters a method has, and whether a rest parameter follows them.
    takes: Option<(usize, bool)>,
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

/// J105-PT104: what iterates the answer of a call (`iterates`).
#[derive(Clone, Copy, PartialEq)]
enum Iterated {
    /// A helper the call is the first argument of, `_js_for_of(f(), "f", True)`: the failed call's bytecode says so.
    Helper,
    /// Something else: the program says so at the call.
    Held,
    /// A `for await`.
    Awaited,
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

/// Which builtins a load-pure module may read a constant of (`load_pure`).
#[derive(Clone, Copy)]
struct Builtins {
    number: bool,
    math: bool,
}

/// J105-MA2 (#52): an item's lines split by when Python runs them: at module time (a statement,
/// a `def` or `class` header, a class body's own statements) or when a function is called (the
/// body of each module-level `def`, by name; every method of each class, by the class's name).
#[derive(Default)]
struct ItemParts {
    now: String,
    bodies: Vec<(String, String)>,
}

fn pad(indent: usize) -> String {
    "    ".repeat(indent)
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
