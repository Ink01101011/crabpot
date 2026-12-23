//! J105-G1B (row 2): which function an `arguments` read belongs to, from a function's source text.
//!
//! `own_arguments` (lower.rs) answers from word counts: a function reads its own `arguments` when the
//! word is there and no other `function`, `class` or `super` word is. A string that says
//! `'function'` (`typeof x === 'function'`) or a nested `function resolver() { … arguments … }`
//! made that answer "no", and the function was refused. This scanner reads the text as tokens
//! (string literals, template text, comments and regular expression literals skipped), finds each
//! nested `function` and the body it owns, and counts the `arguments` reads that are outside every
//! nested one: those are the outer function's own (an arrow's are its enclosing function's, as JS
//! says). A text with a `class` or `super` token, or one it cannot delimit, has no answer (`None`):
//! the caller keeps the word-count answer, which refuses.

/// A code token: an identifier-like word or one punctuation byte, with its byte offset.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Tok<'a> {
    Word(&'a str, usize),
    Punct(u8, usize),
}

/// The words after which a `/` starts a regular expression literal (not a division).
const REGEX_AFTER_WORD: &[&str] = &[
    "return",
    "typeof",
    "case",
    "do",
    "else",
    "in",
    "of",
    "new",
    "delete",
    "void",
    "throw",
    "instanceof",
    "yield",
    "await",
];

fn ident(c: u8) -> bool {
    c.is_ascii_alphanumeric() || c == b'_' || c == b'$' || c >= 0x80
}

/// The code tokens of `text`, or `None` when a literal does not end.
fn tokens(text: &str) -> Option<Vec<Tok<'_>>> {
    let b = text.as_bytes();
    let mut out: Vec<Tok<'_>> = Vec::new();
    // For each `${` open in a template, the brace depth at which its `}` closes it.
    let mut tpl: Vec<usize> = Vec::new();
    let mut braces = 0usize;
    let mut i = 0;
    // Skip template text from `i` (just after a backquote or a `}` closing a `${`); `true` when a
    // `${` was entered.
    let template = |i: &mut usize| -> Option<bool> {
        while *i < b.len() {
            match b[*i] {
                b'\\' => *i += 2,
                b'`' => {
                    *i += 1;
                    return Some(false);
                }
                b'$' if b.get(*i + 1) == Some(&b'{') => {
                    *i += 2;
                    return Some(true);
                }
                _ => *i += 1,
            }
        }
        None
    };
    while i < b.len() {
        let c = b[i];
        match c {
            _ if c.is_ascii_whitespace() => i += 1,
            b'\'' | b'"' => {
                i += 1;
                while i < b.len() && b[i] != c {
                    if b[i] == b'\n' {
                        return None;
                    }
                    i += if b[i] == b'\\' { 2 } else { 1 };
                }
                if i >= b.len() {
                    return None;
                }
                i += 1;
                out.push(Tok::Word("\"\"", i));
            }
            b'`' => {
                i += 1;
                if template(&mut i)? {
                    tpl.push(braces);
                    braces += 1;
                    out.push(Tok::Punct(b'(', i));
                } else {
                    out.push(Tok::Word("\"\"", i));
                }
            }
            b'/' if b.get(i + 1) == Some(&b'/') => {
                while i < b.len() && b[i] != b'\n' {
                    i += 1;
                }
            }
            b'/' if b.get(i + 1) == Some(&b'*') => {
                i += 2;
                while i + 1 < b.len() && !(b[i] == b'*' && b[i + 1] == b'/') {
                    i += 1;
                }
                if i + 1 >= b.len() {
                    return None;
                }
                i += 2;
            }
            b'/' if regex_here(out.last()) => {
                i += 1;
                let mut class = false;
                loop {
                    match b.get(i) {
                        None | Some(b'\n') => return None,
                        Some(b'\\') => i += 2,
                        Some(b'[') => {
                            class = true;
                            i += 1;
                        }
                        Some(b']') => {
                            class = false;
                            i += 1;
                        }
                        Some(b'/') if !class => {
                            i += 1;
                            break;
                        }
                        _ => i += 1,
                    }
                }
                while i < b.len() && ident(b[i]) {
                    i += 1;
                }
                out.push(Tok::Word("\"\"", i));
            }
            b'{' => {
                braces += 1;
                out.push(Tok::Punct(c, i));
                i += 1;
            }
            b'}' => {
                braces = braces.checked_sub(1)?;
                if tpl.last() == Some(&braces) {
                    tpl.pop();
                    out.push(Tok::Punct(b')', i));
                    i += 1;
                    if template(&mut i)? {
                        tpl.push(braces);
                        braces += 1;
                        out.push(Tok::Punct(b'(', i));
                    }
                } else {
                    out.push(Tok::Punct(c, i));
                    i += 1;
                }
            }
            _ if ident(c) => {
                let start = i;
                while i < b.len() && ident(b[i]) {
                    i += 1;
                }
                out.push(Tok::Word(&text[start..i], start));
            }
            _ => {
                out.push(Tok::Punct(c, i));
                i += 1;
            }
        }
    }
    (tpl.is_empty() && braces == 0).then_some(out)
}

