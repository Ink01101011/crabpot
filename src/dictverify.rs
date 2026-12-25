//! `crabpot dict verify` (J105-DX3a, `docs/compiler/dictionary.md` section 5): the proof of a
//! dictionary row.
//!
//! For one row: its hand-written cases (`dictionary/proofs/<id>.jsonl`) and the generator's hard
//! values (5.2) become one tiny TypeScript module (one function per case). Node 26.13.0 runs it (or
//! its recorded answers are read), `crabpot` compiles it, and the interpreter runs the compiled
//! module under two hash seeds. Both sides print through the corpus harness's canonicaliser
//! (`scripts/corpus/node_driver.mjs`, `py_driver.py`, embedded below, never a second copy), and the
//! two texts are compared as text: `-0` vs `0`, `NaN`, `undefined` vs `null`, int vs float, lone
//! surrogates, holes and exceptions (class + message) all count.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};
use std::sync::atomic::{AtomicUsize, Ordering};

use sha2::{Digest, Sha256};

use crate::dictionary::{
    self, CORE_FILES, Emit, Js, LitKind, LitValue, Meaning, NODE, NamesKind, Position, Site,
    Status, V_ALL, V_ARRAY, V_BIGINT, V_BOOL, V_FINITE_FLOAT, V_INDEX, V_INT, V_MAP, V_NONFINITE,
    V_NULL, V_OBJECT, V_STR, V_UNDEF,
};

mod facts;
pub mod mutate;
pub mod own_args;
mod sites;
mod streams;

use sites::{About, Chosen};
use streams::{STREAMS, stream_key};

/// The corpus harness's Node half of the canonicaliser (`scripts/corpus/node_driver.mjs`).
pub const NODE_DRIVER: &str = include_str!("../scripts/corpus/node_driver.mjs");
/// The corpus harness's Python half (`scripts/corpus/py_driver.py`).
pub const PY_DRIVER: &str = include_str!("../scripts/corpus/py_driver.py");

pub const USAGE: &str = "usage: crabpot dict verify [--row ID]... [--config FILE] [--core] [--names] [--record-node]\n                          [--node PATH] [--python PATH] [--jobs N] [--json FILE] [--dictionary DIR]\n       crabpot dict verify --mutate FILE|ROW|all [--mutate ...] [--jobs N]";

/// The hash seeds Python runs under (spec 5.3 step 3).
const SEEDS: [u32; 2] = [0, 4242];
/// At most this many generated cases per row (spec 5.2).
const MAX_CASES: usize = 64;
/// How many calls a property case makes (spec 5.3).
const DEFAULT_REPEAT: usize = 100;
/// At least this many hand-written cases per verified row (spec 5.3).
const MIN_HAND: usize = 5;
/// The helpers the lowering writes in its own words (`isinstance(x, list)`), so no case shows the name.
const INLINED: [&str; 1] = ["_js_is_array"];

// ---- JSON (the repository has no JSON crate; the proof files are small) ------------------------

/// A JSON value. A number keeps its text, so `9007199254740993` is written to TypeScript as it was.
#[derive(Clone, Debug, PartialEq)]
pub enum Json {
    Null,
    Bool(bool),
    Num(String),
    Str(String),
    Arr(Vec<Json>),
    Obj(Vec<(String, Json)>),
}

impl Json {
    pub fn parse(text: &str) -> Result<Json, String> {
        let mut p = JsonParser {
            s: text.as_bytes(),
            i: 0,
        };
        let value = p.value()?;
        p.ws();
        if p.i != p.s.len() {
            return Err(format!("trailing text at byte {}", p.i));
        }
        Ok(value)
    }

    pub fn get(&self, key: &str) -> Option<&Json> {
        match self {
            Json::Obj(fields) => fields.iter().find(|(k, _)| k == key).map(|(_, v)| v),
            _ => None,
        }
    }
}

/// `s` as a JSON string literal.
pub fn json_str(s: &str) -> String {
    let mut out = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

struct JsonParser<'a> {
    s: &'a [u8],
    i: usize,
}

impl JsonParser<'_> {
    fn ws(&mut self) {
        while self.i < self.s.len() && matches!(self.s[self.i], b' ' | b'\t' | b'\n' | b'\r') {
            self.i += 1;
        }
    }

    fn eat(&mut self, c: u8) -> Result<(), String> {
        self.ws();
        if self.s.get(self.i) == Some(&c) {
            self.i += 1;
            Ok(())
        } else {
            Err(format!("expected `{}` at byte {}", c as char, self.i))
        }
    }

    fn value(&mut self) -> Result<Json, String> {
        self.ws();
        match self.s.get(self.i) {
            None => Err("unexpected end".to_string()),
            Some(b'{') => {
                self.i += 1;
                let mut fields = Vec::new();
                self.ws();
                if self.s.get(self.i) == Some(&b'}') {
                    self.i += 1;
                    return Ok(Json::Obj(fields));
                }
                loop {
                    self.ws();
                    let key = self.string()?;
                    self.eat(b':')?;
                    let value = self.value()?;
                    if fields.iter().any(|(k, _)| *k == key) {
                        return Err(format!("duplicate key {key}"));
                    }
                    fields.push((key, value));
                    self.ws();
                    match self.s.get(self.i) {
                        Some(b',') => self.i += 1,
                        Some(b'}') => {
                            self.i += 1;
                            return Ok(Json::Obj(fields));
                        }
                        _ => return Err(format!("expected `,` or `}}` at byte {}", self.i)),
                    }
                }
            }
            Some(b'[') => {
                self.i += 1;
                let mut items = Vec::new();
                self.ws();
                if self.s.get(self.i) == Some(&b']') {
                    self.i += 1;
                    return Ok(Json::Arr(items));
                }
                loop {
                    items.push(self.value()?);
                    self.ws();
                    match self.s.get(self.i) {
                        Some(b',') => self.i += 1,
                        Some(b']') => {
                            self.i += 1;
                            return Ok(Json::Arr(items));
                        }
                        _ => return Err(format!("expected `,` or `]` at byte {}", self.i)),
                    }
                }
            }
            Some(b'"') => Ok(Json::Str(self.string()?)),
            Some(b't') if self.s[self.i..].starts_with(b"true") => {
                self.i += 4;
                Ok(Json::Bool(true))
            }
            Some(b'f') if self.s[self.i..].starts_with(b"false") => {
                self.i += 5;
                Ok(Json::Bool(false))
            }
            Some(b'n') if self.s[self.i..].starts_with(b"null") => {
                self.i += 4;
                Ok(Json::Null)
            }
            Some(_) => {
                let start = self.i;
                while self.i < self.s.len()
                    && matches!(
                        self.s[self.i],
                        b'-' | b'+' | b'.' | b'e' | b'E' | b'0'..=b'9'
                    )
                {
                    self.i += 1;
                }
                let text = std::str::from_utf8(&self.s[start..self.i]).unwrap_or("");
                if text.is_empty() || text.parse::<f64>().is_err() {
                    return Err(format!("not a JSON value at byte {start}"));
                }
                Ok(Json::Num(text.to_string()))
            }
        }
    }

    fn hex4(&mut self) -> Result<u16, String> {
        let digits = self
            .s
            .get(self.i..self.i + 4)
            .and_then(|b| std::str::from_utf8(b).ok())
            .and_then(|t| u16::from_str_radix(t, 16).ok())
            .ok_or_else(|| format!("bad \\u escape at byte {}", self.i))?;
        self.i += 4;
        Ok(digits)
    }

    fn string(&mut self) -> Result<String, String> {
        if self.s.get(self.i) != Some(&b'"') {
            return Err(format!("expected a string at byte {}", self.i));
        }
        self.i += 1;
        let mut out: Vec<u8> = Vec::new();
        loop {
            let Some(&b) = self.s.get(self.i) else {
                return Err("unterminated string".to_string());
            };
            self.i += 1;
            match b {
                b'"' => break,
                b'\\' => {
                    let Some(&e) = self.s.get(self.i) else {
                        return Err("unterminated escape".to_string());
                    };
                    self.i += 1;
                    let ch = match e {
                        b'"' => '"',
                        b'\\' => '\\',
                        b'/' => '/',
                        b'b' => '\u{8}',
                        b'f' => '\u{c}',
                        b'n' => '\n',
                        b'r' => '\r',
                        b't' => '\t',
                        b'u' => {
                            let hi = self.hex4()?;
                            let code = if (0xD800..0xDC00).contains(&hi) {
                                if self.s[self.i..].starts_with(b"\\u") {
                                    self.i += 2;
                                    let lo = self.hex4()?;
                                    if !(0xDC00..0xE000).contains(&lo) {
                                        return Err("a lone surrogate: write it as {\"$\": \"units\", \"v\": [...]}".to_string());
                                    }
                                    0x10000
                                        + ((u32::from(hi) - 0xD800) << 10)
                                        + (u32::from(lo) - 0xDC00)
                                } else {
                                    return Err("a lone surrogate: write it as {\"$\": \"units\", \"v\": [...]}".to_string());
                                }
                            } else if (0xDC00..0xE000).contains(&hi) {
                                return Err("a lone surrogate: write it as {\"$\": \"units\", \"v\": [...]}".to_string());
                            } else {
                                u32::from(hi)
                            };
                            char::from_u32(code).ok_or("bad code point")?
                        }
                        _ => return Err(format!("bad escape at byte {}", self.i)),
                    };
                    let mut buf = [0u8; 4];
                    out.extend_from_slice(ch.encode_utf8(&mut buf).as_bytes());
                }
                _ => out.push(b),
            }
        }
        String::from_utf8(out).map_err(|_| "string is not UTF-8".to_string())
    }
}

// ---- TypeScript text of a value ----------------------------------------------------------------

/// A JS string literal for these UTF-16 units: printable ASCII as is, everything else `\uXXXX`.
pub fn js_string(units: &[u16]) -> String {
    let mut out = String::from("\"");
    for &u in units {
        match u {
            0x22 => out.push_str("\\\""),
            0x5c => out.push_str("\\\\"),
            0x20..=0x7e => out.push(u as u8 as char),
            _ => out.push_str(&format!("\\u{u:04x}")),
        }
    }
    out.push('"');
    out
}

fn is_hole(v: &Json) -> bool {
    matches!(v.get("$"), Some(Json::Str(t)) if t == "hole")
}

/// The TypeScript text of a proof-file value (spec 5.1: JSON plus the typed encoding).
pub fn ts_literal(v: &Json) -> Result<String, String> {
    match v {
        Json::Null => Ok("null".to_string()),
        Json::Bool(b) => Ok(b.to_string()),
        Json::Num(t) => Ok(t.clone()),
        Json::Str(s) => Ok(js_string(&s.encode_utf16().collect::<Vec<_>>())),
        Json::Arr(items) => {
            let mut parts = Vec::new();
            for item in items {
                parts.push(if is_hole(item) {
                    String::new()
                } else {
                    ts_literal(item)?
                });
            }
            let mut text = parts.join(", ");
            if items.last().is_some_and(is_hole) {
                text.push(',');
            }
            Ok(format!("[{text}]"))
        }
        Json::Obj(fields) => {
            if let Some(tag) = v.get("$") {
                let Json::Str(tag) = tag else {
                    return Err("`$` must be a string".to_string());
                };
                return match tag.as_str() {
                    "-0" => Ok("-0".to_string()),
                    "NaN" => Ok("NaN".to_string()),
                    "Infinity" => Ok("Infinity".to_string()),
                    "-Infinity" => Ok("-Infinity".to_string()),
                    "undefined" => Ok("undefined".to_string()),
                    "bigint" => match v.get("v") {
                        Some(Json::Str(d))
                            if !d.is_empty()
                                && d.trim_start_matches('-')
                                    .chars()
                                    .all(|c| c.is_ascii_digit()) =>
                        {
                            Ok(format!("{d}n"))
                        }
                        _ => Err("bigint needs `v`: a decimal string".to_string()),
                    },
                    "units" => match v.get("v") {
                        Some(Json::Arr(units)) => {
                            let mut list = Vec::new();
                            for u in units {
                                match u {
                                    Json::Num(t) => {
                                        list.push(t.parse::<u16>().map_err(|_| {
                                            format!("units: {t} is not a UTF-16 unit")
                                        })?)
                                    }
                                    _ => return Err("units: `v` is a list of numbers".to_string()),
                                }
                            }
                            Ok(js_string(&list))
                        }
                        _ => Err("units needs `v`: a list of numbers".to_string()),
                    },
                    // J105-DX3b: a Map and a Set, so that a method row's receiver can be one
                    // (`{"$": "map", "v": [[1, "a"]]}`, `{"$": "set", "v": [1, 2]}`).
                    "map" | "set" => match v.get("v") {
                        Some(Json::Arr(items)) => {
                            let mut parts = Vec::new();
                            for item in items {
                                parts.push(ts_literal(item)?);
                            }
                            let kind = if tag == "map" { "Map" } else { "Set" };
                            Ok(format!("new {kind}([{}])", parts.join(", ")))
                        }
                        _ => Err(format!("{tag} needs `v`: a list")),
                    },
                    "hole" => Err("a hole is only written inside an array".to_string()),
                    other => Err(format!("unknown typed value `{other}`")),
                };
            }
            let mut parts = Vec::new();
            for (k, x) in fields {
                parts.push(format!(
                    "{}: {}",
                    js_string(&k.encode_utf16().collect::<Vec<_>>()),
                    ts_literal(x)?
                ));
            }
            Ok(format!("{{{}}}", parts.join(", ")))
        }
    }
}

// ---- cases -------------------------------------------------------------------------------------

/// A property a nondeterministic row's answers must have (spec 5.3).
#[derive(Clone, Debug, PartialEq)]
pub enum Prop {
    Type(String),
    Range(f64, f64),
    Integer,
    Length(usize),
    UnitsIn(String),
    NearWallClockMs(f64),
    Distinct,
}

impl Prop {
    fn kind(&self) -> Option<&str> {
        match self {
            Prop::Type(name) => Some(name),
            _ => None,
        }
    }
}

#[derive(Clone, Debug)]
enum Body {
    /// One expression: the answer.
    Expr(String),
    /// A statement body that sets `result`.
    Program(String),
}

#[derive(Clone, Debug)]
struct Case {
    id: String,
    hand: bool,
    body: Body,
    about: About,
    expect_refused: bool,
    props: Vec<Prop>,
    repeat: usize,
    /// For the "one per type in `protos`" rule: the receiver's value class.
    receiver_class: Option<u16>,
    /// J105-LM8: each argument's value class, where the case writes it as a value of a known one.
    arg_classes: Vec<Option<u16>>,
    /// J105-GE1: `"guard": false`, a hand case where the row's guard does not hold (the less
    /// specific row, or the old refusal, answers it). A guarded row needs one.
    guard_off: bool,
    /// J105-DT1: `"tz"`, the time zone both Node and Python run the case in (`TZ`); `None` is
    /// `UTC`, as every case ran before.
    tz: Option<String>,
    /// J105-OC12: `"host"`, the machine the case's recording belongs to (one of `HOSTS`). On another one the
    /// recording is not compared: live Node is what Python must equal, or the case may be refused.
    host: Option<String>,
}

/// J105-OC12: the machines a case's `"host"` may name (Node's `process.platform`-`process.arch`).
const HOSTS: [&str; 6] = [
    "darwin-arm64",
    "darwin-x64",
    "linux-arm64",
    "linux-x64",
    "win32-arm64",
    "win32-x64",
];

/// J105-OC12: this machine, named as in `HOSTS`.
fn this_machine() -> String {
    let os = match std::env::consts::OS {
        "macos" => "darwin",
        "windows" => "win32",
        os => os,
    };
    let arch = match std::env::consts::ARCH {
        "aarch64" => "arm64",
        "x86_64" => "x64",
        arch => arch,
    };
    format!("{os}-{arch}")
}

