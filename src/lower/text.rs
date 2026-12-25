//! source and Python text helpers (split out of `src/lower.rs` by J105-LS; no logic changed).

use super::*;

/// ADLC B3 (#27), R2.12: the text V8 prints for a destructured source in its TypeError: a name,
/// `null`, or a chain of `.name` reads of one (a type assertion `!` is erased). Anything else
/// (a call prints `f(...)`, an index `x[0]`, an operator its own form) is not modelled.
pub(super) fn printable_source(e: &Expression<'_>) -> Option<String> {
    match e {
        Expression::Identifier(id) => Some(id.name.to_string()),
        Expression::NullLiteral(_) => Some("null".to_string()),
        Expression::StaticMemberExpression(m) if !m.optional => Some(format!(
            "{}.{}",
            printable_source(&m.object)?,
            m.property.name
        )),
        Expression::TSNonNullExpression(n) => printable_source(&n.expression),
        Expression::ParenthesizedExpression(p) => printable_source(&p.expression),
        _ => None,
    }
}

/// J105-SCX (SCR B3): an expression's source as V8's CallPrinter prints it in a destructuring
/// TypeError (`'{}'`, `'{(intermediate value)}'`, `'[1,"x"]'`, `'K.x'`, `'mk(...)'`, `'"s"'`),
/// for the forms recorded against Node v26.13.0; None for any other form.
pub(super) fn v8_render(e: &Expression<'_>) -> Option<String> {
    match e {
        Expression::Identifier(id) => Some(id.name.to_string()),
        // J105-SCX (n32): `this.store`, `this.pooled(...)` (recorded against Node v26.13.0).
        Expression::ThisExpression(_) => Some("this".to_string()),
        Expression::NullLiteral(_) => Some("null".to_string()),
        Expression::BooleanLiteral(b) => Some(b.value.to_string()),
        Expression::NumericLiteral(n) => {
            let v = n.value;
            (v.is_finite() && v.fract() == 0.0 && v.abs() < 1e15)
                .then(|| format!("{}", v as i64))
                .or_else(|| {
                    let s = format!("{v}");
                    (v.is_finite()
                        && v.abs() >= 1e-6
                        && v.abs() < 1e15
                        && s.parse::<f64>() == Ok(v))
                    .then_some(s)
                })
        }
        Expression::StringLiteral(s) => s.value.as_str().map(|v| format!("\"{v}\"")),
        Expression::TemplateLiteral(t) if t.expressions.is_empty() && t.quasis.len() == 1 => t
            .quasis[0]
            .value
            .cooked
            .as_ref()
            .and_then(|v| v.as_str())
            .map(|v| format!("\"{v}\"")),
        Expression::UnaryExpression(u)
            if u.operator == UnaryOperator::UnaryNegation
                && matches!(u.argument, Expression::NumericLiteral(_)) =>
        {
            Some(format!("-{}", v8_render(&u.argument)?))
        }
        Expression::ObjectExpression(o) => Some(if o.properties.is_empty() {
            "{}".to_string()
        } else {
            "{(intermediate value)}".to_string()
        }),
        Expression::ArrayExpression(a) => {
            let mut items = Vec::new();
            for element in &a.elements {
                items.push(v8_render(element.as_expression()?)?);
            }
            Some(format!("[{}]", items.join(",")))
        }
        Expression::StaticMemberExpression(m) if !m.optional => {
            Some(format!("{}.{}", v8_render(&m.object)?, m.property.name))
        }
        Expression::ComputedMemberExpression(m) if !m.optional => match &m.expression {
            Expression::StringLiteral(k) => {
                Some(format!("{}.{}", v8_render(&m.object)?, k.value.as_str()?))
            }
            _ => None,
        },
        Expression::CallExpression(c) if !c.optional => {
            Some(format!("{}(...)", v8_render(&c.callee)?))
        }
        Expression::ChainExpression(_) | Expression::NewExpression(_) => {
            Some("(intermediate value)".to_string())
        }
        Expression::TSNonNullExpression(n) => v8_render(&n.expression),
        Expression::TSAsExpression(a) => v8_render(&a.expression),
        Expression::TSSatisfiesExpression(a) => v8_render(&a.expression),
        Expression::ParenthesizedExpression(p) => v8_render(&p.expression),
        _ => None,
    }
}