/// A `/` after `last` starts a regular expression literal: after an operator, an opening bracket, a
/// separator, a keyword that takes an operand, or at the start.
fn regex_here(last: Option<&Tok<'_>>) -> bool {
    match last {
        None => true,
        Some(Tok::Punct(p, _)) => !matches!(p, b')' | b']' | b'}'),
        Some(Tok::Word(w, _)) => *w != "\"\"" && REGEX_AFTER_WORD.contains(w),
    }
}

/// The index of the token that closes the bracket opened at `toks[at]`.
fn closing(toks: &[Tok<'_>], at: usize) -> Option<usize> {
    let mut depth = 0usize;
    for (k, t) in toks.iter().enumerate().skip(at) {
        if let Tok::Punct(p, _) = t {
            match p {
                b'(' | b'[' | b'{' => depth += 1,
                b')' | b']' | b'}' => {
                    depth = depth.checked_sub(1)?;
                    if depth == 0 {
                        return Some(k);
                    }
                }
                _ => {}
            }
        }
    }
    None
}

/// `toks[k]` is a reference (not a member name after `.` / `?.`, nor an object literal key).
fn is_reference(toks: &[Tok<'_>], k: usize) -> bool {
    let before = k.checked_sub(1).map(|j| toks[j]);
    let after = toks.get(k + 1).copied();
    let member = matches!(before, Some(Tok::Punct(b'.', _)));
    let key = matches!(before, Some(Tok::Punct(b'{' | b',', _)))
        && matches!(after, Some(Tok::Punct(b':', _)));
    !member && !key
}

/// How many `arguments` reads of the function whose source is `text` are its own (outside every
/// nested `function`), or `None` when the text names `class` or `super`, or cannot be delimited.
pub(crate) fn own_reads(text: &str) -> Option<usize> {
    let toks = tokens(text)?;
    // The function's own `function` keyword (after `async`), which is not a nested one.
    let head = match toks.first() {
        Some(Tok::Word("function", _)) => Some(0),
        Some(Tok::Word("async", _)) if matches!(toks.get(1), Some(Tok::Word("function", _))) => {
            Some(1)
        }
        _ => None,
    };
    let mut own = 0;
    let mut k = 0;
    while k < toks.len() {
        let Tok::Word(word, _) = toks[k] else {
            k += 1;
            continue;
        };
        if !is_reference(&toks, k) {
            k += 1;
            continue;
        }
        match word {
            "class" | "super" => return None,
            "function" if Some(k) != head => {
                // `function name? ( params ) { body }`: the body's tokens belong to it.
                let open = (k + 1..toks.len()).find(|&j| matches!(toks[j], Tok::Punct(b'(', _)))?;
                let close = closing(&toks, open)?;
                if !matches!(toks.get(close + 1), Some(Tok::Punct(b'{', _))) {
                    return None;
                }
                let end = closing(&toks, close + 1)?;
                k = end + 1;
                continue;
            }
            "arguments" => own += 1,
            _ => {}
        }
        k += 1;
    }
    Some(own)
}

#[cfg(test)]
mod tests {
    use super::own_reads;

    #[test]
    fn strings_comments_and_regexes_are_not_code() {
        assert_eq!(
            own_reads("function f(x) { if (typeof x === 'function') return arguments.length; }"),
            Some(1)
        );
        assert_eq!(
            own_reads("function f() { // function arguments\n return 1; }"),
            Some(0)
        );
        assert_eq!(
            own_reads("function f() { return /function {/.test(`${arguments[0]} function`); }"),
            Some(1)
        );
        assert_eq!(own_reads("function f() { return 'class super'; }"), Some(0));
    }

    #[test]
    fn a_nested_function_owns_its_reads() {
        let t = "function (resolve) { function r() { if (typeof r === 'function') {} resolve(arguments); } }";
        assert_eq!(own_reads(t), Some(0));
        assert_eq!(
            own_reads(
                "function f() { const g = function () { return arguments; }; return arguments[0]; }"
            ),
            Some(1)
        );
        assert_eq!(
            own_reads("function f() { const g = () => arguments[0]; return g(); }"),
            Some(1)
        );
        assert_eq!(
            own_reads("async function f() { return arguments.length; }"),
            Some(1)
        );
    }

    #[test]
    fn member_names_and_keys_are_not_reads() {
        assert_eq!(
            own_reads("function f(o) { return o.arguments + ({ arguments: 1 }).arguments; }"),
            Some(0)
        );
        assert_eq!(own_reads("function f() { return { arguments }; }"), Some(1));
    }

    #[test]
    fn class_super_or_broken_text_has_no_answer() {
        assert_eq!(
            own_reads("function f() { class A {} return arguments; }"),
            None
        );
        assert_eq!(own_reads("function f() { return 'x; }"), None);
        assert_eq!(own_reads("function f() { function g( { } }"), None);
    }
}
