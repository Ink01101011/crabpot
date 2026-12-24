//! J105-G1CXa (docs/compiler/object-model.md 2.3, rule P.3): where each object literal of a module
//! goes, so that a reflective write the lowering does not follow promotes only the literals that
//! can reach it.
//!
//! One walk of the module's syntax tree builds a graph: a node per binding and per allocation site
//! (`{...}`, `Object.create(...)`, `new Object()`, `Object.fromEntries(...)`), an edge where a
//! value goes from one to another (`const o = {}`, `a = b`, `x || {}`, an argument of a function of
//! the module to its parameter), and on each node a flag per use that matters (`ESC`, `THIS`, ...).
//! A site has the flags of everything its value reaches. The graph has no order and no paths: a
//! binding is one node however often it is made (a loop, a recursion), and a use in a closure counts
//! as a use anywhere.
//!
//! A site stays a `dict` only when every use of it was recognised as one that cannot make a
//! reflective write (forms D1-D4: keyed reads and writes, `in`, `delete`, for-in, a spread source,
//! the reading statics, `JSON.stringify`, comparison, a descriptor, a prototype argument). Anything
//! else is `ESC`: an argument of an unproven call, a returned, thrown, exported or stored value
//! (E1-E3), `this` of a call (E4), and every form the walk does not know (a module with a statement
//! it does not know is `opaque`: nothing of it stays a `dict`). A wrong `ESC` costs speed; a wrong
//! `dict` would meet rule R's loud stop.
//!
//! The same graph answers two questions about the sites of rule P (`reflect::plan`):
//! - whether a computed-key write `o[k] = v` can be a symbol write at all (K1-K4): not when `k` is
//!   only ever a string, number, boolean, `null` or `undefined`, nor when `o` is only ever an array;
//!   and when `o` is only ever literals of the module, which ones;
//! - whether an `Object` / `Reflect` value goes anywhere (V1), also one read off another object
//!   (`root.Object`, V3): not when it is only compared, tested or read for a member that writes
//!   nothing (`R.apply`, `R.ownKeys`).
//!
//! J105-G1CXd: the walk also notes with how few arguments each class of the module, or imported into
//! it, may be constructed (`Flow::made`), which `lib.rs` reads for the constructors whose missing
//! arguments must read `undefined`.

use std::collections::{HashMap, HashSet};

use oxc_ast::ast::{Expression, Program, PropertyKey};
use oxc_span::Span;

use super::{ident_refs, is_cast, strip};
use crate::reflect::{Recv, Site};

mod arrays;
mod bindings;
mod calls;
mod exprs;
mod stmts;
mod untyped;

/// The value is handed where the walk does not follow it.
const ESC: u16 = 1;
/// It is `this` of a method call.
const THIS: u16 = 2;
/// A property whose key may be a symbol is written on it: harmless in a unit that makes no symbol.
const SYM: u16 = 4;
/// It is a prototype: harmless in a unit that reads no prototype back.
const PROTO: u16 = 8;
/// It is converted to a primitive or to JSON: `toString`, `valueOf` or `toJSON` runs on it ...
const COERCE: u16 = 16;
/// ... and it may have its own one, which sees it as `this`.
const HOOK: u16 = 32;
/// (An `Object` / `Reflect` value) a member that may write is read off it, or it is written.
const READ: u16 = 64;
/// J105-G1CXd: (on a name itself, never kept on a node) a use that hands no class on: the callee of a
/// `new`, the right side of `instanceof`, a heritage, an export, a member read.
const DIRECT: u16 = 128;

/// J105-G1CXe: (a class) it is handed where the walk does not follow it: `ESC`, but for an export and a
/// heritage (`DIRECT`), which hand it to no call.
const HANDED: u16 = 256;

/// (an import) It goes where no written type says what it is (`untyped.rs`).
const UNTYPED: u16 = 512;

/// J105-G1CXe: (an array) a computed-key write whose key is not proven may land on it.
const INDEX: u16 = 1024;
/// (an array) A method hands it on.
const LEAK: u16 = 2048;
/// It is iterated: `ESC` to an object, whose own iterator sees it as `this`, harmless to an array.
const ITER: u16 = 4096;

