//! A static and an instance method of one name (J105-OC3). A Python class has one dictionary for both, so a
//! static method some class of its chain has an instance member of the name for is kept apart: its `def` is
//! `_js_sm_<name>`, and `_js_s_<name>`, where the class's static fields live, answers it (`_js_static_accessor`,
//! not enumerable, as a method is not). Any other static method stays under its own name.
use std::collections::{BTreeMap, BTreeSet};

use super::{Lowerer, ModuleCtx, py_str};
use crate::types::ClassInfo;

/// What `C.name(...)` calls, `C` a compiled class named there.
pub(super) enum StaticCallee {
    /// The attribute of the class its static method is.
    Method(String),
    /// No class of the chain, all of them known, has a static method of the name: the property's value.
    Value,
    /// The chain ends in a class the compiler does not know.
    Unknown,
}

/// A constructor of the language's own errors: no static method a class's instance member could hide.
fn is_error(base: &str) -> bool {
    matches!(
        base,
        "Error"
            | "TypeError"
            | "RangeError"
            | "SyntaxError"
            | "ReferenceError"
            | "EvalError"
            | "URIError"
    )
}

fn instance_names(info: &ClassInfo) -> impl Iterator<Item = &String> {
    info.declared.iter().chain(&info.assigned)
}

impl ModuleCtx {
    /// The base of compiled class `key`, resolved in its module.
    pub(crate) fn base_key(&self, key: &str) -> Option<String> {
        let info = self.class_infos.get(key)?;
        let base = info.base.as_deref().filter(|b| !b.is_empty())?;
        let (module, _) = key.rsplit_once('#')?;
        self.modules
            .get(module)
            .and_then(|m| m.class_keys.get(base).cloned())
            .or_else(|| {
                let local = format!("{module}#{base}");
                self.class_infos.contains_key(&local).then_some(local)
            })
    }

    /// J105-PF1: the static method `name` of the class `key` reads no `this`, nor does any method it hands its own
    /// on to (`super.m(...)`): which class it is called on cannot be seen.
    pub(crate) fn static_this_free(&self, key: &str, name: &str) -> bool {
        let supers = (self.class_infos.get(key))
            .filter(|info| info.statics.get(name) == Some(&true))
            .and_then(|info| info.static_free.get(name));
        supers.is_some_and(|supers| {
            supers.iter().all(|m| {
                let at = self.chain(key).into_iter().skip(1).find(|k| {
                    (self.class_infos.get(k)).is_some_and(|info| info.statics.contains_key(m))
                });
                at.is_some_and(|k| self.static_this_free(&k, m))
            })
        })
    }

    /// The classes on the prototype chain of `key`, itself first.
    pub(crate) fn chain(&self, key: &str) -> Vec<String> {
        let mut chain = vec![key.to_string()];
        while chain.len() < 64
            && let Some(base) = self.base_key(chain.last().unwrap())
        {
            if chain.contains(&base) {
                break;
            }
            chain.push(base);
        }
        chain
    }

    /// Whether the chain ends in a base that is no compiled class and not `Error`.
    fn open_chain(&self, chain: &[String]) -> bool {
        chain
            .last()
            .and_then(|k| self.class_infos.get(k))
            .is_none_or(|info| info.base.as_deref().is_some_and(|b| !is_error(b)))
    }

    /// Fills `apart_statics` from `class_infos`.
    pub(crate) fn note_apart_statics(&mut self) {
        let mut apart: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
        if self
            .class_infos
            .values()
            .any(|i| i.statics.values().any(|m| *m))
        {
            let chains: Vec<Vec<String>> = self.class_infos.keys().map(|k| self.chain(k)).collect();
            // A base the compiler does not know may be any class.
            let mut anywhere: BTreeSet<&String> = BTreeSet::new();
            let mut open: BTreeSet<&String> = BTreeSet::new();
            for chain in &chains {
                let names = || chain.iter().filter_map(|k| self.class_infos.get(k));
                anywhere.extend(names().flat_map(instance_names));
                if self.open_chain(chain) {
                    open.extend(names().flat_map(instance_names));
                }
            }
            for chain in &chains {
                let is_open = self.open_chain(chain);
                let members: BTreeSet<&String> = chain
                    .iter()
                    .filter_map(|k| self.class_infos.get(k))
                    .flat_map(instance_names)
                    .collect();
                for key in chain {
                    let Some(info) = self.class_infos.get(key) else {
                        continue;
                    };
                    for (name, _) in info.statics.iter().filter(|(_, method)| **method) {
                        if members.contains(name)
                            || open.contains(name)
                            || is_open && anywhere.contains(name)
                        {
                            apart.entry(key.clone()).or_default().insert(name.clone());
                        }
                    }
                }
            }
        }
        self.instance_names = self
            .class_infos
            .values()
            .flat_map(instance_names)
            .cloned()
            .collect();
        self.apart_statics = apart;
    }
}

