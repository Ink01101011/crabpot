//! J105-RF1 (docs/compiler/object-model.md 2.3): which allocation sites of plain objects of a compile
//! unit are emitted as the runtime's `_JsObj` (rule P).
//!
//! The lowering notes, while it lowers a module, every reflective write with a non-default effect
//! (`Object.defineProperty` with a descriptor that is not compile-time default,
//! `Object.defineProperties`, `Object.seal` / `preventExtensions`, `Object.setPrototypeOf`, their
//! `Reflect` forms and a write with a symbol key) and what its receiver is (`Site`); and, for every
//! local name, whether each binding of it is an object literal (`Binds`). `plan` turns the notes of
//! every module into the unit's `Plan`, which the next lowering pass reads in `Lowerer::object`:
//!
//! - P.1, the literal's own syntax: a computed key written as a symbol (`[Symbol.iterator]`,
//!   `[Symbol('s')]`, a local bound to `Symbol(...)`) promotes it. A computed key the lowering cannot
//!   see is a symbol stays a `dict` key through `_js_property_key`, which stops loudly on a symbol
//!   (rule R), so no answer differs; RF1 keeps the other literals as they are so that the output of a
//!   unit without reflection does not change by one byte.
//! - P.2, followed: the receiver is a literal, or a local name whose every binding in its module is
//!   an object literal (a `const` / `let` / `var` initializer or a plain assignment): those literals.
//! - P.3, the unit fallback until TF2: any other receiver (a parameter, a property read, a call
//!   result, a name bound otherwise) may be any object that got there, so it promotes every
//!   allocation site of the unit that can reach such a write (`Plan::promote_all`).
//!   `Plan::causes` lists the receivers, printed as a note by `lib.rs` when
//!   `CRABPOT_EXPLAIN_REFLECT` is set.
//!   - J105-G1CXa: a site proven never to get there stays a `dict` (`Plan::dicts`), per literal: its
//!     every use is one that writes no descriptor, symbol key or prototype
//!     (`lower/reflect_flow.rs`, forms D1-D4). What is not proven is promoted, so a wrong guess
//!     costs speed, never an answer.
//!   - J105-G1C: the host `Object` or `Reflect` read as a value is such a site
//!     (`lower/reflect_values.rs`): a reflective builtin reached through it is a write the lowering
//!     never sees. J105-G1CXa: so is one read off another object (`root.Object`); neither is one
//!     when the value is only compared, tested or read for a member that writes nothing
//!     (`Flow::is_idle`).
//! - J105-G1C (row 5): in a unit one of whose modules names `Symbol`, a computed-key write
//!   `o[k] = v` whose key is not proven a string or a number may be a symbol-keyed write, so it is
//!   a P.2 / P.3 site as `o[sym] = v` is (`Binds::keyed`); in a unit that names no `Symbol` it
//!   notes nothing (no key can be a symbol the unit made), but J105-G1CXa: it promotes the unit's
//!   `Object.create(null)` tables that leave their function (`Flow::tables`), whose keys a caller in
//!   another unit may give (events' `_events`). It is no site at all where the key is only
//!   ever a primitive that is no symbol, or the receiver only ever an array; where the receiver is
//!   only ever literals, it is a P.2 site of those (`Flow::symbol_write`).
//!
//! An allocation site is an object literal, `Object.create(null)` and (J105-G1CXa) `new Object()`
//! and `Object.fromEntries(...)`; J105-G1CXd: and `Object.create(p)`, whose answer is a plain object
//! when `p` is `Object.prototype`, also called through a name only ever bound to it (lodash-es
//! `objectCreate(proto)`). A promoted one is written `Object.create(p, {})`, the same meaning, which
//! the runtime always answers with a `_JsObj` (or the class's instance). A `JSON.parse` result is one only
//! where rule P.2 follows it to a reflective write (J105-EV3, `Plan::parsed`): the outermost object is promoted,
//! what it holds stays a dict (rule R's loud stop), and the unit fallback never reaches one.
//!
//! A receiver that is `this` in a class body, a compiled class instance or a function needs no
//! promotion (an instance gets its side record at run time; a function's own properties are
//! J105-PM1's).

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

