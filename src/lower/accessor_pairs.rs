//! The order a class's methods are written in: a setter stands directly behind the getter of its name.
//!
//! Python takes `@x.setter` anywhere below the property `x`. mypy (and so mypyc, which builds the compiled form of a
//! module) reads the two as one definition only when nothing stands between them: it reports the name as defined twice.

use super::*;

/// `methods` with each setter (one of `setters`, or one that stands among `methods`) behind the getter of its name; a
/// setter without a getter keeps its place, those of `setters` at the end.
pub(super) fn paired<'p, 'a>(
    methods: Vec<&'p MethodDefinition<'a>>,
    setters: impl Iterator<Item = &'p MethodDefinition<'a>>,
) -> Vec<&'p MethodDefinition<'a>> {
    let name = |m: &MethodDefinition<'_>| match &m.key {
        PropertyKey::PrivateIdentifier(id) => Some(format!("#{}", id.name)),
        key => property_key_name(key),
    };
    let all: Vec<&'p MethodDefinition<'a>> = methods.into_iter().chain(setters).collect();
    let getters: HashSet<String> = all
        .iter()
        .filter(|m| m.kind == MethodDefinitionKind::Get)
        .filter_map(|m| name(m))
        .collect();
    let mut behind: HashMap<String, Vec<&'p MethodDefinition<'a>>> = HashMap::new();
    let mut rest = Vec::new();
    for m in all {
        match name(m) {
            Some(n) if m.kind == MethodDefinitionKind::Set && getters.contains(&n) => {
                behind.entry(n).or_default().push(m);
            }
            _ => rest.push(m),
        }
    }
    let mut out = Vec::new();
    for m in rest {
        out.push(m);
        if m.kind == MethodDefinitionKind::Get
            && let Some(n) = name(m)
        {
            out.extend(behind.remove(&n).unwrap_or_default());
        }
    }
    out
}
