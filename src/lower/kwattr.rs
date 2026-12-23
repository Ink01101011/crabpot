//! J105-SY3 (q14): class members named like a Python keyword (`static from(...)`, `in(x)`, `get class()`,
//! a field `is`). The member's Python attribute keeps its JS name, which every runtime helper reads by
//! string (`_js_get(o, "from")`, `_js_invoke(o, "in")`, `_js_own`); only the places the lowering writes
//! it as Python syntax cannot spell it, and are rewritten here, after the module is lowered:
//!
//! - `def from(...)` in a class body is `def _jsk_from(...)` (`@from.setter` is `@_jsk_from.setter`);
//!   after the class block, `setattr(C, "from", C.__dict__["_jsk_from"]); delattr(C, "_jsk_from")`
//!   moves the function (or the `staticmethod` / `property` the decorators made) to its JS name.
//! - `X.from = v` as a statement is `setattr(X, "from", v)`; any other `X.from` is
//!   `getattr(X, "from")`, `X` the atom before the dot (names, dots and balanced brackets).
//!
//! Any other spelling (an augmented assignment, `del`, an atom that cannot be delimited) is not
//! rewritten: the caller refuses the member by name, as before.

use crate::pyfmt::is_py_keyword;

/// The module's code with every keyword attribute rewritten (`None` when it has none), or the
/// first keyword it could not rewrite.
pub(crate) fn rewrite(code: &str) -> Result<Option<String>, String> {
    if !has_keyword_attr(code) {
        return Ok(None);
    }
    let mut lines: Vec<String> = code.split('\n').map(str::to_string).collect();
    rename_defs(&mut lines);
    let mut out = Vec::with_capacity(lines.len());
    for line in lines {
        out.push(rewrite_line(&line)?);
    }
    let code = out.join("\n");
    match first_keyword_attr(&code) {
        Some(word) => Err(word),
        None => Ok(Some(code)),
    }
}

fn has_keyword_attr(code: &str) -> bool {
    first_keyword_attr(code).is_some()
        || code
            .lines()
            .any(|l| def_keyword(l).is_some() || setter_keyword(l).is_some())
}

/// The code outside string literals and comments, as `(byte offset, char)` pairs per line state.
/// `mask[i]` is true where byte `i` is code.
fn code_mask(line: &str, state: &mut Option<&'static str>) -> Vec<bool> {
    // Byte-wise: every byte this looks at (quotes, `#`, `\\`) is ASCII, and no `&str` is sliced,
    // so a multi-byte character in a string is stepped over one byte at a time.
    let bytes = line.as_bytes();
    let mut mask = vec![false; bytes.len()];
    let mut i = 0;
    while i < bytes.len() {
        let rest = &bytes[i..];
        if let Some(close) = *state {
            if rest.starts_with(close.as_bytes()) {
                i += close.len();
                *state = None;
            } else if bytes[i] == b'\\' {
                i += 2;
            } else {
                i += 1;
            }
            continue;
        }
        // A string prefix (r, b, f, u and pairs) is code; the quote opens the literal.
        if rest.starts_with(b"\"\"\"") {
            *state = Some("\"\"\"");
            i += 3;
        } else if rest.starts_with(b"\'\'\'") {
            *state = Some("\'\'\'");
            i += 3;
        } else if bytes[i] == b'"' {
            *state = Some("\"");
            i += 1;
        } else if bytes[i] == b'\'' {
            *state = Some("\'");
            i += 1;
        } else if bytes[i] == b'#' {
            break;
        } else {
            mask[i] = true;
            i += 1;
        }
    }
    // A one-line quote never spans lines in generated code.
    if matches!(*state, Some("\"") | Some("\'")) {
        *state = None;
    }
    mask
}