use oxc_span::Span;

use crate::lower::reflect_flow::Flow;

/// What a reflective write's receiver is, as the lowering sees it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Recv {
    /// Nothing to promote: `this` in a class, `new C(...)`, a function or class name.
    Instance,
    /// An object literal, at this span start.
    Literal(u32),
    /// A local name: followed through `Binds`.
    Name(String),
    /// Not followed (rule P.3): the source text, for the note.
    Unfollowed(String),
    /// J105-G1C: the host `Object` / `Reflect` (this name) read as a value: any object, unless the
    /// value goes nowhere (`Flow::is_idle`).
    Value(&'static str),
}

impl Recv {
    fn text(&self) -> String {
        match self {
            Recv::Name(text) | Recv::Unfollowed(text) => text.clone(),
            Recv::Value(name) => format!("{name} read as a value"),
            Recv::Instance | Recv::Literal(_) => String::new(),
        }
    }
}

/// One reflective write with a non-default effect.
#[derive(Clone, Debug)]
pub struct Site {
    pub recv: Recv,
    /// The call, write or read.
    pub span: Span,
    /// `line:col` of it, for the note.
    pub at: String,
}

/// Per local name, how the module binds it.
#[derive(Clone, Debug, Default)]
pub struct Binds {
    /// The object literals bound to the name, by span start.
    pub literals: HashMap<String, BTreeSet<u32>>,
    /// J105-EV3: the `JSON.parse(...)` calls of the module, by span start.
    pub parsed: HashSet<u32>,
    /// The names bound to anything else somewhere (a parameter, a call result, ...).
    pub other: HashSet<String>,
    /// The names bound to a symbol (`Symbol(...)`, `Symbol.for(...)`, `Symbol.<name>`).
    pub symbols: HashSet<String>,
    /// J105-TF2X row 4: the names bound to a value that is never an object literal of the unit: a
    /// function, an arrow, a class or a `new` result (the one exception, a constructor answering an
    /// object of its own, is a `dict` rule R stops on loudly, never a wrong answer).
    pub fresh: HashSet<String>,
    /// J105-G1C (row 1): the span starts of the host `Object` / `Reflect` names read as an operand
    /// of `==` / `===` / `!=` / `!==` (`global.Object === Object`) or of `typeof`: such a read hands the value to
    /// nothing, so it is no reflective builtin reached through a value (`lower/reflect_values.rs`).
    pub compared: HashSet<u32>,
    /// J105-G1C (row 5): whether the module names `Symbol` (it may make a symbol) ...
    pub makes_symbols: bool,
    /// ... and its computed-key writes `o[k] = v` whose key is not proven a string or a number
    /// (it may be a symbol): rule P.2 / P.3 sites only in a unit that makes symbols.
    pub keyed: Vec<Site>,
    /// J105-G1F: the same for `o[k]++` and a destructuring target `[o[k]] = [v]`: a site only where
    /// the receiver is followed (P.2). Elsewhere (semver's `this.prerelease[i]++`) a symbol key stays
    /// rule R's loud stop, and the unit's literals stay as they are.
    pub updates: Vec<Site>,
}

impl Binds {
    pub fn literal(&mut self, name: &str, at: u32) {
        self.literals
            .entry(name.to_string())
            .or_default()
            .insert(at);
    }
    pub fn other(&mut self, name: &str) {
        self.other.insert(name.to_string());
    }
    pub fn fresh(&mut self, name: &str) {
        self.fresh.insert(name.to_string());
    }
}

