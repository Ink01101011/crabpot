//! J105-FM2b (FM1 spec 8.1, probe p48): a hoisted function declaration used before a `const`, `let` or class of its
//! body that it reads is declared.
//!
//! JS reads that binding in its temporal dead zone if the call runs then (a catchable `ReferenceError`), Python an
//! unbound free variable (a `NameError` no `catch` sees), so the use is refused where the function is first named.
//!
//! J105-GY3: the check is about bindings, not spellings. It reads the places that spell the names (`Token`), without
//! those that are no reference: a member (`x.k`) or an object literal's key (`{ k: 1 }`). They are looked at twice:
//! before the body is lowered, which nearly always finds nothing, and after it, when each function made in it has said
//! which places it binds itself (`note_own_binds`) and each block which names are its own. A place not understood (a
//! word in a string) counts: a refusal, never a different answer.

use super::field_names::Token;
use super::*;

/// What a block's hoisted functions and lexical declarations are called, and where its text names them.
pub(super) struct HoistedReads {
    at: Span,
    /// How many places `Lowerer::field_tokens` held before those of the block.
    outer: usize,
}

impl Lowerer<'_> {
    /// Before the statements of a block are lowered: whether a function of it may be used too early, and then its
    /// places are watched until `leave_hoisted_reads`.
    pub(super) fn enter_hoisted_reads(&mut self, stmts: &[Statement<'_>]) -> Option<HoistedReads> {
        let (first, last) = (stmts.first()?, stmts.last()?);
        let mut names = BTreeSet::new();
        let mut hoists = false;
        for s in stmts {
            if let Statement::FunctionDeclaration(f) = s
                && self.hoisted_fns.contains(&f.span.start)
            {
                hoists = true;
                names.extend(f.id.iter().map(|id| id.name.to_string()));
            }
            names.extend(lexical_names(s));
        }
        if !hoists {
            return None;
        }
        let at = Span::new(first.span().start, last.span().end);
        let mut tokens = self.places(at, names.iter());
        early_use(stmts, &self.hoisted_fns, &tokens)?;
        let outer = self.field_tokens.len();
        self.field_tokens.append(&mut tokens);
        Some(HoistedReads { at, outer })
    }

    /// The places of the code at `at` that may refer to one of `names`: whole words outside the comments that are no
    /// member and no key.
    pub(super) fn places<'n>(
        &self,
        at: Span,
        names: impl Iterator<Item = &'n String>,
    ) -> Vec<Token> {
        let text = self.code_text(at);
        let mut tokens = self.field_tokens(at, names);
        tokens.retain(|t| {
            let here = (t.at - at.start) as usize;
            text[here..].starts_with(&t.name) && !is_key(&text, here, t.name.len())
        });
        tokens
    }

    /// The block is lowered: refuse the use that is too early for a binding the function reads.
    pub(super) fn leave_hoisted_reads(&mut self, stmts: &[Statement<'_>], reads: HoistedReads) {
        let mut tokens = self.field_tokens.split_off(reads.outer);
        // A place in a block inside this one that declares the name again reaches that declaration.
        let sites = self.scope_all_sites.last();
        tokens.retain(|t| {
            !t.own
                && !sites
                    .and_then(|sites| DeclSite::resolve(sites.get(&t.name)?, t.at))
                    .is_some_and(|site| site.start > reads.at.start)
        });
        if let Some((name, span)) = early_use(stmts, &self.hoisted_fns, &tokens) {
            let construct = format!(
                "function declaration used before a binding it reads is initialized ({name})"
            );
            self.refuse(span, construct);
        }
    }
}

/// The names a statement declares that have a dead zone.
fn lexical_names(s: &Statement<'_>) -> Vec<String> {
    let mut names = Vec::new();
    match s {
        Statement::VariableDeclaration(v) if v.kind != VariableDeclarationKind::Var => {
            for d in &v.declarations {
                binding_names(&d.id, &mut names);
            }
        }
        Statement::ClassDeclaration(c) => names.extend(c.id.iter().map(|c| c.name.to_string())),
        _ => {}
    }
    names
}

/// `text[at..at + len]`, a whole word, is the key of an object literal (or a label): after `{` or `,` and before `:`.
/// After a `,` it may also end the test of a clause (`case a, k:`), so a text with a `case` before it says no.
fn is_key(text: &str, at: usize, len: usize) -> bool {
    text[at + len..].trim_start().starts_with(':')
        && match text[..at].trim_end().chars().next_back() {
            Some('{') => true,
            Some(',') => word_count(&text[..at], "case") == 0,
            _ => false,
        }
}

/// The first hoisted function of `stmts` a statement names before a binding the function reads is declared: that
/// binding, and the statement. `tokens` are the places that count.
fn early_use(
    stmts: &[Statement<'_>],
    hoisted: &HashSet<u32>,
    tokens: &[Token],
) -> Option<(String, Span)> {
    let named = |at: Span, name: &str| {
        let mut places = tokens.iter().filter(|t| t.name == name);
        places.any(|t| at.start <= t.at && t.at < at.end)
    };
    let functions: Vec<(&str, Span)> = stmts
        .iter()
        .filter_map(|s| match s {
            Statement::FunctionDeclaration(f) if hoisted.contains(&f.span.start) => {
                Some((f.id.as_ref()?.name.as_str(), f.span))
            }
            _ => None,
        })
        .collect();
    functions.iter().find_map(|&(own, at)| {
        // J105-PM2: a mention inside another hoisted declaration of the body is a use only once
        // that declaration is used, so the names that stand for the function are its own and those of every
        // hoisted declaration that names one of them (`function Inner() { ... Outer ... }`).
        let mut names = vec![own];
        while let Some((more, _)) = functions
            .iter()
            .find(|(g, at)| !names.contains(g) && names.iter().any(|n| named(*at, n)))
        {
            names.push(more);
        }
        let used = |at: Span| names.iter().any(|n| named(at, n));
        let mut first_use = None;
        for s in stmts {
            if matches!(s, Statement::FunctionDeclaration(g) if hoisted.contains(&g.span.start)) {
                continue;
            }
            // `F.prototype = v` / `F.k = v` writes a property of the function and calls nothing.
            if let Statement::ExpressionStatement(e) = s
                && let Expression::AssignmentExpression(a) = &e.expression
                && let AssignmentTarget::StaticMemberExpression(m) = &a.left
                && matches!(strip(&m.object), Expression::Identifier(o) if names.contains(&o.name.as_str()))
                && !used(a.right.span())
            {
                continue;
            }
            if first_use.is_none() && used(s.span()) {
                first_use = Some(s.span());
            }
            if let Some(span) = first_use
                && let Some(name) = lexical_names(s).into_iter().find(|n| named(at, n))
            {
                return Some((name, span));
            }
        }
        None
    })
}
