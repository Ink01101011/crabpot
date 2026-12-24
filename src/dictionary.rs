//! The meaning dictionary (`docs/compiler/dictionary.md`, v1): what a JS phrase means and how Python
//! says it, as data. The core layer is every `dictionary/**/*.toml` file of this repository, embedded
//! in the binary (`CORE_FILES`); a file holds `[[meaning]]` rows and `[[names]]` lists.
//!
//! This module reads the rows (the serde schema of the spec's section 2), checks them (the FIXED guard
//! vocabulary of section 3, the specificity and ambiguity rules of section 4.3, the schema errors of
//! 4.3 rule 5) and indexes them for the lowering. It never chooses a meaning from types: the lowering
//! (`lower.rs`) does, through the lookups below. Every load error is one line,
//! `crabpot: dictionary: <file>: ...`, and stops the compile (exit 2, `cli.rs`).
//!
//! The lookups `method`, `static_call` and `global_call` answer the row WITHOUT a guard (`when`) for
//! the phrase (the migrated rows of the five former `lower.rs` tables are all unguarded). J105-GE1:
//! `select` is the guard evaluator of spec 3 and 4.3: given what the lowering proved at a call site
//! (`Site`), it answers the most specific row whose guard holds there, guarded, unguarded or
//! `status = "refuse"`; the lowering's dictionary call sites go through it (`lower/rows.rs`).

use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::LazyLock;

use serde::Deserialize;

pub mod facts;
pub mod template;

/// The Node version every core proof runs on (spec 2.1 `node`, 5.3).
pub const NODE: &str = "26.13.0";

/// The only flag a row's proof may run Node with (spec 2.1 `node_flags`).
const CODEGEN_FLAG: &str = "--disallow-code-generation-from-strings";

/// The operators an `emit = "binop"` row may write (spec 2.3).
const BINOPS: &[&str] = &[
    "==", "!=", "<", "<=", ">", ">=", "+", "-", "*", "is", "is not",
];

/// The load error of a `binop` row whose guard does not prove what Python's operator needs.
const BINOP_OPERANDS: &str = "emit = \"binop\" needs an op: row with when.args proving both operand types (one proven string is enough for == on op:=== and != on op:!==)";

/// J105-LM5d (driver ruling 2026-12-24): a `binop` row of strict equality with ONE operand guarded as a string.
/// Python never equates a `str` with a value of another type, and neither does `===`; `==` does (`"1" == 1`).
fn one_string(js: &str, py: &str, guard: &Guard) -> bool {
    matches!((js, py), ("op:===", "==") | ("op:!==", "!="))
        && (0..2).any(|i| guard.arg_values(i) == V_STR)
}

/// J105-LM7: the methods whose core rows with a `when.receiver` type are FAST FORMS (`Meaning::fast`):
/// what the phrase's general row means, said in fewer steps for a receiver proven that type.
/// `fast_method` (`lower/builtins.rs`) asks for them once the lowering has lowered the operands its
/// own way, so they do not make the phrase a typed one (`Dictionary::typed`).
const FAST_METHODS: &[&str] = &[
    "codePointAt",
    "endsWith",
    "includes",
    "indexOf",
    "join",
    "push",
    "replace",
    "slice",
    "split",
    "startsWith",
    "toString",
];

/// J105-OP1: the operators an `op:<operator>` row may name (spec 2.2), how many operands each takes,
/// and whether the lowering consults its rows. `unary+` is the prefix `+x` (spec 3: a unary
/// operator's operand is `args[0]`), `truthy` is ToBoolean wherever a value is tested (`if`, `!`,
/// `?:`, a loop's test). J105-LM0c (O): an operator not consulted yet has no site that asks
/// `pick_op`; the unit that adds one (LM5, LM10) sets its flag.
pub const OPERATORS: &[(&str, usize, bool)] = &[
    ("==", 2, true),
    ("!=", 2, true),
    ("unary+", 1, true),
    ("void", 1, true),
    ("truthy", 1, true),
    // J105-BIX: `**` (row `op.pow`).
    ("**", 2, true),
    ("instanceof", 2, true),
    ("===", 2, true),
    ("!==", 2, true),
    ("??", 2, true),
    ("&&", 2, true),
    ("||", 2, true),
    ("typeof", 1, true),
    ("delete", 1, true),
    ("unary-", 1, true),
    ("~", 1, true),
    ("!", 1, true),
    ("<", 2, true),
    ("<=", 2, true),
    (">", 2, true),
    (">=", 2, true),
    ("+", 2, true),
    ("-", 2, true),
    ("*", 2, true),
    ("/", 2, true),
    ("%", 2, true),
    ("&", 2, true),
    ("|", 2, true),
    ("^", 2, true),
    ("<<", 2, true),
    (">>", 2, true),
    (">>>", 2, true),
];

/// J105-OP1: how many operands the operator `op` (without `op:`) takes; `None` for one no row may
/// name.
pub fn operands_of(op: &str) -> Option<usize> {
    OPERATORS
        .iter()
        .find(|(o, _, _)| *o == op)
        .map(|(_, n, _)| *n)
}

/// J105-LM0c (O): the lowering asks for the rows of the operator `op` (without `op:`).
pub fn consulted(op: &str) -> bool {
    OPERATORS.iter().any(|(o, _, asked)| *o == op && *asked)
}

/// J105-OP1: a row of an operator the lowering does not consult would load and be ignored.
fn not_consulted(js: &str) -> String {
    let known: Vec<&str> = OPERATORS
        .iter()
        .filter(|(_, _, asked)| *asked)
        .map(|(o, _, _)| *o)
        .collect();
    format!(
        "js {js:?}: the lowering consults only the operators {}",
        known.join(" ")
    )
}

/// The prototypes a `builtin-methods` list may name (spec 2.6).
const PROTOS: &[&str] = &[
    "String", "Array", "Map/Set", "RegExp", "Number", "Function", "Object", "Buffer",
];

/// The core layer: every file under `dictionary/`, by its path below `dictionary/`, embedded.
/// `tests/dictionary.rs` checks that every `*.toml` file there is listed.
pub const CORE_FILES: &[(&str, &str)] = &[
    (
        "ecma/array.toml",
        include_str!("../dictionary/ecma/array.toml"),
    ),
    (
        "ecma/buffer.toml",
        include_str!("../dictionary/ecma/buffer.toml"),
    ),
    (
        "ecma/collection.toml",
        include_str!("../dictionary/ecma/collection.toml"),
    ),
    (
        "ecma/date.toml",
        include_str!("../dictionary/ecma/date.toml"),
    ),
    (
        "ecma/function.toml",
        include_str!("../dictionary/ecma/function.toml"),
    ),
    (
        "ecma/global.toml",
        include_str!("../dictionary/ecma/global.toml"),
    ),
    (
        "ecma/json.toml",
        include_str!("../dictionary/ecma/json.toml"),
    ),
    (
        "ecma/math.toml",
        include_str!("../dictionary/ecma/math.toml"),
    ),
    (
        "ecma/names.toml",
        include_str!("../dictionary/ecma/names.toml"),
    ),
    (
        "ecma/number.toml",
        include_str!("../dictionary/ecma/number.toml"),
    ),
    (
        "ecma/object.toml",
        include_str!("../dictionary/ecma/object.toml"),
    ),
    (
        "ecma/operator.toml",
        include_str!("../dictionary/ecma/operator.toml"),
    ),
    (
        "ecma/reflect.toml",
        include_str!("../dictionary/ecma/reflect.toml"),
    ),
    (
        "ecma/regexp.toml",
        include_str!("../dictionary/ecma/regexp.toml"),
    ),
    (
        "ecma/string.toml",
        include_str!("../dictionary/ecma/string.toml"),
    ),
    (
        "ecma/symbol.toml",
        include_str!("../dictionary/ecma/symbol.toml"),
    ),
    ("ecma/url.toml", include_str!("../dictionary/ecma/url.toml")),
    // J105-G1B: the first `node:` row group of the core (J105-MO1's seam).
    (
        "node/crypto.toml",
        include_str!("../dictionary/node/crypto.toml"),
    ),
];

/// What the compiler may assume of a row's answer (spec 2.1 `returns`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Returns {
    Boolean,
    String,
    Number,
    Array,
    Match,
    Any,
    Function,
    /// J105-LM0a (R1): always `undefined` (`_JS_UNDEFINED`).
    Undefined,
    /// J105-LM0a (R1): always a BigInt (a `_JsBigInt` itself).
    Bigint,
    /// J105-LM0a (R1): an object of the prototype model (a prototype, a stand-in): never a
    /// primitive, never `null` or `undefined`; the site claims no Python type.
    Proto,
    /// J105-LM0a (R1): of the receiver's JS type (`typeof`), on method rows only.
    Same,
    /// J105-LM8 (R): of an array receiver, an array whose every element is an element of it (`.sort`);
    /// of any other receiver, nothing is claimed.
    #[serde(rename = "same-as-receiver")]
    SameAsReceiver,
    /// J105-LM8 (R): of a Map receiver, one of its values or `undefined` (`.get`); of any other
    /// receiver, nothing is claimed.
    #[serde(rename = "element-of-receiver")]
    ElementOfReceiver,
    /// J105-LM8 (R): an array without holes whose every element is a string (`.split` of a string).
    #[serde(rename = "array-of-string")]
    ArrayOfString,
}

/// J105-LM0c (I): `returns` as a row writes it: a kind, or `"index"`, which is the kind `number`
/// with one more fact (an integer 0..=2^52), so the rest of the compiler reads it as a number.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct RawReturns {
    kind: Returns,
    index: bool,
}

impl<'de> Deserialize<'de> for RawReturns {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        use serde::de::{Error, IntoDeserializer, value};
        let text = String::deserialize(d)?;
        if text == "index" {
            return Ok(RawReturns {
                kind: Returns::Number,
                index: true,
            });
        }
        let kind: Result<Returns, value::Error> =
            Returns::deserialize(text.as_str().into_deserializer());
        kind.map(|kind| RawReturns { kind, index: false })
            .map_err(|e| D::Error::custom(format!("{e}, `index`")))
    }
}

impl Returns {
    /// The `returns` value as written in a row.
    pub fn name(self) -> &'static str {
        match self {
            Returns::Boolean => "boolean",
            Returns::String => "string",
            Returns::Number => "number",
            Returns::Array => "array",
            Returns::Match => "match",
            Returns::Any => "any",
            Returns::Function => "function",
            Returns::Undefined => "undefined",
            Returns::Bigint => "bigint",
            Returns::Proto => "proto",
            Returns::Same => "same",
            Returns::SameAsReceiver => "same-as-receiver",
            Returns::ElementOfReceiver => "element-of-receiver",
            Returns::ArrayOfString => "array-of-string",
        }
    }

    /// J105-LM0a (R1): `dict verify` checks Node's answers against this kind (`admits`).
    pub fn checked(self) -> bool {
        self != Returns::Any
    }

    /// J105-LM0a (R1, spec 5.3): whether Node's answer `canon` (the harness's canonical text, the
    /// answer of a case whose body is the row's own expression) is of the kind this `returns`
    /// declares; `receiver` is the case's receiver's value class (`V_*`), for `same`. `None`: the
    /// kind claims nothing (`any`; J105-LMF3: every other is checked), or the answer says nothing of it
    /// (a throw).
    pub fn admits(self, canon: &str, receiver: Option<u16>) -> Option<bool> {
        let got = typeof_canon(canon)?;
        Some(match self {
            Returns::Undefined => got == "undefined",
            Returns::Bigint => got == "bigint",
            Returns::Proto => matches!(got, "object" | "function") && canon != "null",
            Returns::Same => got == typeof_class(receiver?)?,
            Returns::Boolean | Returns::String | Returns::Number | Returns::Function => {
                got == self.name()
            }
            // The runtime answers a builtin iterator (`.keys()`) as a list.
            Returns::Array => canon.starts_with('[') || canon == "Iterator{}",
            Returns::Match => canon.starts_with('[') || canon == "null",
            Returns::ArrayOfString => canon.starts_with('['),
            // J105-LM8: of an array it is an array; the rest of the claim, and all of it of a
            // Map's, is what the row's fact cases ask (`dictverify/facts.rs`).
            Returns::SameAsReceiver if receiver? == V_ARRAY => canon.starts_with('['),
            Returns::SameAsReceiver | Returns::ElementOfReceiver => return None,
            Returns::Any => return None,
        })
    }
}

/// J105-LM0a (R1): JS's `typeof` of the value the harness printed as `canon`
/// (`scripts/corpus/node_driver.mjs` `canon`); `None` for a throw.
pub fn typeof_canon(canon: &str) -> Option<&'static str> {
    if canon.starts_with("throw(") {
        return None;
    }
    let number = |t: &str| {
        let t = t.strip_prefix('-').unwrap_or(t);
        t == "Infinity"
            || t == "NaN"
            || t.starts_with(|c: char| c.is_ascii_digit()) && t.parse::<f64>().is_ok()
    };
    Some(match canon {
        "undefined" => "undefined",
        "null" => "object",
        "true" | "false" => "boolean",
        "<function>" => "function",
        "<symbol>" => "symbol",
        t if t.starts_with('"') => "string",
        t if t.strip_suffix('n').is_some_and(|d| {
            let d = d.strip_prefix('-').unwrap_or(d);
            !d.is_empty() && d.chars().all(|c| c.is_ascii_digit())
        }) =>
        {
            "bigint"
        }
        t if number(t) => "number",
        _ => "object",
    })
}

/// J105-LM0c (I): the harness printed `canon` for an integer 0..=2^52 (`-0` is none).
fn is_index(canon: &str) -> bool {
    canon.bytes().all(|b| b.is_ascii_digit())
        && canon
            .parse::<u64>()
            .is_ok_and(|n| n <= crate::types::IDX_MAX)
}

