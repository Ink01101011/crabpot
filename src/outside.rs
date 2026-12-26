//! Text that comes from outside the compiled source (paths, folder names, configuration, arguments), where the
//! compiler writes it: into a generated module ([`comment_text`]) and onto the terminal ([`shown`]).

use crate::pyfmt;

/// Characters that reorder the text around them on a screen or have no width. Not the joiners (U+200C, U+200D), which
/// words of some languages need.
fn invisible(c: char) -> bool {
    matches!(c as u32, 0x061c | 0x200b | 0x200e..=0x200f | 0x202a..=0x202e | 0x2060..=0x2069)
}

/// `text` as it stands in a comment and in a double-quoted (or triple-quoted) string of a generated module: one line
/// of plain text, which a Python string reads back as `text`. Ordinary names stay as they are. The escapes are
/// `pyfmt::py_str`'s, and also: `#`, so that a name holds no directive for a linter or a type checker; the invisible
/// characters; and the `:` or `=` after `coding`, which Python reads in a file's first two lines (PEP 263).
pub fn comment_text(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '#' => out.push_str("\\x23"),
            ':' | '=' if out.ends_with("coding") => out.push_str(&format!("\\x{:02x}", c as u32)),
            c if invisible(c) => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => pyfmt::push_char(&mut out, c),
        }
    }
    out
}

/// `text` as a one-line message prints it: control characters, line separators and invisible characters as escapes,
/// anything else as it is.
pub fn shown(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        if c.is_control() || invisible(c) || matches!(c as u32, 0x2028 | 0x2029 | 0xfeff) {
            pyfmt::push_char(&mut out, c);
            if out.ends_with(c) {
                out.pop();
                out.push_str(&format!("\\u{:04x}", c as u32));
            }
        } else {
            out.push(c);
        }
    }
    out
}

/// `text` can be a whole comment line of a Python file: no control character or line separator, no `coding` cookie.
pub fn is_comment_line(text: &str) -> bool {
    text.starts_with('#')
        && !text.contains(|c: char| c.is_control() || matches!(c as u32, 0x2028 | 0x2029))
        && !text.contains("coding:")
        && !text.contains("coding=")
}

/// `name` is a Python name a module can import or define.
pub fn is_name(name: &str) -> bool {
    name.starts_with(|c: char| c == '_' || c.is_alphabetic())
        && name.chars().all(|c| c == '_' || c.is_alphanumeric())
        && !pyfmt::is_py_keyword(name)
}

/// `module` is what stands between `from` and `import`: names joined by dots, after any number of leading dots.
pub fn is_module(module: &str) -> bool {
    let rest = module.trim_start_matches('.');
    (rest.is_empty() && !module.is_empty()) || (!rest.is_empty() && rest.split('.').all(is_name))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ordinary_names_stay_as_they_are() {
        for name in [
            "src/a b/ok.ts",
            "ปู/é.ts",
            "a's/{x}/$y/%z.ts",
            "encoding/x.ts",
            "می\u{200c}خواهم.ts",
        ] {
            assert_eq!(comment_text(name), name);
            assert_eq!(shown(name), name);
        }
    }

    #[test]
    fn a_message_is_one_line_without_control_characters() {
        let text = "a\u{1b}[31m\u{7}\n\r\t\u{0}\u{9b}\u{202e}\u{2028}\\d";
        let want = "a\\x1b[31m\\x07\\n\\r\\t\\x00\\u009b\\u202e\\u2028\\d";
        assert_eq!(shown(text), want);
        assert_eq!(shown(want), want);
    }

    #[test]
    fn modules_and_names() {
        for m in [".", "..", "._rt", "rt", "a.b_c", "..a.b"] {
            assert!(is_module(m), "{m}");
        }
        for m in [
            "", "a b", "a.", "a..b", ".a-b", "a\nb", "a;b", "1a", "a.class",
        ] {
            assert!(!is_module(m), "{m}");
        }
    }
}