/// The unit's promotion plan, read by `Lowerer::object`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Plan {
    /// Rule P.3: every allocation site of the unit is a `_JsObj`, except `dicts`.
    pub promote_all: bool,
    /// Rule P.2: the literals followed to a reflective write, as (module path, span start).
    pub literals: BTreeSet<(String, u32)>,
    /// J105-G1CXa: under `promote_all`, the sites proven never to reach a reflective write
    /// (`Flow::dicts`), as (module path, span start).
    pub dicts: BTreeSet<(String, u32)>,
    /// J105-G1CXd: the promoted `Object.create(p)` calls (`Flow::creates`), as (module path, span
    /// start).
    pub creates: BTreeSet<(String, u32)>,
    /// J105-G1CXe: the `[]` literals a computed-key write whose key is not proven can reach, as (module
    /// path, span start): each starts as an array that can hold holes.
    pub lists: BTreeSet<(String, u32)>,
    /// J105-EV3: the `JSON.parse(...)` calls a followed name takes to a reflective write, as (module path,
    /// span start).
    pub parsed: BTreeSet<(String, u32)>,
    /// The sites that set `promote_all`, as `path:line:col: text`.
    pub causes: Vec<String>,
}

impl Plan {
    /// Whether the literal at `at` of module `path` is promoted.
    pub fn promotes(&self, path: &str, at: u32) -> bool {
        let site = (path.to_string(), at);
        if self.promote_all {
            !self.dicts.contains(&site)
        } else {
            self.literals.contains(&site)
        }
    }

    /// Whether the `[]` at `at` of module `path` may be written past its end.
    pub fn holey(&self, path: &str, at: u32) -> bool {
        !self.lists.is_empty() && self.lists.contains(&(path.to_string(), at))
    }

    /// Whether the two plans lower the unit alike (J105-RF2: under `promote_all`, whatever else
    /// they list).
    pub fn lowers_as(&self, other: &Plan) -> bool {
        self.promote_all == other.promote_all
            && self.literals == other.literals
            && self.dicts == other.dicts
            && self.creates == other.creates
            && self.lists == other.lists
            && self.parsed == other.parsed
    }
}

/// J105-G1A (row 3): the "span" standing for a CommonJS module's fresh `module.exports` object
/// (the dynamic form, `cjs.rs`), which no source literal spells.
pub const EXPORTS_OBJECT: u32 = u32::MAX;