/// J105-DT1: the zone a case runs in when it names none.
const DEFAULT_TZ: &str = "UTC";

fn num_of(v: &Json) -> Result<f64, String> {
    match v {
        Json::Num(t) => t.parse().map_err(|_| format!("{t} is not a number")),
        _ => Err("a number was expected".to_string()),
    }
}

fn parse_props(v: &Json) -> Result<Vec<Prop>, String> {
    let list: Vec<&Json> = match v {
        Json::Arr(items) => items.iter().collect(),
        one @ Json::Obj(_) => vec![one],
        _ => return Err("`property` is an object or a list of objects".to_string()),
    };
    let mut out = Vec::new();
    for item in list {
        let Json::Obj(fields) = item else {
            return Err("`property` entries are objects".to_string());
        };
        if fields.len() != 1 {
            return Err("a property entry has exactly one key".to_string());
        }
        let (key, value) = &fields[0];
        out.push(match (key.as_str(), value) {
            ("type", Json::Str(t)) => Prop::Type(t.clone()),
            ("range", Json::Arr(r)) if r.len() == 2 => Prop::Range(num_of(&r[0])?, num_of(&r[1])?),
            ("integer", Json::Bool(true)) => Prop::Integer,
            ("length", n @ Json::Num(_)) => Prop::Length(num_of(n)? as usize),
            ("units-in", Json::Str(a)) => Prop::UnitsIn(a.clone()),
            ("near-wall-clock-ms", n @ Json::Num(_)) => Prop::NearWallClockMs(num_of(n)?),
            ("distinct", Json::Bool(true)) => Prop::Distinct,
            (other, _) => return Err(format!("unknown property `{other}`")),
        });
    }
    Ok(out)
}

/// The class of a hand case's receiver value, for the "one hand case per `protos` type" rule.
fn class_of(v: &Json) -> u16 {
    match v {
        Json::Str(_) => V_STR,
        Json::Num(_) => V_INT | V_INDEX | V_FINITE_FLOAT,
        Json::Bool(_) => V_BOOL,
        Json::Null => V_NULL,
        Json::Arr(_) => V_ARRAY,
        Json::Obj(_) => match v.get("$") {
            Some(Json::Str(t)) => match t.as_str() {
                "-0" => V_FINITE_FLOAT,
                "NaN" | "Infinity" | "-Infinity" => V_NONFINITE,
                "undefined" => V_UNDEF,
                "bigint" => V_BIGINT,
                "units" => V_STR,
                "map" | "set" => V_MAP,
                _ => 0,
            },
            _ => V_OBJECT,
        },
    }
}

/// The proto name a hand case's receiver stands for (`protos` lists type names, `String` ...).
fn proto_class(proto: &str) -> Option<u16> {
    Some(match proto {
        "String" => V_STR,
        "Number" => V_INT | V_INDEX | V_FINITE_FLOAT | V_NONFINITE,
        "Boolean" => V_BOOL,
        "BigInt" => V_BIGINT,
        "Array" => V_ARRAY,
        "Object" => V_OBJECT,
        "Map" | "Set" => V_MAP,
        _ => return None,
    })
}

/// The expression of a row on a receiver and arguments, at the position its guard names (J105-GE1:
/// `new` builds `new G(...)`, `value` reads the phrase without calling it; `call` and `statement`
/// call it, a statement's case being written as one by `case_body`).
fn call_expr(row: &Meaning, receiver: Option<&str>, args: &[String]) -> Result<String, String> {
    let list = args.join(", ");
    match row.guard.position() {
        Some(Position::Value) => {
            if !args.is_empty() {
                return Err("a position = \"value\" row's case has no `args`".to_string());
            }
            return match &row.js {
                Js::Method(m) => {
                    let recv = receiver.ok_or("a method row's case needs a `receiver`")?;
                    Ok(format!("({recv}).{m}"))
                }
                Js::Static(ns, m) => Ok(format!("{ns}.{m}")),
                Js::Global(g) | Js::Node(_, g) => Ok(g.clone()),
                Js::Op(_) => Err("an `op:` row has no position".to_string()),
            };
        }
        Some(Position::New) => match &row.js {
            Js::Static(ns, m) => return Ok(format!("new {ns}.{m}({list})")),
            Js::Global(g) | Js::Node(_, g) => return Ok(format!("new {g}({list})")),
            _ => {}
        },
        _ => {}
    }
    match &row.js {
        Js::Method(m) => {
            let recv = receiver.ok_or("a method row's case needs a `receiver`")?;
            Ok(format!("({recv}).{m}({list})"))
        }
        Js::Static(ns, m) => Ok(format!("{ns}.{m}({list})")),
        // J105-MO1: a `node:` row's export is bound by its import (`node_header`).
        Js::Global(g) | Js::Node(_, g) => Ok(format!("{g}({list})")),
        // J105-LM0c (O): a `when.right` row's case has the left operand only.
        Js::Op(op) => match row.guard.right() {
            Some(right) if args.len() == 1 => op_expr(op, &[args[0].clone(), right.to_string()]),
            Some(right) => Err(format!(
                "an op:{op} case of a when.right row has the left operand only in `args` (the right one is {right})"
            )),
            None => op_expr(op, args),
        },
    }
}

/// J105-OP1: the expression of an `op:` row on its operands (spec 2.2: `args[0]` left, `args[1]`
/// right; a unary operator's operand is `args[0]`). `truthy` is ToBoolean read through `?:`.
fn op_expr(op: &str, args: &[String]) -> Result<String, String> {
    let n = crate::dictionary::operands_of(op).ok_or(format!("op:{op} is not an operator"))?;
    if args.len() != n {
        return Err(format!(
            "an op:{op} case has {n} operand(s) in `args`, not {}",
            args.len()
        ));
    }
    // J105-LM0c (O): `delete` acts on a reference, which no operand value is (`delete (undefined)` is
    // a SyntaxError in a module and would take every other case with it).
    if op == "delete" {
        return Err("an op:delete case is a `program` (its operand is a reference)".to_string());
    }
    Ok(match (op, args) {
        ("truthy", [x]) => format!("(({x}) ? true : false)"),
        ("unary+", [x]) => format!("+({x})"),
        ("unary-", [x]) => format!("-({x})"),
        (_, [x]) => format!("{op} ({x})"),
        (_, [left, right]) => format!("({left}) {op} ({right})"),
        _ => return Err(format!("op:{op} takes one or two operands")),
    })
}

/// J105-GE1: a case's body: a `statement` row's call stands as a statement (its answer is
/// discarded, so the case compares what it does: a throw, or `undefined`). J105-LM2c: a Float64Array is made only as
/// a `const`'s initializer and is no value itself: its case answers its length and its two ends.
fn case_body(row: &Meaning, expr: String) -> Body {
    if row.guard.position() == Some(Position::Statement) {
        Body::Program(format!("{expr};"))
    } else if row.id == "global.Float64Array.new.length" {
        Body::Program(format!(
            "const t = {expr}; result = [t.length, t[0], t[t.length - 1]];"
        ))
    } else {
        Body::Expr(expr)
    }
}

/// J105-GE1: the TypeScript text of a literal guard's argument: its value, or (a kind without a
/// value) the first hard value of the kind, itself a literal.
fn literal_text(kind: LitKind, value: Option<&LitValue>) -> String {
    match value {
        Some(LitValue::Str(s)) => json_str(s),
        Some(LitValue::Num(bits)) => {
            let f = f64::from_bits(*bits);
            if f == 0.0 && f.is_sign_negative() {
                "-0".to_string()
            } else if f.is_nan() {
                "NaN".to_string()
            } else if f.is_infinite() {
                if f > 0.0 { "Infinity" } else { "-Infinity" }.to_string()
            } else {
                format!("{f}")
            }
        }
        Some(LitValue::Bool(b)) => b.to_string(),
        None => match kind {
            LitKind::String => "\"abc\"".to_string(),
            LitKind::Number => "1".to_string(),
            LitKind::Boolean => "true".to_string(),
            LitKind::Null => "null".to_string(),
        },
    }
}

/// Read `proofs/<id>.jsonl`: the hand-written cases, in file order.
fn parse_proof(row: &Meaning, text: &str) -> Result<Vec<Case>, String> {
    let mut cases: Vec<Case> = Vec::new();
    for (n, line) in text.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let at = |e: String| format!("line {}: {e}", n + 1);
        let obj = Json::parse(line).map_err(&at)?;
        let Json::Obj(fields) = &obj else {
            return Err(at("a case is a JSON object".to_string()));
        };
        for (k, _) in fields {
            if !matches!(
                k.as_str(),
                "id" | "receiver"
                    | "args"
                    | "program"
                    | "expect"
                    | "property"
                    | "repeat"
                    | "note"
                    | "guard"
                    | "tz"
                    | "host"
                    | "at"
            ) {
                return Err(at(format!("unknown key `{k}`")));
            }
        }
        let id = match obj.get("id") {
            Some(Json::Str(s)) if !s.is_empty() => s.clone(),
            _ => return Err(at("a case needs an `id`".to_string())),
        };
        if cases.iter().any(|c| c.id == id) {
            return Err(at(format!("case id `{id}` is used twice")));
        }
        let expect_refused = match obj.get("expect") {
            None => false,
            Some(Json::Str(s)) if s == "refused" => true,
            Some(_) => return Err(at("`expect` is `\"refused\"` or absent".to_string())),
        };
        let props = match obj.get("property") {
            Some(p) => parse_props(p).map_err(&at)?,
            None => Vec::new(),
        };
        let guard_off = match obj.get("guard") {
            None => false,
            Some(Json::Bool(false)) => true,
            Some(_) => {
                return Err(at(
                    "`guard` is `false` (a case where the row's guard does not hold) or absent"
                        .to_string(),
                ));
            }
        };
        let repeat = match obj.get("repeat") {
            Some(n) => num_of(n).map_err(&at)? as usize,
            None => DEFAULT_REPEAT,
        };
        let tz = match obj.get("tz") {
            None => None,
            Some(Json::Str(z)) if !z.is_empty() && !z.contains(['\0', '\n']) => Some(z.clone()),
            Some(_) => {
                return Err(at(
                    "`tz` is a time zone name (a non-empty string)".to_string()
                ));
            }
        };
        let host = match obj.get("host") {
            None => None,
            Some(Json::Str(h)) if HOSTS.contains(&h.as_str()) => Some(h.clone()),
            Some(_) => return Err(at(format!("`host` is one of {}", HOSTS.join(", ")))),
        };
        let at_text = match obj.get("at") {
            None => None,
            Some(Json::Str(t)) if !t.is_empty() && obj.get("program").is_some() => Some(t.clone()),
            Some(_) => return Err(at("`at` is a text of the case's `program`".to_string())),
        };
        // A kind `class_of` does not know (0) says nothing of a claim.
        let known = |v: &Json| Some(class_of(v)).filter(|class| *class != 0);
        let arg_classes = match obj.get("args") {
            Some(Json::Arr(list)) => list.iter().map(known).collect(),
            _ => Vec::new(),
        };
        let (body, about, receiver_class) = if let Some(p) = obj.get("program") {
            let Json::Str(body) = p else {
                return Err(at("`program` is a string".to_string()));
            };
            if obj.get("args").is_some() || obj.get("receiver").is_some() {
                return Err(at("`program` replaces `receiver` and `args`".to_string()));
            }
            // J105-BY1: a `program` with `property` runs `repeat` times as an immediately invoked function
            // (a row such as `Buffer.allocUnsafe`, whose answer is a Buffer of unspecified bytes, is proven by
            // a program that reduces it to a number).
            let about = at_text.map_or(About::Every, About::Text);
            (Body::Program(body.clone()), about, None)
        } else {
            let mut args = Vec::new();
            match obj.get("args") {
                None => {}
                Some(Json::Arr(list)) => {
                    for a in list {
                        args.push(ts_literal(a).map_err(&at)?);
                    }
                }
                Some(_) => return Err(at("`args` is a list".to_string())),
            }
            let receiver = match obj.get("receiver") {
                Some(r) => Some(ts_literal(r).map_err(&at)?),
                None => None,
            };
            let class = obj.get("receiver").map(class_of);
            let phrase = call_expr(row, receiver.as_deref(), &args).map_err(&at)?;
            (case_body(row, phrase.clone()), About::Phrase(phrase), class)
        };
        cases.push(Case {
            id,
            hand: true,
            body,
            about,
            expect_refused,
            props,
            repeat,
            receiver_class,
            arg_classes,
            guard_off,
            tz,
            host,
        });
    }
    Ok(cases)
}

// ---- the generator (spec 5.2) ------------------------------------------------------------------

/// The hard values, each with the value class it belongs to. The order is fixed.
const NUMBERS: [(&str, u16); 15] = [
    ("1", V_INDEX),
    ("0", V_INDEX),
    ("-0", V_FINITE_FLOAT),
    ("0.5", V_FINITE_FLOAT),
    ("-0.5", V_FINITE_FLOAT),
    ("2.5", V_FINITE_FLOAT),
    ("-1", V_INT),
    ("NaN", V_NONFINITE),
    ("Infinity", V_NONFINITE),
    ("-Infinity", V_NONFINITE),
    ("9007199254740991", V_INT),
    ("9007199254740993", V_FINITE_FLOAT),
    ("-9007199254740991", V_INT),
    ("1e21", V_FINITE_FLOAT),
    ("5e-324", V_FINITE_FLOAT),
];
const STRINGS: [&str; 7] = [
    "\"abc\"",
    "\"\"",
    "\"\\ud83d\\ude04\"",
    "\"\\ud800\"",
    "\"\\udc00\"",
    "\" \\t\\n\\u00a0\\ufeff\"",
    "\"\\u00df\"",
];
const BOOLEANS: [&str; 2] = ["true", "false"];
const ARRAYS: [&str; 4] = ["[1, 2, 3]", "[]", "[undefined]", "[1, , 3]"];
const OBJECTS: [&str; 2] = ["{\"a\": 1}", "{}"];
const BIGINTS: [&str; 4] = ["1n", "0n", "-1n", "18446744073709551616n"];
const MAPS: [&str; 2] = ["new Map([[1, 2]])", "new Map()"];

/// The hard values of a set of value classes, in the fixed order. A class set that names
/// "anything" (`any`, `defined`) gets the first two of each family (spec 5.2, the `any` row).
fn hard_values(classes: u16) -> Vec<String> {
    classed_values(classes)
        .into_iter()
        .map(|(t, _)| t)
        .collect()
}

/// `hard_values`, each with the value class it belongs to.
fn classed_values(classes: u16) -> Vec<(String, u16)> {
    let mut out: Vec<(String, u16)> = Vec::new();
    let any = classes & (1 << 13) != 0;
    let take = |n: usize| if any { n } else { usize::MAX };
    for (t, c) in NUMBERS.iter().take(take(2)) {
        out.push((t.to_string(), *c));
    }
    for t in STRINGS.iter().take(take(2)) {
        out.push((t.to_string(), V_STR));
    }
    for t in BOOLEANS.iter().take(take(2)) {
        out.push((t.to_string(), V_BOOL));
    }
    for t in ARRAYS.iter().take(take(2)) {
        out.push((t.to_string(), V_ARRAY));
    }
    for t in OBJECTS.iter().take(take(2)) {
        out.push((t.to_string(), V_OBJECT));
    }
    for t in BIGINTS.iter().take(take(2)) {
        out.push((t.to_string(), V_BIGINT));
    }
    for t in MAPS.iter().take(take(2)) {
        out.push((t.to_string(), V_MAP));
    }
    out.push(("undefined".to_string(), V_UNDEF));
    out.push(("null".to_string(), V_NULL));
    let mut seen: Vec<String> = Vec::new();
    out.into_iter()
        .filter(|(_, c)| classes & c != 0)
        .filter(|(t, _)| {
            let new = !seen.contains(t);
            seen.push(t.clone());
            new
        })
        .collect()
}