fn is_ident(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// The keyword word that starts at byte `at` of `line`, when it is a whole identifier.
fn word_at(line: &str, at: usize) -> Option<&str> {
    let rest = &line[at..];
    let end = rest.find(|c: char| !is_ident(c)).unwrap_or(rest.len());
    let word = &rest[..end];
    (!word.is_empty() && is_py_keyword(word)).then_some(word)
}

fn first_keyword_attr(code: &str) -> Option<String> {
    let mut state = None;
    for line in code.split('\n') {
        let mask = code_mask(line, &mut state);
        for (i, b) in line.bytes().enumerate() {
            if b == b'.'
                && mask[i]
                && i + 1 < line.len()
                && mask[i + 1]
                && let Some(word) = word_at(line, i + 1)
                && !line[..i].ends_with(|c: char| c.is_ascii_digit())
            {
                return Some(word.to_string());
            }
        }
    }
    None
}

/// `<indent>def <kw>(` or `<indent>async def <kw>(`: the keyword.
fn def_keyword(line: &str) -> Option<(usize, &str, usize)> {
    let indent = line.len() - line.trim_start().len();
    let trimmed = &line[indent..];
    let after = trimmed
        .strip_prefix("def ")
        .or_else(|| trimmed.strip_prefix("async def "))?;
    let at = line.len() - after.len();
    let end = after.find('(')?;
    let word = &after[..end];
    is_py_keyword(word).then_some((indent, word, at))
}

/// `<indent>@<kw>.setter` / `.deleter`: the keyword.
fn setter_keyword(line: &str) -> Option<&str> {
    let trimmed = line.trim_start().strip_prefix('@')?;
    let (word, rest) = trimmed.split_once('.')?;
    (is_py_keyword(word) && (rest == "setter" || rest == "deleter")).then_some(word)
}

fn indent_of(line: &str) -> usize {
    line.len() - line.trim_start().len()
}

/// The line after the block that starts at `at` (indented deeper than `indent`), backed over blank
/// lines.
fn block_end(lines: &[String], at: usize, indent: usize) -> usize {
    let mut end = at + 1;
    while end < lines.len() {
        let l = &lines[end];
        if !l.trim().is_empty() && indent_of(l) <= indent {
            break;
        }
        end += 1;
    }
    while end > at + 1 && lines[end - 1].trim().is_empty() {
        end -= 1;
    }
    end
}

/// `def <kw>(` in a class body is `def _jsk_<kw>(`; after the class block, one line per name moves
/// the binding to the JS name: `setattr(C, "kw", C.__dict__["_jsk_kw"]); delattr(C, "_jsk_kw")`.
fn rename_defs(lines: &mut Vec<String>) {
    // (class line, class indent, class name, words)
    let mut classes: Vec<(usize, usize, String, Vec<String>)> = Vec::new();
    for at in 0..lines.len() {
        if let Some(word) = setter_keyword(&lines[at]).map(str::to_string) {
            lines[at] = lines[at].replacen(&format!("@{word}."), &format!("@_jsk_{word}."), 1);
        }
        let Some((indent, word, start)) =
            def_keyword(&lines[at]).map(|(i, w, s)| (i, w.to_string(), s))
        else {
            continue;
        };
        // The enclosing class: the nearest line above, indented less, that opens a class.
        let mut k = at;
        let class = loop {
            if k == 0 {
                break None;
            }
            k -= 1;
            let l = &lines[k];
            if l.trim().is_empty() || indent_of(l) >= indent {
                continue;
            }
            let t = l.trim_start();
            if t.starts_with('@') {
                continue;
            }
            break t.strip_prefix("class ").map(|rest| {
                let end = rest.find(['(', ':']).unwrap_or(rest.len());
                (k, indent_of(l), rest[..end].to_string())
            });
        };
        let Some((cline, cindent, cname)) = class else {
            continue;
        };
        let line = &lines[at];
        lines[at] = format!(
            "{}_jsk_{word}{}",
            &line[..start],
            &line[start + word.len()..]
        );
        match classes.iter_mut().find(|c| c.0 == cline) {
            Some(c) => {
                if !c.3.contains(&word) {
                    c.3.push(word);
                }
            }
            None => classes.push((cline, cindent, cname, vec![word])),
        }
    }
    // Insert from the last class up, so earlier line numbers stay valid.
    classes.sort_by_key(|c| std::cmp::Reverse(c.0));
    for (cline, cindent, cname, words) in classes {
        let end = block_end(lines, cline, cindent);
        let pad = " ".repeat(cindent);
        for (n, word) in words.iter().enumerate() {
            lines.insert(
                end + n,
                format!(
                    "{pad}setattr({cname}, \"{word}\", {cname}.__dict__[\"_jsk_{word}\"]); delattr({cname}, \"_jsk_{word}\")"
                ),
            );
        }
    }
}

/// The start of the atom that ends right before byte `dot` (names, dots, balanced brackets), when
/// it is all code.
fn atom_start(line: &str, dot: usize, mask: &[bool]) -> Option<usize> {
    let bytes = line.as_bytes();
    let mut i = dot;
    loop {
        if i == 0 {
            break;
        }
        let b = bytes[i - 1];
        if !mask[i - 1] {
            // Inside a string: only a whole literal right before a bracket could be part of the
            // atom; treat it as the atom's end.
            break;
        }
        if b == b')' || b == b']' {
            let (open, close) = if b == b')' {
                (b'(', b')')
            } else {
                (b'[', b']')
            };
            let mut depth = 0usize;
            let mut j = i;
            loop {
                if j == 0 {
                    return None;
                }
                j -= 1;
                if !mask[j] {
                    continue;
                }
                if bytes[j] == close {
                    depth += 1;
                } else if bytes[j] == open {
                    depth -= 1;
                    if depth == 0 {
                        break;
                    }
                }
            }
            i = j;
            continue;
        }
        let c = line[..i].chars().next_back()?;
        if is_ident(c) || c == '.' {
            i -= c.len_utf8();
            continue;
        }
        break;
    }
    (i < dot
        && line[i..dot]
            .chars()
            .next()
            .is_some_and(|c| is_ident(c) || c == '(' || c == '['))
    .then_some(i)
}

fn rewrite_line(line: &str) -> Result<String, String> {
    let mut line = line.to_string();
    loop {
        let mut state = None;
        let mask = code_mask(&line, &mut state);
        let Some(dot) = line.bytes().enumerate().position(|(i, b)| {
            b == b'.'
                && mask[i]
                && i + 1 < line.len()
                && mask[i + 1]
                && word_at(&line, i + 1).is_some()
                && !line[..i].ends_with(|c: char| c.is_ascii_digit())
        }) else {
            return Ok(line);
        };
        let word = word_at(&line, dot + 1).expect("found above").to_string();
        let Some(start) = atom_start(&line, dot, &mask) else {
            return Err(word);
        };
        let atom = line[start..dot].to_string();
        let after = dot + 1 + word.len();
        let indent = line.len() - line.trim_start().len();
        let rest = &line[after..];
        if start == indent
            && let Some(value) = rest.strip_prefix(" = ")
        {
            line = format!("{}setattr({atom}, \"{word}\", {value})", " ".repeat(indent));
            continue;
        }
        let trimmed = rest.trim_start();
        if trimmed.starts_with('=') && !trimmed.starts_with("==")
            || [
                "+=", "-=", "*=", "/=", "%=", "&=", "|=", "^=", "<<=", ">>=", "**=", "//=", "@=",
                ":=",
            ]
            .iter()
            .any(|op| trimmed.starts_with(op))
        {
            return Err(word);
        }
        line = format!(
            "{}getattr({atom}, \"{word}\"){}",
            &line[..start],
            &line[after..]
        );
    }
}

#[cfg(test)]
mod tests {
    use super::rewrite;

    #[test]
    fn defs_reads_and_writes() {
        let code = "class _C(_JsObject):\n    def __init__(self):\n        self.is = 1\n\n    @staticmethod\n    def from(s):\n        return _C.from(s)\n\n    @property\n    def class(self):\n        return \"a.in\"\n\n    @class.setter\n    def class(self, v):\n        pass\n\n\nx = super(_C, self).in(f(a.b)[0].not)\n";
        let want = "class _C(_JsObject):\n    def __init__(self):\n        setattr(self, \"is\", 1)\n\n    @staticmethod\n    def _jsk_from(s):\n        return getattr(_C, \"from\")(s)\n\n    @property\n    def _jsk_class(self):\n        return \"a.in\"\n\n    @_jsk_class.setter\n    def _jsk_class(self, v):\n        pass\nsetattr(_C, \"from\", _C.__dict__[\"_jsk_from\"]); delattr(_C, \"_jsk_from\")\nsetattr(_C, \"class\", _C.__dict__[\"_jsk_class\"]); delattr(_C, \"_jsk_class\")\n\n\nx = getattr(super(_C, self), \"in\")(getattr(f(a.b)[0], \"not\"))\n";
        assert_eq!(rewrite(code).unwrap().unwrap(), want);
    }

    #[test]
    fn an_augmented_write_is_refused() {
        assert_eq!(rewrite("self.from += 1\n"), Err("from".to_string()));
    }

    #[test]
    fn text_outside_ascii_is_stepped_over() {
        let code = "x = \"a…b.in\"  # é.from\nclass _K:\n    def in(self):\n        return \"ü\" + self.is\n";
        let want = "x = \"a…b.in\"  # é.from\nclass _K:\n    def _jsk_in(self):\n        return \"ü\" + getattr(self, \"is\")\nsetattr(_K, \"in\", _K.__dict__[\"_jsk_in\"]); delattr(_K, \"_jsk_in\")\n";
        assert_eq!(rewrite(code).unwrap().unwrap(), want);
    }

    #[test]
    fn a_string_is_left_alone() {
        let code = "x = \"o.from(1)\"\n";
        assert_eq!(rewrite(code).unwrap(), None);
    }
}
