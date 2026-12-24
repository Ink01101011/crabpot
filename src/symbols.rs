//! J105-GF2 (J105-GTR B1; dictionary.md 2.7, R): whether a file of the compile can make an object with its own
//! `Symbol.split`, `Symbol.replace`, `Symbol.search` or `Symbol.matchAll`. `s.split(o)` and its family answer what that
//! method answers, so where one can be made a row with `own_symbol` claims its `returns` only of a pattern that is
//! proven a primitive or a regex.
//!
//! The method's key is the symbol itself, and no other value reaches it: a file reads it off `Symbol`, off the global
//! object, or is asked for it by the runtime as a Proxy's trap is. (`RegExp.prototype`'s own symbols, a symbol's
//! constructor and a class with such a member are refused or stop loudly.) The question is asked of the text without
//! its comments; a string that names the symbol counts.

use oxc_ast::ast::Program;

use crate::Host;
use crate::proxies;

/// The members of `Symbol` whose method answers for a pattern (`replaceAll` calls `Symbol.replace`).
const NAMES: [&str; 4] = ["split", "replace", "search", "matchAll"];

/// What an adapter's Python names one of the symbols by.
const RUNTIME_NAMES: [&str; 3] = ["_JS_SYM_", "_JS_V_SYMBOL", "_JS_OB_WELL_KNOWN"];

/// `programs`: every module of the compile. `proxies`: a file of it can make a Proxy (`proxies::made`).
pub(crate) fn made(programs: &[Program<'_>], host: &Host, proxies: bool) -> bool {
    let adapter = |text: &str| RUNTIME_NAMES.iter().any(|name| text.contains(name));
    proxies || programs.iter().any(reads) || host.adapter_source.as_deref().is_some_and(adapter)
}

/// `program` can read one of the symbols.
fn reads(program: &Program<'_>) -> bool {
    let text = program.source_text;
    let code = |at: usize| {
        let mut comments = program.comments.iter();
        !comments.any(|c| (c.span.start as usize..c.span.end as usize).contains(&at))
    };
    let global = |after: &str| match after.strip_prefix("?.") {
        Some(member) => member.starts_with('['),
        None => !after.starts_with('.'),
    };
    let whole_global = ["return this'", "return this\"", "return this`"];
    words(text, "Symbol").any(|(at, before, after)| of_symbol(before, after) && code(at))
        || words(text, "globalThis").any(|(at, _, after)| global(after) && code(at))
        || whole_global.iter().any(|source| text.contains(source))
        || proxies::escaped(text, "SymbolglobalthisplitreplacesearchmatchAll")
}

/// The word `Symbol` between `before` and `after`: it may give one of the symbols.
fn of_symbol(before: &str, after: &str) -> bool {
    if let Some(member) = after.strip_prefix("?.").or_else(|| after.strip_prefix('.')) {
        let member = member.trim_start();
        let name = member.split(|c: char| !is_ident(c)).next();
        // Not a name: a comment, an escape, `?.[key]`.
        return name.is_none_or(|name| name.is_empty() || NAMES.contains(&name));
    }
    if let Some(key) = after.strip_prefix('[') {
        let key = key.trim_start();
        let name = key
            .strip_prefix(['\'', '"'])
            .and_then(|rest| rest.split(['\'', '"']).next());
        return name.is_none_or(|name| NAMES.contains(&name) || name.contains('\\'));
    }
    // A new symbol, a question about `Symbol` itself, or the text of a tag (`[object Symbol]`).
    let asked = ["typeof", "instanceof", "[object"];
    !after.starts_with('(') && !asked.iter().any(|word| before.ends_with(word))
}

/// Where each whole word `word` of `text` is, and what stands before and after it, white space left out.
fn words<'t>(text: &'t str, word: &'t str) -> impl Iterator<Item = (usize, &'t str, &'t str)> {
    text.match_indices(word).filter_map(move |(at, _)| {
        let (before, after) = (&text[..at], &text[at + word.len()..]);
        let whole = !before.ends_with(is_ident) && !after.starts_with(is_ident);
        whole.then(|| (at, before.trim_end(), after.trim_start()))
    })
}

fn is_ident(c: char) -> bool {
    c.is_alphanumeric() || c == '_' || c == '$'
}

#[cfg(test)]
mod tests {
    use oxc_allocator::Allocator;
    use oxc_parser::Parser;
    use oxc_span::SourceType;

    use super::*;

    fn made_with(texts: &[&str], host: &Host, proxies: bool) -> bool {
        let allocator = Allocator::default();
        let programs: Vec<_> = (texts.iter())
            .map(|text| {
                Parser::new(&allocator, text, SourceType::ts())
                    .parse()
                    .program
            })
            .collect();
        super::made(&programs, host, proxies)
    }

    fn made(text: &str) -> bool {
        made_with(&["export {};", text], &Host::default(), false)
    }

    #[test]
    fn a_symbol_read_is_seen_however_it_is_written() {
        for text in [
            "x = { [Symbol.split]: f }",
            "o[Symbol . replace] = f",
            "Symbol?.search",
            "Symbol['matchAll']",
            "Symbol[a + b]",
            "Symbol['\\x73plit']",
            "Symbol./* c */split",
            "Symbol.\\u0073plit",
            "Symb\\u006fl.split",
            "const S = Symbol; S.split",
            "const { split } = Symbol;",
            "f(Symbol)",
            "globalThis.Symbol.split",
            "globalThis['Symbol'].iterator",
            "globalThis[a].split",
            "globalThis?.[a].split",
            "const g = globalThis;",
            "Function('return this')()",
        ] {
            assert!(made(text), "{text}");
        }
    }

    #[test]
    fn another_use_of_symbol_makes_none() {
        for text in [
            "x = { [Symbol.iterator]: f, [Symbol.splitter]: f }",
            "Symbol('split'); Symbol.for('split');",
            "typeof Symbol === 'function' && x instanceof Symbol",
            "Symbol['iterator']",
            "s.split(','); s.replace(a, b); mySymbol.split",
            "globalThis.process; globalThis?.process",
            "// Symbol enabling globalThis\n/* Symbol.split */ x === '[object Symbol]'",
            "'\\u00e9\\u{1F600}'",
        ] {
            assert!(!made(text), "{text}");
        }
    }

    #[test]
    fn a_proxy_or_an_adapter_may_make_one() {
        let host = Host::default();
        assert!(made_with(&[""], &host, true));
        let adapter = |text: &str| {
            let host = Host {
                adapter_source: Some(text.into()),
                ..Host::default()
            };
            made_with(&[""], &host, false)
        };
        assert!(adapter("K = _JS_SYM_SPLIT\n"));
        assert!(!adapter("def isSymbolicLink(self):\n    pass\n"));
    }
}