/// J105-GEX (GER B1): the hard values of a kind-only literal guard, each itself a literal of the
/// kind (spec 3 `literal`), so that the guard holds at every one. Strings add the ones a number
/// parse reads differently (`" 12 "`, `"12px"`, `"0x1F"`, `"Infinity"`, `"-0"`).
fn literal_values(kind: LitKind) -> Vec<String> {
    let mut out: Vec<String> = match kind {
        LitKind::String => STRINGS.iter().map(|t| t.to_string()).collect(),
        LitKind::Number => NUMBERS
            .iter()
            .map(|(t, _)| t.to_string())
            .filter(|t| {
                t.trim_start_matches('-')
                    .parse::<f64>()
                    .is_ok_and(f64::is_finite)
            })
            .collect(),
        LitKind::Boolean => BOOLEANS.iter().map(|t| t.to_string()).collect(),
        LitKind::Null => vec!["null".to_string()],
    };
    if kind == LitKind::String {
        for t in ["\" 12 \"", "\"12px\"", "\"0x1F\"", "\"Infinity\"", "\"-0\""] {
            out.push(t.to_string());
        }
    }
    out
}

/// J105-GEX (GER B1): a hard value written where a type key reads it, in a form the compiler proves
/// to be of its class: a literal `-0.5`, `-0`, `NaN` or `Infinity` is a number but not a proven
/// float, `0 - 0.5` and `0.5 * NaN` are (the value is the same). The selection check of
/// `verify_row_with` still fails a case whose value the compiler does not prove.
fn proven_form(text: &str) -> String {
    match text {
        "-0" => "(0.5 * -0)".to_string(),
        "NaN" | "Infinity" | "-Infinity" => format!("(0.5 * {text})"),
        _ => match text.strip_prefix('-') {
            Some(abs) if abs.contains(['.', 'e']) && abs.parse::<f64>().is_ok() => {
                format!("(0 - {abs})")
            }
            _ => text.to_string(),
        },
    }
}

/// The generated cases of a row: one argument (or the receiver) varies at a time over its hard
/// values, the others stay at the first value of their type. No randomness; at most 64. J105-LM2b: every
/// required argument varies (a fourth one too), an optional one up to the third.
fn generate(row: &Meaning, dictionary: &dictionary::Dictionary) -> Result<Vec<Case>, String> {
    if row.status != Status::Verified || row.js == Js::Op("delete".to_string()) {
        return Ok(Vec::new());
    }
    // J105-LM0c (O): `when.right` writes the right operand of every case; the left one varies.
    let (min, max) = match row.guard.right() {
        Some(_) => (1, 1),
        None => row.min_max(),
    };
    // The positions that vary: the row's required ones, and up to 3 of all it takes.
    let positions = if max == usize::MAX { 2 } else { max }.min(3).max(min);
    // J105-GEX (GER B1): where a type key reads a value, it is written in a form the compiler
    // proves (a row without one keeps its cases as they were).
    let typed_values = |classes: u16| -> Vec<String> {
        let values = hard_values(classes);
        if classes == V_ALL {
            values
        } else {
            values.iter().map(|t| proven_form(t)).collect()
        }
    };
    let first = |classes: u16| {
        typed_values(classes)
            .into_iter()
            .next()
            .unwrap_or_else(|| "undefined".to_string())
    };
    let mut out: Vec<Case> = Vec::new();
    let mut seen: Vec<String> = Vec::new();
    let mut push = |label: String, class: Option<u16>, expr: String, out: &mut Vec<Case>| {
        if out.len() < MAX_CASES && !seen.contains(&expr) {
            seen.push(expr.clone());
            out.push(Case {
                id: label,
                hand: false,
                about: About::Phrase(expr.clone()),
                body: case_body(row, expr),
                expect_refused: false,
                props: Vec::new(),
                repeat: DEFAULT_REPEAT,
                receiver_class: class,
                arg_classes: Vec::new(),
                guard_off: false,
                tz: None,
                host: None,
            });
        }
    };
    // A method's receiver: each type in `protos` the generator knows, else `any`.
    // J105-LM0c: of a read row (`x.k`), only the receivers `select` answers with this row: where a
    // more specific row of the name holds (`.length` of a string beside the general `.length`), that
    // row's own proof has the receiver. A case keeps the number it has in the full list.
    let selected = |class: u16| {
        let site = Site {
            position: Position::Value,
            receiver: class,
            args: Vec::new(),
            spread: false,
            right: None,
        };
        !row.is_read()
            || dictionary
                .select(&row.js_text, &site)
                .is_some_and(|chosen| chosen.id == row.id)
    };
    let receiver_values: Vec<(usize, String, u16)> = if let Js::Method(_) = row.js {
        let (classes, proven) = if row.protos.is_empty() {
            let classes = row.guard.receiver_values();
            (classes, classes != V_ALL)
        } else {
            let protos = row.protos.iter().filter_map(|p| proto_class(p));
            (protos.fold(0, |a, b| a | b), false)
        };
        classed_values(classes)
            .into_iter()
            .enumerate()
            .filter(|(_, (_, class))| selected(*class))
            .map(|(k, (t, class))| (k, if proven { proven_form(&t) } else { t }, class))
            .collect()
    } else {
        Vec::new()
    };
    if row.is_read() && receiver_values.is_empty() {
        return Ok(Vec::new());
    }
    let ordinary_receiver = receiver_values
        .first()
        .map(|(_, t, _)| t.clone())
        .unwrap_or_else(|| "undefined".to_string());
    let ordinary_class = receiver_values.first().map(|(_, _, class)| *class);
    // J105-GE1 (5.4a): a literal-guarded argument with a value is held at its literal; J105-GEX
    // (GER B1): a kind-only one varies over the kind's hard values, each written as a literal.
    let ordinary: Vec<String> = (0..positions)
        .map(|i| match row.guard.literal(i) {
            Some((kind, value)) => literal_text(*kind, value.as_ref()),
            None => first(row.guard.arg_values(i)),
        })
        .collect();
    for (k, value, class) in &receiver_values {
        let args: Vec<String> = ordinary.iter().take(min).cloned().collect();
        push(
            format!("gen.recv.{k}"),
            Some(*class),
            call_expr(row, Some(value), &args)?,
            &mut out,
        );
    }
    for p in 0..positions {
        let values = match row.guard.literal(p) {
            Some((_, Some(_))) => continue,
            Some((kind, None)) => literal_values(*kind),
            None => typed_values(row.guard.arg_values(p)),
        };
        for (k, value) in values.iter().enumerate() {
            let mut args: Vec<String> = ordinary.iter().take(p).cloned().collect();
            args.push(value.clone());
            while args.len() < min {
                args.push(ordinary[args.len()].clone());
            }
            push(
                format!("gen.arg{p}.{k}"),
                ordinary_class,
                call_expr(row, Some(&ordinary_receiver), &args)?,
                &mut out,
            );
        }
    }
    // The arity edge: the fewest arguments the row accepts, all ordinary.
    let args: Vec<String> = ordinary.iter().take(min).cloned().collect();
    push(
        "gen.min-arity".to_string(),
        ordinary_class,
        call_expr(row, Some(&ordinary_receiver), &args)?,
        &mut out,
    );
    Ok(out)
}

/// J105-LM1b (K, spec 5.2): the generated cases of a row with `as_callback`: the global named as a callback, by
/// every hard value (three times over, so at the indices 0, 1 and 2) and a symbol through `map`, which
/// passes the value, its index and the array, then through callers that pass other arguments.
fn callback_cases(row: &Meaning) -> Vec<Case> {
    if row.as_callback.is_none() {
        return Vec::new();
    }
    let g = &row.js_text;
    let mut values = hard_values(V_ALL & !(1 << 13));
    values.push("Symbol(\"s\")".to_string());
    let mut programs: Vec<(String, String)> = values
        .iter()
        .enumerate()
        .map(|(k, v)| (format!("map.{k}"), format!("[{v}, {v}, {v}].map({g})")))
        .collect();
    let list = "[\"10\", \"\", \"abc\", \"0x1F\", \"7\"]";
    for (name, call) in [
        ("filter", format!("{list}.filter({g})")),
        ("find", format!("{list}.find({g})")),
        ("some", format!("{list}.some({g})")),
        ("every", format!("{list}.every({g})")),
        ("flatMap", format!("{list}.flatMap({g})")),
        ("from", format!("Array.from({list}, {g})")),
        ("reduce", format!("{list}.reduce({g}, \"12\")")),
    ] {
        programs.push((name.to_string(), call));
    }
    programs
        .into_iter()
        .map(|(name, call)| Case {
            id: format!("{CALLBACK_CASE}{name}"),
            hand: false,
            body: Body::Program(format!("result = {call};")),
            about: About::Every,
            expect_refused: false,
            props: Vec::new(),
            repeat: DEFAULT_REPEAT,
            receiver_class: None,
            arg_classes: Vec::new(),
            guard_off: false,
            tz: None,
            host: None,
        })
        .collect()
}

/// J105-LM1b (K): what the id of a `callback_cases` case starts with.
const CALLBACK_CASE: &str = "gen.callback.";

// ---- the property check (spec 5.3) -------------------------------------------------------------

/// One element of a canonical array of answers.
#[derive(Debug, PartialEq)]
enum Item {
    Num(f64),
    Str(Vec<u16>),
    Other(String),
    /// J105-TF2X: `float:<repr>`, py_driver's spelling of an integral float within 2^53, which Node
    /// never answers (its integer is the number model's `int`): a leak under any property.
    FloatLeak(String),
}

/// The elements of a canonical array text, or `None` when the text is not an array.
fn canon_items(text: &str) -> Option<Vec<Item>> {
    let inner = text.strip_prefix('[')?.strip_suffix(']')?;
    let b = inner.as_bytes();
    let mut items = Vec::new();
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'"' {
            let mut units: Vec<u16> = Vec::new();
            i += 1;
            while i < b.len() && b[i] != b'"' {
                if b[i] == b'\\' {
                    i += 1;
                    match b.get(i)? {
                        b'n' => units.push(10),
                        b'r' => units.push(13),
                        b't' => units.push(9),
                        b'"' => units.push(0x22),
                        b'\\' => units.push(0x5c),
                        b'u' => {
                            let hex = std::str::from_utf8(b.get(i + 1..i + 5)?).ok()?;
                            units.push(u16::from_str_radix(hex, 16).ok()?);
                            i += 4;
                        }
                        _ => return None,
                    }
                } else {
                    units.push(u16::from(b[i]));
                }
                i += 1;
            }
            i += 1;
            items.push(Item::Str(units));
        } else {
            let start = i;
            while i < b.len() && b[i] != b',' {
                i += 1;
            }
            let t = &inner[start..i];
            items.push(match t.parse::<f64>() {
                _ if t.starts_with("float:") => Item::FloatLeak(t.to_string()),
                Ok(n) if !t.is_empty() => Item::Num(n),
                _ => Item::Other(t.to_string()),
            });
        }
        if b.get(i) == Some(&b',') {
            i += 1;
        }
    }
    Some(items)
}

/// Why `text` (a canonical array of answers) does not have the properties, or `None` when it does. `ran`: the clock
/// before and after the answers were made (J105-LMX1), so how long a loaded machine took says nothing of an answer.
fn check_props(props: &[Prop], text: &str, repeat: usize, ran: (f64, f64)) -> Option<String> {
    let Some(items) = canon_items(text) else {
        return Some(format!("not an array of answers: {text}"));
    };
    if items.len() != repeat {
        return Some(format!("{} answers, {repeat} expected", items.len()));
    }
    if let Some(Item::FloatLeak(t)) = items.iter().find(|i| matches!(i, Item::FloatLeak(_))) {
        return Some(format!(
            "an answer is an integral float ({t}) where Node answers an int (the number model)"
        ));
    }
    for prop in props {
        match prop {
            Prop::Type(t) => {
                let ok = items.iter().all(|i| {
                    matches!(
                        (t.as_str(), i),
                        ("number", Item::Num(_)) | ("string", Item::Str(_))
                    ) || matches!(i, Item::Other(o) if o == t)
                        // J105-DT1: `{"type": "Date"}` is any Date (`Date(<ISO>)`, `Date(Invalid)`).
                        || matches!(i, Item::Other(o) if o.strip_prefix(t.as_str()).is_some_and(|r| r.starts_with('(')))
                });
                if !ok {
                    return Some(format!("an answer is not of type {t}"));
                }
            }
            Prop::Range(lo, hi) => {
                for i in &items {
                    match i {
                        Item::Num(n) if *n >= *lo && *n < *hi => {}
                        other => return Some(format!("{other:?} is not in [{lo}, {hi})")),
                    }
                }
            }
            Prop::Integer => {
                for i in &items {
                    match i {
                        Item::Num(n) if n.fract() == 0.0 => {}
                        other => return Some(format!("{other:?} is not an integer")),
                    }
                }
            }
            Prop::Length(n) => {
                for i in &items {
                    match i {
                        Item::Str(u) if u.len() == *n => {}
                        other => return Some(format!("{other:?} is not {n} units long")),
                    }
                }
            }
            Prop::UnitsIn(alphabet) => {
                let allowed: Vec<u16> = alphabet.encode_utf16().collect();
                for i in &items {
                    match i {
                        Item::Str(u) if u.iter().all(|x| allowed.contains(x)) => {}
                        other => return Some(format!("{other:?} leaves the alphabet")),
                    }
                }
            }
            Prop::NearWallClockMs(ms) => {
                for i in &items {
                    match i {
                        Item::Num(n) if (ran.0 - ms..=ran.1 + ms).contains(n) => {}
                        other => {
                            return Some(format!("{other:?} is not within {ms} ms of the clock"));
                        }
                    }
                }
            }
            Prop::Distinct => {
                for (a, x) in items.iter().enumerate() {
                    if items[a + 1..].contains(x) {
                        return Some("two answers are equal".to_string());
                    }
                }
            }
        }
    }
    None
}

// ---- running both sides ------------------------------------------------------------------------

/// Where Node's answers come from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NodeSource {
    /// Run Node now; compare to the recording if there is one (a stale recording fails).
    Live,
    /// Run Node now and write the recording.
    Record,
    /// Read the recording only (`cargo test`, no Node needed).
    Recorded,
    /// J105-LMF3: run Node now, the recording neither read nor written (`--mutate`).
    Fresh,
}

#[derive(Clone, Debug)]
pub struct Tools {
    pub node: String,
    pub python: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Failure {
    pub case: String,
    pub reason: String,
    pub node: Option<String>,
    pub python: Option<String>,
}

#[derive(Clone, Debug, Default)]
pub struct Outcome {
    pub id: String,
    pub cases: usize,
    pub matched: usize,
    pub refused: usize,
    /// J105-OC12: cases whose `"host"` is not the machine the run is on.
    pub other_host: usize,
    pub failures: Vec<Failure>,
}

impl Outcome {
    pub fn ok(&self) -> bool {
        self.failures.is_empty()
    }
}

/// A driver's answers, by case key (`c<N>`).
type Answers = BTreeMap<String, String>;

static WORK: AtomicUsize = AtomicUsize::new(0);

/// Both sides run with the same environment (as `scripts/corpus/diff.py`): no colour variables,
/// a pinned locale, UTC.
fn base_command(program: &str) -> Command {
    let mut cmd = Command::new(program);
    for k in [
        "NO_COLOR",
        "NODE_DISABLE_COLORS",
        "NODE_OPTIONS",
        "NODE_PATH",
        "PYTHONPATH",
    ] {
        cmd.env_remove(k);
    }
    cmd.env("FORCE_COLOR", "1")
        .env("TERM", "xterm")
        .env("LANG", "C.UTF-8")
        .env("LC_ALL", "C.UTF-8")
        .env("TZ", "UTC");
    cmd
}

fn parse_lines(text: &str) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    for line in text.split('\n') {
        if let Some((k, v)) = line.split_once('\t') {
            out.insert(k.to_string(), v.to_string());
        }
    }
    out
}