/// J105-LM0a (R1): JS's `typeof` of every value of the value classes `class` (`V_*`), if they share
/// one (`None` for a class set that holds two kinds, or values no type names).
fn typeof_class(class: u16) -> Option<&'static str> {
    let number = V_INDEX | V_INT | V_FINITE_FLOAT | V_NONFINITE;
    let object = V_ARRAY | V_MAP | V_OBJECT | V_MATCH | V_NULL;
    let kinds: [(u16, &str); 5] = [
        (V_STR, "string"),
        (number, "number"),
        (V_BOOL, "boolean"),
        (V_BIGINT, "bigint"),
        (V_UNDEF, "undefined"),
    ];
    if class != 0 && class & !object == 0 {
        return Some("object");
    }
    kinds
        .iter()
        .find(|(k, _)| class != 0 && class & !k == 0)
        .map(|(_, name)| *name)
}

/// A row's status (spec 2.1, section 6): nothing else exists.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Status {
    Verified,
    Refuse,
}

/// How a site is written (spec 2.3).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Emit {
    Call,
    Value,
    Binop,
    /// J105-LM5d: `not py(operands)`, an operator row only.
    Not,
    /// J105-LM7 (T): `py` is a text of the fixed list `template::TEMPLATES`.
    Template,
}

/// Where the phrase stands (spec 3 `position`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Position {
    Call,
    Statement,
    Value,
    New,
}

/// A guard's type name (spec 3), each the set of values its `types.rs` fact holds of.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Type {
    String,
    Number,
    Float,
    Int,
    Index,
    FiniteNumber,
    Boolean,
    Bigint,
    Array,
    Map,
    Object,
    Match,
    Null,
    Undefined,
    Defined,
    Any,
}

// The value classes the type names are sets of (spec 3, corrected in J105-DX2: implication is set
// inclusion, overlap is a common value).
pub const V_STR: u16 = 1;
pub const V_INDEX: u16 = 1 << 1; // an int in 0..2^52
pub const V_INT: u16 = 1 << 2; // any other int within +-2^53
pub const V_FINITE_FLOAT: u16 = 1 << 3;
pub const V_NONFINITE: u16 = 1 << 4; // NaN, +-Infinity (floats)
pub const V_BOOL: u16 = 1 << 5;
pub const V_BIGINT: u16 = 1 << 6;
pub const V_ARRAY: u16 = 1 << 7;
pub const V_MAP: u16 = 1 << 8;
pub const V_OBJECT: u16 = 1 << 9;
pub const V_MATCH: u16 = 1 << 10; // a match array (not `None`)
pub const V_NULL: u16 = 1 << 11;
pub const V_UNDEF: u16 = 1 << 12;
// Bit 13: anything no type names (a function, a class instance, ...), only in `defined` and `any`.
pub const V_ALL: u16 = (1 << 14) - 1;

impl Type {
    fn values(self) -> u16 {
        match self {
            Type::String => V_STR,
            Type::Number => V_INDEX | V_INT | V_FINITE_FLOAT | V_NONFINITE,
            Type::Float => V_FINITE_FLOAT | V_NONFINITE,
            Type::Int => V_INDEX | V_INT,
            Type::Index => V_INDEX,
            Type::FiniteNumber => V_INDEX | V_INT | V_FINITE_FLOAT,
            Type::Boolean => V_BOOL,
            Type::Bigint => V_BIGINT,
            // J105-DXX (DXR M3): a match array is an array (`_JsMatchArray(list)`; Node:
            // `Array.isArray(/a/.exec("a"))` is true), so `array` covers it.
            Type::Array => V_ARRAY | V_MATCH,
            Type::Map => V_MAP,
            Type::Object => V_OBJECT,
            Type::Match => V_MATCH | V_NULL,
            Type::Null => V_NULL,
            Type::Undefined => V_UNDEF,
            Type::Defined => V_ALL & !(V_NULL | V_UNDEF),
            Type::Any => V_ALL,
        }
    }

    fn name(self) -> &'static str {
        match self {
            Type::String => "string",
            Type::Number => "number",
            Type::Float => "float",
            Type::Int => "int",
            Type::Index => "index",
            Type::FiniteNumber => "finite-number",
            Type::Boolean => "boolean",
            Type::Bigint => "bigint",
            Type::Array => "array",
            Type::Map => "map",
            Type::Object => "object",
            Type::Match => "match",
            Type::Null => "null",
            Type::Undefined => "undefined",
            Type::Defined => "defined",
            Type::Any => "any",
        }
    }
}

/// A literal guard's kind (spec 3 `literal`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum LitKind {
    String,
    Number,
    Boolean,
    Null,
}

impl LitKind {
    pub fn values(self) -> u16 {
        match self {
            LitKind::String => Type::String.values(),
            LitKind::Number => Type::Number.values(),
            LitKind::Boolean => Type::Boolean.values(),
            LitKind::Null => Type::Null.values(),
        }
    }
}

/// A literal's value: strings by code unit, numbers as doubles (`-0` is not `0`).
#[derive(Clone, Debug, PartialEq)]
pub enum LitValue {
    Str(String),
    /// The double's bits.
    Num(u64),
    Bool(bool),
}

// ---- the file schema (spec 2.1, 2.6, 3): unknown keys are load errors -------------------------

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawLiteral {
    arg: i64,
    kind: LitKind,
    value: Option<toml::Value>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawWhen {
    receiver: Option<Type>,
    args: Option<Vec<Type>>,
    arity: Option<Vec<toml::Value>>,
    literal: Option<Vec<RawLiteral>>,
    position: Option<Position>,
    spread: Option<bool>,
    /// J105-LM0c (O): `op:` rows only: the left operand's type (a binary operator), the operand's
    /// (a unary one), and the global `x instanceof <right>` names.
    left: Option<Type>,
    operand: Option<Type>,
    right: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawMeaning {
    id: String,
    js: String,
    when: Option<RawWhen>,
    py: Option<String>,
    emit: Option<Emit>,
    arity: Option<Vec<toml::Value>>,
    returns: Option<RawReturns>,
    callback: Option<i64>,
    protos: Option<Vec<String>>,
    node: Option<String>,
    node_flags: Option<Vec<String>>,
    proof: Option<String>,
    status: Status,
    why: String,
    warn: Option<String>,
    #[serde(rename = "override")]
    override_: Option<bool>,
    /// J105-LM0a (B): Python literals written before the call's arguments. J105-LM5c: on an
    /// `op:instanceof` row with `when.right`, the right operand's word.
    bind: Option<Vec<String>>,
    /// J105-LM1b (K): the helper of the builtin named as a callback (`xs.map(String)`).
    as_callback: Option<String>,
    /// J105-LM8 (R): the answer is an array nothing else holds.
    fresh: Option<bool>,
    own_method: Option<bool>,
    own_symbol: Option<bool>,
    /// J105-LM8 (R3): what the predicate proves of an argument where it holds.
    narrows: Option<facts::Narrows>,
    /// J105-LMF6: the argument counts with which the helper hands a plain object's own method every argument.
    own_args: Option<Vec<toml::Value>>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum NamesKind {
    BuiltinMethods,
    ObjectPrototype,
    ReservedGlobals,
    /// J105-LM0c (N): every identifier-named property of `globalThis` and its prototype chain.
    NodeGlobals,
    /// J105-LM0c (N): globals a kept block binding may shadow (J105-NGX).
    ScopedGlobals,
    /// J105-LM0c (N): the array methods whose second argument is the callback's `this`.
    ThisArgCallbacks,
    /// J105-LM0c (N): `String.prototype`'s HTML methods (Annex B).
    LegacyHtml,
    /// J105-LM0c (N): builtin constants (`Math.PI`) and calls (`Array.isArray()`) with no effect.
    PureBuiltins,
}

impl NamesKind {
    /// The `kind` value as written in a list.
    pub fn name(self) -> &'static str {
        match self {
            NamesKind::BuiltinMethods => "builtin-methods",
            NamesKind::ObjectPrototype => "object-prototype",
            NamesKind::ReservedGlobals => "reserved-globals",
            NamesKind::NodeGlobals => "node-globals",
            NamesKind::ScopedGlobals => "scoped-globals",
            NamesKind::ThisArgCallbacks => "this-arg-callbacks",
            NamesKind::LegacyHtml => "legacy-html",
            NamesKind::PureBuiltins => "pure-builtins",
        }
    }
}

/// J105-LM0c (N): the namespaces a `pure-builtins` name may stand in (`dict verify` reads and calls
/// the names, so none may reach the host).
const PURE_NAMESPACES: &[&str] = &["Array", "Math", "Number", "Object", "String"];

/// J105-LM0c (N): a `pure-builtins` name: `Ns.name` (a constant) or `Ns.name()` (a call).
fn pure_builtin_name(name: &str) -> bool {
    name.strip_suffix("()")
        .unwrap_or(name)
        .split_once('.')
        .is_some_and(|(ns, member)| PURE_NAMESPACES.contains(&ns) && is_ident(member))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawNames {
    kind: NamesKind,
    proto: Option<String>,
    names: Vec<String>,
    node: String,
}

// ---- the checked rows -------------------------------------------------------------------------

/// What a row's `js` names (spec 2.2).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Js {
    /// `.name`: a method of any receiver.
    Method(String),
    /// `Ns.name`: a member of a builtin namespace global.
    Static(String, String),
    /// `name`: a global.
    Global(String),
    /// `op:<operator>`.
    Op(String),
    /// J105-MO1 (C02): `node:<module>.<name>`, the export `name` of the Node builtin module
    /// `node:<module>`, read through an import (`import { name } from 'node:<module>'`). Its rows live
    /// in the row group `node/<module>.toml` only.
    Node(String, String),
}

/// One argument's guard: its value classes and its literal (kind, value).
type ArgGuard = (u16, Option<(LitKind, Option<LitValue>)>);

/// A guard, normalized (spec 3): a missing key is the weakest constraint.
#[derive(Clone, Debug, PartialEq)]
pub struct Guard {
    /// The receiver's value classes (`V_ALL` = unconstrained).
    receiver: u16,
    /// Per argument: its value classes (from `args` and a literal's kind) and its literal.
    args: BTreeMap<usize, ArgGuard>,
    /// `arity`, `max` `usize::MAX` for `"inf"`.
    arity: (usize, usize),
    /// `None` on `op:` rows, else `call` by default.
    position: Option<Position>,
    /// `spread = false`.
    no_spread: bool,
    /// J105-LM0c (O): the global the right operand of `op:instanceof` names (`when.right`).
    right: Option<String>,
    /// J105-GE1: the guard has a `receiver` or `args` key, so it reads type facts the lowering knows
    /// only once the receiver and the arguments are lowered.
    typed: bool,
    /// The guard as written, for messages.
    shown: String,
}

/// One checked `[[meaning]]` row.
#[derive(Clone, Debug)]
pub struct Meaning {
    pub id: String,
    pub js: Js,
    /// The `js` text as written.
    pub js_text: String,
    pub guarded: bool,
    pub guard: Guard,
    pub py: Option<String>,
    pub emit: Emit,
    /// `[min, max]`, `max` `usize::MAX` for `"inf"`; `None` on `op:` rows.
    pub arity: Option<(usize, usize)>,
    pub returns: Option<Returns>,
    /// J105-LM0c (I): `returns = "index"`: the number (`returns` is then `Number`) is an integer
    /// 0..=2^52 (`types::IDX_MAX`).
    pub index: bool,
    pub callback: Option<usize>,
    pub protos: Vec<String>,
    pub node: Option<String>,
    pub node_flags: Vec<String>,
    pub proof: Option<String>,
    pub status: Status,
    pub why: String,
    pub warn: Option<String>,
    /// `override = true` (spec 2.1; host rows only, J105-DX4).
    pub override_: bool,
    /// J105-LMF1: the row is of the core layer, not a host file's.
    pub core: bool,
    /// J105-LM0a (B, spec 2.7): the Python literals written before the call's arguments (after a
    /// method's receiver), as the row writes them. J105-LM5c: of an `op:instanceof` row with
    /// `when.right`, the second argument: the builtin's runtime class or its name.
    pub bind: Vec<String>,
    /// J105-LM1b (K, spec 2.7): the helper a callback slot calls when the builtin is named there.
    pub as_callback: Option<String>,
    /// J105-LM8 (R, spec 2.7): the answer is a new array, which only the site holds.
    pub fresh: bool,
    /// J105-LM8 (R): the helper calls an object's own method of the name and passes its answer on, so
    /// `returns` is claimed only of a receiver proven a builtin's.
    pub own_method: bool,
    /// J105-GF2 (R): the helper calls the first argument's own symbol method (`Symbol.split`, ...) and passes its answer
    /// on, so `returns` is not claimed where a file of the compile can make one (`symbols.rs`).
    pub own_symbol: bool,
    /// J105-LM8 (R3, spec 2.7): what the answer `true` (of `op:typeof`, a word) proves of an argument.
    pub narrows: Option<facts::Narrows>,
    /// J105-LMF6 (spec 2.7 M): with `min` to `max` arguments the helper calls a plain object's own
    /// method of the row's name with every one of them; `None`: with no count does it.
    pub own_args: Option<(usize, usize)>,
    /// J105-LM7: a fast form of the core (`FAST_METHODS`).
    pub fast: bool,
    /// The file the row was read from (below `dictionary/` for core rows).
    pub file: String,
}

impl Meaning {
    /// `min`, `max` of a method, static or global row (every such row has an `arity`); J105-OP1:
    /// an `op:` row's operand count, both ways.
    pub fn min_max(&self) -> (usize, usize) {
        if let Js::Op(op) = &self.js
            && let Some(n) = operands_of(op)
        {
            return (n, n);
        }
        self.arity.unwrap_or((0, usize::MAX))
    }

    /// J105-LM0b (P): a read of the property (`js = ".k"` at `position = "value"`), not a call of it.
    pub fn is_read(&self) -> bool {
        matches!(self.js, Js::Method(_)) && self.guard.position == Some(Position::Value)
    }

    /// J105-LM5c: the runtime class every instance of the builtin `when.right` names is one of, where
    /// the row tests one.
    pub fn tested_class(&self) -> Option<&str> {
        self.guard.right.as_ref()?;
        self.bind.iter().map(String::as_str).find(|b| class_name(b))
    }

    /// J105-LM0c (I): the `returns` value as the row writes it.
    pub fn returns_name(&self) -> &'static str {
        match self.returns {
            _ if self.index => "index",
            Some(r) => r.name(),
            None => "",
        }
    }

    /// J105-LM0a (R1), J105-LM0c (I): `dict verify` checks Node's answers against `returns`.
    pub fn returns_checked(&self) -> bool {
        self.index || self.returns.is_some_and(Returns::checked)
    }

    /// J105-LM0c (I): whether Node's answer `canon` is what `returns` declares: an index, or
    /// `Returns::admits`.
    pub fn admits(&self, canon: &str, receiver: Option<u16>) -> Option<bool> {
        if self.index {
            typeof_canon(canon)?;
            return Some(is_index(canon));
        }
        self.returns?.admits(canon, receiver)
    }

    /// J105-LMF1: the core's own verified row: a host row may take a core row's id (spec 4.3 rule 2), so an
    /// id alone does not say which layer answers. Code that writes a row's meaning in its own words asks this.
    pub fn is_cores_own(&self) -> bool {
        self.core && self.status == Status::Verified
    }

    /// J105-LMX3: the helper takes calls whose arguments it does not all hand an own method.
    pub fn own_partly(&self) -> bool {
        self.own_args != self.arity
    }

    /// The helper a `call` row names.
    pub fn helper(&self) -> &str {
        self.py.as_deref().unwrap_or("")
    }
}

/// One checked `[[names]]` list.
#[derive(Clone, Debug)]
pub struct Names {
    pub kind: NamesKind,
    pub proto: Option<String>,
    pub names: Vec<String>,
    pub node: String,
    pub file: String,
}

/// The effective dictionary: the core layer, or (`host_layer`, J105-DX4) a host file's rows over it.
#[derive(Default, Debug)]
pub struct Dictionary {
    pub meanings: Vec<Meaning>,
    pub names: Vec<Names>,
    methods: HashMap<String, usize>,
    statics: HashMap<(String, String), usize>,
    globals: HashMap<String, usize>,
    namespaces: HashSet<String>,
    /// J105-LM0b (D): some row's `js` is a dotted path (`Ns.a.b`).
    has_paths: bool,
    /// J105-LM0b (P): every property some read row (`Meaning::is_read`) means.
    reads: HashSet<String>,
    global_names: HashSet<String>,
    builtin_methods: HashSet<String>,
    object_proto: HashSet<String>,
    reserved_globals: HashSet<String>,
    /// J105-LM0c (N): the names of each list kind job LM added (`is_listed`).
    listed: HashMap<NamesKind, HashSet<String>>,
    /// J105-GE1: every row of a phrase (its `js` text), guarded or not, verified or `refuse`.
    by_js: HashMap<String, Vec<usize>>,
    /// J105-MO1: every module a `node:` row group holds rows of (`node/<module>.toml`).
    node_modules: HashSet<String>,
}

impl Dictionary {
    /// J105-GE1 (spec 4.3, "Selection at a site"): among the rows of `js` whose guard holds at
    /// `site`, the most specific; `None` when no row holds (the site is then refused, or lowered,
    /// as before). Rules 3 and 4 make the rows that hold at one site a chain, so one is more
    /// specific than every other; were it not so, `None` (the caller's refusal is loud).
    pub fn select(&self, js: &str, site: &Site) -> Option<&Meaning> {
        self.select_where(js, site, |_| true)
    }

    /// J105-LM7: `select` among the rows of `js` that `may` answer here.
    pub fn select_where(
        &self,
        js: &str,
        site: &Site,
        may: impl Fn(&Meaning) -> bool,
    ) -> Option<&Meaning> {
        let holding: Vec<&Meaning> = self
            .rows_of(js)
            .filter(|row| row.guard.holds(site) && may(row))
            .collect();
        holding
            .iter()
            .find(|row| {
                holding
                    .iter()
                    .all(|o| std::ptr::eq(**row, *o) || row.guard.more_specific(&o.guard))
            })
            .copied()
    }

    /// J105-GE1: every row of the phrase `js` (`.name`, `Ns.name`, `name`; J105-OP1: `op:<operator>`),
    /// in load order.
    pub fn rows_of(&self, js: &str) -> impl Iterator<Item = &Meaning> {
        self.by_js
            .get(js)
            .into_iter()
            .flatten()
            .map(|&i| &self.meanings[i])
    }

    /// J105-LM0b (P): the rows of `js` a call site may take: a property's read rows are no call's.
    pub fn call_rows(&self, js: &str) -> impl Iterator<Item = &Meaning> {
        self.rows_of(js).filter(|row| !row.is_read())
    }

    /// J105-GE1: some call row of `js` reads type facts (`receiver`, `args`), so the site's receiver
    /// and arguments are lowered before a row is chosen. J105-LM7: a fast form does not count.
    pub fn typed(&self, js: &str) -> bool {
        self.call_rows(js).any(|row| row.guard.typed() && !row.fast)
    }

    /// J105-LM7: `method` has fast forms.
    pub fn has_fast_forms(&self, method: &str) -> bool {
        FAST_METHODS.contains(&method)
    }

    /// J105-LM0b (P): some row means a read of the property `name`.
    pub fn is_read_name(&self, name: &str) -> bool {
        self.reads.contains(name)
    }

    /// The unguarded verified row of `.name` (the former `METHODS` entry).
    pub fn method(&self, name: &str) -> Option<&Meaning> {
        self.methods.get(name).map(|&i| &self.meanings[i])
    }

    /// The unguarded verified row of `Ns.name` (the former `STATIC_CALLS` entry).
    pub fn static_call(&self, namespace: &str, name: &str) -> Option<&Meaning> {
        self.statics
            .get(&(namespace.to_string(), name.to_string()))
            .map(|&i| &self.meanings[i])
    }

    /// The unguarded verified row of the global `name` (the former `GLOBAL_CALLS` entry).
    pub fn global_call(&self, name: &str) -> Option<&Meaning> {
        self.globals.get(name).map(|&i| &self.meanings[i])
    }

    /// J105-LM1b (K, spec 2.7): the row that answers the builtin `name` named as a callback
    /// (`xs.map(String)`): of a phrase some row of which says `as_callback` (a core row's a host row
    /// replaced included), the row that holds where it is called with a value, an index and the array,
    /// nothing proven of them. `None`: `name` is handed over as its value (`global.<name>.value`).
    pub fn callback_row(&self, name: &str) -> Option<&Meaning> {
        self.rows_of(name)
            .chain(core().rows_of(name))
            .find(|row| row.as_callback.is_some())?;
        let unproven = ArgSite {
            values: V_ALL,
            literal: None,
        };
        let site = Site {
            position: Position::Call,
            receiver: V_ALL,
            args: vec![unproven; 3],
            spread: false,
            right: None,
        };
        self.select(name, &site)
    }

    /// `name` is the namespace of some `Ns.name` row.
    pub fn is_namespace(&self, name: &str) -> bool {
        self.namespaces.contains(name)
    }

    /// J105-LM0b (D): some row means a dotted path, so a site written as one is looked up.
    pub fn has_paths(&self) -> bool {
        self.has_paths
    }

    /// `name` is the `js` of some global row.
    pub fn is_global_row(&self, name: &str) -> bool {
        self.global_names.contains(name)
    }

    /// `name` is in a `builtin-methods` list (the former `JS_METHOD_NAMES`).
    pub fn is_builtin_method_name(&self, name: &str) -> bool {
        self.builtin_methods.contains(name)
    }

    /// `name` is in the `object-prototype` list (the former `OBJECT_PROTO_NAMES`).
    pub fn is_object_proto_name(&self, name: &str) -> bool {
        self.object_proto.contains(name)
    }

    /// J105-MO1 (C02): the Node builtin module `module` (`node:<module>` without `node:`) has a row
    /// group, so an import of it binds its exports to their rows.
    pub fn is_node_module(&self, module: &str) -> bool {
        self.node_modules.contains(module)
    }

    /// `name` is in a `reserved-globals` list (the globals a nested block may not bind, `is_mapped_global`).
    pub fn is_reserved_global(&self, name: &str) -> bool {
        self.reserved_globals.contains(name)
    }

    /// J105-LM0c (N): `name` is in a list of `kind`, one of the kinds job LM added (`node-globals`,
    /// `scoped-globals`, `this-arg-callbacks`, `legacy-html`, `pure-builtins`; the three older
    /// kinds have their own readers above).
    pub fn is_listed(&self, kind: NamesKind, name: &str) -> bool {
        self.listed.get(&kind).is_some_and(|set| set.contains(name))
    }
}

// J105-DXX (DXR M4): a row's `py` may be defined in the core or in a submodule (`_regex.py`, J105-HP3),
// so the names come from the whole runtime as one module.
static CORE: LazyLock<Result<Dictionary, String>> =
    LazyLock::new(|| load(CORE_FILES, crate::runtime_single()));

/// Whether the embedded core dictionary loads (the CLI checks this before compiling: exit 2).
pub fn check_core() -> Result<(), String> {
    CORE.as_ref().map(|_| ()).map_err(Clone::clone)
}

/// The core dictionary. `cargo test` (`tests/dictionary.rs`) proves it loads; a binary whose embedded
/// files do not load stops in `cli.rs` before any lowering asks.
pub fn core() -> &'static Dictionary {
    match CORE.as_ref() {
        Ok(dictionary) => dictionary,
        Err(err) => panic!("{err}"),
    }
}