/// The unit's plan from each module's notes (path, sites, binds) and the value flow of every module
/// of the unit, by path.
pub fn plan<'a>(
    modules: impl IntoIterator<Item = (&'a str, &'a [Site], &'a Binds)>,
    flows: &BTreeMap<&str, Flow>,
) -> Plan {
    let mut out = Plan::default();
    let modules: Vec<_> = modules.into_iter().collect();
    // J105-G1C (row 5): a write whose key may be a symbol is a symbol-keyed write in a unit that
    // makes symbols (events' `events[type] = listener` with `type` a `Symbol(...)` of its caller).
    let symbols = modules.iter().any(|(_, _, binds)| binds.makes_symbols)
        || flows.values().any(|f| f.makes_symbols);
    // J105-G1CXa (V3): `root.Object` that goes somewhere, in any module.
    for (path, flow) in flows {
        for site in &flow.members {
            out.promote_all = true;
            out.causes
                .push(format!("{path}:{}: {}", site.at, site.recv.text()));
        }
    }
    for (path, sites, binds) in modules {
        let flow = flows.get(path);
        // J105-G1CXa: in a unit that makes no symbol, a key given by a caller may still be one of the
        // caller's unit (events' `emitter.on(sym, f)`): the tables made to hold such keys take it.
        let open = |site: &Site| {
            flow.and_then(|f| f.symbol_write(site.span))
                .is_none_or(|l| !l.is_empty())
        };
        if !symbols && binds.keyed.iter().any(open) {
            for (path, flow) in flows {
                let tables = flow.tables.iter().map(|at| (path.to_string(), *at));
                out.literals.extend(tables);
            }
        }
        // J105-G1CXa (K1-K4): a keyed write whose key is never a symbol, or whose receiver is only
        // ever an array, is no site; one whose receiver is only ever literals is theirs (P.2).
        let mut keyed = Vec::new();
        for site in binds.keyed.iter().filter(|_| symbols) {
            match flow.and_then(|f| f.symbol_write(site.span)) {
                Some(literals) => {
                    let followed = literals.iter().map(|at| (path.to_string(), *at));
                    out.literals.extend(followed);
                }
                None => keyed.push(site),
            }
        }
        for site in binds.updates.iter().filter(|_| symbols) {
            let literals = flow.and_then(|f| f.symbol_write(site.span));
            let followed = literals.into_iter().flatten();
            out.literals
                .extend(followed.map(|at| (path.to_string(), *at)));
        }
        for site in sites.iter().chain(keyed) {
            let followed = match &site.recv {
                Recv::Literal(at) => BTreeSet::from([*at]),
                Recv::Name(name) => binds.literals.get(name).cloned().unwrap_or_default(),
                _ => BTreeSet::new(),
            };
            let parsed = followed.iter().filter(|at| binds.parsed.contains(at));
            out.parsed.extend(parsed.map(|at| (path.to_string(), *at)));
            match &site.recv {
                Recv::Instance => {}
                Recv::Literal(at) => {
                    out.literals.insert((path.to_string(), *at));
                }
                // J105-G1A (row 3): a CommonJS module's `exports` / `module.exports` start as
                // one fresh object the lowering makes (`EXPORTS_OBJECT`), followed as a literal.
                Recv::Name(name) if name == "exports" || name == "module$exports" => {
                    out.literals.insert((path.to_string(), EXPORTS_OBJECT));
                    match binds.literals.get(name) {
                        Some(spans) if !binds.other.contains(name) => {
                            for at in spans {
                                out.literals.insert((path.to_string(), *at));
                            }
                        }
                        None if !binds.other.contains(name) => {}
                        _ => {
                            out.promote_all = true;
                            out.causes.push(format!("{path}:{}: {name}", site.at));
                        }
                    }
                }
                Recv::Name(name) => match binds.literals.get(name) {
                    Some(spans) if !binds.other.contains(name) => {
                        for at in spans {
                            out.literals.insert((path.to_string(), *at));
                        }
                    }
                    // J105-TF2X row 4: bound only to functions, classes and `new` results.
                    None if !binds.other.contains(name) && binds.fresh.contains(name) => {}
                    _ => {
                        out.promote_all = true;
                        out.causes.push(format!("{path}:{}: {name}", site.at));
                    }
                },
                // J105-G1CXa (V1): the value is only compared, tested or read for a reading member.
                Recv::Value(_) if flow.is_some_and(|f| f.is_idle(site.span.start)) => {}
                recv => {
                    out.promote_all = true;
                    out.causes
                        .push(format!("{path}:{}: {}", site.at, recv.text()));
                }
            }
        }
    }
    if out.promote_all {
        out.literals.clear();
        // J105-G1CXa: the sites no unfollowed write can reach stay dicts, per literal.
        let prototypes = flows.values().any(|f| f.reads_prototypes);
        for (path, flow) in flows {
            let dicts = flow.dicts(symbols, prototypes);
            out.dicts.extend(dicts.map(|at| (path.to_string(), at)));
        }
    }
    // J105-G1CXe: the syntax alone decides, so every pass has the same ones.
    let index_writes = flows.values().any(|f| f.index_writes);
    for (path, flow) in flows {
        let leaving = flow.leaving_lists.iter().filter(|_| index_writes);
        let lists = flow.lists.iter().chain(leaving);
        out.lists.extend(lists.map(|at| (path.to_string(), *at)));
        for &at in &flow.creates {
            if out.promotes(path, at) {
                out.creates.insert((path.to_string(), at));
            }
        }
    }
    out
}

