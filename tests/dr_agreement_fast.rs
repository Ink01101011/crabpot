//! ADLC DR (#48), DR7 (AT1): the runtime's fast translator answers what the compiler's
//! `translate_regex` answers, on every pattern of the corpus below and for the flags `""`, `g`, `i`
//! and `gi`. Python is called once with the whole list.
mod dr_support;

/// X1-X4 (spec section 1).
const X: [&str; 4] = [
    r"^([0-9a-f]{40}|[0-9a-f]{64})$",
    r"^[A-Za-z0-9][A-Za-z0-9._-]*$",
    r"^sha256:[0-9a-f]{64}$",
    r"^\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}\.\d{3}Z$",
];

/// The regex strings of `tests/refusals.rs` (`regex_python_cannot_compile`,
/// `regex_range_out_of_order`, the `\B` case), `tests/j103_u6.rs` (`j103_u6_b6_twins_stay_refused`
/// and the `i` patterns around it), `tests/j103_ux3.rs` (the `regex_*` tests) and the
/// `regex_translation` unit test.
const FROM_TESTS: [&str; 74] = [
    // refusals.rs
    r"\B",
    "^[\u{1F600}-\u{1F602}]$",
    "[z-a]",
    "a{3,2}",
    "a**",
    "(?=a)*",
    "(a",
    r"[a-\d]",
    "a{99999}",
    "a{,2}",
    "{",
    "]",
    r"a\B",
    // j103_u6.rs
    "\u{17f}",
    r"\u212a",
    r"[\u0100-\u017f]",
    r"\xe9",
    "a",
    r"^https?:\/\/",
    "k",
    "s",
    "i",
    "[a-z]",
    "[^a-z]",
    r"\w",
    r"\W",
    r"\s",
    r"\S",
    "[Z-a]",
    ".",
    r"[\x41-\x5a]",
    r"\u006b",
    r"\bkelvin\b",
    // j103_ux3.rs: the refused and the accepted repeats
    "(a*|b)+",
    "(a*)?",
    "(a*)+",
    "(a|b*)*c",
    "((?:a*|b))+",
    "(a?){0,2}",
    "(a*?)+",
    "(?:a*|b)+",
    "(?:a*|b)*",
    "(?:a*|b){2,3}",
    r"(?:\s*|,)+",
    "(?:^|,)*x",
    "(?:a??)*",
    "(?:(?:a*|b))*",
    "(?:(?=a)|b)+",
    "(?:(a)|b)+",
    "(?:x(a)?)+",
    "((a)|b)*",
    "((a)b){2}",
    "(?:(a)b){1,}",
    "(?:a*|b){2}",
    "(?:a?)*b",
    "(?:a*)?b",
    "(a*){2}",
    "(a)+",
    "(a|b)*c",
    "(?:ab|a)*",
    "(?:x(a)?)?",
    "((a)b){1}",
    "(?:^|,)a",
    r"([a-z]+)(?:\.([a-z]+))?",
    r"(?:[a-z]+\.)*([a-z]+)",
    r"^(?: *(?:#[^\n]*)?(?:\n|$))*",
    // regex_translation (src/lower.rs)
    "^[A-Za-z]:",
    "a$",
    r"\d+",
    r"[\s]",
    "(?<n>a)",
    "^a.b$",
    "\u{1F600}",
    "[\u{1F600}]",
];

const TOKENS: [&str; 44] = [
    "a", "b", "0", "9", "_", "-", ",", ":", "/", "^", "$", ".", "|", "*", "+", "?", "(", ")", "[",
    "]", "{", "}", r"\d", r"\w", r"\s", r"\D", r"\W", r"\S", r"\b", r"\B", r"\n", r"\x41",
    r"\u0041", "(?:", "(?=", "(?!", "(?<=", "(?<!", "{2}", "{1,3}", "{2,}", "[a-c]", "[^0-9]",
    r"\u00e9",
];

/// 3,000 patterns of 1 to 8 tokens from the LCG of the plan, seed 48.
fn generated() -> Vec<String> {
    let mut x: u64 = 48;
    let mut next = || {
        x = x
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (x >> 33) as usize
    };
    (0..3000)
        .map(|_| {
            let count = 1 + next() % 8;
            (0..count).map(|_| TOKENS[next() % 44]).collect::<String>()
        })
        .collect()
}

fn hex(text: &str) -> String {
    text.bytes().map(|b| format!("{b:02x}")).collect()
}

#[test]
fn fast_translator_agrees() {
    let mut patterns: Vec<String> = X.iter().map(|p| p.to_string()).collect();
    patterns.extend(FROM_TESTS.iter().map(|p| p.to_string()));
    patterns.extend(generated());
    assert!(patterns.iter().all(|p| !p.contains('\0')));
    let flags = ["", "g", "i", "gi"];

    let mut expected = Vec::new();
    for pattern in &patterns {
        for f in flags {
            expected.push(match crabpot::regex_fast_translation(pattern, f) {
                Some(text) => format!("+{}", hex(&text)),
                None => "-".to_string(),
            });
        }
    }
    let accepted = expected.iter().filter(|e| e.starts_with('+')).count();
    assert!(
        accepted > 1000,
        "the corpus is too thin: {accepted} accepted"
    );
    assert!(
        expected.len() - accepted > 1000,
        "the corpus refuses too little"
    );

    let joined = patterns.join("\0");
    let code = format!(
        "patterns = bytes.fromhex('{}').decode('utf-8').split(chr(0))\n\
         for p in patterns:\n\
         \x20   for f in ('', 'g', 'i', 'gi'):\n\
         \x20       t = rt._js_regexp_fast_plan(p, f, None)\n\
         \x20       print('-' if t is None else '+' + t.encode('utf-8').hex())\n",
        hex(&joined)
    );
    let out = dr_support::rt(&code).unwrap_or_else(|stderr| panic!("python failed:\n{stderr}"));
    let got: Vec<&str> = out.lines().collect();
    assert_eq!(got.len(), expected.len());
    for (k, (g, e)) in got.iter().zip(&expected).enumerate() {
        assert_eq!(
            g,
            e,
            "pattern {:?} flags {:?}: python and rust differ",
            patterns[k / 4],
            flags[k % 4]
        );
    }
}