/// The names `runtime` defines at module level: `def`, `async def`, `class`, an assignment.
fn runtime_names(runtime: &str) -> HashSet<&str> {
    let mut out = HashSet::new();
    for line in runtime.lines() {
        let rest = line
            .strip_prefix("async def ")
            .or_else(|| line.strip_prefix("def "))
            .or_else(|| line.strip_prefix("class "))
            .unwrap_or(line);
        let end = rest
            .find(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
            .unwrap_or(rest.len());
        let name = &rest[..end];
        if name.is_empty() || name.starts_with(|c: char| c.is_ascii_digit()) {
            continue;
        }
        let tail = rest[end..].trim_start();
        let defines = rest.len() != line.len()
            || tail.starts_with('=') && !tail.starts_with("==")
            || tail.starts_with(':');
        if defines {
            out.insert(name);
        }
    }
    out
}

fn is_ident(s: &str) -> bool {
    let mut chars = s.chars();
    matches!(chars.next(), Some(c) if c.is_ascii_alphabetic() || c == '_' || c == '$')
        && chars.all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '$')
}

fn valid_id(s: &str) -> bool {
    let mut chars = s.chars();
    matches!(chars.next(), Some(c) if c.is_ascii_alphanumeric())
        && chars.all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '.' | ':' | '-'))
}

/// `_js_[a-z0-9_]+`, `_js_m_[A-Za-z0-9_]+` or `_JS_[A-Z0-9_]+` (spec 2.1 `py`).
fn helper_name(s: &str) -> bool {
    if let Some(rest) = s.strip_prefix("_js_m_") {
        return !rest.is_empty() && rest.chars().all(|c| c.is_ascii_alphanumeric() || c == '_');
    }
    if let Some(rest) = s.strip_prefix("_js_") {
        return !rest.is_empty()
            && rest
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_');
    }
    if let Some(rest) = s.strip_prefix("_JS_") {
        return !rest.is_empty()
            && rest
                .chars()
                .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_');
    }
    false
}

/// J105-LM0a (B): a Python literal a row may bind: a numeric literal (`1`, `-2.5`), a
/// double-quoted string as the compiler writes one (`"getTime"`), `None`, `True` or `False`.
fn python_literal(s: &str) -> bool {
    if matches!(s, "None" | "True" | "False") || is_numeric_literal(s) {
        return true;
    }
    s.len() >= 2
        && s.starts_with('"')
        && s.ends_with('"')
        && crate::pyfmt::py_str(&s[1..s.len() - 1]) == s
}

/// J105-LM0a (C): `_Js[A-Z][A-Za-z0-9]*`, a runtime class's name (spec 2.7).
fn class_name(s: &str) -> bool {
    s.strip_prefix("_Js").is_some_and(|rest| {
        rest.starts_with(|c: char| c.is_ascii_uppercase())
            && rest.chars().all(|c| c.is_ascii_alphanumeric())
    })
}

/// J105-LM0a (X1): `py` is written as a decimal or float literal: `-`? digits, then `.` digits
/// and/or an exponent (`e`, a sign, digits) optional.
pub fn is_numeric_literal(s: &str) -> bool {
    let body = s.strip_prefix('-').unwrap_or(s);
    let (mantissa, exponent) = match body.split_once(['e', 'E']) {
        Some((m, e)) => (m, Some(e.strip_prefix(['+', '-']).unwrap_or(e))),
        None => (body, None),
    };
    let (int, frac) = match mantissa.split_once('.') {
        Some((i, f)) => (i, Some(f)),
        None => (mantissa, None),
    };
    let digits = |t: &str| !t.is_empty() && t.bytes().all(|b| b.is_ascii_digit());
    digits(int) && frac.is_none_or(digits) && exponent.is_none_or(digits)
}

/// J105-LM1b (X2): the loanword of `py` written negated (`-_JS_INFINITY`).
pub fn negated_loanword(py: &str) -> Option<&str> {
    py.strip_prefix('-')
        .filter(|name| name.starts_with("_JS_") && helper_name(name))
}

/// J105-LM0a (X1): a numeric literal Python reads as the double JS holds: an integer within
/// +-2^53 (exact in both), no leading zero, not `-0` (Python's `-0` is the int 0, JS's `-0` is not
/// `0`); a float finite and, when integral within +-2^53, written as the integer (Python prints
/// `2.0` where JS prints `2`).
fn check_numeric_literal(s: &str) -> Result<(), String> {
    let body = s.strip_prefix('-').unwrap_or(s);
    if body.len() > 1 && body.starts_with('0') && !body.starts_with("0.") {
        return Err("a leading zero is not a Python literal".to_string());
    }
    let integer = !body.contains(['.', 'e', 'E']);
    if integer {
        let n: i128 = s.parse().map_err(|_| "not an integer".to_string())?;
        if n.unsigned_abs() > 1u128 << 53 {
            return Err("an integer past 2^53 is not the double JS holds".to_string());
        }
        if n == 0 && s.starts_with('-') {
            return Err("-0 is the integer 0 in Python, not JS's -0".to_string());
        }
        return Ok(());
    }
    let v: f64 = s.parse().map_err(|_| "not a float".to_string())?;
    if !v.is_finite() {
        return Err(
            "a float literal must be finite (a non-finite constant is a loanword)".to_string(),
        );
    }
    if v.fract() == 0.0 && v.abs() <= (1u64 << 53) as f64 {
        return Err(
            "an integral float within 2^53 is written as the integer (Python prints 2.0 where JS prints 2)"
                .to_string(),
        );
    }
    Ok(())
}