/// The answers a driver wrote to its plan's file, which is taken away: the next run writes its own.
fn read_answers(path: &Path) -> Result<BTreeMap<String, String>, String> {
    let bytes = std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
    std::fs::remove_file(path).map_err(|e| format!("{}: {e}", path.display()))?;
    Ok(parse_lines(&String::from_utf8_lossy(&bytes)))
}

/// Case `key`'s answer and what it wrote, taken from `from` into `to`.
fn take_answer(key: &str, from: &Answers, to: &mut Answers) {
    for k in std::iter::once(key.to_string()).chain(STREAMS.map(|s| stream_key(key, s))) {
        match from.get(&k) {
            Some(t) => to.insert(k, t.clone()),
            None => to.remove(&k),
        };
    }
}

/// `node --version` is exactly `v26.13.0` (spec 5.3 step 2), else the message of an exit 2.
pub fn check_node(node: &str) -> Result<(), String> {
    let out = Command::new(node)
        .arg("--version")
        .output()
        .map_err(|e| format!("crabpot: dict verify: cannot run {node}: {e}"))?;
    let got = String::from_utf8_lossy(&out.stdout).trim().to_string();
    if got != format!("v{NODE}") {
        return Err(format!(
            "crabpot: dict verify: {node} is Node {got}; the proofs are pinned to v{NODE}"
        ));
    }
    Ok(())
}

/// The interpreter runs.
pub fn check_python(python: &str) -> Result<(), String> {
    let out = Command::new(python)
        .arg("--version")
        .output()
        .map_err(|e| format!("crabpot: dict verify: cannot run {python}: {e}"))?;
    if !out.status.success() {
        return Err(format!("crabpot: dict verify: {python} --version failed"));
    }
    Ok(())
}

/// The path of a row's recording: `<proof>` with `.jsonl` replaced by `.node.jsonl`.
fn recording_path(proof: &Path) -> PathBuf {
    let name = proof.file_name().unwrap_or_default().to_string_lossy();
    let stem = name.strip_suffix(".jsonl").unwrap_or(&name);
    proof.with_file_name(format!("{stem}.node.jsonl"))
}

fn read_recording(
    path: &Path,
    flags: &[String],
) -> Result<Option<BTreeMap<String, String>>, String> {
    let Ok(text) = std::fs::read_to_string(path) else {
        return Ok(None);
    };
    let mut lines = text.lines();
    let header = Json::parse(lines.next().unwrap_or(""))
        .map_err(|e| format!("{}: header: {e}", path.display()))?;
    match header.get("node") {
        Some(Json::Str(v)) if v == NODE => {}
        other => {
            return Err(format!(
                "{}: recorded with Node {other:?}, not {NODE}",
                path.display()
            ));
        }
    }
    let recorded_flags: Vec<String> = match header.get("flags") {
        Some(Json::Arr(list)) => list
            .iter()
            .filter_map(|f| match f {
                Json::Str(s) => Some(s.clone()),
                _ => None,
            })
            .collect(),
        _ => Vec::new(),
    };
    if recorded_flags != flags {
        return Err(format!(
            "{}: recorded with flags {recorded_flags:?}, the row says {flags:?}",
            path.display()
        ));
    }
    let mut out = BTreeMap::new();
    for line in lines {
        if line.trim().is_empty() {
            continue;
        }
        let v = Json::parse(line).map_err(|e| format!("{}: {e}", path.display()))?;
        let id = match v.get("id") {
            Some(Json::Str(s)) => s.clone(),
            _ => return Err(format!("{}: a line has no `id`", path.display())),
        };
        let canon = match v.get("canon") {
            Some(Json::Str(s)) => s.clone(),
            _ => String::new(),
        };
        for stream in STREAMS {
            if let Some(Json::Str(wrote)) = v.get(stream) {
                out.insert(stream_key(&id, stream), wrote.clone());
            }
        }
        out.insert(id, canon);
    }
    Ok(Some(out))
}

fn write_recording(
    path: &Path,
    flags: &[String],
    cases: &[Case],
    node: &BTreeMap<String, String>,
) -> Result<(), String> {
    let flags_json: Vec<String> = flags.iter().map(|f| json_str(f)).collect();
    let mut text = format!(
        "{{\"node\": {}, \"flags\": [{}]}}\n",
        json_str(NODE),
        flags_json.join(", ")
    );
    for (n, c) in cases.iter().enumerate() {
        let canon = node.get(&format!("c{n}")).cloned().unwrap_or_default();
        if c.props.is_empty() {
            let mut wrote = String::new();
            for stream in STREAMS {
                if let Some(w) = node.get(&stream_key(&format!("c{n}"), stream)) {
                    wrote.push_str(&format!(", \"{stream}\": {}", json_str(w)));
                }
            }
            text.push_str(&format!(
                "{{\"id\": {}, \"canon\": {}{wrote}}}\n",
                json_str(&c.id),
                json_str(&canon)
            ));
        } else {
            text.push_str(&format!(
                "{{\"id\": {}, \"property\": true}}\n",
                json_str(&c.id)
            ));
        }
    }
    std::fs::write(path, text).map_err(|e| format!("cannot write {}: {e}", path.display()))
}

/// The TypeScript module of these cases: one function per case, `c<N>`.
fn program_text(cases: &[Case], blank: &[bool], header: &str) -> (String, Vec<(usize, usize)>) {
    // J105-DX4: an adapter proof's import line comes first (`Setup::header`).
    let mut text = header.to_string();
    let mut lines: Vec<(usize, usize)> = Vec::new();
    let mut line = 1 + header.matches('\n').count();
    for (n, c) in cases.iter().enumerate() {
        let chunk = if blank[n] {
            String::new()
        } else {
            match &c.body {
                Body::Expr(e) if c.props.is_empty() => {
                    format!("export function c{n}() {{ return {e}; }}")
                }
                Body::Expr(e) => format!(
                    "export function c{n}() {{ const out: unknown[] = []; for (let i = 0; i < {}; i++) {{ out.push({e}); }} return out; }}",
                    c.repeat
                ),
                Body::Program(b) if c.props.is_empty() => format!(
                    "export function c{n}() {{\nlet result: unknown;\n{b}\nreturn result;\n}}"
                ),
                Body::Program(b) => format!(
                    "export function c{n}() {{\nconst out: unknown[] = [];\nfor (let i = 0; i < {}; i++) {{\nout.push((() => {{\nlet result: unknown;\n{b}\nreturn result;\n}})());\n}}\nreturn out;\n}}",
                    c.repeat
                ),
            }
        };
        let span = chunk.matches('\n').count() + 1;
        lines.push((line, line + span - 1));
        line += span;
        text.push_str(&chunk);
        text.push('\n');
    }
    (text, lines)
}

/// The drivers' plan. J105-LM2b: they write their answers to `answers`, not to stdout: a case may write to
/// stdout itself (`process.stdout.write("abc")`), and its text would join the next answer's line.
fn plan_json(
    parent: Option<&Path>,
    package: &str,
    file: Option<&Path>,
    count: usize,
    answers: &Path,
) -> String {
    let answers = json_str(&answers.to_string_lossy());
    let mut cases = Vec::new();
    for n in 0..count {
        cases.push(match file {
            Some(f) => format!(
                "{{\"key\": \"c{n}\", \"file\": {}, \"call\": \"c{n}\", \"args\": []}}",
                json_str(&f.to_string_lossy())
            ),
            None => format!("{{\"key\": \"c{n}\", \"module\": \"cases\", \"call\": \"c{n}\"}}"),
        });
    }
    match parent {
        Some(p) => format!(
            "{{\"answers\": {answers}, \"streams\": true, \"parent\": {}, \"package\": {}, \"cases\": [{}]}}",
            json_str(&p.to_string_lossy()),
            json_str(package),
            cases.join(", ")
        ),
        None => format!(
            "{{\"answers\": {answers}, \"streams\": true, \"cases\": [{}]}}",
            cases.join(", ")
        ),
    }
}

fn run_node(
    tools: &Tools,
    flags: &[String],
    work: &Path,
    source: &str,
    count: usize,
    tz: &str,
) -> Result<BTreeMap<String, String>, String> {
    let file = work.join("cases.ts");
    std::fs::write(&file, source).map_err(|e| e.to_string())?;
    std::fs::write(work.join("node_driver.mjs"), NODE_DRIVER).map_err(|e| e.to_string())?;
    let plan = work.join("plan-node.json");
    let answers = work.join("answers-node.txt");
    std::fs::write(&plan, plan_json(None, "", Some(&file), count, &answers))
        .map_err(|e| e.to_string())?;
    let mut cmd = base_command(&tools.node);
    cmd.args(flags)
        .arg(work.join("node_driver.mjs"))
        .arg(&plan)
        .env("NODE_NO_WARNINGS", "1")
        .env("TZ", tz);
    let status =
        streams::run(&mut cmd, work).map_err(|e| format!("cannot run {}: {e}", tools.node))?;
    if !status.success() {
        return Err(format!("node failed: {}", streams::complaint(work)));
    }
    let mut got = read_answers(&answers)?;
    streams::read(work, count, &mut got)?;
    Ok(got)
}

/// J105-DX3b: a proof compile declares no adapter of its own (`adapters.rs`). J105-BY1: the one it
/// had, `Buffer.from` (receivers for the two Buffer rows), is gone: `Buffer.from` is a dictionary row
/// now (`buffer.toml`), so those rows are proven on the Buffers the row itself makes.
const PROOF_ADAPTER_PY: &str = "";

fn proof_host() -> crate::Host {
    crate::Host::default()
}

/// Compile the cases; a case the compiler refuses (a line it names) is blanked and noted, the rest
/// compiled again. Answers the compiled modules and the refused cases' messages.
/// J105-DX4: what a row's proof compiles and runs with. A core row: the one proof adapter
/// (`proof_host`), the core dictionary, generated cases. A host `[[meaning]]` row: the same, with the
/// host's effective dictionary (host > core), so the case compiles to what a compile with the host
/// file writes. A host `[[adapter]]` row with a `proof`: the host's adapters and adapter module, the
/// adapter's import line first, hand-written cases only (an adapter declares no types to generate
/// from: it is not a dictionary row, spec 4.1).
#[derive(Clone, Debug)]
pub struct Setup {
    pub host: crate::Host,
    pub adapters_py: String,
    pub header: String,
    pub generated: bool,
    /// J105-GEX (GER B1): the row is one the lowering selects (a core or host `[[meaning]]` row),
    /// so each case must prove it selected it; an `[[adapter]]` row is not a dictionary row.
    pub selects: bool,
    /// J105-LMF3: the answers a mutation run holds (`mutate`), else every run is made.
    pub memo: Option<std::sync::Arc<mutate::Memo>>,
    /// J105-OC12: the machine the verifier takes itself to be on (`HOSTS`). Not a user's switch: only a
    /// test sets another than this one.
    #[doc(hidden)]
    pub machine: String,
}

impl Setup {
    pub fn core() -> Setup {
        Setup {
            host: proof_host(),
            adapters_py: PROOF_ADAPTER_PY.to_string(),
            header: String::new(),
            generated: true,
            selects: true,
            memo: None,
            machine: this_machine(),
        }
    }

    /// A host `[[meaning]]` row's: the core setup over the host's effective dictionary.
    pub fn host_rows(layer: &dictionary::HostLayer) -> Setup {
        let mut setup = Setup::core();
        setup.host.dictionary = Some(layer.clone());
        setup
    }
}

/// J105-GEX (GER B1): with the line span of each case in the module that compiled, and its text.
type CompiledCases = (
    Vec<crate::Compiled>,
    BTreeMap<usize, String>,
    Vec<(usize, usize)>,
    String,
);

fn compile_cases(cases: &[Case], setup: &Setup) -> Result<CompiledCases, String> {
    let mut blank = vec![false; cases.len()];
    let mut refused: BTreeMap<usize, String> = BTreeMap::new();
    let options = crate::Options {
        runtime_module: Some("._crabpot_runtime".to_string()),
        package_root: Some("pkg".to_string()),
        host: setup.host.clone().into(),
        ..crate::Options::default()
    };
    loop {
        let (text, spans) = program_text(cases, &blank, &setup.header);
        match crate::compile_modules(&[("pkg/cases.ts", &text)], &options) {
            Ok(modules) => return Ok((modules, refused, spans, text)),
            Err(lines) => {
                let mut progress = false;
                for l in &lines {
                    let Some(rest) = l.strip_prefix("pkg/cases.ts:") else {
                        return Err(format!("compile failed: {l}"));
                    };
                    let line: usize = rest
                        .split(':')
                        .next()
                        .and_then(|n| n.parse().ok())
                        .ok_or_else(|| format!("compile failed: {l}"))?;
                    let at = spans
                        .iter()
                        .position(|&(a, b)| a <= line && line <= b)
                        .ok_or_else(|| format!("compile failed outside a case: {l}"))?;
                    if !blank[at] {
                        blank[at] = true;
                        refused.insert(at, l.clone());
                        progress = true;
                    }
                }
                if !progress {
                    return Err(format!("compile failed: {}", lines.join("; ")));
                }
            }
        }
    }
}

fn run_python(
    tools: &Tools,
    work: &Path,
    modules: &[crate::Compiled],
    count: usize,
    setup: &Setup,
    tz: &str,
) -> Result<[BTreeMap<String, String>; 2], String> {
    let pkg = work.join("pk");
    std::fs::create_dir_all(&pkg).map_err(|e| e.to_string())?;
    std::fs::write(pkg.join("__init__.py"), "").map_err(|e| e.to_string())?;
    let host = crate::Host::default();
    // J105-DXX (DXR M4): the core and each submodule it imports on first use (J105-HP3).
    for (file, text) in crate::runtime_files("_crabpot_runtime", None, &host) {
        std::fs::write(pkg.join(file), text).map_err(|e| e.to_string())?;
    }
    std::fs::write(pkg.join("_crabpot_adapters.py"), &setup.adapters_py)
        .map_err(|e| e.to_string())?;
    for m in modules {
        let target = pkg.join(&m.file);
        if let Some(dir) = target.parent() {
            std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
        }
        std::fs::write(&target, &m.code).map_err(|e| e.to_string())?;
        if let Some(side) = &m.sidecar {
            let name = Path::new(&m.sidecar_file).file_name().unwrap_or_default();
            std::fs::write(target.with_file_name(name), side).map_err(|e| e.to_string())?;
        }
    }
    std::fs::write(work.join("py_driver.py"), PY_DRIVER).map_err(|e| e.to_string())?;
    let plan = work.join("plan-py.json");
    let answers = work.join("answers-py.txt");
    std::fs::write(&plan, plan_json(Some(work), "pk", None, count, &answers))
        .map_err(|e| e.to_string())?;
    let mut both = [BTreeMap::new(), BTreeMap::new()];
    // A mutation run asks one seed.
    let seeds = if setup.memo.is_some() { 1 } else { SEEDS.len() };
    for (slot, seed) in SEEDS.iter().enumerate().take(seeds) {
        let mut cmd = base_command(&tools.python);
        // Python's own warnings stay on (J105-LM5d): a SyntaxWarning of the compiled text is a mismatch.
        cmd.args(["-P", "-B", "-s"])
            .arg(work.join("py_driver.py"))
            .arg(&plan)
            .env("PYTHONHASHSEED", seed.to_string())
            .env("PYTHONDONTWRITEBYTECODE", "1")
            .env("TZ", tz)
            .current_dir(work);
        let status = streams::run(&mut cmd, work)
            .map_err(|e| format!("cannot run {}: {e}", tools.python))?;
        if !status.success() {
            return Err(format!(
                "python driver failed: {}",
                streams::complaint(work)
            ));
        }
        both[slot] = read_answers(&answers)?;
        streams::read(work, count, &mut both[slot])?;
    }
    Ok(both)
}

