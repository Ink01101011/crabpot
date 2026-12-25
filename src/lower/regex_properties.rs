//! J105-GY3: `\p{...}` and `\P{...}` in a regex literal, written as the code points they stand for.
//!
//! The runtime knows no properties: Python's Unicode data differs by version and from Node's. So the compiler puts
//! the ranges of `regex_properties.txt` (made with Node 26.13.0) in the place of the escape: a class of its own
//! (`[\u00ad\u0600-\u0605...]`), or, inside a class, more members of it. `\P` is the ranges of all the other code
//! points, not a negated class: under `iu` a class matches a character when any character of the same case folding
//! is in it, so `\P{Lu}` matches `A` (`a` is no `Lu`) where `[^\p{Lu}]` does not.
//!
//! The literal's `source` stays as it was written (`program_lines`).

use crate::pyfmt::py_str;

/// The first and the last code point of each range, ascending, with a gap between any two.
type Ranges = Vec<(u32, u32)>;

const LAST: u32 = 0x10_FFFF;

/// The code points of the property an escape names between its braces (`L`, `Script=Thai`, `Alphabetic`), if the
/// table holds it.
fn property(named: &str) -> Option<Ranges> {
    let (kinds, name): (&[&str], &str) = match named.split_once('=') {
        Some(("General_Category" | "gc", value)) => (&["gc"], value),
        Some(("Script" | "sc", value)) => (&["sc"], value),
        Some(("Script_Extensions" | "scx", value)) => (&["scx"], value),
        Some(_) => return None,
        None => (&["gc", "b"], named),
    };
    let ranges = include_str!("regex_properties.txt")
        .lines()
        .find_map(|line| {
            let mut fields = line.split(' ');
            let kind = fields.next()?;
            let names = fields.next()?;
            (kinds.contains(&kind) && names.split(',').any(|n| n == name))
                .then(|| fields.next())
                .flatten()
        })?;
    let mut at = 0;
    let number = |text: &str| u32::from_str_radix(text, 36).expect("a number of the table");
    let read = |range: &str| {
        let (gap, more) = range.split_once('.').unwrap_or((range, "0"));
        let first = at + number(gap);
        let last = first + number(more);
        at = last + 1;
        (first, last)
    };
    Some(ranges.split(',').map(read).collect())
}

/// Every code point `ranges` leave out.
fn complement(ranges: &Ranges) -> Ranges {
    let mut out = Vec::new();
    let mut at = 0;
    for &(first, last) in ranges {
        if at < first {
            out.push((at, first - 1));
        }
        at = last + 1;
    }
    if at <= LAST {
        out.push((at, LAST));
    }
    out
}

/// `ranges` as members of a class, all escapes, so that no neighbour reads one as syntax. A surrogate has braces:
/// `\ud800` before a written `\udc00` would be one character.
fn members(ranges: &Ranges) -> String {
    let one = |cp: u32| match cp {
        0xD800..=0xDFFF | 0x1_0000.. => format!("\\u{{{cp:x}}}"),
        _ => format!("\\u{cp:04x}"),
    };
    let range = |&(first, last): &(u32, u32)| match last - first {
        0 => one(first),
        _ => format!("{}-{}", one(first), one(last)),
    };
    ranges.iter().map(range).collect()
}

/// The pattern `source` of a literal with the flag `u`, each property escape written out; `None` when the table does
/// not hold one of them.
pub(super) fn expand(source: &str) -> Option<String> {
    let mut out = String::with_capacity(source.len());
    let mut in_class = false;
    let mut rest = source;
    while let Some(c) = rest.chars().next() {
        let mut taken = c.len_utf8();
        if c == '\\' {
            let kind = rest[1..].chars().next()?;
            taken += kind.len_utf8();
            if matches!(kind, 'p' | 'P') {
                let body = rest[taken..].strip_prefix('{')?;
                let end = body.find('}')?;
                let mut ranges = property(&body[..end])?;
                if kind == 'P' {
                    ranges = complement(&ranges);
                }
                let members = members(&ranges);
                out += &if in_class {
                    members
                } else {
                    format!("[{members}]")
                };
                rest = &body[end + 1..];
                continue;
            }
        } else if c == '[' {
            in_class = true;
        } else if c == ']' {
            in_class = false;
        }
        out.push_str(&rest[..taken]);
        rest = &rest[taken..];
    }
    Some(out)
}

/// The module's lines that bind `_JS_REP_<index>`, the shared program of a literal. One whose properties were written
/// out (`expanded`) runs the program of that pattern under its own `source`; one the runtime refuses stays the refusal.
pub(super) fn program_lines(
    index: usize,
    source: &str,
    flags: &str,
    expanded: Option<&str>,
) -> String {
    let name = format!("_JS_REP_{index}");
    let mut lines = format!(
        "{name} = _js_regexp_program_literal({}, {})\n",
        py_str(expanded.unwrap_or(source)),
        py_str(flags)
    );
    if expanded.is_some() {
        lines += &format!(
            "if isinstance({name}, _JsRegExpProgram):\n    {name} = _JsRegExpProgram({}, {}, {name}.ast, {name}.fast, {name}.engine)\n",
            py_str(source),
            py_str(flags)
        );
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The premise of `property`: the 30 categories hold every code point once, and every name reads as ranges with
    /// a gap between any two.
    #[test]
    fn the_categories_are_a_partition_of_the_code_points() {
        let mut all = Vec::new();
        for line in include_str!("regex_properties.txt").lines().skip(1) {
            let fields: Vec<&str> = line.split(' ').collect();
            for name in fields[1].split(',') {
                let named = match fields[0] {
                    "b" => name.to_string(),
                    kind => format!("{kind}={name}"),
                };
                let ranges = property(&named).expect(&named);
                assert!(ranges.iter().all(|r| r.0 <= r.1 && r.1 <= LAST), "{named}");
                assert!(ranges.windows(2).all(|w| w[0].1 + 1 < w[1].0), "{named}");
            }
            let short = fields[1].split(',').next().unwrap();
            if fields[0] == "gc" && short.len() == 2 && short != "LC" {
                all.extend(property(short).unwrap());
            }
        }
        all.sort_unstable();
        assert_eq!((all[0].0, all[all.len() - 1].1), (0, LAST));
        assert!(all.windows(2).all(|w| w[0].1 + 1 == w[1].0));
    }

    #[test]
    fn an_escape_becomes_ranges() {
        let expand = |s| expand(s).unwrap();
        assert_eq!(expand(r"a\p{Zl}+"), r"a[\u2028]+");
        assert_eq!(expand(r"[^\]\p{Zl}-]\\p{2}"), r"[^\]\u2028-]\\p{2}");
        assert_eq!(expand(r"\P{Any}|[^\P{Any}]"), "[]|[^]");
        assert_eq!(expand(r"\p{Cs}"), r"[\u{d800}-\u{dfff}]");
        assert_eq!(expand(r"\P{ASCII}"), r"[\u0080-\u{10ffff}]");
        assert_eq!(super::expand(r"\p{Script=Hrkt}"), None);
    }
}