/// J105-MO1 (C02): the module of a `node:` row group's file (`node/<module>.toml`), if `file` is one.
pub fn node_group(file: &str) -> Option<&str> {
    let module = file.strip_prefix("node/")?.strip_suffix(".toml")?;
    let ok = !module.is_empty()
        && module.split('/').all(|seg| {
            !seg.is_empty()
                && seg
                    .chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
        });
    ok.then_some(module)
}

/// `parse_js` for a row of `file`: a `node:<module>.<name>` row loads from the row group
/// `node/<module>.toml` (J105-MO1), and only there; every other file reads `parse_js`.
fn parse_js_in(js: &str, file: &str) -> Result<Js, String> {
    let Some(rest) = js.strip_prefix("node:") else {
        return parse_js(js);
    };
    let Some(group) = node_group(file) else {
        return parse_js(js);
    };
    match rest.rsplit_once('.') {
        Some((module, name)) if module == group && is_ident(name) => {
            Ok(Js::Node(module.to_string(), name.to_string()))
        }
        _ => Err(format!(
            "js {js:?}: a row of node/{group}.toml means node:{group}.<name>, an export of node:{group}"
        )),
    }
}

fn parse_js(js: &str) -> Result<Js, String> {
    if js.starts_with("npm:") || js.starts_with("node:") {
        return Err(format!(
            "js {js:?}: npm: and node: rows belong to the community layer, which 0.2.0 does not load"
        ));
    }
    if let Some(op) = js.strip_prefix("op:") {
        if op.is_empty() || op.chars().any(char::is_whitespace) {
            return Err(format!("js {js:?}: an op: row names one operator"));
        }
        if operands_of(op).is_none() {
            return Err(not_consulted(js));
        }
        return Ok(Js::Op(op.to_string()));
    }
    if let Some(name) = js.strip_prefix('.') {
        if is_ident(name) {
            return Ok(Js::Method(name.to_string()));
        }
    } else if let Some((ns, name)) = js.rsplit_once('.') {
        // J105-LM0b (D): `Ns.a.b`, a path of three names: the member `b` of `Ns.a`.
        let links = ns.split('.').count();
        if ns.split('.').all(is_ident) && is_ident(name) {
            if links > 2 {
                return Err(format!(
                    "js {js:?}: a dotted path has at most three names (Ns.a.b)"
                ));
            }
            return Ok(Js::Static(ns.to_string(), name.to_string()));
        }
    } else if is_ident(js) {
        return Ok(Js::Global(js.to_string()));
    }
    Err(format!(
        "js {js:?} is none of .name, Ns.name, Ns.a.b, name, op:<operator>"
    ))
}

fn parse_arity(what: &str, raw: &[toml::Value]) -> Result<(usize, usize), String> {
    let bound = |v: &toml::Value, inf_ok: bool| -> Option<usize> {
        match v {
            toml::Value::Integer(n) if *n >= 0 => usize::try_from(*n).ok(),
            toml::Value::String(s) if inf_ok && s == "inf" => Some(usize::MAX),
            _ => None,
        }
    };
    let pair = match raw {
        [lo, hi] => bound(lo, false).zip(bound(hi, true)),
        _ => None,
    };
    match pair {
        Some((lo, hi)) if lo <= hi => Ok((lo, hi)),
        _ => Err(format!(
            "{what} must be [min, max], min an integer, max an integer or \"inf\", min <= max"
        )),
    }
}

fn shown_arity((lo, hi): (usize, usize)) -> String {
    if hi == usize::MAX {
        format!("[{lo}, \"inf\"]")
    } else {
        format!("[{lo}, {hi}]")
    }
}

fn parse_guard(raw: Option<&RawWhen>, js: &Js) -> Result<Guard, String> {
    let op = matches!(js, Js::Op(_));
    let mut guard = Guard {
        receiver: V_ALL,
        args: BTreeMap::new(),
        arity: (0, usize::MAX),
        position: (!op).then_some(Position::Call),
        no_spread: false,
        right: None,
        typed: false,
        shown: "when = {}".to_string(),
    };
    let Some(raw) = raw else {
        return Ok(guard);
    };
    let mut shown = Vec::new();
    guard.typed = raw.receiver.is_some() || raw.args.is_some();
    if let Some(t) = raw.receiver {
        if !matches!(js, Js::Method(_)) {
            return Err("when.receiver is for method rows (js = \".name\") only".to_string());
        }
        guard.receiver = t.values();
        shown.push(format!("receiver = {:?}", t.name()));
    }
    if let Some(args) = &raw.args {
        if let Js::Op(o) = js
            && args.len() > operands_of(o).unwrap_or(0)
        {
            return Err(format!(
                "when.args names {} operands; op:{o} takes {}",
                args.len(),
                operands_of(o).unwrap_or(0)
            ));
        }
        for (i, t) in args.iter().enumerate() {
            guard.args.entry(i).or_insert((V_ALL, None)).0 &= t.values();
        }
        let names: Vec<String> = args.iter().map(|t| format!("{:?}", t.name())).collect();
        shown.push(format!("args = [{}]", names.join(", ")));
    }
    // J105-LM0c (O): `left` and `operand` say `args[0]`'s type by the operand's name.
    let operands = match js {
        Js::Op(o) => operands_of(o).unwrap_or(0),
        _ => 0,
    };
    for (key, count, t) in [("left", 2, raw.left), ("operand", 1, raw.operand)] {
        let Some(t) = t else {
            continue;
        };
        if operands != count {
            let kind = if count == 2 { "binary" } else { "unary" };
            return Err(format!("when.{key} is for rows of a {kind} operator only"));
        }
        if raw.args.is_some() {
            return Err(format!("when.{key} and when.args both name args[0]"));
        }
        guard.typed = true;
        guard.args.entry(0).or_insert((V_ALL, None)).0 &= t.values();
        shown.push(format!("{key} = {:?}", t.name()));
    }
    if let Some(right) = &raw.right {
        if *js != Js::Op("instanceof".to_string()) {
            return Err("when.right is for op:instanceof rows only".to_string());
        }
        if !is_ident(right) {
            return Err(format!("when.right {right:?} is not the name of a global"));
        }
        if raw.args.as_ref().is_some_and(|a| a.len() > 1) {
            return Err("when.right and when.args both name the right operand".to_string());
        }
        guard.right = Some(right.clone());
        shown.push(format!("right = {right:?}"));
    }
    if let Some(arity) = &raw.arity {
        guard.arity = parse_arity("when.arity", arity)?;
        shown.push(format!("arity = {}", shown_arity(guard.arity)));
    }
    if let Some(literals) = &raw.literal {
        let mut parts = Vec::new();
        for lit in literals {
            let arg = usize::try_from(lit.arg)
                .map_err(|_| "when.literal arg must be a non-negative integer".to_string())?;
            let value = match (&lit.value, lit.kind) {
                (None, _) => None,
                (Some(toml::Value::String(s)), LitKind::String) => Some(LitValue::Str(s.clone())),
                (Some(toml::Value::Integer(n)), LitKind::Number) => {
                    Some(LitValue::Num((*n as f64).to_bits()))
                }
                (Some(toml::Value::Float(f)), LitKind::Number) => Some(LitValue::Num(f.to_bits())),
                (Some(toml::Value::Boolean(b)), LitKind::Boolean) => Some(LitValue::Bool(*b)),
                _ => {
                    return Err(format!(
                        "when.literal for argument {arg}: the value is not a literal of its kind"
                    ));
                }
            };
            let slot = guard.args.entry(arg).or_insert((V_ALL, None));
            if slot.1.is_some() {
                return Err(format!("when.literal names argument {arg} twice"));
            }
            slot.0 &= lit.kind.values();
            slot.1 = Some((lit.kind, value));
            let kind = format!("{:?}", lit.kind).to_lowercase();
            parts.push(format!("{{ arg = {arg}, kind = {kind:?} }}"));
        }
        shown.push(format!("literal = [{}]", parts.join(", ")));
    }
    if let Some(position) = raw.position {
        if op {
            return Err("when.position is not allowed on op: rows".to_string());
        }
        guard.position = Some(position);
        shown.push(format!(
            "position = {:?}",
            format!("{position:?}").to_lowercase()
        ));
    }
    if let Some(spread) = raw.spread {
        if spread {
            return Err("when.spread may only be false".to_string());
        }
        guard.no_spread = true;
        shown.push("spread = false".to_string());
    }
    guard.shown = format!("when = {{ {} }}", shown.join(", "));
    Ok(guard)
}

impl Guard {
    /// The value classes (`V_*`) the receiver may be: `V_ALL` when the guard says nothing (J105-DX3a, the proof generator).
    pub fn receiver_values(&self) -> u16 {
        self.receiver
    }

    /// The value classes (`V_*`) argument `i` may be: `V_ALL` when the guard says nothing.
    pub fn arg_values(&self, i: usize) -> u16 {
        self.args.get(&i).map_or(V_ALL, |a| a.0)
    }

    /// Every site this guard holds at, `other` holds at too (spec 4.3 specificity, the inclusion half).
    fn implies(&self, other: &Guard) -> bool {
        if self.receiver & !other.receiver != 0 {
            return false;
        }
        if other.right.is_some() && self.right != other.right {
            return false;
        }
        for (i, (theirs, their_lit)) in &other.args {
            let (mine, my_lit) = self.args.get(i).cloned().unwrap_or((V_ALL, None));
            if mine & !theirs != 0 {
                return false;
            }
            if let Some((kind, value)) = their_lit {
                match my_lit {
                    Some((k, v)) if k == *kind && (value.is_none() || v == *value) => {}
                    _ => return false,
                }
            }
        }
        let (lo, hi) = self.arity;
        if lo < other.arity.0 || hi > other.arity.1 {
            return false;
        }
        let position = match (self.position, other.position) {
            (a, b) if a == b => true,
            (Some(Position::Statement), Some(Position::Call)) => true,
            _ => false,
        };
        position && (self.no_spread || !other.no_spread)
    }

    /// Some site satisfies both guards (spec 4.3 overlap).
    fn overlaps(&self, other: &Guard) -> bool {
        if self.receiver & other.receiver == 0 {
            return false;
        }
        if self.right.is_some() && other.right.is_some() && self.right != other.right {
            return false;
        }
        for (i, (mine, my_lit)) in &self.args {
            let Some((theirs, their_lit)) = other.args.get(i) else {
                continue;
            };
            if mine & theirs == 0 {
                return false;
            }
            if let (Some((k1, Some(v1))), Some((k2, Some(v2)))) = (my_lit, their_lit)
                && (k1 != k2 || v1 != v2)
            {
                return false;
            }
        }
        if self.arity.0.max(other.arity.0) > self.arity.1.min(other.arity.1) {
            return false;
        }
        match (self.position, other.position) {
            (a, b) if a == b => true,
            (Some(Position::Statement), Some(Position::Call))
            | (Some(Position::Call), Some(Position::Statement)) => true,
            _ => false,
        }
    }

    /// Strictly more specific than `other` (spec 4.3).
    pub fn more_specific(&self, other: &Guard) -> bool {
        self.implies(other) && !other.implies(self)
    }

    /// J105-GE1: the guard reads type facts (`receiver`, `args`).
    pub fn typed(&self) -> bool {
        self.typed
    }

    /// J105-GE1: the `position` the guard names (`call` when it names none; `None` on `op:` rows).
    pub fn position(&self) -> Option<Position> {
        self.position
    }

    /// J105-LM0c (O): the global `when.right` names.
    pub fn right(&self) -> Option<&str> {
        self.right.as_deref()
    }

    /// J105-GE1: the literal (kind, value) argument `i` is guarded to be, if any.
    pub fn literal(&self, i: usize) -> Option<&(LitKind, Option<LitValue>)> {
        self.args.get(&i).and_then(|a| a.1.as_ref())
    }

    /// J105-GE1 (spec 3): the guard holds at `site`. A type key holds only when the site's proven
    /// value classes lie inside the guard's (an optimistic or unknown value is `V_ALL`, so it never
    /// satisfies a type key); an argument the site does not pass is `undefined`; past a spread
    /// nothing is known, and a spread site satisfies neither `spread = false` nor an `arity` key.
    pub fn holds(&self, site: &Site) -> bool {
        let position = match (self.position, site.position) {
            (None, _) => true,
            (Some(Position::Call), Position::Call | Position::Statement) => true,
            (Some(want), got) => want == got,
        };
        if !position || site.receiver & !self.receiver != 0 {
            return false;
        }
        if self.right.is_some() && self.right != site.right {
            return false;
        }
        if site.spread && (self.no_spread || self.arity != (0, usize::MAX)) {
            return false;
        }
        let n = site.args.len();
        if !site.spread && (n < self.arity.0 || n > self.arity.1) {
            return false;
        }
        let unknown = ArgSite {
            values: V_ALL,
            literal: None,
        };
        let absent = ArgSite {
            values: V_UNDEF,
            literal: None,
        };
        self.args.iter().all(|(i, (values, lit))| {
            let arg = match site.args.get(*i) {
                Some(a) => a,
                None if site.spread => &unknown,
                None => &absent,
            };
            if arg.values & !values != 0 {
                return false;
            }
            match (lit, &arg.literal) {
                (None, _) => true,
                (Some((kind, value)), Some((k, v))) => kind == k && (value.is_none() || value == v),
                (Some(_), None) => false,
            }
        })
    }
}

