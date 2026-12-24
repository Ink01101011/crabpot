//! J105-LM8b (J105-LMR5 M1; dictionary.md 2.7, R3): whether a file of the compile can make a Proxy. `Array.isArray` is
//! true of a Proxy of an array, which is no Python list. Where nothing can make one, the site is the test
//! `isinstance(x, list)`, and that test is what proves the list; else it is the call, which proves nothing.

use crate::Host;

/// `sources`: every module of the compile, whatever imports it (statically or not). A host's adapter
/// or row can only make one through the runtime's constructor, which it must name.
pub(crate) fn made(sources: &[(&str, &str)], host: &Host) -> bool {
    let named = |text: &str| text.contains("Proxy") || text.contains("_js_px");
    sources
        .iter()
        .any(|(_, text)| text.contains("Proxy") || escaped(text, "Proxy"))
        || host.adapter_source.as_deref().is_some_and(named)
        || host.dictionary.as_ref().is_some_and(|layer| {
            let rows = &layer.dictionary.meanings;
            rows.iter()
                .any(|row| !row.core && row.py.as_deref().is_some_and(named))
        })
}

/// A letter of `name` written as an escape (`Pr\u006fxy`).
pub(crate) fn escaped(text: &str, name: &str) -> bool {
    text.match_indices("\\u").any(|(at, _)| {
        let rest = &text[at + 2..];
        let hex = match rest.strip_prefix('{') {
            Some(braced) => braced.split('}').next(),
            None => rest.get(..4),
        };
        hex.and_then(|h| u32::from_str_radix(h, 16).ok())
            .and_then(char::from_u32)
            .is_some_and(|c| name.contains(c))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_proxy_is_seen_in_any_file_and_however_it_is_spelled() {
        let host = Host::default();
        let made = |texts: &[&str]| {
            let sources: Vec<(&str, &str)> = texts.iter().map(|t| ("a.ts", *t)).collect();
            super::made(&sources, &host)
        };
        assert!(!made(&["const a = '\\u00e9\\u{1F600}';", "export {};"]));
        assert!(made(&["export {};", "new Proxy([], {})"]));
        assert!(made(&["new Pr\\u006fxy([], {})"]));
        assert!(made(&["new Pr\\u{6F}xy([], {})"]));
        let adapter = Host {
            adapter_source: Some("def f(x):\n    return _js_px_new(x, {})\n".into()),
            ..Host::default()
        };
        assert!(super::made(&[("a.ts", "")], &adapter));
    }
}