/// J105-DT1: the zones the cases run in (`"tz"`, else UTC), each once, in a fixed order.
fn zones_of(cases: &[Case]) -> BTreeSet<&str> {
    cases
        .iter()
        .map(|c| c.tz.as_deref().unwrap_or(DEFAULT_TZ))
        .collect()
}

/// J105-DT1: keep from one zone's run the answers of the cases that run in that zone.
fn take_zone(
    cases: &[Case],
    tz: &str,
    run: BTreeMap<String, String>,
    into: &mut BTreeMap<String, String>,
) {
    for (n, c) in cases.iter().enumerate() {
        if c.tz.as_deref().unwrap_or(DEFAULT_TZ) == tz {
            let key = format!("c{n}");
            for key in STREAMS
                .map(|s| stream_key(&key, s))
                .into_iter()
                .chain([key])
            {
                if let Some(answer) = run.get(&key) {
                    into.insert(key, answer.clone());
                }
            }
        }
    }
}

/// Python stopped with crabpot's loud refusal (`... is outside the subset`).
fn is_refusal(text: &str) -> bool {
    text.starts_with("throw(\"TypeError\",") && text.contains("outside the subset")
}

fn now_ms() -> f64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0.0, |d| d.as_millis() as f64)
}

/// Whether a generated case of `row` that did not select `row` is still a case of it (J105-LM2b, spec
/// 5.4d): what the compiler chose at the case, `chosen`, holds rows of the row's own phrase, and each
/// of them is a strictly more specific row than `row` (spec 4.3: two numbers at `op:==`, an int at
/// `BigInt` of a number). Such a row is what `select` must answer there, and its answer is still
/// compared with Node's. A row of another phrase is an operand's or the receiver's (`undefined`,
/// `new Map(...)`): it says nothing of this site, so a case that chose only such rows fails.
/// The lowering records the phrase's general row before it asks for a fast form (spec 2.7), so where
/// `row` is a fast form only fast forms are compared.
fn narrower_answered(row: &Meaning, chosen: &[&str], dictionary: &dictionary::Dictionary) -> bool {
    let mut of_phrase = dictionary
        .rows_of(&row.js_text)
        .filter(|r| chosen.contains(&r.id.as_str()) && (r.fast || !row.fast))
        .peekable();
    of_phrase.peek().is_some() && of_phrase.all(|r| r.guard.more_specific(&row.guard))
}

/// Verify one row (spec 5.3). `dict_dir` is the checkout's `dictionary/`. An `Err` is a setup
/// failure (exit 2); a row that does not pass is an `Outcome` with failures (exit 1).
pub fn verify_row(
    row: &Meaning,
    dict_dir: &Path,
    tools: &Tools,
    source: NodeSource,
) -> Result<Outcome, String> {
    verify_row_with(row, dict_dir, tools, source, &Setup::core())
}