/// J105-GE1: what the lowering knows of one argument at a site (spec 3): the value classes (`V_*`)
/// its proven fact allows (`V_ALL` when nothing is proven, or the fact is still optimistic), and,
/// when it is written as a literal (after parentheses and TS casts), its kind and value (`None`: a
/// string literal holding a lone surrogate, which no TOML literal can equal).
#[derive(Clone, Debug, PartialEq)]
pub struct ArgSite {
    pub values: u16,
    pub literal: Option<(LitKind, Option<LitValue>)>,
}

/// J105-GE1: a call site as the guard evaluator sees it (spec 3). `args` holds the arguments before
/// the first spread when `spread` is set (the count is then unknown).
#[derive(Clone, Debug, PartialEq)]
pub struct Site {
    pub position: Position,
    /// The receiver's proven value classes (method rows); `V_ALL` for any other row.
    pub receiver: u16,
    pub args: Vec<ArgSite>,
    pub spread: bool,
    /// J105-LM0c (O): the unshadowed global the right operand of `instanceof` names; `None` for any
    /// other operand, and at any other site.
    pub right: Option<String>,
}

/// The layer a row is read in (spec 4.1): `override` is a host row's key only.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Layer {
    Core,
    Host,
}

impl Layer {
    fn name(self) -> &'static str {
        match self {
            Layer::Core => "core",
            Layer::Host => "host",
        }
    }
}

fn check_meaning(
    raw: RawMeaning,
    file: &str,
    defined: &HashSet<&str>,
    layer: Layer,
) -> Result<Meaning, String> {
    let row = |what: String| format!("row {}: {what}", raw.id);
    if !valid_id(&raw.id) {
        return Err(row("id must match [A-Za-z0-9][A-Za-z0-9_.:-]*".to_string()));
    }
    let js = parse_js_in(&raw.js, file).map_err(row)?;
    // J105-LM0c (O): a core row of an operator without a site yet fails `dict verify` (no case
    // selects it); a host's `refuse` row needs no proof, so it would be ignored in silence.
    if let Js::Op(o) = &js
        && layer == Layer::Host
        && !consulted(o)
    {
        return Err(row(not_consulted(&raw.js)));
    }
    let guard = parse_guard(raw.when.as_ref(), &js).map_err(row)?;
    let op = matches!(js, Js::Op(_));
    let arity = match (&raw.arity, op) {
        (Some(_), true) => return Err(row("arity is not allowed on op: rows".to_string())),
        (None, true) => None,
        (Some(a), false) => Some(parse_arity("arity", a).map_err(row)?),
        (None, false) => {
            return Err(row(
                "arity is required (method, static and global rows)".to_string()
            ));
        }
    };
    let emit = raw.emit.unwrap_or(Emit::Call);
    let index = raw.returns.is_some_and(|r| r.index);
    let returns = raw.returns.map(|r| r.kind);
    // J105-LM0c (I): the fact is of a helper's answer; `protos = ["Date"]` claims no type (DTX).
    if index
        && (!matches!(emit, Emit::Call | Emit::Template)
            || matches!(raw.protos.as_deref(), Some([p]) if p == "Date"))
    {
        return Err(row(
            "returns = \"index\" is for emit = \"call\" and \"template\" rows, not of a Date"
                .to_string(),
        ));
    }
    let verified = raw.status == Status::Verified;
    if raw.override_.is_some() && layer == Layer::Core {
        return Err(row("override is not allowed in a core row".to_string()));
    }
    if raw.why.trim().is_empty() || raw.why.contains('\n') {
        return Err(row("why must be one non-empty line".to_string()));
    }
    match &raw.py {
        None if verified => {
            return Err(row("py is required unless status = \"refuse\"".to_string()));
        }
        None => {}
        Some(py) if emit == Emit::Binop => {
            if !BINOPS.contains(&py.as_str()) {
                return Err(row(format!(
                    "py {py:?} is not one of the binop operators {}",
                    BINOPS.join(" ")
                )));
            }
        }
        // J105-LM7 (T): a text of the fixed list, with the guard its words need.
        Some(py) if emit == Emit::Template => {
            template::check(py, &js, &guard, arity).map_err(row)?;
        }
        // J105-LM0a (X1): a numeric literal, the constant itself (no helper, no runtime bytes).
        Some(py) if is_numeric_literal(py) => {
            if emit != Emit::Value || returns != Some(Returns::Number) {
                return Err(row(format!(
                    "py {py:?}: a numeric literal is for emit = \"value\" rows with returns = \"number\""
                )));
            }
            check_numeric_literal(py).map_err(|e| row(format!("py {py:?}: {e}")))?;
        }
        // J105-LM1b (X2): a number loanword negated, the constant itself (`-_JS_INFINITY`).
        Some(py) if let Some(loanword) = negated_loanword(py) => {
            if emit != Emit::Value || returns != Some(Returns::Number) {
                return Err(row(format!(
                    "py {py:?}: a negated loanword is for emit = \"value\" rows with returns = \"number\""
                )));
            }
            if !defined.contains(loanword) {
                return Err(row(format!(
                    "py {loanword:?} is not defined by the runtime"
                )));
            }
        }
        // J105-LM0a (C): a runtime class (`_JsMap`, `_JsBigInt`), called or constructed with the
        // site's arguments.
        Some(py) if class_name(py) => {
            let called = matches!(
                guard.position,
                Some(Position::Call | Position::Statement | Position::New)
            );
            if emit != Emit::Call || !called {
                return Err(row(format!(
                    "py {py:?}: a runtime class is for emit = \"call\" rows at position = \"call\" or \"new\""
                )));
            }
            if !defined.contains(py.as_str()) {
                return Err(row(format!("py {py:?} is not defined by the runtime")));
            }
        }
        Some(py) => {
            if !helper_name(py) {
                return Err(row(format!(
                    "py {py:?} is not a runtime helper (_js_..., _js_m_...) or loanword (_JS_...)"
                )));
            }
            if !defined.contains(py.as_str()) {
                return Err(row(format!("py {py:?} is not defined by the runtime")));
            }
        }
    }
    match emit {
        Emit::Binop => {
            let proven = |i: usize| {
                guard
                    .args
                    .get(&i)
                    .is_some_and(|(values, _)| *values != V_ALL)
            };
            // J105-LM5b (Q-LP-3): Python's identity is JS's `===` only against a value there is one of:
            // two equal strings or numbers may be two Python objects.
            let py = raw.py.as_deref().unwrap_or_default();
            if matches!(py, "is" | "is not") {
                let one = |i: usize| matches!(guard.arg_values(i), V_NULL | V_UNDEF);
                if !op || !(one(0) || one(1)) {
                    return Err(row(format!(
                        "py {py:?} (identity) needs an op: row with an operand guarded as null or undefined"
                    )));
                }
            } else if !op || !(proven(0) && proven(1) || one_string(&raw.js, py, &guard)) {
                return Err(row(BINOP_OPERANDS.to_string()));
            }
        }
        Emit::Not => {
            let helper = raw.py.as_deref().is_none_or(|py| py.starts_with("_js_"));
            if !op || !helper || verified && returns != Some(Returns::Boolean) {
                return Err(row(
                    "emit = \"not\" is for op: rows with a helper (_js_...) and returns = \"boolean\""
                        .to_string(),
                ));
            }
        }
        Emit::Value => {
            let (_, row_max) = arity.unwrap_or((0, 0));
            let max = row_max.min(guard.arity.1);
            let all_literal = max != usize::MAX
                && (0..max).all(|i| guard.args.get(&i).is_some_and(|(_, lit)| lit.is_some()));
            if !all_literal {
                return Err(row(
                    "emit = \"value\" needs every argument guarded as a literal (when.literal)"
                        .to_string(),
                ));
            }
        }
        // J105-LM0a (V): a getter at a value read (`process.pid` is `_js_node_pid()`): the read
        // passes no argument, so the row takes none.
        Emit::Call if verified && guard.position == Some(Position::Value) => {
            if arity != Some((0, 0)) {
                return Err(row(
                    "emit = \"call\" at position = \"value\" writes py() (a value read passes no argument): arity must be [0, 0]"
                        .to_string(),
                ));
            }
        }
        Emit::Call | Emit::Template => {}
    }
    if verified && returns.is_none() {
        return Err(row(
            "returns is required when status = \"verified\"".to_string()
        ));
    }
    // J105-LM0b (D): no site of the lowering constructs a path, so such a row would be ignored.
    if matches!(&js, Js::Static(ns, _) if ns.contains('.')) && guard.position == Some(Position::New)
    {
        return Err(row(
            "position = \"new\" is not for a dotted path (js = \"Ns.a.b\")".to_string(),
        ));
    }
    // J105-LM0a (R1): "the receiver's type" needs a receiver.
    if returns == Some(Returns::Same) && !matches!(js, Js::Method(_)) {
        return Err(row(
            "returns = \"same\" is for method rows (js = \".name\") only".to_string(),
        ));
    }
    let said = facts::Declared {
        returns,
        fresh: raw.fresh,
        own_method: raw.own_method,
        own_symbol: raw.own_symbol,
        narrows: raw.narrows,
        protos: raw.protos.as_deref().unwrap_or_default(),
    };
    facts::check(&said, &js, &guard, emit, arity).map_err(row)?;
    match raw.node.as_deref() {
        Some(NODE) => {}
        Some(other) => {
            return Err(row(format!(
                "node {other:?}: a {} row's proof runs on {NODE:?}",
                layer.name()
            )));
        }
        None if verified => {
            return Err(row(
                "node is required when status = \"verified\"".to_string()
            ));
        }
        None => {}
    }
    if verified && raw.proof.is_none() {
        return Err(row(
            "proof is required when status = \"verified\"".to_string()
        ));
    }
    let node_flags = raw.node_flags.unwrap_or_default();
    if let Some(flag) = node_flags.iter().find(|f| *f != CODEGEN_FLAG) {
        return Err(row(format!(
            "node_flags {flag:?}: only {CODEGEN_FLAG:?} is allowed"
        )));
    }
    // J105-LM0a (B): bound leading literals, on a call row the dictionary writes (`when` keeps it
    // from the lowering's own code for the phrase, which writes the arguments only).
    let bound = raw.bind.is_some();
    let bind = raw.bind.unwrap_or_default();
    if bound {
        let right = guard.right.is_some();
        if emit != Emit::Call || (op && !right) || raw.py.is_none() {
            return Err(row(
                "bind is for emit = \"call\" rows of a method, a static, a global, a node: export or op:instanceof with when.right"
                    .to_string(),
            ));
        }
        if raw.when.is_none() {
            return Err(row(
                "bind needs a when guard (an unguarded row is written by the lowering's own code)"
                    .to_string(),
            ));
        }
        if bind.is_empty() {
            return Err(row("bind names at least one literal".to_string()));
        }
        // J105-LM5c: the right operand `when.right` names, as the row's helper takes it.
        if right {
            let [operand] = bind.as_slice() else {
                return Err(row(
                    "bind of an op:instanceof row is one word, its right operand".to_string(),
                ));
            };
            if class_name(operand) && !defined.contains(operand.as_str()) {
                return Err(row(format!(
                    "bind {operand:?} is not defined by the runtime"
                )));
            }
        }
        let word = |b: &str| python_literal(b) || right && class_name(b);
        if let Some(bad) = bind.iter().find(|b| !word(b)) {
            return Err(row(format!(
                "bind {bad:?} is not a Python literal (a number, a double-quoted string, None, True, False)"
            )));
        }
    }
    // J105-LM1b (K): the helper of a call the callback slot makes, whose arguments prove nothing.
    if let Some(helper) = &raw.as_callback {
        let callable = verified
            && emit == Emit::Call
            && matches!(js, Js::Global(_))
            && guard.position == Some(Position::Call)
            && guard.args.is_empty();
        if !callable {
            return Err(row(
                "as_callback is for verified emit = \"call\" rows of a global's call with no guard on an argument"
                    .to_string(),
            ));
        }
        if !matches!(arity, Some((_, max)) if max >= 1 && max != usize::MAX) {
            return Err(row(
                "as_callback needs an arity with a maximum of 1 or more (the arguments the callback passes on)"
                    .to_string(),
            ));
        }
        if !helper.starts_with("_js_") || !helper_name(helper) {
            return Err(row(format!(
                "as_callback {helper:?} is not a runtime helper (_js_...)"
            )));
        }
        if !defined.contains(helper.as_str()) {
            return Err(row(format!(
                "as_callback {helper:?} is not defined by the runtime"
            )));
        }
    }
    // J105-LMF6 (M): what the helper does with a plain object that has the method itself.
    let own_row = verified
        && emit == Emit::Call
        && matches!(js, Js::Method(_))
        && guard.position != Some(Position::Value)
        && guard.receiver & V_OBJECT != 0;
    let own_args = match raw.own_args.as_deref() {
        Some(_) if !own_row => {
            return Err(row(
                "own_args is for verified emit = \"call\" rows of a method's call whose receiver may be a plain object".to_string(),
            ));
        }
        Some([]) => None,
        Some(counts) => {
            let (lo, hi) = parse_arity("own_args", counts).map_err(row)?;
            let (min, max) = arity.unwrap_or((0, 0));
            if lo < min || hi > max {
                return Err(row(format!(
                    "own_args {} is not within the arity {} (the calls the row's helper is given)",
                    shown_arity((lo, hi)),
                    shown_arity((min, max))
                )));
            }
            Some((lo, hi))
        }
        // `tests/lm_object_methods.rs` holds each core helper to this; `host_layer` asks the core first.
        None if own_row => arity,
        None => None,
    };
    let callback = match raw.callback {
        None => None,
        Some(n) => Some(
            usize::try_from(n)
                .map_err(|_| row("callback must be a non-negative integer".to_string()))?,
        ),
    };
    // J105-LM7: a builtin's row group (`ecma/`); the tests load host-like rows as a core file.
    let fast = layer == Layer::Core
        && file.starts_with("ecma/")
        && guard.receiver != V_ALL
        && guard.position != Some(Position::Value)
        && matches!(&js, Js::Method(m) if FAST_METHODS.contains(&m.as_str()));
    Ok(Meaning {
        id: raw.id,
        js,
        js_text: raw.js,
        guarded: raw.when.is_some(),
        guard,
        py: raw.py,
        emit,
        arity,
        returns,
        index,
        callback,
        protos: raw.protos.unwrap_or_default(),
        node: raw.node,
        node_flags,
        proof: raw.proof,
        status: raw.status,
        why: raw.why,
        warn: raw.warn,
        override_: raw.override_.unwrap_or(false),
        core: layer == Layer::Core,
        bind,
        as_callback: raw.as_callback,
        fresh: raw.fresh.unwrap_or(false),
        own_method: raw.own_method.unwrap_or(false),
        own_symbol: raw.own_symbol.unwrap_or(false),
        narrows: raw.narrows,
        own_args,
        fast,
        file: file.to_string(),
    })
}