/// A non-computed property key's name (`a`, `'a'`), if it is a plain one.
pub(super) fn property_key_name(key: &PropertyKey<'_>) -> Option<String> {
    match key {
        PropertyKey::StaticIdentifier(id) => Some(id.name.to_string()),
        PropertyKey::StringLiteral(s) => s.value.as_str().map(str::to_string),
        _ => None,
    }
    .filter(|name| {
        let mut chars = name.chars();
        chars
            .next()
            .is_some_and(|c| c.is_ascii_alphabetic() || c == '_' || c == '$')
            && chars.all(|c| c.is_ascii_alphanumeric() || c == '_')
            && !name.contains('$')
    })
}

/// The names `text` spells outside its plain string literals (`"..."`, as `py_str` writes them;
/// a prefixed one, `f"..."`, is read whole: it may run code).
pub(super) fn identifiers(text: &str) -> Vec<String> {
    let mut code = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    let mut prev = ' ';
    while let Some(c) = chars.next() {
        if c == '"' && !(prev.is_ascii_alphanumeric() || prev == '_') {
            while let Some(d) = chars.next() {
                match d {
                    '\\' => {
                        chars.next();
                    }
                    '"' => break,
                    _ => {}
                }
            }
            code.push(' ');
            prev = ' ';
            continue;
        }
        code.push(c);
        prev = c;
    }
    // J105-MSX (MSR B3): a non-ASCII character outside a string is part of an identifier (a
    // name such as `ｓｕｍ`, which Python reads as `sum`).
    code.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_' || !c.is_ascii()))
        .filter(|w| w.chars().next().is_some_and(|c| !c.is_ascii_digit()))
        .map(str::to_string)
        .collect()
}

pub(super) fn uses_ident(code: &str, name: &str) -> bool {
    let ident = |c: char| c.is_ascii_alphanumeric() || c == '_';
    code.match_indices(name).any(|(at, _)| {
        let before = code[..at].chars().next_back();
        let after = code[at + name.len()..].chars().next();
        !before.is_some_and(ident) && !after.is_some_and(ident)
    })
}

/// `code` is one call: its first `(` is closed by its last character.
pub(super) fn balanced_call(code: &str) -> bool {
    let Some(open) = code.find('(') else {
        return false;
    };
    let mut depth = 0i32;
    let mut quote: Option<char> = None;
    let mut escaped = false;
    for (i, c) in code.char_indices().skip_while(|(i, _)| *i < open) {
        if let Some(q) = quote {
            if escaped {
                escaped = false;
            } else if c == '\\' {
                escaped = true;
            } else if c == q {
                quote = None;
            }
            continue;
        }
        match c {
            '"' | '\'' => quote = Some(c),
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' => {
                depth -= 1;
                if depth == 0 {
                    return i + 1 == code.len();
                }
            }
            _ => {}
        }
    }
    false
}

/// J103-U4: whether `code` holds `name` as a whole Python identifier.
/// `name` appears in the Python `code` as a bare identifier (not an attribute, `.name`).
pub(super) fn reads_bare_name(code: &str, name: &str) -> bool {
    let word = |c: char| c.is_alphanumeric() || c == '_';
    code.match_indices(name).any(|(at, _)| {
        !code[..at]
            .chars()
            .next_back()
            .is_some_and(|c| word(c) || c == '.')
            && !code[at + name.len()..].chars().next().is_some_and(word)
    })
}

pub(super) fn mentions(code: &str, name: &str) -> bool {
    let word = |c: char| c.is_alphanumeric() || c == '_';
    code.match_indices(name).any(|(at, _)| {
        !code[..at].chars().next_back().is_some_and(word)
            && !code[at + name.len()..].chars().next().is_some_and(word)
    })
}

/// ADLC B3 (#27): how many times `name` stands as a whole JS identifier token in `text` (a
/// string, a comment or a property of that spelling counts too: the test errs toward refusing).
pub(super) fn word_count(text: &str, name: &str) -> usize {
    let ident = |c: char| c.is_alphanumeric() || c == '_' || c == '$';
    text.match_indices(name)
        .filter(|(at, _)| {
            !text[..*at].chars().next_back().is_some_and(ident)
                && !text[at + name.len()..].chars().next().is_some_and(ident)
        })
        .count()
}