/// The members of `Object` and `Reflect` through which no property, prototype or integrity level of
/// an existing object is written (`freeze` is a `dict`'s too).
const READING: &[&str] = &[
    "apply",
    "construct",
    "create",
    "entries",
    "freeze",
    "fromEntries",
    "get",
    "getOwnPropertyDescriptor",
    "getOwnPropertyDescriptors",
    "getOwnPropertyNames",
    "getOwnPropertySymbols",
    "getPrototypeOf",
    "has",
    "hasOwn",
    "is",
    "isExtensible",
    "isFrozen",
    "isSealed",
    "keys",
    "length",
    "name",
    "ownKeys",
    "values",
];

/// The constructors whose instances are arrays or typed arrays.
const ARRAYS: &[&str] = &[
    "Array",
    "BigInt64Array",
    "BigUint64Array",
    "Float32Array",
    "Float64Array",
    "Int16Array",
    "Int32Array",
    "Int8Array",
    "Uint16Array",
    "Uint32Array",
    "Uint8Array",
    "Uint8ClampedArray",
];

/// What the lowering and `reflect::plan` ask of one module's graph.
#[derive(Clone, Debug, Default)]
pub struct Flow {
    /// The allocation sites that never reach a reflective write, by span start, with the uses that
    /// are harmless only in some units.
    dicts: Vec<(u32, u16)>,
    /// The `Object` / `Reflect` names read as a value that goes nowhere, by span start.
    idle: HashSet<u32>,
    /// `x.Object` / `x.Reflect` read as a value that goes somewhere (V3).
    pub members: Vec<Site>,
    /// Per computed-key write, by span: the literals a symbol key can be written on (none when the
    /// key is never a symbol or the receiver is never a plain object). A write not here is not
    /// followed.
    writes: HashMap<(u32, u32), Vec<u32>>,
    /// J105-G1CXd: some computed-key write may write a symbol on a plain object, as far as the syntax
    /// says (the lowering's facts may still prove its key a string or number).
    pub open_writes: bool,
    /// The `Object.create(null)` sites not proven to stay dicts, or written with a key that may be a
    /// symbol, by span start: tables whose keys the callers of the unit may give.
    pub tables: Vec<u32>,
    /// J105-G1CXd: the calls `Object.create(p)`, also of a name only ever bound to `Object.create`
    /// (lodash-es `_baseCreate`), by span start, unless `p` is only ever a literal of the module.
    pub creates: Vec<u32>,
    /// J105-G1CXe: the `[]` sites a write whose key is not proven reaches, by span start, ...
    pub lists: Vec<u32>,
    /// ... those one reaches only from outside what the walk follows, and whether the module makes
    /// such a write on a receiver the walk does not know.
    pub leaving_lists: Vec<u32>,
    pub index_writes: bool,
    /// The module may read a prototype back (`Object.getPrototypeOf`, `__proto__`).
    pub reads_prototypes: bool,
    /// The module names `Symbol`: it may make a symbol.
    pub makes_symbols: bool,
    /// J105-G1CXd: the fewest arguments each class, by its name in the module, is constructed with:
    /// 0 when it is read as a value (anything may construct it).
    pub made: HashMap<String, usize>,
    /// J105-G1CXe: the imports handed on as a value, by name (one may be a class); whether a class of the
    /// module is.
    pub handed: HashSet<String>,
    pub hands_class: bool,
    /// The calls of a name, by span start, whose callee may be a class (`true`), or is one only if
    /// some code of the unit hands one on.
    pub class_calls: Vec<(u32, bool)>,
    /// The imports that go where no type checker sees them called (`untyped.rs`), by name ...
    pub untyped: HashSet<String>,
    /// ... those passed to an import: the name, the callee's, the argument's place; and which parameters
    /// of each function of the module's scope take a value there.
    pub passed: Vec<(String, String, usize)>,
    pub loose_params: HashMap<String, Vec<bool>>,
    /// ... and any class of the unit, through `new x.constructor(...)`, `new this(...)` or a
    /// `.constructor` read as a value.
    pub made_any: Option<usize>,
}

