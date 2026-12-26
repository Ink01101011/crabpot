//! J105-OC1: the names a class field's initializer shares with the constructor.
//!
//! A field is set inside `__init__`, whose Python scope holds the constructor's parameters and locals, which the
//! initializer does not see in JS. A name both spell is refused, as Python would read the constructor's. It is safe
//! where a function of the initializer binds the name around every place that spells it: Python's `def` binds it
//! there too. A place is any whole word that is no member (`this.reducer`), a string's or a type's included, so a
//! place not understood refuses.

use std::collections::HashSet;

use oxc_ast::ast::{BindingPattern, FormalParameters};
use oxc_span::{GetSpan, Span};

use super::{DeclSite, Lowerer, binding_names};

/// A place in the source (`at`) that spells `name`; `bound`: a function of the initializer binds it there; `own`
/// (J105-GY3): a function, method, block or `catch` inside the code the place was taken from does.
pub(super) struct Token {
    pub(super) name: String,
    pub(super) at: u32,
    bound: bool,
    pub(super) own: bool,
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
        let mut note = |name: &str, at: usize| {
            let before = text[..at].trim_end();
            if !before.ends_with('.') || before.ends_with("...") {
                tokens.push(Token {
                    name: name.to_string(),
                    at: span.start + at as u32,
                    bound: false,
                    own: false,
                });
            }
        };
        let (plain, other): (HashSet<&str>, HashSet<&str>) = names
            .filter(|n| !n.is_empty())
            .map(String::as_str)
            .partition(|n| n.chars().all(word));
        let mut at = 0;
        while !plain.is_empty()
            && let Some(start) = text[at..].find(word).map(|i| at + i)
        {
            at = start + (text[start..].find(|c| !word(c))).unwrap_or(text.len() - start);
            if plain.contains(&text[start..at]) {
                note(&text[start..at], start);
            }
        }
        // A letter no `char::is_alphanumeric` is (a combining mark).
        for name in other {
            for (at, _) in text.match_indices(name) {
                if !text[..at].chars().next_back().is_some_and(word)
                    && !text[at + name.len()..].chars().next().is_some_and(word)
                {
                    note(name, at);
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
        self.note_own_binds(params, body);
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
            token.own |= token.bound;
        }
        self.field_tokens = tokens;
    }
    /// J105-GY3: the places a function or method whose scope was just pushed binds itself: those of a parameter's name,
    /// from the parameters on (a default sees them all), and those a declaration of its body reaches.
    pub(super) fn note_own_binds(&mut self, params: &FormalParameters<'_>, body: Span) {
        if self.field_tokens.is_empty() {
            return;
        }
        let mut names = Vec::new();
        for p in &params.items {
            binding_names(&p.pattern, &mut names);
        }
        if let Some(rest) = &params.rest {
            binding_names(&rest.rest.argument, &mut names);
        }
        let sites = self.scope_all_sites.last();
        for token in &mut self.field_tokens {
            let declared = || DeclSite::resolve(sites?.get(&token.name)?, token.at);
            token.own |= params.span.start.min(body.start) <= token.at
                && token.at < body.end
                && (names.contains(&token.name) || body.start <= token.at && declared().is_some());
        }
    }

    /// J105-GY3: the places in the `catch` clause at `span`, which binds `name`.
    pub(super) fn note_catch(&mut self, name: &str, span: Span) {
        for token in &mut self.field_tokens {
            token.own |= token.name == name && span.start <= token.at && token.at < span.end;
        }
    }
}