/// J105-SCX (SCR M1): `text` (an expression's source) reads `name` as an identifier reference:
/// a whole token outside string literals, template text and comments, that is not a member name
/// (after `.` or `?.`) nor an object literal's key (after `{` or `,` and before `:`). A key of a
/// method, a computed member, or a name in a nested function still counts (the test errs toward
/// refusing).
pub(super) fn reads_ident(text: &str, name: &str) -> bool {
    !ident_refs(text, name).is_empty()
}

/// J105-SCX: where (byte offsets in `text`) `reads_ident` finds `name` read.
pub(super) fn ident_refs(text: &str, name: &str) -> Vec<usize> {
    let mut found = Vec::new();
    let b = text.as_bytes();
    let ident = |c: u8| c.is_ascii_alphanumeric() || c == b'_' || c == b'$' || c >= 0x80;
    // The byte before `i` that is not white space, and the one from `j` on.
    let prev = |i: usize| {
        b[..i]
            .iter()
            .rev()
            .find(|c| !c.is_ascii_whitespace())
            .copied()
    };
    let next = |j: usize| b[j..].iter().find(|c| !c.is_ascii_whitespace()).copied();
    let mut depth_tpl: Vec<usize> = Vec::new(); // brace depth at each `${` opened in a template
    let mut braces = 0usize;
    let mut i = 0;
    let mut in_tpl = false;
    while i < b.len() {
        let c = b[i];
        if in_tpl {
            match c {
                b'\\' => i += 2,
                b'`' => {
                    in_tpl = false;
                    i += 1;
                }
                b'$' if b.get(i + 1) == Some(&b'{') => {
                    in_tpl = false;
                    depth_tpl.push(braces);
                    braces += 1;
                    i += 2;
                }
                _ => i += 1,
            }
            continue;
        }
        match c {
            b'\'' | b'"' => {
                i += 1;
                while i < b.len() && b[i] != c {
                    i += if b[i] == b'\\' { 2 } else { 1 };
                }
                i += 1;
            }
            b'`' => {
                in_tpl = true;
                i += 1;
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
                i += 2;
            }
            b'{' => {
                braces += 1;
                i += 1;
            }
            b'}' => {
                braces = braces.saturating_sub(1);
                if depth_tpl.last() == Some(&braces) {
                    depth_tpl.pop();
                    in_tpl = true;
                }
                i += 1;
            }
            _ if ident(c) => {
                let start = i;
                while i < b.len() && ident(b[i]) {
                    i += 1;
                }
                if &text[start..i] != name || b[start].is_ascii_digit() {
                    continue;
                }
                let before = prev(start);
                let member = before == Some(b'.');
                let key = matches!(before, Some(b'{') | Some(b',')) && next(i) == Some(b':');
                if !member && !key {
                    found.push(start);
                }
            }
            _ => i += 1,
        }
    }
    found
}

/// `word` appears in `line` as a whole identifier.
pub(super) fn has_word(line: &str, word: &str) -> bool {
    let ident = |c: char| c.is_ascii_alphanumeric() || c == '_';
    line.match_indices(word).any(|(at, _)| {
        !line[..at].chars().next_back().is_some_and(ident)
            && !line[at + word.len()..].chars().next().is_some_and(ident)
    })
}

/// J105-FM3: the index of the `)` that closes the `(` at `open` (brackets and string quotes
/// counted).
pub(super) fn balanced_close(line: &str, open: usize) -> Option<usize> {
    let mut depth = 0usize;
    let mut quote: Option<u8> = None;
    let bytes = line.as_bytes();
    let mut i = open;
    while i < bytes.len() {
        let c = bytes[i];
        match quote {
            Some(q) => {
                if c == b'\\' {
                    i += 1;
                } else if c == q {
                    quote = None;
                }
            }
            None => match c {
                b'"' | b'\'' => quote = Some(c),
                b'(' | b'[' | b'{' => depth += 1,
                b')' | b']' | b'}' => {
                    depth -= 1;
                    if depth == 0 {
                        return (c == b')').then_some(i);
                    }
                }
                _ => {}
            },
        }
        i += 1;
    }
    None
}
