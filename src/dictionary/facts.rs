//! J105-LM8 (R, R3, spec 2.7): the keys by which a row says what its answer is made of (`returns`' forms
//! of the receiver, `fresh`) and what a predicate that holds proves of its argument (`narrows`), with
//! the checks a loader can make. That Node agrees is `dictverify/facts.rs`'s to show; what the
//! lowering makes of them is `lower/answers.rs`'s.

use serde::Deserialize;

use super::{Emit, Guard, Js, Meaning, Position, Returns, Status, V_ARRAY, V_MAP, V_OBJECT, V_STR};

/// What the argument is where the predicate answered `true`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum NarrowTo {
    /// An array.
    Array,
    /// A number that is finite.
    FiniteNumber,
    /// `op:typeof` only: of the type the word is that the answer equals.
    Typeof,
}

impl NarrowTo {
    /// The value as written in a row.
    pub fn name(self) -> &'static str {
        match self {
            NarrowTo::Array => "array",
            NarrowTo::FiniteNumber => "finite-number",
            NarrowTo::Typeof => "typeof",
        }
    }
}

/// `narrows = { arg = 0, to = "array" }`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Narrows {
    pub arg: usize,
    pub to: NarrowTo,
}

/// The keys of a row as the loader read them.
pub(super) struct Declared<'r> {
    pub returns: Option<Returns>,
    pub fresh: Option<bool>,
    pub own_method: Option<bool>,
    pub own_symbol: Option<bool>,
    pub narrows: Option<Narrows>,
    pub protos: &'r [String],
}

/// Why the row may not say what it says of its answer or of its argument, if it may not.
pub(super) fn check(
    said: &Declared<'_>,
    js: &Js,
    guard: &Guard,
    emit: Emit,
    arity: Option<(usize, usize)>,
) -> Result<(), String> {
    let called = emit == Emit::Call && guard.position() == Some(Position::Call);
    let method = matches!(js, Js::Method(_));
    if let Some(kind) = said.returns.filter(|r| r.of_receiver()) {
        if !method || !called {
            return Err(format!(
                "returns = {:?} is for emit = \"call\" rows of a method's call (js = \".name\")",
                kind.name()
            ));
        }
        let (values, proto, word) = match kind {
            Returns::SameAsReceiver => (V_ARRAY, "Array", "array"),
            Returns::ElementOfReceiver => (V_MAP, "Map", "map"),
            _ => (V_STR, "String", "string"),
        };
        let guarded = guard.receiver_values();
        // The first two claim nothing of another receiver; an array of strings is claimed outright.
        let may = if kind == Returns::ArrayOfString {
            guarded == values
        } else {
            guarded & values != 0
        };
        if !may || !said.protos.is_empty() && !said.protos.iter().any(|p| p == proto) {
            return Err(format!(
                "returns = {:?} needs a receiver that may be {word:?}{}",
                kind.name(),
                if kind == Returns::ArrayOfString {
                    ", proven so (when.receiver)"
                } else {
                    ""
                }
            ));
        }
    }
    match said.fresh {
        None => {}
        Some(false) => return Err("fresh is true or absent".to_string()),
        Some(true) => {
            let whole = [Returns::SameAsReceiver, Returns::ArrayOfString];
            if said.returns.is_none_or(|kind| !whole.contains(&kind)) {
                return Err(
                    "fresh is for returns = \"same-as-receiver\" or \"array-of-string\""
                        .to_string(),
                );
            }
        }
    }
    match said.own_method {
        None => {}
        Some(false) => return Err("own_method is true or absent".to_string()),
        Some(true) => {
            if !method || !called || said.returns.is_none_or(|kind| kind == Returns::Any) {
                return Err(
                    "own_method is for emit = \"call\" rows of a method's call (js = \".name\") whose returns claims something"
                        .to_string(),
                );
            }
            if guard.receiver_values() & V_OBJECT == 0 {
                return Err(
                    "own_method needs a receiver that may be \"object\": no other holds its own method"
                        .to_string(),
                );
            }
        }
    }
    match said.own_symbol {
        None => {}
        Some(false) => return Err("own_symbol is true or absent".to_string()),
        Some(true) => {
            let claims = said.returns.is_some_and(|kind| kind != Returns::Any);
            if !method || !called || !claims || arity.is_none_or(|(min, _)| min == 0) {
                return Err(
                    "own_symbol is for emit = \"call\" rows of a method's call (js = \".name\") with an argument whose returns claims something"
                        .to_string(),
                );
            }
        }
    }
    let Some(Narrows { arg, to }) = said.narrows else {
        return Ok(());
    };
    if to == NarrowTo::Typeof {
        if *js != Js::Op("typeof".to_string()) || arg != 0 || emit != Emit::Call {
            return Err(
                "narrows to \"typeof\" is for an emit = \"call\" row of op:typeof, arg = 0"
                    .to_string(),
            );
        }
        return Ok(());
    }
    if !matches!(js, Js::Static(..)) || !called || said.returns != Some(Returns::Boolean) {
        return Err(format!(
            "narrows to {:?} is for emit = \"call\" rows of a call Ns.name(...) with returns = \"boolean\"",
            to.name()
        ));
    }
    if arity.is_none_or(|(min, _)| arg >= min) {
        return Err(format!(
            "narrows.arg = {arg}: the row's arity does not require that argument"
        ));
    }
    Ok(())
}

impl Returns {
    /// The kinds that say what the answer is made of, from the receiver.
    pub fn of_receiver(self) -> bool {
        matches!(
            self,
            Returns::SameAsReceiver | Returns::ElementOfReceiver | Returns::ArrayOfString
        )
    }
}

impl super::Dictionary {
    /// What `js`, called (or applied, an `op:`), proves of an argument where it holds: what every row that
    /// may answer the call says alike. `None` where one of them says nothing or something else: the
    /// row that answers is then not known here to prove it (a host's row without the key, a refusal).
    pub fn narrows(&self, js: &str) -> Option<Narrows> {
        let mut said = self
            .rows_of(js)
            .filter(|row: &&Meaning| row.guard.position() != Some(Position::Value))
            .map(|row| row.narrows.filter(|_| row.status == Status::Verified));
        let first = said.next()??;
        said.all(|other| other == Some(first)).then_some(first)
    }
}
