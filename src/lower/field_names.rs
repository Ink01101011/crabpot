//! J105-OC1: the names a class field's initializer shares with the constructor.
//!
//! A field is set inside `__init__`, whose Python scope holds the constructor's parameters and locals, which the
//! initializer does not see in JS. A name both spell is refused, as Python would read the constructor's. It is safe
//! where a function of the initializer binds the name around every place that spells it: Python's `def` binds it
//! there too. A place is any whole word that is no member (`this.reducer`), a string's or a type's included, so a
//! place not understood refuses.

use oxc_ast::ast::{BindingPattern, FormalParameters};
use oxc_span::{GetSpan, Span};

use super::Lowerer;

/// A place in the source (`at`) that spells `name`; `bound`: a function of the initializer binds it there.
pub(super) struct Token {
    name: String,
    at: u32,
    bound: bool,
}

/// Whether the initializer spells `name` and each time inside a function of its own that binds it.
pub(super) fn bound_inside(tokens: &[Token], name: &str) -> bool {
    let mut places = tokens.iter().filter(|t| t.name == name).peekable();
    places.peek().is_some() && places.all(|t| t.bound)
}

/// `code` (Python) without the text of its string literals; unchanged where one may read a name (an f-string).
pub(super) fn without_strings(code: &str) -> String {
    if code.contains("f\"") || code.contains("f'") {
        return code.to_string();
    }
    let mut out = String::with_capacity(code.len());
    let mut open: Option<char> = None;
    let mut chars = code.chars();
    while let Some(c) = chars.next() {
        match open {
            Some(_) if c == '\\' => {
                chars.next();
            }
            Some(q) if c == q => {
                open = None;
                out.push(c);
            }
            Some(_) => {}
            None => {
                if c == '"' || c == '\'' {
                    open = Some(c);
                }
                out.push(c);
            }
        }
    }
    out
}

impl Lowerer<'_> {
    /// The places of the initializer at `span` that spell one of `names`.
    pub(super) fn field_tokens<'n>(
        &self,
        span: Span,
        names: impl Iterator<Item = &'n String>,
    ) -> Vec<Token> {
        let text = self.text(span);
        let word = |c: char| c.is_alphanumeric() || c == '_' || c == '$';
        let mut tokens = Vec::new();
        for name in names.filter(|n| !n.is_empty()) {
            for (at, _) in text.match_indices(name.as_str()) {
                let before = &text[..at];
                let whole = !before.chars().next_back().is_some_and(word)
                    && !text[at + name.len()..].chars().next().is_some_and(word);
                let left = before.trim_end();
                let member = left.ends_with('.') && !left.ends_with("...");
                if whole && !member {
                    tokens.push(Token {
                        name: name.clone(),
                        at: span.start + at as u32,
                        bound: false,
                    });
                }
            }
        }
        tokens
    }

    /// A function of the initializer (at `span`, its body at `body`) whose scope was just pushed: it binds the name
    /// of a plain parameter in all of it, one of a pattern with no default in the pattern, and any of its names where
    /// its body can see the declaration.
    pub(super) fn note_field_binds(
        &mut self,
        params: &FormalParameters<'_>,
        span: Span,
        body: Span,
    ) {
        if self.field_tokens.is_empty() {
            return;
        }
        let own = self.scopes.len() - 1;
        let mut tokens = std::mem::take(&mut self.field_tokens);
        for token in tokens.iter_mut().filter(|t| !t.bound) {
            let inside = |s: Span| s.start <= token.at && token.at < s.end;
            let param = params.items.iter().any(|p| match &p.pattern {
                BindingPattern::BindingIdentifier(id) => {
                    id.name == token.name.as_str() && inside(span)
                }
                pattern => inside(pattern.span()) && !self.text(pattern.span()).contains('='),
            });
            token.bound = self.scopes[own].contains(&token.name)
                && (param || inside(body) && self.scope_of(&token.name, token.at) == Some(own));
        }
        self.field_tokens = tokens;
    }
}
