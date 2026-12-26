//! J105-LMX3: a fresh local array nothing but its function's own code reaches: nobody can have frozen it.
//!
//! `const xs = [...]` whose name stands, in the rest of its block, only where an element or the length is read or
//! written (`xs[i]`, `xs.length`; not `xs[i](...)`, which passes `xs` as `this`), or as the block's own `return xs`,
//! after which no code of the function runs. A store whose value acts need not put the value before the test for a
//! frozen array there. The scan is by text, like `dead_zone.rs`'s: a word in a string or a comment only takes the proof
//! away.

use super::dead_zone::words_at;
use super::*;

/// The statements of a block being lowered.
pub(super) struct OpenBlock {
    at: Span,
    /// The names its own `return x` statements give.
    returned: Vec<Span>,
}

impl OpenBlock {
    pub(super) fn span(&self) -> Span {
        self.at
    }

    pub(super) fn of(stmts: &[Statement<'_>]) -> Self {
        let edge = |s: Option<&Statement<'_>>| s.map(|s| s.span()).unwrap_or_default();
        let returned = stmts.iter().filter_map(|s| match s {
            Statement::ReturnStatement(r) => match r.argument.as_ref().map(strip) {
                Some(Expression::Identifier(id)) => Some(id.span),
                _ => None,
            },
            _ => None,
        });
        OpenBlock {
            at: Span::new(edge(stmts.first()).start, edge(stmts.last()).end),
            returned: returned.collect(),
        }
    }
}

/// `rest`, the text after an array's name, reads or writes an element or the length, and calls no element.
fn element_or_length(rest: &str) -> bool {
    if let Some(after) = rest.strip_prefix(".length") {
        return !after
            .starts_with(|c: char| c.is_alphanumeric() || "_$\\".contains(c) || !c.is_ascii());
    }
    if !rest.starts_with('[') {
        return false;
    }
    let mut depth = 0;
    for (at, c) in rest.char_indices() {
        match c {
            '[' => depth += 1,
            ']' => depth -= 1,
            // A text or a comment in the index may hold a bracket.
            '"' | '\'' | '`' | '/' => return false,
            _ => {}
        }
        if depth == 0 {
            // `xs[i]!(...)`, `(xs[i])(...)` and `(xs[i] as F)(...)` call the element on `xs` too.
            let after = rest[at + 1..]
                .trim_start_matches(|c: char| c == '!' || c == ')' || c.is_whitespace());
            let cast = words_at(after)
                .next()
                .is_some_and(|(at, _, w, _)| at == 0 && matches!(&*w, "as" | "satisfies"));
            return !cast && !after.starts_with(['(', '`', '/']) && !after.starts_with("?.");
        }
    }
    false
}

impl Lowerer<'_> {
    /// Notes `binding`, the fresh array declared as `id`, where only its function's code reaches it.
    pub(super) fn note_own_array(&mut self, id: &BindingIdentifier<'_>, binding: &Binding) {
        let Some(block) = self.open_blocks.last() else {
            return;
        };
        let text = self.text(block.at);
        let own = words_at(text).all(|(at, end, word, member)| {
            let start = block.at.start + at as u32;
            member
                || word != id.name.as_str()
                || start == id.span.start
                || block.returned.iter().any(|r| r.start == start)
                || element_or_length(text[end..].trim_start())
        });
        if own {
            self.own_arrays.insert(binding.clone());
        }
    }

    /// `id` is such an array, of the function being lowered.
    pub(super) fn own_array(&self, id: &IdentifierReference<'_>) -> bool {
        let name = id.name.as_str();
        self.scopes.last().is_some_and(|s| s.contains(name))
            && self
                .binding_at(name, id.span.start)
                .is_some_and(|b| self.own_arrays.contains(&b))
    }
}

#[cfg(test)]
mod tests {
    use super::element_or_length;

    #[test]
    fn an_element_that_is_called_gets_the_array() {
        for yes in [
            "[i] = 2;",
            "[i]!;",
            "[i] ?? 0",
            "[ys[i]]) {",
            ".length;",
            "[i].f()",
            "[i] != 0",
            "[i], g(1)",
            "[i] assert",
        ] {
            assert!(element_or_length(yes), "{yes}");
        }
        for no in [
            "",
            ";",
            "[i]()",
            "[i]!()",
            "[i])()",
            "[i] \n(1)",
            "[i]`t`",
            "[i]?.()",
            "[i] as F)()",
            "[i] satisfies F)()",
            "['a]']()",
            "[/]/]()",
            "[i]/**/()",
            ".lengthy",
            ".push(1)",
            " = 1",
            "?.[i]",
            "[i",
        ] {
            assert!(!element_or_length(no), "{no}");
        }
    }
}