fn check_names(raw: RawNames, file: &str) -> Result<Names, String> {
    match (raw.kind, &raw.proto) {
        (NamesKind::BuiltinMethods, None) => {
            return Err("names: a builtin-methods list needs proto".to_string());
        }
        (NamesKind::BuiltinMethods, Some(p)) if !PROTOS.contains(&p.as_str()) => {
            return Err(format!(
                "names: proto {p:?} is not one of {}",
                PROTOS.join(", ")
            ));
        }
        (NamesKind::BuiltinMethods, Some(_)) | (_, None) => {}
        (_, Some(_)) => {
            return Err("names: proto is for builtin-methods lists only".to_string());
        }
    }
    if raw.node != NODE {
        return Err(format!(
            "names: node {:?}: a core list is checked against {NODE:?}",
            raw.node
        ));
    }
    if let Some(name) = raw.names.iter().find(|n| n.is_empty()) {
        return Err(format!("names: {name:?} is not a name"));
    }
    // J105-LM0c (N): how a list of the newer kinds writes its names.
    let (written, how): (fn(&str) -> bool, String) = match raw.kind {
        NamesKind::BuiltinMethods | NamesKind::ObjectPrototype | NamesKind::ReservedGlobals => {
            (|_| true, String::new())
        }
        NamesKind::PureBuiltins => (
            pure_builtin_name,
            format!(
                "Ns.name (a constant) or Ns.name() (a call), Ns one of {}",
                PURE_NAMESPACES.join(", ")
            ),
        ),
        _ => (is_ident, "an identifier".to_string()),
    };
    if let Some(name) = raw.names.iter().find(|n| !written(n)) {
        return Err(format!(
            "names: {name:?}: a {} name is {how}",
            raw.kind.name()
        ));
    }
    Ok(Names {
        kind: raw.kind,
        proto: raw.proto,
        names: raw.names,
        node: raw.node,
        file: file.to_string(),
    })
}