impl Lowerer<'_> {
    /// The static methods `names` of the class being lowered that are kept apart. `own`: the names its instances
    /// have; `derived`: it extends a class. Any function-local class may be extended by another of the module.
    pub(super) fn apart_methods(
        &self,
        class: &str,
        names: &BTreeSet<String>,
        own: &BTreeSet<String>,
        derived: bool,
    ) -> BTreeSet<String> {
        let local = self.local_class.is_some();
        let noted = self
            .ctx
            .apart_statics
            .get(&format!("{}#{class}", self.ctx.path))
            .filter(|_| !local);
        names
            .iter()
            .filter(|n| {
                own.contains(*n)
                    || noted.is_some_and(|a| a.contains(*n))
                    || local && self.assume.local_methods.contains(*n)
                    || local && derived && self.ctx.instance_names.contains(*n)
            })
            .cloned()
            .collect()
    }

    /// An instance member of the function-local class being lowered, which extends the class named `base`, may hide
    /// a static method that is not kept apart: the classes of the compile were read without it.
    pub(super) fn hides_static(&self, base: &str, own: &BTreeSet<String>) -> bool {
        let key = (!self.is_scoped(base))
            .then(|| self.static_key(base))
            .filter(|k| self.ctx.class_infos.contains_key(k));
        own.iter().any(|name| match &key {
            Some(key) => {
                matches!(self.static_callee_of(key, name), StaticCallee::Method(def) if def == *name)
            }
            None => {
                self.local_statics.values().any(|s| s.contains(name))
                    || self.ctx.class_infos.iter().any(|(k, info)| {
                        info.statics.get(name) == Some(&true) && !self.is_apart(k, name)
                    })
            }
        })
    }

    /// The key of the compiled class named `class` in this module.
    fn static_key(&self, class: &str) -> String {
        self.ctx
            .modules
            .get(&self.ctx.path)
            .and_then(|m| m.class_keys.get(class).cloned())
            .unwrap_or_else(|| format!("{}#{class}", self.ctx.path))
    }

    fn is_apart(&self, key: &str, name: &str) -> bool {
        self.ctx
            .apart_statics
            .get(key)
            .is_some_and(|a| a.contains(name))
    }

    /// Whether some class of the compile keeps a static method `name` apart: a receiver may be that class.
    pub(super) fn apart_static_name(&self, name: &str) -> bool {
        let def = apart_def(name);
        self.ctx.apart_statics.values().any(|a| a.contains(name))
            || self.local_statics.values().any(|s| s.contains(&def))
            || self
                .local_apart
                .as_ref()
                .is_some_and(|(_, apart)| apart.contains(name))
    }

    /// The static method `name` of the classes from `key` up: the nearest class's.
    pub(super) fn static_callee_of(&self, key: &str, name: &str) -> StaticCallee {
        let chain = self.ctx.chain(key);
        for k in &chain {
            let method = self
                .ctx
                .class_infos
                .get(k)
                .and_then(|info| info.statics.get(name));
            match method {
                Some(true) if self.is_apart(k, name) => {
                    return StaticCallee::Method(apart_def(name));
                }
                Some(true) => return StaticCallee::Method(name.to_string()),
                Some(false) => return StaticCallee::Value,
                None => {}
            }
        }
        let last = chain.last().and_then(|k| self.ctx.class_infos.get(k));
        // `Error` has one function of its own.
        let closed = |info: &ClassInfo| match info.base.as_deref() {
            None => true,
            Some(base) => is_error(base) && name != "captureStackTrace",
        };
        match last.is_some_and(closed) {
            true => StaticCallee::Value,
            false => StaticCallee::Unknown,
        }
    }

    /// J105-OC10: the nearest class above `key` that has a static member `name` has a field or an accessor of it.
    pub(super) fn base_static_value(&self, key: &str, name: &str) -> bool {
        self.ctx
            .chain(key)
            .iter()
            .skip(1)
            .find_map(|k| self.ctx.class_infos.get(k)?.statics.get(name))
            == Some(&false)
    }

    /// `C.name(...)` of the class named `class` here.
    pub(super) fn static_callee(&self, class: &str, name: &str) -> StaticCallee {
        // The function-local class being lowered, by its own name.
        if let Some((_, apart)) = self.local_apart.as_ref().filter(|(c, _)| c == class) {
            let own = self.class_static_methods.get(class);
            return if apart.contains(name) {
                StaticCallee::Method(apart_def(name))
            } else if own.is_some_and(|names| names.contains(name)) {
                StaticCallee::Method(name.to_string())
            } else {
                StaticCallee::Value
            };
        }
        self.static_callee_of(&self.static_key(class), name)
    }
}

/// The name of the `def` of a static method kept apart.
pub(super) fn apart_def(name: &str) -> String {
    format!("_js_sm_{name}")
}

/// The lines after the class that make `_js_s_<name>` answer the method: one value at every read, named as
/// written, and no write (as for any other static method).
pub(super) fn apart_lines(class: &str, name: &str) -> (String, String) {
    let def = py_str(&apart_def(name));
    (
        format!("_js_class_get({class}, {def})._js_name = {}", py_str(name)),
        format!(
            "_js_static_accessor(lambda _js_v=_js_class_get({class}, {def}): _js_v, {class}._js_ss_{name})"
        ),
    )
}

/// The setter of the accessor: loud, as `_js_class_put` is for any other static method.
pub(super) fn apart_setter(name: &str) -> [String; 4] {
    let text = format!("crabpot: assigning the static method '{name}' is outside the subset");
    [
        String::new(),
        "    @staticmethod".to_string(),
        format!("    def _js_ss_{name}(_js_v):"),
        format!("        raise TypeError({})", py_str(&text)),
    ]
}
