//! J105-LM7 (T, spec 2.7): the Python-word templates an `emit = "template"` row may write, and what a
//! row must guard to write one. The list is fixed: a new template is a compiler change, never data.
//! `lower/rows.rs` writes them (`Lowerer::templated`).

use super::{Guard, Js, LitKind, LitValue, Position, V_ALL, V_ARRAY, V_INDEX, V_MATCH, V_STR};

/// What a template reads at one argument of the call.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Operand {
    /// Any value, written where the template says.
    Any,
    /// A proven string.
    Str,
    /// The string literal `""`, which the template's word already means (not written).
    Empty,
    /// This number literal, which the template's word already means (not written).
    Num(f64),
}

/// What the lowering must see at the site, beside the row's guard, to write a template. Where it
/// does not, the row does not hold there and the next less specific one is taken.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Need {
    Nothing,
    /// The receiver is written more than once: reading it again has no effect and gives the same.
    /// J105-LMF2: and the text tests it before the arguments, so each argument is quiet
    /// (`lower/order.rs`), or they are bound first, where nothing assigns the receiver.
    PureReceiver,
    /// The receiver is written more than once and must be a name.
    NamedReceiver,
    /// The operands are written in the other order: neither has an effect the other can see
    /// (J105-LMF2: both are quiet, or one is a literal or a name nothing assigns).
    EitherPure,
    /// Argument 0 is written as an ASCII string literal.
    AsciiLiteral,
    /// The receiver is one code point (the `const` of a for-of over a proven string).
    CodePoint,
    /// Argument 0 is a regex literal that takes a run of listed ASCII characters off one end of the
    /// string (`/^[C]+/`, `/[C]+$/`) or off both (`/^[C]+|[C]+$/g`).
    StripClass,
}

/// How tight a template's text binds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Binds {
    Atom,
    Comparison,
}

/// One template. In `text`, `{x}` is the receiver, `{0}` the first argument, `{*}` the tuple of every argument;
/// `{strip}` and `{chars}` are what `Need::StripClass` read of the regex.
#[derive(Debug)]
pub struct Template {
    pub text: &'static str,
    /// The value classes the receiver must be proven to lie in.
    receiver: u16,
    position: Position,
    /// The arguments, exactly as many (at least as many with `more`).
    args: &'static [Operand],
    more: bool,
    pub need: Need,
    pub binds: Binds,
}

const fn template(
    text: &'static str,
    receiver: u16,
    args: &'static [Operand],
    need: Need,
) -> Template {
    Template {
        text,
        receiver,
        position: Position::Call,
        args,
        more: false,
        need,
        binds: Binds::Atom,
    }
}

const ARRAY: u16 = V_ARRAY | V_MATCH;

/// Every template (spec 2.7, T).
pub const TEMPLATES: &[Template] = &[
    Template {
        position: Position::Value,
        ..template("len({x})", ARRAY, &[], Need::Nothing)
    },
    Template {
        position: Position::Statement,
        ..template(
            "_JS_FROZEN and _js_frozen_write({x}, len({x})); {x}.append({0})",
            ARRAY,
            &[Operand::Any],
            Need::PureReceiver,
        )
    },
    Template {
        position: Position::Statement,
        more: true,
        ..template(
            "_JS_FROZEN and _js_frozen_write({x}, len({x})); {x}.extend({*})",
            ARRAY,
            &[Operand::Any, Operand::Any],
            Need::PureReceiver,
        )
    },
    Template {
        binds: Binds::Comparison,
        ..template("{0} in {x}", ARRAY, &[Operand::Str], Need::EitherPure)
    },
    template(
        "{x}.startswith({0})",
        V_STR,
        &[Operand::Str],
        Need::AsciiLiteral,
    ),
    template(
        "{x}.endswith({0})",
        V_STR,
        &[Operand::Str],
        Need::AsciiLiteral,
    ),
    template(
        "{x}.{strip}({chars})",
        V_STR,
        &[Operand::Any, Operand::Empty],
        Need::StripClass,
    ),
    template(
        "_js_b_format({x}, \"b\")",
        V_INDEX,
        &[Operand::Num(2.0)],
        Need::Nothing,
    ),
    template(
        "_js_b_format({x}, \"o\")",
        V_INDEX,
        &[Operand::Num(8.0)],
        Need::Nothing,
    ),
    template(
        "_js_b_format({x}, \"d\")",
        V_INDEX,
        &[Operand::Num(10.0)],
        Need::Nothing,
    ),
    template(
        "_js_b_format({x}, \"x\")",
        V_INDEX,
        &[Operand::Num(16.0)],
        Need::Nothing,
    ),
    template("ord({x})", V_STR, &[Operand::Num(0.0)], Need::CodePoint),
    template(
        "(ord({x}) if len({x}) == 1 else _js_m_codePointAt({x}, 0))",
        V_STR,
        &[Operand::Num(0.0)],
        Need::NamedReceiver,
    ),
];

/// The template a row's `py` names.
pub fn find(py: &str) -> Option<&'static Template> {
    TEMPLATES.iter().find(|t| t.text == py)
}

/// The load rule of an `emit = "template"` row: its `py` is in the list, and its guard proves what
/// the template needs. THE ONE PLACE that says which facts may guard a template: today only
/// `when.receiver` (owner ruling Q-LP-1); whether `when.args` facts alone may is an open question.
pub(super) fn check(
    py: &str,
    js: &Js,
    guard: &Guard,
    arity: Option<(usize, usize)>,
) -> Result<(), String> {
    let Some(t) = find(py) else {
        let known: Vec<&str> = TEMPLATES.iter().map(|t| t.text).collect();
        return Err(format!(
            "py {py:?} is not one of the templates {}",
            known.join(" | ")
        ));
    };
    if !matches!(js, Js::Method(_)) || guard.receiver_values() == V_ALL {
        return Err(
            "emit = \"template\" needs a method row (js = \".name\") with a when.receiver type"
                .to_string(),
        );
    }
    let bad = |what: &str| Err(format!("template {py:?} needs {what}"));
    if guard.receiver_values() & !t.receiver != 0 {
        return bad(match t.receiver {
            V_STR => "when.receiver = \"string\"",
            V_INDEX => "when.receiver = \"index\"",
            _ => "when.receiver = \"array\"",
        });
    }
    if guard.position() != Some(t.position) {
        return bad(match t.position {
            Position::Statement => "when.position = \"statement\"",
            Position::Value => "when.position = \"value\"",
            _ => "position = \"call\"",
        });
    }
    let (lo, hi) = arity.unwrap_or((0, usize::MAX));
    let (lo, hi) = (lo.max(guard.arity.0), hi.min(guard.arity.1));
    let n = t.args.len();
    if lo < n || hi > n && !t.more {
        return bad(&format!(
            "{} {n} argument(s) (arity)",
            if t.more { "at least" } else { "exactly" }
        ));
    }
    for (i, operand) in t.args.iter().enumerate() {
        let literal = guard.literal(i);
        let holds = match operand {
            Operand::Any => true,
            Operand::Str => guard.arg_values(i) & !V_STR == 0,
            Operand::Empty => {
                literal == Some(&(LitKind::String, Some(LitValue::Str(String::new()))))
            }
            Operand::Num(n) => {
                literal == Some(&(LitKind::Number, Some(LitValue::Num(n.to_bits()))))
            }
        };
        if !holds {
            return bad(&match operand {
                Operand::Num(n) => format!("argument {i} guarded as the literal {n}"),
                Operand::Empty => format!("argument {i} guarded as the literal \"\""),
                _ => format!("argument {i} guarded as a string"),
            });
        }
    }
    Ok(())
}