/// `verify_row` with a `Setup` (J105-DX4: host rows; `dict_dir` is then the config file's directory).
pub fn verify_row_with(
    row: &Meaning,
    dict_dir: &Path,
    tools: &Tools,
    source: NodeSource,
    setup: &Setup,
) -> Result<Outcome, String> {
    // J105-MO1: a `node:` row's cases call the export its import binds, first in the module.
    let node_setup;
    let setup = match &row.js {
        Js::Node(module, name) if setup.header.is_empty() => {
            let mut s = setup.clone();
            s.header = format!(
                "import {{ {name} }} from {};\n",
                json_str(&format!("node:{module}"))
            );
            node_setup = s;
            &node_setup
        }
        _ => setup,
    };
    let mut outcome = Outcome {
        id: row.id.clone(),
        ..Outcome::default()
    };
    let fail = |outcome: &mut Outcome, case: &str, reason: String| {
        outcome.failures.push(Failure {
            case: case.to_string(),
            reason,
            node: None,
            python: None,
        });
    };
    let Some(proof_rel) = &row.proof else {
        fail(&mut outcome, "-", "the row has no `proof`".to_string());
        return Ok(outcome);
    };
    let proof_path = dict_dir.join(proof_rel);
    let Ok(proof_text) = std::fs::read_to_string(&proof_path) else {
        fail(
            &mut outcome,
            "-",
            format!("missing proof file {}", proof_path.display()),
        );
        return Ok(outcome);
    };
    let hand = match parse_proof(row, &proof_text) {
        Ok(h) => h,
        Err(e) => {
            fail(&mut outcome, "-", format!("{}: {e}", proof_path.display()));
            return Ok(outcome);
        }
    };
    let mut cases = hand;
    // A nondeterministic row (a hand case with `property`) is proven by its properties alone: a
    // generated case would compare two runs of the clock, or of the random source, value for value.
    let layer = setup.host.dictionary.as_ref();
    let dictionary = layer.map_or_else(dictionary::core, |layer| layer.dictionary);
    let nondeterministic = cases.iter().any(|c| !c.props.is_empty());
    let generated = if nondeterministic || !setup.generated {
        Vec::new()
    } else {
        generate(row, dictionary)?
    };
    cases.extend(generated);
    if !nondeterministic {
        cases.extend(callback_cases(row));
        cases.extend(facts::cases(row));
    }
    outcome.cases = cases.len();
    let foreign = |c: &Case| c.host.as_ref().is_some_and(|h| *h != setup.machine);
    outcome.other_host = cases.iter().filter(|c| foreign(c)).count();
    // J105-OC12: cases of another machine that no Node here answers, so nothing judges their value.
    let mut unjudged: BTreeSet<usize> = BTreeSet::new();

    let hands: Vec<&Case> = cases.iter().filter(|c| c.hand).collect();
    // J105-GE1: a guarded row's proof shows the site where its guard does not hold too.
    if row.guarded && !hands.iter().any(|c| c.guard_off) {
        fail(
            &mut outcome,
            "-",
            "a guarded row needs a hand-written case where its guard does not hold (\"guard\": false)"
                .to_string(),
        );
    }
    for proto in &row.protos {
        if let Some(class) = proto_class(proto)
            && !hands
                .iter()
                .any(|c| c.receiver_class.is_some_and(|k| k & class != 0))
        {
            fail(
                &mut outcome,
                "-",
                format!("no hand-written case has a {proto} receiver"),
            );
        }
    }

    // Node's answers.
    let recording = recording_path(&proof_path);
    let recorded = read_recording(&recording, &row.node_flags);
    let work = std::env::temp_dir().join(format!(
        "crabpot-dict-verify-{}-{}",
        std::process::id(),
        WORK.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = std::fs::remove_dir_all(&work);
    std::fs::create_dir_all(&work).map_err(|e| format!("cannot create {}: {e}", work.display()))?;
    let result = (|| -> Result<Outcome, String> {
        let began = now_ms();
        let node: BTreeMap<String, String> = match source {
            NodeSource::Recorded => match &recorded {
                Ok(Some(map)) => {
                    let mut by_key = BTreeMap::new();
                    for (n, c) in cases.iter().enumerate() {
                        match map.get(&c.id) {
                            Some(t) => {
                                by_key.insert(format!("c{n}"), t.clone());
                                for s in STREAMS {
                                    if let Some(wrote) = map.get(&stream_key(&c.id, s)) {
                                        let key = stream_key(&format!("c{n}"), s);
                                        by_key.insert(key, wrote.clone());
                                    }
                                }
                            }
                            None => fail(
                                &mut outcome,
                                &c.id,
                                "the recording has no answer for this case (stale: run dict verify --record-node)"
                                    .to_string(),
                            ),
                        }
                    }
                    // J105-OC12: another machine's recording answers nothing here: live Node does,
                    // where there is one.
                    if outcome.other_host > 0 {
                        if check_node(&tools.node).is_ok() {
                            let (all, _) =
                                program_text(&cases, &vec![false; cases.len()], &setup.header);
                            let mut live = BTreeMap::new();
                            for tz in zones_of(&cases) {
                                let run =
                                    run_node(tools, &row.node_flags, &work, &all, cases.len(), tz)?;
                                take_zone(&cases, tz, run, &mut live);
                            }
                            for (n, _) in cases.iter().enumerate().filter(|(_, c)| foreign(c)) {
                                take_answer(&format!("c{n}"), &live, &mut by_key);
                            }
                        } else {
                            unjudged = (0..cases.len()).filter(|&n| foreign(&cases[n])).collect();
                            eprintln!(
                                "dict verify: {}: {} cases recorded on another host, no Node v{NODE} here: their values are not checked",
                                row.id,
                                unjudged.len()
                            );
                        }
                    }
                    by_key
                }
                Ok(None) => {
                    fail(
                        &mut outcome,
                        "-",
                        format!("missing recording {}", recording.display()),
                    );
                    return Ok(outcome.clone());
                }
                Err(e) => {
                    fail(&mut outcome, "-", e.clone());
                    return Ok(outcome.clone());
                }
            },
            NodeSource::Live | NodeSource::Record | NodeSource::Fresh => {
                let (all, _) = program_text(&cases, &vec![false; cases.len()], &setup.header);
                // J105-DT1: one Node run per zone the cases name; each case keeps the answer of
                // its own zone's run.
                let mut live = BTreeMap::new();
                for tz in zones_of(&cases) {
                    let run = || run_node(tools, &row.node_flags, &work, &all, cases.len(), tz);
                    let run = match &setup.memo {
                        Some(memo) => memo.answers(format!("{tz} {:?} {all}", row.node_flags), run),
                        None => run(),
                    }?;
                    take_zone(&cases, tz, run, &mut live);
                }
                if source == NodeSource::Record {
                    // J105-OC12: a recording of another machine stays that machine's.
                    let mut kept = live.clone();
                    if let Ok(Some(map)) = &recorded {
                        for (n, c) in cases.iter().enumerate() {
                            if foreign(c) && map.contains_key(&c.id) {
                                let mut then = BTreeMap::new();
                                let key = format!("c{n}");
                                then.insert(key.clone(), map[&c.id].clone());
                                for s in STREAMS {
                                    if let Some(wrote) = map.get(&stream_key(&c.id, s)) {
                                        then.insert(stream_key(&key, s), wrote.clone());
                                    }
                                }
                                take_answer(&key, &then, &mut kept);
                            }
                        }
                    }
                    write_recording(&recording, &row.node_flags, &cases, &kept)?;
                } else if source == NodeSource::Live {
                    match &recorded {
                        Ok(Some(map)) => {
                            for (n, c) in cases.iter().enumerate() {
                                if !c.props.is_empty() || foreign(c) {
                                    continue;
                                }
                                let key = format!("c{n}");
                                let now = live.get(&key);
                                for s in STREAMS {
                                    let then = map.get(&stream_key(&c.id, s));
                                    if live.get(&stream_key(&key, s)) != then {
                                        let reason = format!(
                                            "stale recording: {s} differs from what Node writes now (recorded: {})",
                                            then.map_or("nothing", String::as_str)
                                        );
                                        fail(&mut outcome, &c.id, reason);
                                    }
                                }
                                if map.get(&c.id) != now {
                                    outcome.failures.push(Failure {
                                        case: c.id.clone(),
                                        // J105-DXX (DXR m4): the recorded answer is not
                                        // Python's, so it is named in the reason.
                                        reason: format!(
                                            "stale recording: it differs from Node's answer now (recorded: {})",
                                            map.get(&c.id).map_or("none", String::as_str)
                                        ),
                                        node: now.cloned(),
                                        python: None,
                                    });
                                }
                            }
                        }
                        Ok(None) => fail(
                            &mut outcome,
                            "-",
                            format!("missing recording {}", recording.display()),
                        ),
                        Err(e) => fail(&mut outcome, "-", e.clone()),
                    }
                }
                live
            }
        };

        // Python's answers.
        let (modules, compile_refused, spans, text) = compile_cases(&cases, setup)?;
        let sites = Chosen::new(&text, &modules);
        let mut py = [BTreeMap::new(), BTreeMap::new()];
        for tz in zones_of(&cases) {
            let [p0, p1] = match &setup.memo {
                Some(memo) => {
                    let code: String = modules
                        .iter()
                        .flat_map(|m| [m.code.as_str(), m.sidecar.as_deref().unwrap_or("")])
                        .collect();
                    let one = memo.answers(format!("{tz} {} {code}", cases.len()), || {
                        run_python(tools, &work, &modules, cases.len(), setup, tz)
                            .map(|[first, _]| first)
                    })?;
                    [one.clone(), one]
                }
                None => run_python(tools, &work, &modules, cases.len(), setup, tz)?,
            };
            take_zone(&cases, tz, p0, &mut py[0]);
            take_zone(&cases, tz, p1, &mut py[1]);
        }
        let ran = (began, now_ms());
        // J105-LMF6b: a host row's `own_args`; a test holds the core's (`tests/lm_object_methods.rs`).
        if layer.is_some() {
            let (_, wrong) = own_args::check([row], &tools.python, &work, "pk._crabpot_runtime")?;
            if let Some((_, did)) = wrong.into_iter().next() {
                let reason = format!(
                    "own_args: {} does not hand a plain object's own {} its arguments as the row says (the core's row, where it says nothing): with {did}",
                    row.helper(),
                    row.js_text
                );
                fail(&mut outcome, "-", reason);
            }
        }
        let mut kinds_checked = 0usize;
        let (mut own_answers, mut symbol_answers) = (false, false);
        let mut callbacks_matched = 0usize;
        let mut shown = facts::Shown::default();
        let mut kinds_seen: BTreeSet<&str> = BTreeSet::new();
        // J105-LMF3: the hand-written cases that are cases of the row (spec 5.3).
        let mut own_hands = 0usize;
        for (n, c) in cases.iter().enumerate() {
            let key = format!("c{n}");
            let refused_at_compile = compile_refused.get(&n);
            // J105-GEX (GER B1): the rows the compiler chose at the case's sites. A case that
            // compiled must have selected the row under test (a `"guard": false` case must not):
            // else what ran was another row, and its answer proves nothing of this one.
            // J105-LM7 (T): another row of the phrase answered this generated case of a template row.
            let mut elsewhere = false;
            if setup.selects && refused_at_compile.is_none() {
                // J105-LMF3: at the sites the case is about; a `"guard": false` case nowhere.
                let all = sites.within(spans[n]);
                let at_sites = match sites.at_case(c, spans[n], row, dictionary) {
                    Ok(at_sites) => at_sites,
                    Err(e) => {
                        fail(&mut outcome, &c.id, e);
                        continue;
                    }
                };
                let own = |ids: &Vec<&str>| ids.contains(&row.id.as_str());
                let here = if c.guard_off {
                    own(&all)
                } else {
                    !at_sites.is_empty() && at_sites.iter().all(own)
                };
                let chosen: Vec<&str> = at_sites.into_iter().flatten().collect();
                let others = || {
                    let mut o: Vec<&str> = all.clone();
                    o.retain(|id| *id != row.id);
                    o.dedup();
                    if o.is_empty() {
                        "no row".to_string()
                    } else {
                        format!("row {}", o.join(", "))
                    }
                };
                if c.guard_off && here {
                    fail(
                        &mut outcome,
                        &c.id,
                        "the case says \"guard\": false, but the compiler selected the row here (its guard holds)"
                            .to_string(),
                    );
                    continue;
                }
                // J105-LM7 (T): a generated case of a template row whose site does not show what the
                // template needs (a receiver read twice that is a literal) is answered by another row
                // of the phrase; the hand cases select the template.
                let template = row.emit == Emit::Template
                    && dictionary
                        .rows_of(&row.js_text)
                        .any(|r| r.id != row.id && chosen.contains(&r.id.as_str()));
                elsewhere = !here && row.emit == Emit::Template;
                if !c.guard_off
                    && !here
                    && (c.hand || !(template || narrower_answered(row, &chosen, dictionary)))
                {
                    fail(
                        &mut outcome,
                        &c.id,
                        format!(
                            "the row's guard does not hold here: the compiler did not select it ({} answered); write the case so the compiler proves what the guard reads{}",
                            others(),
                            if c.about == About::Every && own(&all) {
                                ", or name the site the case is about (\"at\")"
                            } else {
                                ""
                            }
                        ),
                    );
                    continue;
                }
            }
            own_hands += usize::from(c.hand && !c.guard_off && refused_at_compile.is_none());
            let Some(node_text) = node.get(&key) else {
                continue; // already reported (stale recording)
            };
            // J105-LM0a (R1, spec 5.3): Node's answer is of the kind the row's `returns` declares.
            if !c.guard_off
                && !elsewhere
                && c.props.is_empty()
                && (sites.answers_phrase(c, spans[n], row)
                    // J105-LM7 (T): the receiver `ord({x})` needs is a loop's `const`: the hand
                    // programs of a template row with `returns = "index"` answer the phrase.
                    || c.hand && row.index && row.emit == Emit::Template)
                && let Some(ok) = row.admits(node_text, c.receiver_class)
            {
                kinds_checked += 1;
                kinds_seen.insert(if node_text.starts_with('[') {
                    "["
                } else {
                    node_text
                });
                // J105-LM8: an object's own method answers what it likes (a program holds the object; a
                // case with a receiver of its own is a builtin's).
                // J105-GF2: so does a pattern's own symbol method (the program names the symbol).
                let program = |by_symbol: bool| matches!(&c.body, Body::Program(p) if p.contains("Symbol.") == by_symbol);
                let own = !ok && row.own_method && program(false);
                let symbol = !ok && row.own_symbol && program(true);
                own_answers |= own;
                symbol_answers |= symbol;
                if !ok && !own && !symbol {
                    let what = if row.index {
                        "no integer from 0 to 2^52".to_string()
                    } else {
                        format!(
                            "of typeof {}",
                            crate::dictionary::typeof_canon(node_text).unwrap_or("?")
                        )
                    };
                    fail(
                        &mut outcome,
                        &c.id,
                        format!(
                            "returns = {:?}, but Node's answer {node_text} is {what}",
                            row.returns_name()
                        ),
                    );
                }
            }
            // J105-LM8: and is made of what the row says; a predicate that holds proves what it says.
            if !c.guard_off
                && let Some(reason) = shown.told(row, c, node_text)
            {
                fail(&mut outcome, &c.id, reason);
            }
            // J105-LMF3: a property case says the kind of every answer (`{"type": "number"}`).
            if let Some(kind) = c.props.iter().find_map(Prop::kind)
                && matches!(c.body, Body::Expr(_))
                && row.returns_checked()
            {
                kinds_checked += 1;
                if kind != row.returns_name() {
                    let reason = format!(
                        "returns = {:?}, but the case's answers are of type {kind}",
                        row.returns_name()
                    );
                    fail(&mut outcome, &c.id, reason);
                }
            }
            let (p0, p1) = (py[0].get(&key), py[1].get(&key));
            let python_text: String = match (refused_at_compile, p0) {
                (Some(m), _) => format!("<refused at compile time: {m}>"),
                (None, Some(t)) => t.clone(),
                (None, None) => {
                    fail(&mut outcome, &c.id, "Python printed no answer".to_string());
                    continue;
                }
            };
            if refused_at_compile.is_none() && c.props.is_empty() && p0 != p1 {
                outcome.failures.push(Failure {
                    case: c.id.clone(),
                    reason: "seed-dependent: the two hash seeds answered differently".to_string(),
                    node: Some(node_text.clone()),
                    python: Some(format!(
                        "seed 0: {}; seed 4242: {}",
                        p0.map_or("-", String::as_str),
                        p1.map_or("-", String::as_str)
                    )),
                });
                continue;
            }
            if !c.props.is_empty() {
                // Nondeterministic row: properties, not values; Node's values are not recorded.
                let side = |text: &str, who: &str, outcome: &mut Outcome| {
                    if let Some(why) = check_props(&c.props, text, c.repeat, ran) {
                        outcome.failures.push(Failure {
                            case: c.id.clone(),
                            reason: format!("property ({who}): {why}"),
                            node: None,
                            python: None,
                        });
                        false
                    } else {
                        true
                    }
                };
                let node_ok =
                    source == NodeSource::Recorded || side(node_text, "node", &mut outcome);
                if refused_at_compile.is_some() {
                    outcome.refused += 1;
                } else if side(&python_text, "python", &mut outcome) && node_ok {
                    outcome.matched += 1;
                }
                continue;
            }
            let verdict = if refused_at_compile.is_some() || is_refusal(&python_text) {
                if python_text == *node_text {
                    "match"
                } else {
                    "refused"
                }
            } else if python_text == *node_text {
                "match"
            } else {
                "mismatch"
            };
            // J105-LMF3: what the case wrote to each stream is part of its answer.
            let wrote = STREAMS
                .map(|s| stream_key(&key, s))
                .into_iter()
                .find(|k| py.iter().any(|answers| answers.get(k) != node.get(k)))
                .filter(|_| !unjudged.contains(&n));
            match verdict {
                "match" if wrote.is_some() => {
                    let stream = wrote.unwrap_or_default();
                    outcome.failures.push(Failure {
                        case: c.id.clone(),
                        reason: format!(
                            "mismatch in what is written to {}",
                            stream.rsplit('\t').next().unwrap_or_default()
                        ),
                        node: Some(node.get(&stream).cloned().unwrap_or_default()),
                        python: Some(py[0].get(&stream).cloned().unwrap_or_default()),
                    });
                }
                "match" => {
                    if c.expect_refused && !foreign(c) {
                        outcome.failures.push(Failure {
                            case: c.id.clone(),
                            reason: "expected a refusal, Python answered as Node does".to_string(),
                            node: Some(node_text.clone()),
                            python: Some(python_text.clone()),
                        });
                    } else {
                        outcome.matched += 1;
                        callbacks_matched += usize::from(c.id.starts_with(CALLBACK_CASE));
                        shown.claims += usize::from(facts::is_claim(c) && node_text == "true");
                    }
                }
                "refused" => {
                    outcome.refused += 1;
                    if c.hand && !c.expect_refused && !foreign(c) {
                        outcome.failures.push(Failure {
                            case: c.id.clone(),
                            reason: "a hand-written case was refused; it must match (or say \"expect\": \"refused\")"
                                .to_string(),
                            node: Some(node_text.clone()),
                            python: Some(python_text.clone()),
                        });
                    }
                }
                _ if unjudged.contains(&n) => {}
                _ => outcome.failures.push(Failure {
                    case: c.id.clone(),
                    reason: "mismatch".to_string(),
                    node: Some(node_text.clone()),
                    python: Some(python_text.clone()),
                }),
            }
        }
        if row.as_callback.is_some() && callbacks_matched == 0 {
            fail(
                &mut outcome,
                "-",
                "as_callback: no case that names the global as a callback matches Node".to_string(),
            );
        }
        if let Some(reason) = shown.missing(row) {
            fail(&mut outcome, "-", reason);
        }
        // The row passes only with enough hand-written cases (spec 5.3).
        if own_hands < MIN_HAND {
            let reason = format!(
                "{own_hands} hand-written cases of the row (not refused at compile time, not \"guard\": false), at least {MIN_HAND} are needed"
            );
            fail(&mut outcome, "-", reason);
        }
        // J105-LMF3: the row's own `py` is what ran, not only code the lowering has for the phrase.
        let py_text = row.helper();
        if setup.selects
            && matches!(row.emit, Emit::Call | Emit::Value)
            && !INLINED.contains(&py_text)
            && !modules.iter().any(|m| m.code.contains(py_text))
        {
            let reason = format!("no case is compiled to the row's own py, {py_text}");
            fail(&mut outcome, "-", reason);
        }
        // J105-LMF3: a match is `null` or an array: one of each, or it is an array's row.
        if row.returns == Some(dictionary::Returns::Match)
            && !(kinds_seen.contains("null") && kinds_seen.contains("["))
        {
            let reason = "returns = \"match\": no case answers null, or none a match".to_string();
            fail(&mut outcome, "-", reason);
        }
        if row.own_method && !own_answers {
            let reason = "own_method = true: no program ends in the phrase on an object whose own method answers another type".to_string();
            fail(&mut outcome, "-", reason);
        }
        if row.own_symbol && !symbol_answers {
            let reason = "own_symbol = true: no program ends in the phrase with an argument whose own symbol method answers another type".to_string();
            fail(&mut outcome, "-", reason);
        }
        // A statement's answer is discarded, so its row has nothing to claim but `any`.
        if row.returns_checked() && kinds_checked == 0 && shown.claims == 0 {
            fail(
                &mut outcome,
                "-",
                format!(
                    "returns = {:?}: no case's answer shows the kind (a case that is the row's own phrase, or a program that ends in `result = <phrase>;`); a row of statements says \"any\"",
                    row.returns_name()
                ),
            );
        }
        Ok(outcome.clone())
    })();
    let _ = std::fs::remove_dir_all(&work);
    result
}

// ---- the command -------------------------------------------------------------------------------

fn sha(text: &[u8]) -> String {
    Sha256::digest(text)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// The checkout's `dictionary/` files hash to what this binary embeds (spec 5.4), else the message.
pub fn check_checkout(dir: &Path) -> Result<(), String> {
    for (file, text) in CORE_FILES {
        let disk = std::fs::read(dir.join(file)).map_err(|e| {
            format!(
                "crabpot: dict verify: cannot read {}: {e}",
                dir.join(file).display()
            )
        })?;
        if sha(&disk) != sha(text.as_bytes()) {
            return Err(format!(
                "crabpot: dict verify: {} does not match the dictionary this binary embeds (sha256 {} on disk, {} embedded); build crabpot from this checkout",
                dir.join(file).display(),
                &sha(&disk)[..12],
                &sha(text.as_bytes())[..12]
            ));
        }
    }
    Ok(())
}

// ---- the `[[names]]` lists (spec 5.6) ---------------------------------------------------------

/// Node's side of 5.6, run once for every list, as an ES module file (`node -e` adds the builtin
/// modules, `fs` and the rest, to `globalThis`; a module of a program does not see them): the problems of each list, one tab-separated line
/// per list (`index`, the problems joined with `,`, how many of Node's own names the list leaves out).
/// A `builtin-methods` name must be an own function of its prototype (`constructor` counts); an
/// `object-prototype` list must be `Object.prototype`'s own names plus `__proto__`; a
/// `reserved-globals` name must be a property of `globalThis`. J105-LM0c (N): a
/// `scoped-globals` name must be one a strict block may bind (and a global row's, checked below:
/// `self` is mapped though Node has no such global); a `node-globals`, `this-arg-callbacks` or `legacy-html` list that has names
/// must be exactly what Node answers (an empty one is not filled yet); a `pure-builtins` constant must
/// be a primitive no program can change, and a call must answer without running any code of its
/// argument (every trap of a Proxy is watched), twice the same.
const NAMES_SCRIPT: &str = r#"
const lists = JSON.parse(process.argv[2]);
const protos = {
  String: [String.prototype], Array: [Array.prototype], 'Map/Set': [Map.prototype, Set.prototype],
  RegExp: [RegExp.prototype], Number: [Number.prototype], Function: [Function.prototype],
  Object: [Object.prototype], Buffer: [Buffer.prototype],
};
const functions = (o) => Object.getOwnPropertyNames(o).filter((n) => {
  const d = Object.getOwnPropertyDescriptor(o, n);
  return d !== undefined && typeof d.value === 'function';
});
const nodeGlobals = () => {
  const names = new Set();
  for (let o = globalThis; o; o = Object.getPrototypeOf(o)) {
    for (const n of Object.getOwnPropertyNames(o)) if (/^[A-Za-z_$][\w$]*$/.test(n)) names.add(n);
  }
  return names;
};
const takesThis = (n) => {
  const mark = {};
  let got;
  try { [1, 2][n](function () { got = this; return true; }, mark); } catch { return false; }
  return got === mark;
};
const answersHtml = (n) => {
  try { return /^<([a-z]+)(?: [a-z]+="")?>x<\/\1>$/.test('x'[n]('')); } catch { return false; }
};
const impure = (path) => {
  const call = path.endsWith('()');
  const [ns, member] = path.replace('()', '').split('.');
  const d = Object.getOwnPropertyDescriptor(globalThis[ns], member);
  if (d === undefined) return 'no own property';
  const primitive = (v) => v === null || (typeof v !== 'object' && typeof v !== 'function');
  if (!call) {
    if (!('value' in d) || d.writable || d.configurable) return 'not a constant';
    return primitive(d.value) ? '' : 'not a primitive';
  }
  if (typeof d.value !== 'function') return 'not a function';
  if (d.value.length === 0) return 'takes no argument';
  let touched = false;
  const watch = new Proxy({}, { get() { touched = true; return undefined; } });
  try {
    for (const v of [new Proxy(function () {}, watch), new Proxy({}, watch), 1, 'a', undefined, null, [1]]) {
      const [a, b] = [globalThis[ns][member](v), globalThis[ns][member](v)];
      if (!primitive(a) || !Object.is(a, b)) return 'not one primitive answer';
    }
  } catch { return 'throws'; }
  return touched ? 'runs code of its argument' : '';
};
const exactly = (names, have, what) => names.length === 0 ? [] : [
  ...names.filter((n) => !have.has(n)).map((n) => what + ': ' + n),
  ...[...have].filter((n) => !names.includes(n)).map((n) => 'missing: ' + n)];
lists.forEach((l, i) => {
  let bad = [];
  let left = 0;
  if (l.kind === 'builtin-methods') {
    const have = new Set((protos[l.proto] || []).flatMap(functions));
    bad = l.names.filter((n) => !have.has(n));
    left = [...have].filter((n) => !l.names.includes(n)).length;
    if (!protos[l.proto]) bad = ['unknown prototype ' + l.proto];
  } else if (l.kind === 'object-prototype') {
    const have = new Set([...Object.getOwnPropertyNames(Object.prototype), '__proto__']);
    bad = [...l.names.filter((n) => !have.has(n)).map((n) => 'not on Object.prototype: ' + n),
           ...[...have].filter((n) => !l.names.includes(n)).map((n) => 'missing: ' + n)];
  } else if (l.kind === 'node-globals') {
    bad = exactly(l.names, nodeGlobals(), 'not a global');
  } else if (l.kind === 'this-arg-callbacks') {
    bad = exactly(l.names, new Set(functions(Array.prototype).filter(takesThis)), 'takes no callback this');
  } else if (l.kind === 'legacy-html') {
    bad = exactly(l.names, new Set(functions(String.prototype).filter(answersHtml)), 'answers no HTML');
    const others = Object.entries(protos).filter(([p]) => p !== 'String').flatMap(([, o]) => o);
    bad.push(...l.names.filter((n) => others.some((o) => n in o)).map((n) => 'on another prototype: ' + n));
  } else if (l.kind === 'scoped-globals') {
    const binds = (n) => {
      try { new Function(`"use strict"; { let ${n}; }`); return true; } catch { return false; }
    };
    bad = l.names.filter((n) => !binds(n)).map((n) => 'no block may bind: ' + n);
  } else if (l.kind === 'pure-builtins') {
    bad = l.names.filter((n) => impure(n) !== '').map((n) => impure(n) + ': ' + n);
  } else {
    bad = l.names.filter((n) => !(n in globalThis)).map((n) => 'not a global: ' + n);
  }
  console.log([i, bad.join(','), left].join('\t'));
});
"#;

/// The names of the runtime's `_JS_OBJECT_PROTO_NAMES`, read from its text.
fn runtime_object_proto_names() -> Result<Vec<String>, String> {
    let marker = "_JS_OBJECT_PROTO_NAMES: _Final = frozenset(";
    let start = crate::RUNTIME
        .find(marker)
        .ok_or("the runtime has no _JS_OBJECT_PROTO_NAMES")?;
    let end = start
        + crate::RUNTIME[start..]
            .find("\n)\n")
            .ok_or("cannot read _JS_OBJECT_PROTO_NAMES")?;
    Ok(crate::RUNTIME[start..end]
        .lines()
        .filter_map(|l| l.trim().strip_prefix('"')?.strip_suffix("\","))
        .map(str::to_string)
        .collect())
}

fn names_id(list: &dictionary::Names) -> String {
    let kind = list.kind.name();
    match &list.proto {
        Some(p) => format!("names:{kind}:{p}"),
        None => format!("names:{kind}"),
    }
}

/// Check every core `[[names]]` list against Node (spec 5.6). One outcome per list: `cases` is the
/// list's length, `matched` the names found.
pub fn verify_names(tools: &Tools) -> Result<Vec<Outcome>, String> {
    verify_names_lists(&dictionary::core().names, tools)
}

/// J105-LM0c: `verify_names` over `lists`.
pub fn verify_names_lists(
    lists: &[dictionary::Names],
    tools: &Tools,
) -> Result<Vec<Outcome>, String> {
    let mut spec = Vec::new();
    for l in lists {
        let names: Vec<String> = l.names.iter().map(|n| json_str(n)).collect();
        spec.push(format!(
            "{{\"kind\": {}, \"proto\": {}, \"names\": [{}]}}",
            json_str(l.kind.name()),
            json_str(l.proto.as_deref().unwrap_or("")),
            names.join(", ")
        ));
    }
    let script = std::env::temp_dir().join(format!(
        "crabpot-dict-names-{}-{}.mjs",
        std::process::id(),
        WORK.fetch_add(1, Ordering::Relaxed)
    ));
    std::fs::write(&script, NAMES_SCRIPT)
        .map_err(|e| format!("cannot write {}: {e}", script.display()))?;
    let run = base_command(&tools.node)
        .arg(&script)
        .arg(format!("[{}]", spec.join(", ")))
        .output();
    let _ = std::fs::remove_file(&script);
    let out = run.map_err(|e| format!("cannot run {}: {e}", tools.node))?;
    if !out.status.success() {
        return Err(format!(
            "node failed on the names lists: {}",
            String::from_utf8_lossy(&out.stderr)
                .chars()
                .take(1000)
                .collect::<String>()
        ));
    }
    let text = String::from_utf8_lossy(&out.stdout).into_owned();
    let mut outcomes = Vec::new();
    for (i, l) in lists.iter().enumerate() {
        let line = text
            .lines()
            .find(|row| row.split('\t').next() == Some(&i.to_string()))
            .ok_or_else(|| format!("node printed nothing for the names list {i}"))?;
        let mut parts = line.split('\t');
        let (_, bad, left) = (
            parts.next(),
            parts.next().unwrap_or(""),
            parts.next().unwrap_or("0"),
        );
        let mut outcome = Outcome {
            id: names_id(l),
            cases: l.names.len(),
            ..Outcome::default()
        };
        // The number of Node's own functions this list leaves out is information, not a failure
        // (spec 5.6: a list holds the names the lowering refuses to read as values).
        outcome.refused = left.parse().unwrap_or(0);
        for problem in bad.split(',').filter(|p| !p.is_empty()) {
            outcome.failures.push(Failure {
                case: problem.to_string(),
                reason: "the list disagrees with Node".to_string(),
                node: None,
                python: None,
            });
        }
        if l.kind == NamesKind::ScopedGlobals {
            let core = dictionary::core();
            for name in l.names.iter().filter(|n| !core.is_global_row(n)) {
                outcome.failures.push(Failure {
                    case: format!("no global row: {name}"),
                    reason: "the list names a global no row means".to_string(),
                    node: None,
                    python: None,
                });
            }
        }
        if l.kind == NamesKind::ObjectPrototype {
            let runtime = runtime_object_proto_names()?;
            let mut want: Vec<&str> = l.names.iter().map(String::as_str).collect();
            want.sort_unstable();
            let mut have: Vec<&str> = runtime.iter().map(String::as_str).collect();
            have.sort_unstable();
            if want != have {
                outcome.failures.push(Failure {
                    case: "_JS_OBJECT_PROTO_NAMES".to_string(),
                    reason: "the list differs from the runtime's _JS_OBJECT_PROTO_NAMES"
                        .to_string(),
                    node: Some(want.join(",")),
                    python: Some(have.join(",")),
                });
            }
        }
        outcome.matched = l.names.len().saturating_sub(outcome.failures.len());
        outcomes.push(outcome);
    }
    Ok(outcomes)
}

/// The report: the lines of 5.4 and the JSON.
pub fn render(outcomes: &[Outcome], names: &[Outcome]) -> (String, String) {
    let mut text = String::new();
    let mut rows = Vec::new();
    let failed = outcomes.iter().filter(|o| !o.ok()).count();
    for o in outcomes {
        if o.ok() {
            text.push_str(&format!(
                "ok {} {} cases ({} match, {} refused)\n",
                o.id, o.cases, o.matched, o.refused
            ));
        } else {
            for f in &o.failures {
                text.push_str(&format!("FAIL {} {}: {}\n", o.id, f.case, f.reason));
                if let Some(n) = &f.node {
                    text.push_str(&format!("  node:   {n}\n"));
                }
                if let Some(p) = &f.python {
                    text.push_str(&format!("  python: {p}\n"));
                }
            }
        }
        let failures: Vec<String> = o
            .failures
            .iter()
            .map(|f| {
                let opt =
                    |v: &Option<String>| v.as_ref().map_or("null".to_string(), |s| json_str(s));
                format!(
                    "{{\"case\": {}, \"reason\": {}, \"node\": {}, \"python\": {}}}",
                    json_str(&f.case),
                    json_str(&f.reason),
                    opt(&f.node),
                    opt(&f.python)
                )
            })
            .collect();
        rows.push(format!(
            "{{\"id\": {}, \"ok\": {}, \"cases\": {}, \"match\": {}, \"refused\": {}, \"failures\": [{}]}}",
            json_str(&o.id),
            o.ok(),
            o.cases,
            o.matched,
            o.refused,
            failures.join(", ")
        ));
    }
    for o in names {
        if o.ok() {
            text.push_str(&format!(
                "ok {} {} names (Node's own functions the list leaves out: {})\n",
                o.id, o.cases, o.refused
            ));
        } else {
            for f in &o.failures {
                text.push_str(&format!("FAIL {} {}: {}\n", o.id, f.case, f.reason));
                if let Some(n) = &f.node {
                    text.push_str(&format!("  list:    {n}\n"));
                }
                if let Some(p) = &f.python {
                    text.push_str(&format!("  runtime: {p}\n"));
                }
            }
        }
    }
    let names_failed = names.iter().filter(|o| !o.ok()).count();
    if !names.is_empty() {
        text.push_str(&format!(
            "dict verify: {} names lists, {names_failed} failed\n",
            names.len()
        ));
    }
    let elsewhere: usize = outcomes.iter().map(|o| o.other_host).sum();
    if elsewhere > 0 {
        text.push_str(&format!(
            "dict verify: {elsewhere} cases recorded on another host: not compared with their recording\n"
        ));
    }
    text.push_str(&format!(
        "dict verify: {} rows, {failed} failed\n",
        outcomes.len()
    ));
    let json = format!(
        "{{\"rows\": [{}], \"total\": {}, \"failed\": {failed}, \"names\": {}, \"names_failed\": {names_failed}}}\n",
        rows.join(", "),
        outcomes.len(),
        names.len()
    );
    (text, json)
}

/// J105-DX4: one host row `dict verify --config` runs: the row (an adapter's as `adapter_meaning`
/// makes it), its setup, its name in the stamp and its canonical TOML.
pub type HostCheck = (Meaning, Setup, String, String);

/// J105-DX4: what `dict verify --config` runs for `host` (the file named `shown`): every verified
/// `[[meaning]]` row and every `[[adapter]]` row with a `proof`, in file order.
pub fn host_checks(host: &crate::Host, shown: &str) -> Result<Vec<HostCheck>, String> {
    let mut work: Vec<HostCheck> = Vec::new();
    if let Some(layer) = &host.dictionary {
        let setup = Setup::host_rows(layer);
        for r in &layer.rows {
            if r.meaning.status == Status::Verified {
                work.push((
                    r.meaning.clone(),
                    setup.clone(),
                    r.meaning.id.clone(),
                    r.canonical.clone(),
                ));
            }
        }
    }
    for a in &host.adapter_proofs {
        let local = a.name.clone();
        let header = match &a.module {
            Some(m) => format!("import {{ {local} }} from {};\n", json_str(m)),
            None => String::new(),
        };
        let setup = Setup {
            host: host.clone(),
            adapters_py: host
                .adapters_module("._crabpot_runtime")
                .unwrap_or_default(),
            header,
            generated: false,
            selects: false,
            memo: None,
            machine: this_machine(),
        };
        let row = dictionary::adapter_meaning(&a.label, &local, &a.proof, shown)
            .map_err(|e| format!("crabpot: dict verify: {}: {e}", a.label))?;
        work.push((row, setup, a.label.clone(), a.canonical.clone()));
    }
    Ok(work)
}

/// J105-DX4: verify a host file's rows (spec 5.4 `--config`): every verified `[[meaning]]` row (over
/// the host's effective dictionary) and every `[[adapter]]` row with a `proof`, or those `--row`
/// names (a meaning row's id, an adapter's label). Each that passes gets its stamp,
/// `<proof>.verified`; one that fails loses it. `Err((2, message))` is a setup failure.
fn verify_config(
    path: &Path,
    rows: &[String],
    tools: &Tools,
    source: NodeSource,
    jobs: usize,
) -> Result<Vec<Outcome>, (u8, String)> {
    let shown = path.display().to_string();
    let text = std::fs::read_to_string(path)
        .map_err(|e| (2, format!("crabpot: dict verify: cannot read {shown}: {e}")))?;
    let base = path.parent().unwrap_or(Path::new(".")).to_path_buf();
    let host = crate::Host::parse_named(&text, &base, &shown, false).map_err(|e| {
        if e.starts_with("crabpot: ") {
            (2, e)
        } else {
            (2, format!("crabpot: {shown}: {e}"))
        }
    })?;
    check_node(&tools.node)
        .and_then(|()| check_python(&tools.python))
        .map_err(|e| (2, e))?;
    let mut work = host_checks(&host, &shown).map_err(|e| (2, e))?;
    if !rows.is_empty() {
        for id in rows {
            if !work.iter().any(|w| w.2 == *id) {
                return Err((
                    2,
                    format!("crabpot: dict verify: no host row `{id}` in {shown}"),
                ));
            }
        }
        work.retain(|w| rows.contains(&w.2));
    }
    let next = AtomicUsize::new(0);
    let results: std::sync::Mutex<Vec<Option<Result<Outcome, String>>>> =
        std::sync::Mutex::new((0..work.len()).map(|_| None).collect());
    std::thread::scope(|scope| {
        for _ in 0..jobs.min(work.len().max(1)) {
            scope.spawn(|| {
                loop {
                    let n = next.fetch_add(1, Ordering::Relaxed);
                    if n >= work.len() {
                        break;
                    }
                    let (row, setup, _, _) = &work[n];
                    let r = verify_row_with(row, &base, tools, source, setup);
                    results.lock().unwrap()[n] = Some(r);
                }
            });
        }
    });
    let mut outcomes = Vec::new();
    for (r, (row, _, name, canonical)) in results.into_inner().unwrap().into_iter().zip(&work) {
        let outcome = match r {
            Some(Ok(o)) => o,
            Some(Err(e)) => return Err((2, format!("crabpot: dict verify: {e}"))),
            None => unreachable!("every row was verified"),
        };
        let proof = row.proof.as_deref().unwrap_or("");
        let stamp = dictionary::stamp_path(&base, proof);
        if outcome.ok() {
            let proof_bytes = std::fs::read(base.join(proof)).map_err(|e| {
                (
                    2,
                    format!(
                        "crabpot: dict verify: cannot read {}: {e}",
                        base.join(proof).display()
                    ),
                )
            })?;
            std::fs::write(
                &stamp,
                dictionary::stamp_text(name, canonical, &proof_bytes),
            )
            .map_err(|e| {
                (
                    2,
                    format!(
                        "crabpot: dict verify: cannot write {}: {e}",
                        stamp.display()
                    ),
                )
            })?;
        } else {
            let _ = std::fs::remove_file(&stamp);
        }
        outcomes.push(outcome);
    }
    Ok(outcomes)
}

/// `crabpot dict verify ...` (`args` are the arguments after `dict verify`).
pub fn run(args: &[String]) -> ExitCode {
    let usage = |msg: &str| {
        eprintln!("crabpot: dict verify: {msg}\n{USAGE}");
        ExitCode::from(2)
    };
    let mut rows: Vec<String> = Vec::new();
    let mut config: Option<String> = None;
    let mut record = false;
    let mut names_too = false;
    let mut core_too = false;
    let mut node = std::env::var("CRABPOT_NODE").unwrap_or_else(|_| "node".to_string());
    let mut python = std::env::var("CRABPOT_PYTHON").unwrap_or_else(|_| "python3".to_string());
    let mut jobs = 4usize;
    let mut json: Option<String> = None;
    let mut dir: Option<String> = None;
    let mut mutate: Vec<String> = Vec::new();
    let mut i = 0;
    while i < args.len() {
        let value = |i: usize| args.get(i + 1).cloned();
        match args[i].as_str() {
            "--row" | "--config" | "--node" | "--python" | "--jobs" | "--json" | "--dictionary"
            | "--mutate" => {
                let Some(v) = value(i) else {
                    return usage(&format!("{} needs a value", args[i]));
                };
                match args[i].as_str() {
                    "--row" => rows.push(v),
                    "--mutate" => mutate.push(v),
                    "--config" => config = Some(v),
                    "--node" => node = v,
                    "--python" => python = v,
                    "--jobs" => match v.parse::<usize>() {
                        Ok(n) if n >= 1 => jobs = n,
                        _ => return usage("--jobs needs a positive number"),
                    },
                    "--json" => json = Some(v),
                    _ => dir = Some(v),
                }
                i += 1;
            }
            "--core" => core_too = true,
            "--names" => names_too = true,
            "--record-node" => record = true,
            other => return usage(&format!("unexpected argument {other}")),
        }
        i += 1;
    }
    if let Err(err) = dictionary::check_core() {
        eprintln!("{err}");
        return ExitCode::from(2);
    }
    let tools = Tools {
        node: node.clone(),
        python: python.clone(),
    };
    let source = if record {
        NodeSource::Record
    } else {
        NodeSource::Live
    };
    // J105-DX4: `--config FILE` verifies the host's rows (its `[[meaning]]` rows and every
    // `[[adapter]]` row with a `proof`) and writes the stamp of each that passes (spec 5.4); with
    // `--core` the core rows too (that needs a checkout), else no checkout is needed.
    let host_part = match &config {
        None => None,
        Some(path) => match verify_config(Path::new(path), &rows, &tools, source, jobs) {
            Ok(o) => Some(o),
            Err((code, e)) => {
                eprintln!("{e}");
                return ExitCode::from(code);
            }
        },
    };
    if let Some(outcomes) = &host_part
        && !core_too
    {
        let (text, data) = render(outcomes, &[]);
        print!("{text}");
        if let Some(path) = json
            && let Err(e) = std::fs::write(&path, data)
        {
            eprintln!("crabpot: dict verify: cannot write {path}: {e}");
            return ExitCode::from(2);
        }
        return if outcomes.iter().all(Outcome::ok) {
            ExitCode::SUCCESS
        } else {
            ExitCode::from(1)
        };
    }
    let rows: Vec<String> = if config.is_some() { Vec::new() } else { rows };
    let dict_dir = PathBuf::from(dir.unwrap_or_else(|| "dictionary".to_string()));
    if !dict_dir.is_dir() {
        return usage(&format!(
            "no dictionary directory at {} (run it from a crabpot checkout, or pass --dictionary DIR)",
            dict_dir.display()
        ));
    }
    if let Err(e) = check_checkout(&dict_dir) {
        eprintln!("{e}");
        return ExitCode::from(2);
    }
    if let Err(e) = check_node(&node).and_then(|()| check_python(&python)) {
        eprintln!("{e}");
        return ExitCode::from(2);
    }
    if !mutate.is_empty() {
        return match mutate::run(&mutate, &dict_dir, &tools, jobs) {
            Ok(report) => {
                print!("{report}");
                ExitCode::SUCCESS
            }
            Err(e) => usage(&e),
        };
    }
    let all: Vec<&Meaning> = dictionary::core()
        .meanings
        .iter()
        .filter(|m| m.status == Status::Verified)
        .collect();
    let selected: Vec<&Meaning> = if rows.is_empty() {
        all
    } else {
        let mut picked = Vec::new();
        for id in &rows {
            match all.iter().find(|m| m.id == *id) {
                Some(m) => picked.push(*m),
                None => return usage(&format!("no verified core row `{id}`")),
            }
        }
        picked
    };
    let next = AtomicUsize::new(0);
    let results: std::sync::Mutex<Vec<Option<Result<Outcome, String>>>> =
        std::sync::Mutex::new((0..selected.len()).map(|_| None).collect());
    std::thread::scope(|scope| {
        for _ in 0..jobs.min(selected.len().max(1)) {
            scope.spawn(|| {
                loop {
                    let n = next.fetch_add(1, Ordering::Relaxed);
                    if n >= selected.len() {
                        break;
                    }
                    let r = verify_row(selected[n], &dict_dir, &tools, source);
                    results.lock().unwrap()[n] = Some(r);
                }
            });
        }
    });
    let mut outcomes = host_part.unwrap_or_default();
    for r in results.into_inner().unwrap() {
        match r {
            Some(Ok(o)) => outcomes.push(o),
            Some(Err(e)) => {
                eprintln!("crabpot: dict verify: {e}");
                return ExitCode::from(2);
            }
            None => unreachable!("every row was verified"),
        }
    }
    // Spec 5.6: the `[[names]]` lists are verified too, in a full run (no `--row`) or with `--names`.
    let names = if rows.is_empty() || names_too {
        match verify_names(&tools) {
            Ok(n) => n,
            Err(e) => {
                eprintln!("crabpot: dict verify: {e}");
                return ExitCode::from(2);
            }
        }
    } else {
        Vec::new()
    };
    let (text, data) = render(&outcomes, &names);
    print!("{text}");
    if let Some(path) = json
        && let Err(e) = std::fs::write(&path, data)
    {
        eprintln!("crabpot: dict verify: cannot write {path}: {e}");
        return ExitCode::from(2);
    }
    if outcomes.iter().all(Outcome::ok) && names.iter().all(Outcome::ok) {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(1)
    }
}

#[cfg(test)]
mod host_rows;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn json_reads_and_writes_what_a_proof_line_holds() {
        let v = Json::parse(
            r#"{"id": "a", "args": [1, -0.5, "x\u00e9\ud83d\ude04", null, true, {"$": "NaN"}]}"#,
        )
        .unwrap();
        assert_eq!(v.get("id"), Some(&Json::Str("a".into())));
        let Some(Json::Arr(args)) = v.get("args") else {
            panic!("args")
        };
        assert_eq!(args[2], Json::Str("x\u{e9}\u{1f604}".into()));
        assert_eq!(json_str("a\"b\\\n\u{1}"), r#""a\"b\\\n\u0001""#);
        assert!(Json::parse(r#"{"a": 1,}"#).is_err());
        assert!(Json::parse(r#"{"a": 1, "a": 2}"#).is_err());
        assert!(Json::parse(r#""\ud800""#).unwrap_err().contains("units"));
    }

    #[test]
    fn typed_values_become_typescript() {
        let ts = |t: &str| ts_literal(&Json::parse(t).unwrap()).unwrap();
        assert_eq!(ts(r#"{"$": "-0"}"#), "-0");
        assert_eq!(ts(r#"{"$": "bigint", "v": "-12"}"#), "-12n");
        assert_eq!(ts(r#"{"$": "units", "v": [55296, 97]}"#), "\"\\ud800a\"");
        assert_eq!(ts(r#"[1, {"$": "hole"}, 3]"#), "[1, , 3]");
        assert_eq!(ts(r#"[1, {"$": "hole"}]"#), "[1, ,]");
        assert_eq!(
            ts(r#"{"$": "map", "v": [[1, "a"], [{"$": "NaN"}, 2]]}"#),
            "new Map([[1, \"a\"], [NaN, 2]])"
        );
        assert_eq!(ts(r#"{"$": "set", "v": []}"#), "new Set([])");
        assert_eq!(ts("9007199254740993"), "9007199254740993");
        assert_eq!(ts(r#""\ud83d\ude04""#), "\"\\ud83d\\ude04\"");
        assert!(ts_literal(&Json::parse(r#"{"$": "hole"}"#).unwrap()).is_err());
        assert!(ts_literal(&Json::parse(r#"{"$": "wat"}"#).unwrap()).is_err());
    }

    #[test]
    fn the_generator_is_deterministic_and_bounded() {
        let row = dictionary::core().static_call("Math", "round").unwrap();
        let a = generate(row, dictionary::core()).unwrap();
        let b = generate(row, dictionary::core()).unwrap();
        let ids = |v: &[Case]| v.iter().map(|c| c.id.clone()).collect::<Vec<_>>();
        assert_eq!(ids(&a), ids(&b));
        assert!(!a.is_empty() && a.len() <= MAX_CASES);
        // an unguarded argument is `any`: the first two of each family, undefined, null
        let texts: Vec<String> = a
            .iter()
            .filter_map(|c| match &c.body {
                Body::Expr(e) => Some(e.clone()),
                Body::Program(_) => None,
            })
            .collect();
        for needle in [
            "Math.round(1)",
            "Math.round(\"abc\")",
            "Math.round(undefined)",
            "Math.round(null)",
            "Math.round(0n)",
        ] {
            assert!(texts.iter().any(|t| t == needle), "{needle} in {texts:?}");
        }
    }

    #[test]
    fn typed_arguments_get_their_whole_list() {
        let numbers = hard_values(
            dictionary::V_INDEX
                | dictionary::V_INT
                | dictionary::V_FINITE_FLOAT
                | dictionary::V_NONFINITE,
        );
        assert_eq!(numbers.len(), 15);
        assert!(numbers.contains(&"-0".to_string()) && numbers.contains(&"NaN".to_string()));
        let finite =
            hard_values(dictionary::V_INDEX | dictionary::V_INT | dictionary::V_FINITE_FLOAT);
        assert!(!finite.contains(&"NaN".to_string()) && finite.contains(&"-0".to_string()));
        let index = hard_values(dictionary::V_INDEX);
        assert_eq!(index, vec!["1".to_string(), "0".to_string()]);
        assert_eq!(hard_values(dictionary::V_STR).len(), 7);
    }

    #[test]
    fn properties_are_checked_on_a_canonical_array() {
        let props = [
            Prop::Type("number".into()),
            Prop::Range(0.0, 1.0),
            Prop::Distinct,
        ];
        assert_eq!(check_props(&props, "[0.25,0.5,0.75]", 3, (0.0, 0.0)), None);
        assert!(
            check_props(&props, "[0.25,0.25,0.75]", 3, (0.0, 0.0))
                .unwrap()
                .contains("equal")
        );
        assert!(
            check_props(&props, "[0.25,1,0.75]", 3, (0.0, 0.0))
                .unwrap()
                .contains("not in")
        );
        assert!(
            check_props(&props, "[0.25]", 3, (0.0, 0.0))
                .unwrap()
                .contains("answers")
        );
        let len = [Prop::Length(2), Prop::UnitsIn("ab".into())];
        assert_eq!(check_props(&len, "[\"ab\",\"ba\"]", 2, (0.0, 0.0)), None);
        assert!(check_props(&len, "[\"ab\",\"bc\"]", 2, (0.0, 0.0)).is_some());
        assert_eq!(check_props(&[Prop::Integer], "[1,2]", 2, (0.0, 0.0)), None);
        // J105-TF2X: an integral float within 2^53 (`float:2.0`, py_driver's spelling) is a leak of
        // the number model where Node answers an int, under any property, never a pass.
        for props in [
            vec![Prop::Integer],
            vec![Prop::Type("number".into())],
            vec![],
        ] {
            assert!(
                check_props(&props, "[1,float:2.0]", 2, (0.0, 0.0))
                    .unwrap()
                    .contains("float:2.0"),
                "{props:?}"
            );
        }
        assert_eq!(
            check_props(&[Prop::Type("number".into())], "[0.5,-0]", 2, (0.0, 0.0)),
            None
        );
        assert_eq!(
            check_props(
                &[Prop::NearWallClockMs(10.0)],
                "[1000,1005]",
                2,
                (1000.0, 1000.0)
            ),
            None
        );
        assert!(
            check_props(
                &[Prop::NearWallClockMs(10.0)],
                "[1000,1500]",
                2,
                (1000.0, 1000.0)
            )
            .is_some()
        );
        // The run took nine seconds: an answer of any moment of it is near the clock, one from before it is not.
        let near = [Prop::NearWallClockMs(10.0)];
        assert_eq!(
            check_props(&near, "[1000,5000,10009]", 3, (1000.0, 10000.0)),
            None
        );
        for far in ["[989]", "[10011]"] {
            assert!(
                check_props(&near, far, 1, (1000.0, 10000.0)).is_some(),
                "{far}"
            );
        }
    }

    /// J105-LM2b: a row of 4 or more required arguments has its generated cases (they panicked: J105-LM9), each of
    /// all the arguments, and each argument varies.
    #[test]
    fn the_generator_writes_cases_of_five_required_arguments() {
        let text = "[[meaning]]\nid = \"t.five\"\njs = \"T.five\"\nwhen = { args = [\"boolean\", \"int\", \"any\", \"string\"] }\npy = \"_js_strict_eq\"\narity = [5, 6]\nreturns = \"any\"\nnode = \"26.13.0\"\nproof = \"p.jsonl\"\nstatus = \"verified\"\nwhy = \"w\"\n";
        let d = dictionary::load(&[("t.toml", text)], crate::runtime_single()).unwrap();
        let cases = generate(&d.meanings[0], &d).unwrap();
        let text_of = |id: &str| {
            let case = cases.iter().find(|c| c.id == id);
            match &case.unwrap_or_else(|| panic!("no {id}")).body {
                Body::Expr(e) => e.clone(),
                Body::Program(p) => p.clone(),
            }
        };
        assert_eq!(text_of("gen.arg0.0"), "T.five(true, 1, 1, \"abc\", 1)");
        assert_eq!(text_of("gen.arg0.1"), "T.five(false, 1, 1, \"abc\", 1)");
        assert_eq!(text_of("gen.arg1.2"), "T.five(true, -1, 1, \"abc\", 1)");
        assert_eq!(text_of("gen.arg3.1"), "T.five(true, 1, 1, \"\", 1)");
        assert_eq!(text_of("gen.arg4.1"), "T.five(true, 1, 1, \"abc\", 0)");
        assert!(cases.iter().all(|c| !c.id.starts_with("gen.arg5.")));
        assert!(cases.len() <= MAX_CASES);
    }

    /// J105-LM2c: a Float64Array's generated case binds it by a `const`, the only place the compiler writes one.
    #[test]
    fn a_float64_array_case_is_a_const() {
        let core = dictionary::core();
        let row = core
            .meanings
            .iter()
            .find(|r| r.id == "global.Float64Array.new.length");
        let cases = generate(row.unwrap(), core).unwrap();
        assert!(!cases.is_empty());
        for case in &cases {
            let Body::Program(text) = &case.body else {
                panic!("{}: an expression", case.id);
            };
            assert!(text.starts_with("const t = new Float64Array("), "{text}");
        }
    }

    /// J105-LM2b: which rows, chosen at a generated case, answer it in the place of the tested one.
    #[test]
    fn only_a_narrower_row_of_the_phrase_answers_for_the_tested_one() {
        let row = |id: &str| {
            dictionary::core()
                .meanings
                .iter()
                .find(|r| r.id == id)
                .unwrap()
        };
        for (tested, chosen, answered) in [
            // `m.set(1)`: the row of one argument, alone or beside its receiver's or operand's row
            ("method.set", &["method.set.one"][..], true),
            ("method.set", &["global.Set.new", "method.set.one"], true),
            // the site chose no row of the phrase: an operand's row says nothing of it
            ("method.set", &["global.Set.new"], false),
            ("method.set", &["method.get", "global.NaN.value"], false),
            ("method.set", &[], false),
            // a less specific row of the phrase answered: the tested row's guard did not hold
            ("method.set.one", &["method.set"], false),
            ("method.set.one", &["global.Set.new", "method.set"], false),
            // a guarded row whose sibling's types lie inside its own: an int at `BigInt` of a number
            ("global.BigInt.number", &["global.BigInt.int"], true),
            ("global.BigInt.int", &["global.BigInt.number"], false),
            ("global.BigInt.number", &["global.BigInt"], false),
            // a fast form: the general row is recorded beside the fast one that answered
            (
                "method.startsWith.string",
                &["method.startsWith", "method.startsWith.ascii"],
                true,
            ),
            ("method.startsWith.string", &["method.startsWith"], false),
            (
                "method.startsWith.ascii",
                &["method.startsWith", "method.startsWith.string"],
                false,
            ),
        ] {
            assert_eq!(
                narrower_answered(row(tested), chosen, dictionary::core()),
                answered,
                "{tested}: {chosen:?}"
            );
        }
    }

    #[test]
    fn a_proof_file_is_read_strictly() {
        let row = dictionary::core().static_call("Math", "floor").unwrap();
        let ok = parse_proof(row, "{\"id\": \"a\", \"args\": [1]}\n\n{\"id\": \"b\", \"expect\": \"refused\", \"args\": []}\n").unwrap();
        assert_eq!(ok.len(), 2);
        assert!(ok[1].expect_refused);
        for (text, needle) in [
            ("{\"args\": [1]}", "needs an `id`"),
            ("{\"id\": \"a\", \"arg\": [1]}", "unknown key"),
            ("{\"id\": \"a\"}\n{\"id\": \"a\"}", "used twice"),
            ("{\"id\": \"a\", \"expect\": \"fine\"}", "expect"),
            ("{\"id\": \"a\", \"args\": 1}", "list"),
            ("not json", "byte"),
        ] {
            let err = parse_proof(row, text).unwrap_err();
            assert!(err.contains(needle), "{text}: {err}");
        }
    }

    #[test]
    fn the_embedded_drivers_are_the_corpus_harness_files() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("scripts/corpus");
        assert_eq!(
            NODE_DRIVER,
            std::fs::read_to_string(root.join("node_driver.mjs")).unwrap()
        );
        assert_eq!(
            PY_DRIVER,
            std::fs::read_to_string(root.join("py_driver.py")).unwrap()
        );
    }

    #[test]
    fn a_refusal_is_the_loud_type_error() {
        assert!(is_refusal(
            "throw(\"TypeError\",\"crabpot: String() of X is outside the subset\")"
        ));
        assert!(!is_refusal("throw(\"TypeError\",\"x is not a function\")"));
        assert!(!is_refusal("1"));
    }
}