/// J105-G1CXd: the plan the syntax alone expects (`flows`), before anything is lowered: what `plan`
/// answers when the lowering notes no reflective write and a computed-key write wherever the syntax
/// leaves the key open. The pre-pass lowers under it (`lib.rs`), so that its lowerings are the first
/// pass's when the notes agree (events, whose `_events` tables take a key of the caller).
pub fn expected(flows: &BTreeMap<&str, Flow>) -> Plan {
    let mut out = plan([], flows);
    if !out.promote_all
        && flows.values().any(|f| f.open_writes)
        && !flows.values().any(|f| f.makes_symbols)
    {
        for (path, flow) in flows {
            let tables = flow.tables.iter().map(|at| (path.to_string(), *at));
            out.literals.extend(tables);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn none() -> BTreeMap<&'static str, Flow> {
        BTreeMap::new()
    }

    #[test]
    fn a_name_bound_only_to_literals_promotes_those() {
        let mut binds = Binds::default();
        binds.literal("o", 10);
        binds.literal("o", 40);
        let sites = [Site {
            recv: Recv::Name("o".into()),
            span: Span::new(0, 0),
            at: "1:1".into(),
        }];
        let p = plan([("m.ts", &sites[..], &binds)], &none());
        assert!(!p.promote_all);
        assert!(p.promotes("m.ts", 10) && p.promotes("m.ts", 40) && !p.promotes("m.ts", 11));
    }

    #[test]
    fn a_name_bound_otherwise_is_the_unit_fallback() {
        let mut binds = Binds::default();
        binds.literal("o", 10);
        binds.other("o");
        let sites = [Site {
            recv: Recv::Name("o".into()),
            span: Span::new(0, 0),
            at: "2:3".into(),
        }];
        let p = plan([("m.ts", &sites[..], &binds)], &none());
        assert!(p.promote_all && p.promotes("other.ts", 99));
        assert_eq!(p.causes, vec!["m.ts:2:3: o".to_string()]);
    }

    #[test]
    fn a_name_bound_only_to_fresh_values_promotes_nothing() {
        let mut binds = Binds::default();
        binds.fresh("g");
        binds.fresh("h");
        binds.literal("h", 7);
        binds.fresh("k");
        binds.other("k");
        let site = |n: &str| Site {
            recv: Recv::Name(n.into()),
            span: Span::new(0, 0),
            at: "1:1".into(),
        };
        assert_eq!(
            plan([("m.ts", &[site("g")][..], &binds)], &none()),
            Plan::default()
        );
        let h = plan([("m.ts", &[site("h")][..], &binds)], &none());
        assert!(!h.promote_all && h.promotes("m.ts", 7));
        assert!(plan([("m.ts", &[site("k")][..], &binds)], &none()).promote_all);
        // A name the module never binds (an import, a global) is not followed.
        assert!(plan([("m.ts", &[site("z")][..], &binds)], &none()).promote_all);
    }

    #[test]
    fn a_maybe_symbol_key_counts_only_where_symbols_are_made() {
        let mut binds = Binds::default();
        binds.literal("o", 4);
        binds.keyed.push(Site {
            recv: Recv::Name("o".into()),
            span: Span::new(0, 0),
            at: "3:1".into(),
        });
        binds.keyed.push(Site {
            recv: Recv::Unfollowed("p".into()),
            span: Span::new(0, 0),
            at: "5:1".into(),
        });
        assert_eq!(plan([("m.ts", &[][..], &binds)], &none()), Plan::default());
        let maker = Binds {
            makes_symbols: true,
            ..Binds::default()
        };
        let p = plan(
            [("m.ts", &[][..], &binds), ("s.ts", &[][..], &maker)],
            &none(),
        );
        assert!(p.promote_all);
        assert_eq!(p.causes, vec!["m.ts:5:1: p".to_string()]);
        binds.keyed.pop();
        let p = plan(
            [("m.ts", &[][..], &binds), ("s.ts", &[][..], &maker)],
            &none(),
        );
        assert!(!p.promote_all && p.promotes("m.ts", 4));
    }

    #[test]
    fn an_instance_promotes_nothing() {
        let binds = Binds::default();
        let sites = [Site {
            recv: Recv::Instance,
            span: Span::new(0, 0),
            at: "1:1".into(),
        }];
        assert_eq!(
            plan([("m.ts", &sites[..], &binds)], &none()),
            Plan::default()
        );
    }
}
