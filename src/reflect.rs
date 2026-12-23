//! J105-RF1 (docs/compiler/object-model.md 2.3): which object-literal allocation sites of a compile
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
//!   result, a name bound otherwise) promotes every object literal of the unit; `Plan::causes` lists
//!   the sites, printed as a note by `lib.rs` when `CRABPOT_EXPLAIN_REFLECT` is set. J105-G1C: the
//!   host `Object` or `Reflect` read as a value that goes somewhere (not only compared or `typeof`)
//!   is such a site (`lower/reflect_values.rs`): a reflective builtin reached through it is a write
//!   the lowering never sees.
//! - J105-G1C (row 5): in a unit one of whose modules names `Symbol`, a computed-key write
//!   `o[k] = v` whose key is not proven a string or a number may be a symbol-keyed write, so it is
//!   a P.2 / P.3 site as `o[sym] = v` is (`Binds::keyed`); in a unit that names no `Symbol` it
//!   notes nothing (no key can be a symbol the unit made).
//!
//! A receiver that is `this` in a class body, a compiled class instance or a function needs no
//! promotion (an instance gets its side record at run time; a function's own properties are
//! J105-PM1's).

use std::collections::{BTreeSet, HashMap, HashSet};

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
}

/// One reflective write with a non-default effect.
#[derive(Clone, Debug)]
pub struct Site {
    pub recv: Recv,
    /// `line:col` of the call, for the note.
    pub at: String,
}

/// Per local name, how the module binds it.
#[derive(Clone, Debug, Default)]
pub struct Binds {
    /// The object literals bound to the name, by span start.
    pub literals: HashMap<String, BTreeSet<u32>>,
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
    /// Rule P.3: every object literal of the unit is a `_JsObj`.
    pub promote_all: bool,
    /// Rule P.2: the literals followed to a reflective write, as (module path, span start).
    pub literals: BTreeSet<(String, u32)>,
    /// The sites that set `promote_all`, as `path:line:col: text`.
    pub causes: Vec<String>,
}

impl Plan {
    /// Whether the literal at `at` of module `path` is promoted.
    pub fn promotes(&self, path: &str, at: u32) -> bool {
        self.promote_all || self.literals.contains(&(path.to_string(), at))
    }
}

/// J105-G1A (row 3): the "span" standing for a CommonJS module's fresh `module.exports` object
/// (the dynamic form, `cjs.rs`), which no source literal spells.
pub const EXPORTS_OBJECT: u32 = u32::MAX;

/// The unit's plan from each module's notes (path, sites, binds).
pub fn plan<'a>(modules: impl IntoIterator<Item = (&'a str, &'a [Site], &'a Binds)>) -> Plan {
    let mut out = Plan::default();
    let modules: Vec<_> = modules.into_iter().collect();
    // J105-G1C (row 5): a write whose key may be a symbol is a symbol-keyed write in a unit that
    // makes symbols (events' `events[type] = listener` with `type` a `Symbol(...)` of its caller).
    let symbols = modules.iter().any(|(_, _, binds)| binds.makes_symbols);
    for (path, sites, binds) in modules {
        let keyed = if symbols { &binds.keyed[..] } else { &[] };
        for site in sites.iter().chain(keyed) {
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
                Recv::Unfollowed(text) => {
                    out.promote_all = true;
                    out.causes.push(format!("{path}:{}: {text}", site.at));
                }
            }
        }
    }
    if out.promote_all {
        out.literals.clear();
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_bound_only_to_literals_promotes_those() {
        let mut binds = Binds::default();
        binds.literal("o", 10);
        binds.literal("o", 40);
        let sites = [Site {
            recv: Recv::Name("o".into()),
            at: "1:1".into(),
        }];
        let p = plan([("m.ts", &sites[..], &binds)]);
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
            at: "2:3".into(),
        }];
        let p = plan([("m.ts", &sites[..], &binds)]);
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
            at: "1:1".into(),
        };
        assert_eq!(plan([("m.ts", &[site("g")][..], &binds)]), Plan::default());
        let h = plan([("m.ts", &[site("h")][..], &binds)]);
        assert!(!h.promote_all && h.promotes("m.ts", 7));
        assert!(plan([("m.ts", &[site("k")][..], &binds)]).promote_all);
        // A name the module never binds (an import, a global) is not followed.
        assert!(plan([("m.ts", &[site("z")][..], &binds)]).promote_all);
    }

    #[test]
    fn a_maybe_symbol_key_counts_only_where_symbols_are_made() {
        let mut binds = Binds::default();
        binds.literal("o", 4);
        binds.keyed.push(Site {
            recv: Recv::Name("o".into()),
            at: "3:1".into(),
        });
        binds.keyed.push(Site {
            recv: Recv::Unfollowed("p".into()),
            at: "5:1".into(),
        });
        assert_eq!(plan([("m.ts", &[][..], &binds)]), Plan::default());
        let maker = Binds {
            makes_symbols: true,
            ..Binds::default()
        };
        let p = plan([("m.ts", &[][..], &binds), ("s.ts", &[][..], &maker)]);
        assert!(p.promote_all);
        assert_eq!(p.causes, vec!["m.ts:5:1: p".to_string()]);
        binds.keyed.pop();
        let p = plan([("m.ts", &[][..], &binds), ("s.ts", &[][..], &maker)]);
        assert!(!p.promote_all && p.promotes("m.ts", 4));
    }

    #[test]
    fn an_instance_promotes_nothing() {
        let binds = Binds::default();
        let sites = [Site {
            recv: Recv::Instance,
            at: "1:1".into(),
        }];
        assert_eq!(plan([("m.ts", &sites[..], &binds)]), Plan::default());
    }
}