impl Flow {
    /// The graph of `program`; `exported` are the module-level names exported by no statement (the
    /// names `esm.rs` and `cjs.rs` made for `export default` and `module.exports`).
    pub fn of<'a>(program: &'a Program<'a>, exported: &[&'a str]) -> Flow {
        let mut w = Walk {
            typed: program.source_type.is_typescript(),
            text: program.source_text,
            ..Walk::default()
        };
        w.scopes.push(Scope {
            parent: None,
            function: true,
            names: HashMap::new(),
        });
        w.stmts(&program.body);
        for name in exported {
            w.reads.push((name, 0, Use::flag(ESC | DIRECT), 0));
        }
        let text = program.source_text;
        let mut flow = w.finish(text);
        flow.makes_symbols = !ident_refs(text, "Symbol").is_empty();
        flow.reads_prototypes = text.contains("getPrototypeOf") || text.contains("__proto__");
        flow
    }

    /// The sites that stay dicts in a unit that makes symbols (`symbols`) and reads prototypes back
    /// (`prototypes`).
    pub fn dicts(&self, symbols: bool, prototypes: bool) -> impl Iterator<Item = u32> {
        let bad = if symbols { SYM } else { 0 } | if prototypes { PROTO } else { 0 };
        self.dicts
            .iter()
            .filter(move |(_, flags)| flags & bad == 0)
            .map(|(at, _)| *at)
    }

    /// The `Object` / `Reflect` name at `at` is only compared, tested or read for a reading member.
    pub fn is_idle(&self, at: u32) -> bool {
        self.idle.contains(&at)
    }

    /// The literals the computed-key write at `span` can write a symbol key on; `None` when its
    /// receiver is not followed.
    pub fn symbol_write(&self, span: Span) -> Option<&[u32]> {
        self.writes.get(&(span.start, span.end)).map(|v| &v[..])
    }
}

/// Where a value goes: the uses it meets there, and the node it flows into.
#[derive(Clone, Copy)]
struct Use {
    flags: u16,
    node: Option<usize>,
}

impl Use {
    const SAFE: Use = Use {
        flags: 0,
        node: None,
    };
    const fn flag(flags: u16) -> Use {
        Use { flags, node: None }
    }
    const fn node(node: usize) -> Use {
        Use {
            flags: 0,
            node: Some(node),
        }
    }
}

/// What a value is, where the walk sees it made.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Made {
    /// An allocation site of a plain object, by span start.
    Object(u32),
    /// A function of the module (`Walk::functions`).
    Function(usize),
    /// An array or a typed array.
    Array,
    /// J105-G1CXe: a `[]`, by span start.
    List(u32),
    /// `x.length`: a number as an array's index, though an object's own may be anything.
    Length,
    /// A primitive that is no symbol.
    Primitive,
    /// The host `Object` / `Reflect`: its span start, and its name when read off another object.
    Builtin(u32, Option<&'static str>),
    /// J105-G1CXd: `Object.create` read as a value.
    Create,
    /// J105-G1CXe: a class.
    Class,
    /// J105-G1CXe: `x.apply` read as a value: `Reflect.apply` (or a function's own `apply`), which
    /// only reads the list of arguments.
    Apply,
    Other,
}

#[derive(Default)]
struct Node {
    flags: u16,
    made: Option<Made>,
    from: Vec<usize>,
    to: Vec<usize>,
}

struct Scope<'a> {
    parent: Option<usize>,
    function: bool,
    names: HashMap<&'a str, usize>,
}

/// What a call of a function of the module does with its arguments.
struct Called {
    params: Vec<usize>,
    /// J105-G1CXe: `Walk::note_params`.
    loose: Vec<bool>,
    rest: bool,
    arguments: bool,
}