/// A TOML error as one line (a load error is one line of stderr).
fn one_line(e: &toml::de::Error) -> String {
    e.to_string()
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

/// Read one file's rows and lists, in file order.
fn read_file(
    file: &str,
    text: &str,
    defined: &HashSet<&str>,
) -> Result<(Vec<Meaning>, Vec<Names>), String> {
    let table: toml::Table = toml::from_str(text).map_err(|e| one_line(&e))?;
    let mut meanings = Vec::new();
    let mut names = Vec::new();
    for (key, value) in table {
        let toml::Value::Array(items) = value else {
            return Err(format!("{key} must be an array of tables ([[{key}]])"));
        };
        match key.as_str() {
            "meaning" => {
                for item in items {
                    let id = item
                        .get("id")
                        .and_then(toml::Value::as_str)
                        .unwrap_or("<no id>")
                        .to_string();
                    let raw: RawMeaning = item
                        .try_into()
                        .map_err(|e: toml::de::Error| format!("row {id}: {}", one_line(&e)))?;
                    meanings.push(check_meaning(raw, file, defined, Layer::Core)?);
                }
            }
            "names" => {
                for item in items {
                    let raw: RawNames = item
                        .try_into()
                        .map_err(|e: toml::de::Error| format!("names: {}", one_line(&e)))?;
                    names.push(check_names(raw, file)?);
                }
            }
            other => {
                return Err(format!(
                    "unknown key {other} (a file holds [[meaning]] rows and [[names]] lists)"
                ));
            }
        }
    }
    Ok((meanings, names))
}

/// Load the core layer from `files` (path below `dictionary/`, text), checking every `py` against
/// the names `runtime` defines. The first error is returned, as the compile stops on it.
pub fn load(files: &[(&str, &str)], runtime: &str) -> Result<Dictionary, String> {
    let defined = runtime_names(runtime);
    let mut dictionary = Dictionary::default();
    for (file, text) in files {
        let (meanings, names) = read_file(file, text, &defined)
            .map_err(|e| format!("crabpot: dictionary: {file}: {e}"))?;
        dictionary.meanings.extend(meanings);
        dictionary.names.extend(names);
    }
    // Rule 1: one id once in the layer.
    let mut seen: HashMap<&str, &str> = HashMap::new();
    for row in &dictionary.meanings {
        if let Some(first) = seen.insert(&row.id, &row.file) {
            return Err(format!(
                "crabpot: dictionary: {}: row {} is declared twice ({first}, {})",
                row.file, row.id, row.file
            ));
        }
    }
    // Rule 4: two rows of one phrase whose guards overlap, neither more specific.
    let mut by_js: BTreeMap<&str, Vec<&Meaning>> = BTreeMap::new();
    for row in &dictionary.meanings {
        by_js.entry(&row.js_text).or_default().push(row);
    }
    for rows in by_js.values() {
        for (i, a) in rows.iter().enumerate() {
            for b in &rows[i + 1..] {
                if a.guard.overlaps(&b.guard)
                    && !a.guard.more_specific(&b.guard)
                    && !b.guard.more_specific(&a.guard)
                {
                    return Err(format!(
                        "crabpot: dictionary: {}: rows {} and {} both apply to {} {} (make one guard more specific)",
                        b.file, a.id, b.id, a.js_text, a.guard.shown
                    ));
                }
            }
        }
    }
    dictionary.index();
    Ok(dictionary)
}

impl Dictionary {
    fn index(&mut self) {
        for (i, row) in self.meanings.iter().enumerate() {
            self.by_js.entry(row.js_text.clone()).or_default().push(i);
            match &row.js {
                // J105-LM0b (D): the global of a dotted path is the namespace.
                Js::Static(ns, _) => {
                    let root = ns.split('.').next().unwrap_or(ns);
                    self.has_paths |= root.len() < ns.len();
                    self.namespaces.insert(root.to_string());
                }
                Js::Global(name) => {
                    self.global_names.insert(name.clone());
                }
                Js::Node(module, _) => {
                    self.node_modules.insert(module.clone());
                }
                Js::Method(name) if row.is_read() => {
                    self.reads.insert(name.clone());
                }
                _ => {}
            }
            if row.guarded || row.status != Status::Verified {
                continue;
            }
            match &row.js {
                Js::Method(name) => {
                    self.methods.insert(name.clone(), i);
                }
                Js::Static(ns, name) => {
                    self.statics.insert((ns.clone(), name.clone()), i);
                }
                Js::Global(name) => {
                    self.globals.insert(name.clone(), i);
                }
                Js::Op(_) | Js::Node(..) => {}
            }
        }
        for list in &self.names {
            let set = match list.kind {
                NamesKind::BuiltinMethods => &mut self.builtin_methods,
                NamesKind::ObjectPrototype => &mut self.object_proto,
                NamesKind::ReservedGlobals => &mut self.reserved_globals,
                newer => self.listed.entry(newer).or_default(),
            };
            set.extend(list.names.iter().cloned());
        }
    }
}

// ---- the host layer (spec 4.1, 4.3, 5.4 stamps, 6; J105-DX4) ----------------------------------

/// The sha256 of `bytes`, lower-case hex.
pub fn sha256_hex(bytes: &[u8]) -> String {
    use sha2::{Digest, Sha256};
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// A row's TOML in one canonical form (keys sorted, one line): what a stamp hashes, so that any edit
/// of the row after `dict verify --config` makes its stamp stale. Strings are JSON-quoted; numbers
/// print as TOML reads them (a float by its bits, so `-0.0` is not `0.0`).
pub fn canonical_toml(v: &toml::Value) -> String {
    match v {
        toml::Value::String(s) => crate::dictverify::json_str(s),
        toml::Value::Integer(n) => n.to_string(),
        toml::Value::Float(f) => format!("float:{:016x}", f.to_bits()),
        toml::Value::Boolean(b) => b.to_string(),
        toml::Value::Datetime(d) => format!("datetime:{d:?}"),
        toml::Value::Array(items) => format!(
            "[{}]",
            items
                .iter()
                .map(canonical_toml)
                .collect::<Vec<_>>()
                .join(",")
        ),
        toml::Value::Table(t) => {
            let mut keys: Vec<&String> = t.keys().collect();
            keys.sort();
            let parts: Vec<String> = keys
                .iter()
                .map(|k| {
                    format!(
                        "{}={}",
                        crate::dictverify::json_str(k),
                        canonical_toml(&t[*k])
                    )
                })
                .collect();
            format!("{{{}}}", parts.join(","))
        }
    }
}

/// The stamp a passing `dict verify --config` writes beside a host row's proof as `<proof>.verified`
/// (spec 5.4): the sha256 of the row's canonical TOML, of the proof file, crabpot's version, the core
/// dictionary's and the runtime's sha256 (`runtime_sha256`: the core and every submodule, J105-DXX
/// M4), and the verdict. One JSON line.
pub fn stamp_text(row: &str, canonical: &str, proof: &[u8]) -> String {
    format!(
        "{{\"row\": {}, \"row_sha256\": \"{}\", \"proof_sha256\": \"{}\", \"crabpot\": \"{}\", \"core_sha256\": \"{}\", \"runtime_sha256\": \"{}\", \"verdict\": \"pass\"}}\n",
        crate::dictverify::json_str(row),
        sha256_hex(canonical.as_bytes()),
        sha256_hex(proof),
        env!("CARGO_PKG_VERSION"),
        core_sha256(),
        crate::runtime_sha256(),
    )
}

/// J105-DXX (DXR m2): the sha256 of the core dictionary this binary embeds (each `CORE_FILES` path
/// and text), so that a stamp goes stale when the core layer under a host row changes within one
/// crabpot version.
pub fn core_sha256() -> String {
    let mut all: Vec<u8> = Vec::new();
    for (file, text) in CORE_FILES {
        for part in [file.as_bytes(), text.as_bytes()] {
            all.extend_from_slice(part);
            all.push(0);
        }
    }
    sha256_hex(&all)
}

/// `<proof>.verified`, `proof` relative to `base` (the config file's directory).
pub fn stamp_path(base: &std::path::Path, proof: &str) -> std::path::PathBuf {
    base.join(format!("{proof}.verified"))
}

/// Whether the stamp of a row matches (spec 6): the stamp file holds exactly the text `dict verify
/// --config` writes for this row, this proof file, this crabpot and this runtime.
pub fn stamp_matches(base: &std::path::Path, proof: &str, row: &str, canonical: &str) -> bool {
    let Ok(proof_bytes) = std::fs::read(base.join(proof)) else {
        return false;
    };
    std::fs::read_to_string(stamp_path(base, proof))
        .is_ok_and(|t| t == stamp_text(row, canonical, &proof_bytes))
}

/// One host `[[meaning]]` row and its canonical TOML (what its stamp hashes).
#[derive(Clone, Debug)]
pub struct HostRow {
    pub meaning: Meaning,
    pub canonical: String,
}

/// The host layer of a `--config` file: its rows and the effective dictionary (host > core). The
/// dictionary is built once per host file and lives as long as the process (`&'static`), as the
/// core layer does.
#[derive(Clone, Debug)]
pub struct HostLayer {
    pub rows: Vec<HostRow>,
    pub dictionary: &'static Dictionary,
}

impl PartialEq for HostLayer {
    fn eq(&self, other: &Self) -> bool {
        std::ptr::eq(self.dictionary, other.dictionary)
    }
}

/// Read a host file's `[[meaning]]` rows (`items`, as TOML values) into the host layer over the core
/// layer (spec 4.3): rule 5 per row; rule 1 (one id twice in the host layer); rule 2 (a core row's id
/// without `override = true` and a proof); rule 4 (two host rows of one phrase, neither more
/// specific); rule 3 (a host row shadowing a core row of the same phrase without `override = true`
/// and a more specific guard); and, with `stamps`, the load rule (section 6: a verified host row
/// loads only with a matching `<proof>.verified`). `file` names the config file in messages; `base`
/// is its directory. `stamps` is false only for `crabpot dict verify --config`, which writes them.
pub fn host_layer(
    file: &str,
    items: &[toml::Value],
    base: &std::path::Path,
    stamps: bool,
) -> Result<HostLayer, String> {
    let core = core();
    let defined = runtime_names(crate::runtime_single());
    let err = |what: String| format!("crabpot: dictionary: {file}: {what}");
    let mut rows: Vec<HostRow> = Vec::new();
    for item in items {
        let id = item
            .get("id")
            .and_then(toml::Value::as_str)
            .unwrap_or("<no id>")
            .to_string();
        let raw: RawMeaning = item
            .clone()
            .try_into()
            .map_err(|e: toml::de::Error| err(format!("row {id}: {}", one_line(&e))))?;
        let silent = raw.own_args.is_none();
        let mut meaning = check_meaning(raw, file, &defined, Layer::Host).map_err(&err)?;
        // J105-LMF6: a row that does not say is taken to do as the core's row of the method: the one
        // that calls its helper, the one it replaces, or the first.
        if silent && meaning.own_args.is_some() {
            let of = |test: &dyn Fn(&Meaning) -> bool| {
                core.meanings
                    .iter()
                    .find(|c| c.js == meaning.js && !c.is_read() && !c.fast && test(c))
            };
            let row = of(&|c| c.py == meaning.py)
                .or_else(|| of(&|c| c.id == meaning.id))
                .or_else(|| of(&|_| true));
            if let Some(c) = row.filter(|c| c.own_args != c.arity) {
                meaning.own_args = c.own_args;
            }
        }
        rows.push(HostRow {
            meaning,
            canonical: canonical_toml(item),
        });
    }
    // Rule 1, in the host layer.
    let mut seen: HashSet<&str> = HashSet::new();
    for r in &rows {
        if !seen.insert(&r.meaning.id) {
            return Err(err(format!(
                "row {} is declared twice ({file}, {file})",
                r.meaning.id
            )));
        }
    }
    // Rule 2: the same id as a core row replaces it, with `override = true` and a proof only.
    let mut replaced: HashSet<&str> = HashSet::new();
    for r in &rows {
        let m = &r.meaning;
        if core.meanings.iter().any(|c| c.id == m.id) {
            if !m.override_ || m.proof.is_none() {
                return Err(err(format!(
                    "row {} replaces the core row {} without override = true and a proof",
                    m.id, m.id
                )));
            }
            replaced.insert(&m.id);
        } else if m.override_ && m.proof.is_none() {
            return Err(err(format!(
                "row {}: override = true needs its own proof",
                m.id
            )));
        }
    }
    // Rule 4, in the host layer.
    for (i, a) in rows.iter().enumerate() {
        for b in &rows[i + 1..] {
            let (a, b) = (&a.meaning, &b.meaning);
            if a.js_text == b.js_text
                && a.guard.overlaps(&b.guard)
                && !a.guard.more_specific(&b.guard)
                && !b.guard.more_specific(&a.guard)
            {
                return Err(err(format!(
                    "rows {} and {} both apply to {} {} (make one guard more specific)",
                    a.id, b.id, a.js_text, a.guard.shown
                )));
            }
        }
    }
    // Rule 3: shadowing a core row of the same phrase.
    for r in &rows {
        let m = &r.meaning;
        for c in &core.meanings {
            if c.js_text != m.js_text || c.id == m.id || replaced.contains(c.id.as_str()) {
                continue;
            }
            // J105-LM7: a fast form is asked for only where the phrase's general core row holds, so
            // the general row's own conflict says it all, and a host row that holds is always taken.
            if c.fast {
                continue;
            }
            // J105-LMF1: a row that replaces a core row (rule 2) stands where that row stood: a core row more
            // specific than both keeps answering its own guard.
            let narrower_sibling = core.meanings.iter().any(|old| {
                old.id == m.id && old.js_text == m.js_text && c.guard.more_specific(&old.guard)
            }) && c.guard.more_specific(&m.guard);
            if m.guard.overlaps(&c.guard)
                && !(m.override_ && m.guard.more_specific(&c.guard))
                && !narrower_sibling
            {
                return Err(err(format!(
                    "row {} overlaps the core row {} (both apply to {} {}): set override = true with a more specific guard, or narrow it",
                    m.id, c.id, m.js_text, m.guard.shown
                )));
            }
        }
    }
    // J105-DXX (DXR M2) refused an `op:` host row at load while the lowering ignored it. J105-OP1:
    // the lowering consults operator rows (`lower/rows.rs` `pick_op`), so they load as any other row.
    // Section 6: the load rule.
    if stamps {
        for r in &rows {
            let m = &r.meaning;
            if m.status != Status::Verified {
                continue;
            }
            let proof = m.proof.as_deref().unwrap_or("");
            if !stamp_matches(base, proof, &m.id, &r.canonical) {
                return Err(err(format!(
                    "row {} has no passing proof for this crabpot (run crabpot dict verify --config {file})",
                    m.id
                )));
            }
        }
    }
    let mut dictionary = Dictionary {
        meanings: core
            .meanings
            .iter()
            .filter(|c| !replaced.contains(c.id.as_str()))
            .cloned()
            .chain(rows.iter().map(|r| r.meaning.clone()))
            .collect(),
        names: core.names.clone(),
        ..Dictionary::default()
    };
    dictionary.index();
    Ok(HostLayer {
        rows,
        dictionary: Box::leak(Box::new(dictionary)),
    })
}

/// J105-DX4: an `[[adapter]]` row with a proof, as a row `dict verify` can run: `js` is the name
/// the proof cases call (a global's own name, or an import's local binding), unguarded, any arity,
/// verified. It is not a dictionary row (spec 4.1 point 1); `dict verify` only reads its cases.
pub fn adapter_meaning(id: &str, js: &str, proof: &str, file: &str) -> Result<Meaning, String> {
    let js_parsed = parse_js(js)?;
    let guard = parse_guard(None, &js_parsed)?;
    Ok(Meaning {
        id: id.to_string(),
        js: js_parsed,
        js_text: js.to_string(),
        guarded: false,
        guard,
        py: None,
        emit: Emit::Call,
        arity: Some((0, usize::MAX)),
        returns: Some(Returns::Any),
        index: false,
        callback: None,
        protos: Vec::new(),
        node: Some(NODE.to_string()),
        node_flags: Vec::new(),
        proof: Some(proof.to_string()),
        status: Status::Verified,
        why: String::new(),
        warn: None,
        override_: false,
        core: false,
        bind: Vec::new(),
        as_callback: None,
        fresh: false,
        own_method: false,
        own_symbol: false,
        narrows: None,
        own_args: None,
        fast: false,
        file: file.to_string(),
    })
}

thread_local! {
    /// The effective dictionary of the compile running on this thread (`active`).
    static ACTIVE: std::cell::Cell<Option<&'static Dictionary>> = const { std::cell::Cell::new(None) };
}

/// The dictionary the lowering reads: the host's effective dictionary while a compile with a host
/// layer runs on this thread (`Active`), else the core layer.
pub fn active() -> &'static Dictionary {
    ACTIVE.with(std::cell::Cell::get).unwrap_or_else(core)
}

/// While alive, `active()` on this thread answers `dictionary` (`None`: the core layer); dropping it
/// restores what was there before (a compile inside a compile, as `dict verify` runs one).
pub struct Active(Option<&'static Dictionary>);

impl Active {
    pub fn set(dictionary: Option<&'static Dictionary>) -> Active {
        Active(ACTIVE.with(|a| a.replace(dictionary)))
    }
}

impl Drop for Active {
    fn drop(&mut self) {
        ACTIVE.with(|a| a.set(self.0));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A runtime that defines the helpers the fixtures name.
    const RUNTIME: &str = "def _js_round(value):\n    pass\n\nasync def _js_m_split(r, s):\n    pass\n\n_JS_GLOBAL_THIS: _Final = 1\n\ndef _js_function_return_this(_source):\n    pass\n\n_js_code_generation_disallowed = 2\n";

    fn load_one(name: &str, text: &str) -> Result<Dictionary, String> {
        load(&[(name, text)], RUNTIME)
    }

    fn err(name: &str, text: &str) -> String {
        load_one(name, text).expect_err("the fixture must not load")
    }

    #[test]
    fn good_rows_load() {
        let d = load_one(
            "good.toml",
            include_str!("../tests/fixtures/dictionary/good.toml"),
        )
        .unwrap();
        assert_eq!(d.meanings.len(), 6);
        let round = d.static_call("Math", "round").unwrap();
        assert_eq!((round.helper(), round.min_max()), ("_js_round", (1, 1)));
        assert_eq!(d.method("split").unwrap().returns, Some(Returns::Array));
        // The guarded Function rows are loaded but not the unguarded lookup's answer.
        assert!(d.global_call("Function").is_none());
        assert!(d.is_global_row("Function"));
        assert!(d.is_namespace("Math"));
        assert!(d.is_object_proto_name("__proto__"));
        assert!(d.is_builtin_method_name("split"));
    }

    #[test]
    fn runtime_names_reads_defs_and_assignments() {
        let names = runtime_names(RUNTIME);
        for n in [
            "_js_round",
            "_js_m_split",
            "_JS_GLOBAL_THIS",
            "_js_function_return_this",
            "_js_code_generation_disallowed",
        ] {
            assert!(names.contains(n), "{n}");
        }
        assert!(!names.contains("pass"));
    }

    // ---- J105-GE1: the guard evaluator (`Guard::holds`, `Dictionary::select`) -----------------

    /// A row of `js` with the guard `when` (TOML inline table, empty = unguarded), helper `_js_round`.
    /// A row at a value read is a getter, so it takes no argument (V, dictionary.md 2).
    fn grow(id: &str, js: &str, when: &str) -> String {
        let arity = if when.contains("position = \"value\"") {
            "[0, 0]"
        } else {
            "[0, \"inf\"]"
        };
        let when = if when.is_empty() {
            String::new()
        } else {
            format!("when = {{ {when} }}\n")
        };
        format!(
            "[[meaning]]\nid = \"{id}\"\njs = \"{js}\"\n{when}py = \"_js_round\"\narity = {arity}\nreturns = \"any\"\nnode = \"26.13.0\"\nproof = \"p\"\nstatus = \"verified\"\nwhy = \"w\"\n"
        )
    }

    fn rows(list: &[(&str, &str, &str)]) -> Dictionary {
        let text: String = list.iter().map(|(i, j, w)| grow(i, j, w)).collect();
        load_one("t.toml", &text).unwrap_or_else(|e| panic!("{e}"))
    }

    fn arg(values: u16) -> ArgSite {
        ArgSite {
            values,
            literal: None,
        }
    }

    fn lit(kind: LitKind, value: Option<LitValue>) -> ArgSite {
        ArgSite {
            values: kind.values(),
            literal: Some((kind, value)),
        }
    }

    fn site(position: Position, receiver: u16, args: Vec<ArgSite>) -> Site {
        Site {
            position,
            receiver,
            args,
            spread: false,
            right: None,
        }
    }

    fn picked(d: &Dictionary, js: &str, s: &Site) -> Option<String> {
        d.select(js, s).map(|m| m.id.clone())
    }

    #[test]
    fn select_reads_each_guard_key() {
        // receiver
        let d = rows(&[("m", ".f", ""), ("m.str", ".f", "receiver = \"string\"")]);
        let call = |r| site(Position::Call, r, vec![]);
        assert_eq!(picked(&d, ".f", &call(V_STR)).as_deref(), Some("m.str"));
        assert_eq!(
            picked(&d, ".f", &call(V_STR | V_NULL)).as_deref(),
            Some("m")
        );
        // args (an `int` fact is inside `number`; a missing argument is `undefined`)
        let d = rows(&[("g", "G", ""), ("g.num", "G", "args = [\"number\"]")]);
        let one = |v| site(Position::Call, V_ALL, vec![arg(v)]);
        assert_eq!(picked(&d, "G", &one(V_INDEX)).as_deref(), Some("g.num"));
        assert_eq!(picked(&d, "G", &one(V_ALL)).as_deref(), Some("g"));
        let d = rows(&[("g", "G", ""), ("g.u", "G", "args = [\"undefined\"]")]);
        assert_eq!(
            picked(&d, "G", &site(Position::Call, V_ALL, vec![])).as_deref(),
            Some("g.u")
        );
        // arity
        let d = rows(&[("g", "G", ""), ("g.two", "G", "arity = [2, 2]")]);
        let n = |k: usize| site(Position::Call, V_ALL, vec![arg(V_ALL); k]);
        assert_eq!(picked(&d, "G", &n(2)).as_deref(), Some("g.two"));
        assert_eq!(picked(&d, "G", &n(3)).as_deref(), Some("g"));
        // literal: kind, value; -0 is not 0
        let d = rows(&[
            ("g", "G", ""),
            ("g.s", "G", "literal = [{ arg = 0, kind = \"string\" }]"),
            (
                "g.x",
                "G",
                "literal = [{ arg = 0, kind = \"string\", value = \"x\" }]",
            ),
            (
                "g.z",
                "G",
                "literal = [{ arg = 0, kind = \"number\", value = 0 }]",
            ),
            (
                "g.nz",
                "G",
                "literal = [{ arg = 0, kind = \"number\", value = -0.0 }]",
            ),
        ]);
        let with = |a| site(Position::Call, V_ALL, vec![a]);
        let s = |t: &str| lit(LitKind::String, Some(LitValue::Str(t.to_string())));
        let num = |f: f64| lit(LitKind::Number, Some(LitValue::Num(f.to_bits())));
        assert_eq!(picked(&d, "G", &with(s("x"))).as_deref(), Some("g.x"));
        assert_eq!(picked(&d, "G", &with(s("y"))).as_deref(), Some("g.s"));
        assert_eq!(
            picked(&d, "G", &with(lit(LitKind::String, None))).as_deref(),
            Some("g.s")
        );
        assert_eq!(picked(&d, "G", &with(arg(V_STR))).as_deref(), Some("g"));
        assert_eq!(picked(&d, "G", &with(num(0.0))).as_deref(), Some("g.z"));
        assert_eq!(picked(&d, "G", &with(num(-0.0))).as_deref(), Some("g.nz"));
        assert_eq!(picked(&d, "G", &with(num(1.0))).as_deref(), Some("g"));
        // position: `statement` is a `call`; `value` and `new` are neither
        let d = rows(&[
            ("g", "G", ""),
            ("g.st", "G", "position = \"statement\""),
            ("g.v", "G", "position = \"value\""),
            ("g.n", "G", "position = \"new\""),
        ]);
        let at = |p| site(p, V_ALL, vec![]);
        assert_eq!(picked(&d, "G", &at(Position::Call)).as_deref(), Some("g"));
        assert_eq!(
            picked(&d, "G", &at(Position::Statement)).as_deref(),
            Some("g.st")
        );
        assert_eq!(
            picked(&d, "G", &at(Position::Value)).as_deref(),
            Some("g.v")
        );
        assert_eq!(picked(&d, "G", &at(Position::New)).as_deref(), Some("g.n"));
        let d = rows(&[("g", "G", "")]);
        assert_eq!(picked(&d, "G", &at(Position::Value)), None);
        assert_eq!(picked(&d, "G", &at(Position::New)), None);
        assert_eq!(
            picked(&d, "G", &at(Position::Statement)).as_deref(),
            Some("g")
        );
        // spread = false; a spread site knows no count and nothing past the spread
        let d = rows(&[
            ("g", "G", ""),
            ("g.ns", "G", "spread = false"),
            ("g.a1", "G", "arity = [1, 1], spread = false"),
        ]);
        let spread = Site {
            spread: true,
            ..site(Position::Call, V_ALL, vec![])
        };
        assert_eq!(picked(&d, "G", &spread).as_deref(), Some("g"));
        assert_eq!(picked(&d, "G", &n(0)).as_deref(), Some("g.ns"));
        assert_eq!(picked(&d, "G", &n(1)).as_deref(), Some("g.a1"));
        let d = rows(&[("g", "G", ""), ("g.num", "G", "args = [\"number\"]")]);
        let spread_first = Site {
            spread: true,
            ..site(Position::Call, V_ALL, vec![])
        };
        assert_eq!(picked(&d, "G", &spread_first).as_deref(), Some("g"));
    }

    #[test]
    fn select_takes_the_most_specific_row() {
        // A chain: any < number < int < index, each implied by the next.
        let d = rows(&[
            ("g", "G", ""),
            ("g.num", "G", "args = [\"number\"]"),
            ("g.int", "G", "args = [\"int\"]"),
            ("g.idx", "G", "args = [\"index\"]"),
        ]);
        let one = |v| site(Position::Call, V_ALL, vec![arg(v)]);
        assert_eq!(picked(&d, "G", &one(V_INDEX)).as_deref(), Some("g.idx"));
        assert_eq!(picked(&d, "G", &one(V_INT)).as_deref(), Some("g.int"));
        assert_eq!(
            picked(&d, "G", &one(V_INDEX | V_INT)).as_deref(),
            Some("g.int")
        );
        assert_eq!(
            picked(&d, "G", &one(V_FINITE_FLOAT)).as_deref(),
            Some("g.num")
        );
        // A literal implies its kind's type; `statement` implies `call`; a narrower arity wins.
        let d = rows(&[
            ("g.str", "G", "args = [\"string\"]"),
            ("g.lit", "G", "literal = [{ arg = 0, kind = \"string\" }]"),
        ]);
        let s = lit(LitKind::String, None);
        assert_eq!(
            picked(&d, "G", &site(Position::Call, V_ALL, vec![s])).as_deref(),
            Some("g.lit")
        );
        let d = rows(&[
            ("g.call", "G", "position = \"call\", arity = [0, 2]"),
            ("g.st", "G", "position = \"statement\", arity = [0, 2]"),
            ("g.one", "G", "position = \"statement\", arity = [1, 1]"),
        ]);
        let st = |k: usize| site(Position::Statement, V_ALL, vec![arg(V_ALL); k]);
        assert_eq!(picked(&d, "G", &st(0)).as_deref(), Some("g.st"));
        assert_eq!(picked(&d, "G", &st(1)).as_deref(), Some("g.one"));
        assert_eq!(
            picked(&d, "G", &site(Position::Call, V_ALL, vec![arg(V_ALL)])).as_deref(),
            Some("g.call")
        );
        // A refuse row is selected like any other.
        let text = format!(
            "{}[[meaning]]\nid = \"g.r\"\njs = \"G\"\nwhen = {{ position = \"value\" }}\narity = [0, 0]\nstatus = \"refuse\"\nwhy = \"G read as a value\"\n",
            grow("g", "G", "")
        );
        let d = load_one("t.toml", &text).unwrap();
        let row = d
            .select("G", &site(Position::Value, V_ALL, vec![]))
            .unwrap();
        assert_eq!((row.id.as_str(), row.status), ("g.r", Status::Refuse));
    }

    #[test]
    fn optimistic_facts_select_the_unguarded_row() {
        // The lowering passes `V_ALL` for a value whose fact is optimistic (`top`), so no type
        // key holds and the less specific row is taken, as the method dispatch's `optimistic`
        // branch does.
        let d = rows(&[
            ("m", ".f", ""),
            ("m.str", ".f", "receiver = \"string\", args = [\"string\"]"),
        ]);
        let s = site(Position::Call, V_ALL, vec![arg(V_ALL)]);
        assert_eq!(picked(&d, ".f", &s).as_deref(), Some("m"));
        let s = site(Position::Call, V_STR, vec![arg(V_ALL)]);
        assert_eq!(picked(&d, ".f", &s).as_deref(), Some("m"));
        let s = site(Position::Call, V_STR, vec![arg(V_STR)]);
        assert_eq!(picked(&d, ".f", &s).as_deref(), Some("m.str"));
        assert!(d.typed(".f"));
        assert!(!rows(&[("m", ".f", "")]).typed(".f"));
    }

    macro_rules! bad {
        ($test:ident, $file:literal, $expected:literal) => {
            #[test]
            fn $test() {
                let text = include_str!(concat!("../tests/fixtures/dictionary/bad/", $file));
                assert_eq!(err($file, text), $expected);
            }
        };
    }

    bad!(
        unknown_key,
        "unknown-key.toml",
        "crabpot: dictionary: unknown-key.toml: row math.round: unknown field `helper`, expected one of `id`, `js`, `when`, `py`, `emit`, `arity`, `returns`, `callback`, `protos`, `node`, `node_flags`, `proof`, `status`, `why`, `warn`, `override`, `bind`, `as_callback`, `fresh`, `own_method`, `own_symbol`, `narrows`, `own_args`"
    );
    bad!(
        unknown_guard_key,
        "guard-expression.toml",
        "crabpot: dictionary: guard-expression.toml: row math.round: unknown field `version`, expected one of `receiver`, `args`, `arity`, `literal`, `position`, `spread`, `left`, `operand`, `right` in `when`"
    );
    bad!(
        unknown_type,
        "unknown-type.toml",
        "crabpot: dictionary: unknown-type.toml: row math.round: unknown variant `integer`, expected one of `string`, `number`, `float`, `int`, `index`, `finite-number`, `boolean`, `bigint`, `array`, `map`, `object`, `match`, `null`, `undefined`, `defined`, `any` in `when.args`"
    );
    bad!(
        wrong_type,
        "wrong-type.toml",
        "crabpot: dictionary: wrong-type.toml: row math.round: invalid type: integer `1`, expected a string in `py`"
    );
    bad!(
        missing_status,
        "missing-status.toml",
        "crabpot: dictionary: missing-status.toml: row math.round: missing field `status`"
    );
    bad!(
        bad_id,
        "bad-id.toml",
        "crabpot: dictionary: bad-id.toml: row _math: id must match [A-Za-z0-9][A-Za-z0-9_.:-]*"
    );
    bad!(
        bad_js,
        "bad-js.toml",
        "crabpot: dictionary: bad-js.toml: row math.round: js \"Math.round()\" is none of .name, Ns.name, Ns.a.b, name, op:<operator>"
    );
    bad!(
        npm_row,
        "npm-row.toml",
        "crabpot: dictionary: npm-row.toml: row ms.default: js \"npm:ms/default\": npm: and node: rows belong to the community layer, which 0.2.0 does not load"
    );
    bad!(
        duplicate_id,
        "duplicate-id.toml",
        "crabpot: dictionary: duplicate-id.toml: row math.round is declared twice (duplicate-id.toml, duplicate-id.toml)"
    );
    bad!(
        ambiguous,
        "ambiguous.toml",
        "crabpot: dictionary: ambiguous.toml: rows global.Function.a and global.Function.b both apply to Function when = { position = \"call\" } (make one guard more specific)"
    );
    bad!(
        ambiguous_unguarded,
        "ambiguous-unguarded.toml",
        "crabpot: dictionary: ambiguous-unguarded.toml: rows math.round and math.round.again both apply to Math.round when = {} (make one guard more specific)"
    );
    bad!(
        ambiguous_match_array,
        "ambiguous-match-array.toml",
        "crabpot: dictionary: ambiguous-match-array.toml: rows method.at.match and method.at.array both apply to .at when = { receiver = \"match\" } (make one guard more specific)"
    );
    bad!(
        ambiguous_number_types,
        "ambiguous-number-types.toml",
        "crabpot: dictionary: ambiguous-number-types.toml: rows math.round.float and math.round.finite both apply to Math.round when = { args = [\"float\"] } (make one guard more specific)"
    );
    bad!(
        py_undefined,
        "py-undefined.toml",
        "crabpot: dictionary: py-undefined.toml: row math.round: py \"_js_round_half_up\" is not defined by the runtime"
    );
    bad!(
        py_builtin,
        "py-builtin.toml",
        "crabpot: dictionary: py-builtin.toml: row math.round: py \"round\" is not a runtime helper (_js_..., _js_m_...) or loanword (_JS_...)"
    );
    bad!(
        py_missing,
        "py-missing.toml",
        "crabpot: dictionary: py-missing.toml: row math.round: py is required unless status = \"refuse\""
    );
    bad!(
        value_without_literals,
        "value-without-literals.toml",
        "crabpot: dictionary: value-without-literals.toml: row global.Function.return-this: emit = \"value\" needs every argument guarded as a literal (when.literal)"
    );
    bad!(
        binop_without_types,
        "binop-without-types.toml",
        "crabpot: dictionary: binop-without-types.toml: row op.loose-eq: emit = \"binop\" needs an op: row with when.args proving both operand types (one proven string is enough for == on op:=== and != on op:!==)"
    );
    // J105-LM5d: `not` writes `not helper(...)`, a boolean, at an operator's site.
    bad!(
        not_of_a_method,
        "not-of-a-method.toml",
        "crabpot: dictionary: not-of-a-method.toml: row method.includes: emit = \"not\" is for op: rows with a helper (_js_...) and returns = \"boolean\""
    );
    bad!(
        not_of_a_value,
        "not-of-a-value.toml",
        "crabpot: dictionary: not-of-a-value.toml: row op.not: emit = \"not\" is for op: rows with a helper (_js_...) and returns = \"boolean\""
    );
    // J105-LM5d: one proven string is enough for `===` only: `"1" == 1` holds in JS.
    bad!(
        binop_one_string_loose,
        "binop-one-string-loose.toml",
        "crabpot: dictionary: binop-one-string-loose.toml: row op.loose-eq.string: emit = \"binop\" needs an op: row with when.args proving both operand types (one proven string is enough for == on op:=== and != on op:!==)"
    );
    bad!(
        binop_one_number,
        "binop-one-number.toml",
        "crabpot: dictionary: binop-one-number.toml: row op.strict-eq.number: emit = \"binop\" needs an op: row with when.args proving both operand types (one proven string is enough for == on op:=== and != on op:!==)"
    );
    bad!(
        binop_identity_of_strings,
        "binop-identity-of-strings.toml",
        "crabpot: dictionary: binop-identity-of-strings.toml: row op.strict-eq.same-string: py \"is\" (identity) needs an op: row with an operand guarded as null or undefined"
    );
    bad!(
        override_in_core,
        "override-in-core.toml",
        "crabpot: dictionary: override-in-core.toml: row math.round: override is not allowed in a core row"
    );
    bad!(
        returns_missing,
        "returns-missing.toml",
        "crabpot: dictionary: returns-missing.toml: row math.round: returns is required when status = \"verified\""
    );
    bad!(
        node_other,
        "node-other.toml",
        "crabpot: dictionary: node-other.toml: row math.round: node \"24.0.0\": a core row's proof runs on \"26.13.0\""
    );
    bad!(
        proof_missing,
        "proof-missing.toml",
        "crabpot: dictionary: proof-missing.toml: row math.round: proof is required when status = \"verified\""
    );
    bad!(
        node_flag_other,
        "node-flag-other.toml",
        "crabpot: dictionary: node-flag-other.toml: row global.eval.call: node_flags \"--expose-gc\": only \"--disallow-code-generation-from-strings\" is allowed"
    );
    bad!(
        arity_on_op,
        "arity-on-op.toml",
        "crabpot: dictionary: arity-on-op.toml: row op.loose-eq.same-string: arity is not allowed on op: rows"
    );
    bad!(
        arity_missing,
        "arity-missing.toml",
        "crabpot: dictionary: arity-missing.toml: row math.round: arity is required (method, static and global rows)"
    );
    bad!(
        arity_bad,
        "arity-bad.toml",
        "crabpot: dictionary: arity-bad.toml: row math.round: arity must be [min, max], min an integer, max an integer or \"inf\", min <= max"
    );
    bad!(
        receiver_not_method,
        "receiver-not-method.toml",
        "crabpot: dictionary: receiver-not-method.toml: row math.round: when.receiver is for method rows (js = \".name\") only"
    );
    bad!(
        position_on_op,
        "position-on-op.toml",
        "crabpot: dictionary: position-on-op.toml: row op.loose-eq.same-string: when.position is not allowed on op: rows"
    );
    bad!(
        spread_true,
        "spread-true.toml",
        "crabpot: dictionary: spread-true.toml: row math.round: when.spread may only be false"
    );
    bad!(
        why_two_lines,
        "why-two-lines.toml",
        "crabpot: dictionary: why-two-lines.toml: row math.round: why must be one non-empty line"
    );
    bad!(
        unknown_table,
        "unknown-table.toml",
        "crabpot: dictionary: unknown-table.toml: unknown key adapter (a file holds [[meaning]] rows and [[names]] lists)"
    );
    bad!(
        names_unknown_kind,
        "names-unknown-kind.toml",
        "crabpot: dictionary: names-unknown-kind.toml: names: unknown variant `globals`, expected one of `builtin-methods`, `object-prototype`, `reserved-globals`, `node-globals`, `scoped-globals`, `this-arg-callbacks`, `legacy-html`, `pure-builtins` in `kind`"
    );
    bad!(
        names_no_proto,
        "names-no-proto.toml",
        "crabpot: dictionary: names-no-proto.toml: names: a builtin-methods list needs proto"
    );
    bad!(
        names_bad_proto,
        "names-bad-proto.toml",
        "crabpot: dictionary: names-bad-proto.toml: names: proto \"Symbol\" is not one of String, Array, Map/Set, RegExp, Number, Function, Object, Buffer"
    );
    bad!(
        names_node_other,
        "names-node-other.toml",
        "crabpot: dictionary: names-node-other.toml: names: node \"24.0.0\": a core list is checked against \"26.13.0\""
    );
    bad!(
        literal_wrong_kind,
        "literal-wrong-kind.toml",
        "crabpot: dictionary: literal-wrong-kind.toml: row global.Function.return-this: when.literal for argument 0: the value is not a literal of its kind"
    );
}