/// A computed-key write: its key and receiver nodes, whether its value may be a function that reads
/// `this`, and its span when it is an assignment.
struct KeyedWrite {
    key: usize,
    /// J105-G1CXe: nothing but the walk says what the key is (`Walk::any_key`).
    untyped: bool,
    object: usize,
    hook: bool,
    span: Option<(u32, u32)>,
    /// J105-G1F: `o[k] = v`, not an update or a pattern's target (`Binds::updates`).
    assigned: bool,
}

#[derive(Default)]
struct Walk<'a> {
    nodes: Vec<Node>,
    scopes: Vec<Scope<'a>>,
    scope: usize,
    functions: Vec<Called>,
    /// The functions around the walk that have their own `arguments`.
    around: Vec<usize>,
    /// Name reads and writes, resolved once every declaration is known (JS hoists): the name, its
    /// scope, and where its value goes / the node written into it.
    reads: Vec<(&'a str, usize, Use, u32)>,
    writes: Vec<(&'a str, usize, usize)>,
    /// Calls of a name: the name, its scope, and each argument's node.
    calls: Vec<(&'a str, usize, Vec<usize>)>,
    /// J105-G1CXe: every call of a name: the name, its scope, the call's span start.
    called: Vec<(&'a str, usize, u32)>,
    /// The nodes of the imported names; the module is TypeScript; its text.
    imports: HashSet<usize>,
    /// Those of a namespace (`import * as ns`), and the members read off one: its name, the member's
    /// and its node.
    namespaces: HashSet<usize>,
    members: Vec<(String, String, usize)>,
    typed: bool,
    text: &'a str,
    /// J105-G1CXd: the calls `Object.create(p)`: the answer's node, `p`'s and the call's span start.
    creates: Vec<(usize, usize, u32)>,
    /// The calls of a name with one argument, which may be such: the name, its scope, the same.
    single: Vec<(&'a str, usize, (usize, usize, u32))>,
    /// J105-G1CXd: the nodes of the names bound to a class or an import, and that name; the `new` calls
    /// of a name: the name, its scope, how many arguments at least; `Flow::made_any`.
    classes: HashMap<usize, &'a str>,
    news: Vec<(&'a str, usize, usize)>,
    made_any: Option<usize>,
    /// The nodes of the `x.constructor` values, and of a static method's `this`.
    constructors: Vec<usize>,
    /// The next function walked is a static method; the walk is in one (or an arrow of it).
    static_next: bool,
    static_this: bool,
    keyed: Vec<KeyedWrite>,
    /// J105-G1CXe: the module is TypeScript; the nodes of its names declared `any`.
    anys: HashSet<usize>,
    /// J105-EV3 (`arrays.rs`): the parameters of `function`s; the `[]` put in a property, by its name and span
    /// start; the properties whose array is written at such a parameter.
    given: HashSet<usize>,
    put: Vec<(&'a str, u32)>,
    indexed: HashSet<&'a str>,
    /// J105-G1K: a value and what was read out of it or, of a literal, what was put in and it (`untyped.rs`).
    parts: Vec<(usize, usize)>,
    /// The `Object.create(null)` sites, by span start.
    tables: HashSet<u32>,
    /// The host globals whose meaning the walk used: none may be declared in the module.
    hosts: HashSet<&'static str>,
    opaque: bool,
}

fn global<'b>(e: &'b Expression<'_>) -> Option<&'b str> {
    match strip(e) {
        Expression::Identifier(id) => Some(id.name.as_str()),
        _ => None,
    }
}

/// The name a key that is not computed spells; empty for a number.
fn key_name<'b>(key: &'b PropertyKey<'_>) -> &'b str {
    match key {
        PropertyKey::StaticIdentifier(id) => id.name.as_str(),
        PropertyKey::StringLiteral(s) => s.value.as_str().unwrap_or(""),
        _ => "",
    }
}

/// `DIRECT` for a name or `this`, else nothing.
fn direct(e: &Expression<'_>) -> u16 {
    match strip(e) {
        Expression::Identifier(_) | Expression::ThisExpression(_) => DIRECT,
        _ => 0,
    }
}

fn is_hook(key: &str) -> bool {
    matches!(key, "toString" | "valueOf" | "toJSON")
}

fn reflective_global(name: &str) -> Option<&'static str> {
    match name {
        "Object" => Some("Object"),
        "Reflect" => Some("Reflect"),
        _ => None,
    }
}

impl<'a> Walk<'a> {
    pub(super) fn make(&mut self, made: Option<Made>, to: Use) -> usize {
        let handed = if to.flags & ESC != 0 { HANDED } else { 0 };
        self.nodes.push(Node {
            flags: to.flags | handed,
            made,
            ..Node::default()
        });
        let n = self.nodes.len() - 1;
        if let Some(t) = to.node {
            self.edge(n, t);
        }
        n
    }

    pub(super) fn edge(&mut self, from: usize, to: usize) {
        self.nodes[from].to.push(to);
        self.nodes[to].from.push(from);
    }

    /// A value of kind `made` goes to `to`: only a node keeps what it is.
    pub(super) fn value(&mut self, made: Made, to: Use) {
        if to.node.is_some() {
            self.make(Some(made), to);
        }
    }

    pub(super) fn both(&mut self, a: Use, b: Use) -> Use {
        let n = self.make(None, a);
        self.nodes[n].flags |= b.flags;
        if let Some(t) = b.node {
            self.edge(n, t);
        }
        Use::node(n)
    }

    pub(super) fn open(&mut self, function: bool) -> usize {
        let before = self.scope;
        self.scopes.push(Scope {
            parent: Some(before),
            function,
            names: HashMap::new(),
        });
        self.scope = self.scopes.len() - 1;
        before
    }

    pub(super) fn declare_in(&mut self, scope: usize, name: &'a str) -> usize {
        if let Some(&n) = self.scopes[scope].names.get(name) {
            return n;
        }
        let n = self.make(None, Use::SAFE);
        self.scopes[scope].names.insert(name, n);
        n
    }

    pub(super) fn declare(&mut self, name: &'a str, var: bool) -> usize {
        let mut scope = self.scope;
        while var && !self.scopes[scope].function {
            scope = self.scopes[scope].parent.expect("the module's scope");
        }
        self.declare_in(scope, name)
    }

    pub(super) fn resolve(&self, name: &str, mut scope: usize) -> Option<usize> {
        loop {
            if let Some(&n) = self.scopes[scope].names.get(name) {
                return Some(n);
            }
            scope = self.scopes[scope].parent?;
        }
    }

    pub(super) fn write_name(&mut self, name: &'a str) -> Use {
        let n = self.make(None, Use::SAFE);
        self.writes.push((name, self.scope, n));
        Use::node(n)
    }

    /// `name` is the host global here: checked at the end (`hosts`).
    pub(super) fn host(&mut self, name: &'static str) {
        self.hosts.insert(name);
    }

    /// Everything `n` can hold, as made; `Made::Other` when something unknown.
    fn holds(&self, n: usize) -> Vec<Made> {
        let mut seen = HashSet::from([n]);
        let mut work = vec![n];
        let mut out = Vec::new();
        while let Some(n) = work.pop() {
            if let Some(made) = self.nodes[n].made
                && !out.contains(&made)
            {
                if made == Made::Other {
                    return vec![Made::Other];
                }
                out.push(made);
            }
            work.extend(self.nodes[n].from.iter().filter(|f| seen.insert(**f)));
        }
        out
    }

    /// Per node, whether it can hold a value of kind `made`.
    fn holding(&self, made: Made) -> Vec<bool> {
        self.reached(self.nodes.iter().map(|n| n.made == Some(made)).collect())
    }

    /// J105-G1F: per node, whether it can hold a class of another compile unit: a value the walk does not
    /// know, in TypeScript only one no written type says is a function (`any`, `unknown`, a cast).
    /// What is read out of such a value is one too (J105-G1K).
    fn foreign(&self) -> Vec<bool> {
        if !self.typed {
            return self.holding(Made::Other);
        }
        let mut out = self.reached(self.nodes.iter().map(|n| n.flags & UNTYPED != 0).collect());
        loop {
            let mut more = false;
            for &(whole, part) in &self.parts {
                more |= out[whole] && !std::mem::replace(&mut out[part], true);
            }
            if !more {
                return out;
            }
            out = self.reached(out);
        }
    }

    /// The nodes the values of `out` reach.
    fn reached(&self, mut out: Vec<bool>) -> Vec<bool> {
        let mut work: Vec<usize> = (0..out.len()).filter(|n| out[*n]).collect();
        while let Some(n) = work.pop() {
            for &t in &self.nodes[n].to {
                if !std::mem::replace(&mut out[t], true) {
                    work.push(t);
                }
            }
        }
        out
    }

    /// The module has a class expression: one that only names itself is a declaration.
    fn class_expression(&self) -> bool {
        self.nodes.iter().enumerate().any(|(i, n)| {
            n.made == Some(Made::Class)
                && !self.constructors.contains(&i)
                && !n.to.iter().any(|t| self.classes.contains_key(t))
        })
    }

    /// J105-G1CXd: `class` is constructed with `args` arguments somewhere.
    fn made(made: &mut HashMap<String, usize>, class: &str, args: usize) {
        match made.get_mut(class) {
            Some(least) => *least = args.min(*least),
            None => {
                made.insert(class.to_string(), args);
            }
        }
    }

    fn finish(mut self, text: &str) -> Flow {
        let mut made: HashMap<String, usize> = HashMap::new();
        let mut handed_on: HashSet<String> = HashSet::new();
        let mut own_class = false;
        for (name, scope, args) in std::mem::take(&mut self.news) {
            if let Some(n) = self.resolve(name, scope)
                && let Some(class) = self.classes.get(&n)
            {
                Self::made(&mut made, class, args);
            }
        }
        for (name, scope, to, at) in std::mem::take(&mut self.reads) {
            let handed = to.flags & DIRECT == 0 && (to.flags != 0 || to.node.is_some());
            let escapes = to.flags & (ESC | DIRECT) == ESC;
            let to = Use {
                flags: to.flags & !DIRECT | if escapes { HANDED } else { 0 },
                ..to
            };
            match self.resolve(name, scope) {
                Some(n) => {
                    if handed && let Some(class) = self.classes.get(&n) {
                        Self::made(&mut made, class, 0);
                        // A member read off it, or a pattern, hands it to nothing.
                        if escapes || to.node.is_some() {
                            if self.nodes[n]
                                .from
                                .iter()
                                .any(|f| self.nodes[*f].made == Some(Made::Class))
                            {
                                own_class = true;
                            } else {
                                handed_on.insert(class.to_string());
                            }
                        }
                    }
                    self.nodes[n].flags |= to.flags;
                    if let Some(t) = to.node {
                        self.edge(n, t);
                    }
                }
                None => match name {
                    "undefined" | "NaN" | "Infinity" => self.value(Made::Primitive, to),
                    _ if reflective_global(name).is_some() => {
                        self.make(Some(Made::Builtin(at, None)), to);
                    }
                    _ => self.value(Made::Other, to),
                },
            }
        }
        for (name, scope, value) in std::mem::take(&mut self.writes) {
            match self.resolve(name, scope) {
                Some(n) => self.edge(value, n),
                None => {
                    // A write of a host global patches it.
                    self.opaque |= self.hosts.contains(name);
                    self.nodes[value].flags |= ESC | HANDED;
                }
            }
        }
        self.opaque |= self
            .scopes
            .iter()
            .any(|s| s.names.keys().any(|name| self.hosts.contains(name)));
        if self.opaque {
            let read = !self.constructors.is_empty();
            // The arguments are not in place: a class expression may go anywhere.
            let (class, foreign) = (self.holding(Made::Class), self.foreign());
            let class: Vec<bool> = class.iter().zip(foreign).map(|(c, f)| *c || f).collect();
            let holds = |(name, scope, _): &(&str, usize, u32)| {
                self.resolve(name, *scope).is_some_and(|n| class[n])
            };
            return Flow {
                made,
                handed: handed_on,
                hands_class: own_class || self.class_expression(),
                class_calls: self.called.iter().map(|c| (c.2, holds(c))).collect(),
                made_any: if read { Some(0) } else { self.made_any },
                ..self.opaque_flow(text)
            };
        }
        // J105-G1CXd: `Object.create(p)`, or `create(p)` with `create` only ever `Object.create`, makes
        // an object here; one whose prototype is only ever a literal is a `_JsObj` as it is.
        let literal = |w: &Self, p: usize| {
            let held = w.holds(p);
            !held.is_empty() && held.iter().all(|m| matches!(m, Made::Object(_)))
        };
        let mut calls = std::mem::take(&mut self.creates);
        for (name, scope, call) in std::mem::take(&mut self.single) {
            if let Some(n) = self.resolve(name, scope)
                && self.holds(n) == [Made::Create]
            {
                calls.push(call);
            }
        }
        calls.retain(|(_, proto, _)| !literal(&self, *proto));
        let mut creates = Vec::new();
        for (answer, _, at) in calls {
            self.nodes[answer].made = Some(Made::Object(at));
            creates.push(at);
        }
        // D3: an argument of a function of the module goes to its parameter.
        let mut passed = Vec::new();
        for (name, scope, args) in std::mem::take(&mut self.calls) {
            if self
                .resolve(name, scope)
                .is_some_and(|n| self.imports.contains(&n))
            {
                passed.extend(args.iter().enumerate().map(|(i, arg)| (name, i, *arg)));
            }
            let held = self.resolve(name, scope).map(|n| self.holds(n));
            let known = |m: &Made| match m {
                Made::Function(f) => !self.functions[*f].arguments,
                m => *m == Made::Apply,
            };
            let callees = match held {
                Some(held) if !held.is_empty() && held.iter().all(known) => held,
                _ => vec![Made::Other],
            };
            for callee in callees {
                for (i, &arg) in args.iter().enumerate() {
                    match callee {
                        Made::Function(f) => match self.functions[f].params.get(i) {
                            Some(&param) => self.edge(arg, param),
                            None if !self.functions[f].rest => {}
                            None => self.nodes[arg].flags |= ESC | HANDED,
                        },
                        Made::Apply if i == 2 => self.nodes[arg].flags |= ITER,
                        _ => self.nodes[arg].flags |= ESC | HANDED,
                    }
                }
            }
        }
        // J105-G1CXe: with the arguments in place, a parameter may hold a class.
        let class = self.holding(Made::Class);
        let other = self.holding(Made::Other);
        let foreign = self.foreign();
        let class_calls = std::mem::take(&mut self.called)
            .into_iter()
            .filter_map(|(name, scope, at)| {
                let n = self.resolve(name, scope)?;
                // An import that is a class is refused; a class of a function is called here.
                let value = !self.imports.contains(&n) && (class[n] || other[n]);
                value.then_some((at, class[n] || foreign[n]))
            })
            .collect();
        let mut writes = HashMap::new();
        let mut open_writes = false;
        let mut index_writes = false;
        for w in std::mem::take(&mut self.keyed) {
            let key = self.holds(w.key);
            let string = key.iter().all(|m| *m == Made::Primitive);
            if !string {
                self.nodes[w.object].flags |= SYM;
                let index = |m: &Made| matches!(m, Made::Primitive | Made::Length);
                if w.untyped && !key.iter().all(index) {
                    self.nodes[w.object].flags |= INDEX;
                    index_writes |= self.holds(w.object).contains(&Made::Other);
                }
            }
            if w.hook {
                self.nodes[w.object].flags |= HOOK;
            }
            let Some(span) = w.span else { continue };
            let mut literals = Vec::new();
            if !string {
                let held = self.holds(w.object);
                if held.iter().any(|m| {
                    matches!(
                        m,
                        Made::Other
                            | Made::Length
                            | Made::Builtin(..)
                            | Made::Function(_)
                            | Made::Create
                            | Made::Class
                            | Made::Apply
                    )
                }) {
                    open_writes |= w.assigned;
                    continue;
                }
                literals.extend(held.iter().filter_map(|m| match m {
                    Made::Object(at) => Some(*at),
                    _ => None,
                }));
            }
            open_writes |= w.assigned && !literals.is_empty();
            writes.insert(span, literals);
        }
        // Each node has the flags of every node its value reaches.
        let mut work: Vec<usize> = (0..self.nodes.len())
            .filter(|n| self.nodes[*n].flags != 0)
            .collect();
        while let Some(n) = work.pop() {
            let flags = self.nodes[n].flags;
            let from = std::mem::take(&mut self.nodes[n].from);
            for &f in &from {
                if self.nodes[f].flags | flags != self.nodes[f].flags {
                    self.nodes[f].flags |= flags;
                    work.push(f);
                }
            }
            self.nodes[n].from = from;
        }
        // An object's `.constructor` is a class only where the unit or a caller has one.
        let hands_class = self.nodes.iter().enumerate().any(|(i, n)| {
            n.made == Some(Made::Class) && n.flags & HANDED != 0 && !self.constructors.contains(&i)
        });
        // A `.constructor` only compared, tested or read for its name constructs nothing.
        let made_by = |n: &usize| self.nodes[*n].flags & !(COERCE | HOOK) != 0;
        if self.constructors.iter().any(made_by) {
            self.made_any = Some(0);
        }
        let mut flow = Flow {
            writes,
            open_writes,
            creates,
            made,
            handed: handed_on,
            hands_class,
            class_calls,
            made_any: self.made_any,
            index_writes,
            lists: self.lists_indexed(),
            ..Flow::default()
        };
        self.out_of_sight(passed, &mut flow);
        for node in &self.nodes {
            let flags = node.flags;
            match node.made {
                Some(Made::Object(at))
                    if self.tables.contains(&at) && flags & (ESC | ITER | THIS | SYM) != 0 =>
                {
                    flow.tables.push(at);
                }
                Some(Made::Object(at))
                    if flags & (ESC | ITER | THIS) == 0
                        && flags & (COERCE | HOOK) != COERCE | HOOK =>
                {
                    flow.dicts.push((at, flags & (SYM | PROTO)));
                }
                Some(Made::List(at)) if flags & INDEX != 0 => flow.lists.push(at),
                Some(Made::List(at)) if flags & (ESC | LEAK) != 0 => flow.leaving_lists.push(at),
                Some(Made::Builtin(at, name)) => {
                    let idle = flags & (ESC | ITER | SYM | PROTO | READ) == 0;
                    match name {
                        None if idle => {
                            flow.idle.insert(at);
                        }
                        Some(name) if !idle => flow.members.push(member_site(text, at, name)),
                        _ => {}
                    }
                }
                _ => {}
            }
        }
        flow
    }

    /// Nothing is known: no site stays a dict, no write is followed, every value goes somewhere.
    fn opaque_flow(&self, text: &str) -> Flow {
        Flow {
            creates: self.creates.iter().map(|(_, _, at)| *at).collect(),
            tables: self.tables.iter().copied().collect(),
            leaving_lists: self
                .nodes
                .iter()
                .filter_map(|n| match n.made {
                    Some(Made::List(at)) => Some(at),
                    _ => None,
                })
                .collect(),
            index_writes: self.keyed.iter().any(|w| w.untyped),
            lists: self.lists_indexed(),
            members: self
                .nodes
                .iter()
                .filter_map(|n| match n.made {
                    Some(Made::Builtin(at, Some(name))) => Some(member_site(text, at, name)),
                    _ => None,
                })
                .collect(),
            ..Flow::default()
        }
    }
}

fn member_site(text: &str, at: u32, name: &'static str) -> Site {
    let (line, col) = crate::line_col(text, at);
    Site {
        recv: Recv::Value(name),
        span: Span::new(at, at),
        at: format!("{line}:{col}"),
    }
}
