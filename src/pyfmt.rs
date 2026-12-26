//! Python spelling: string literals, number literals and identifier names.

/// Python keywords: an identifier that spells one gets a trailing `_`.
const KEYWORDS: &[&str] = &[
    "False", "None", "True", "and", "as", "assert", "async", "await", "break", "class", "continue",
    "def", "del", "elif", "else", "except", "finally", "for", "from", "global", "if", "import",
    "in", "is", "lambda", "nonlocal", "not", "or", "pass", "raise", "return", "try", "while",
    "with", "yield",
];

/// Builtins the runtime support module calls. A MODULE-LEVEL name that spells one would shadow it
/// for the inlined helpers, so it gets a trailing `_` too. J105-FX2: a builtin the runtime reads
/// at call time that is NOT listed here (`map`, `sum`, `next`, `zip`, `format`, ...) is read
/// through its alias `_js_b_<name>`, bound once at the top of the runtime before any generated
/// code runs (`tests/fx2_builtin_aliases.rs` holds every runtime file to that), so a source name
/// that spells one keeps its name and shadows nothing. J89-2: so does a LOCAL (a parameter
/// above all): since J87 a function body itself spells `type(x) is str`, `len(xs)` and
/// `isinstance(...)` in its guarded entry and fast paths, so `weightOf(type: string, ...)` made
/// the guard call the string (`'str' object is not callable`).
const RUNTIME_BUILTINS: &[&str] = &[
    "BaseException",
    "Exception",
    "abs",
    "all",
    "any",
    "bool",
    "callable",
    "chr",
    "dict",
    "divmod",
    "enumerate",
    "float",
    "frozenset",
    "getattr",
    "hash",
    "id",
    "int",
    "isinstance",
    "iter",
    "len",
    "list",
    "max",
    "min",
    "object",
    "ord",
    "range",
    "repr",
    "reversed",
    "set",
    "setattr",
    "sorted",
    "str",
    "super",
    "type",
    "TypeError",
    "ValueError",
    // J105-FX1 row 6 (from J105-NKX): the emitted code names these too: the module `__getattr__`
    // raises `AttributeError` and package mode's import check `ImportError`. J105-FX2: `format`
    // is no longer here. The emitted `n.toString(16)` on an index calls `_js_b_format`, the
    // runtime's own alias of it, so a source `format` keeps its name (ms exports one).
    "AttributeError",
    "ImportError",
];

/// J105-NKX (NKR B1): names the emitted code binds itself, so a source name that Python reads as one
/// (`py_key`) gets a trailing `_` too. Every emitted method binds its instance as `self`, so a
/// method's local or parameter `self` (or `ｓｅｌｆ`, which Python reads as `self`) replaced the
/// instance, and a module-level `self` was hidden inside every method. No emitted code binds `cls`
/// (a static method is a `@staticmethod`), so `cls` stays free.
///
/// J105-LMF7: and the runtime's four public names. In a one-file output a source `function runLoop` or
/// `class JsRejected` replaced the runtime's, which its event loop calls and catches.
const RESERVED: &[&str] = &[
    "self",
    "JsNeverSettles",
    "JsRejected",
    "JsUnhandledRejection",
    "run_loop",
];

/// `camelCase` / `PascalCase` to `snake_case`. An all-caps name (`MAX_WIDTH`) is kept as written;
/// an acronym run stays one word (`parseJSONValue` -> `parse_json_value`).
pub fn snake_case(name: &str) -> String {
    let chars: Vec<char> = name.chars().collect();
    if chars
        .iter()
        .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || *c == '_')
        && chars.iter().any(|c| c.is_ascii_uppercase())
    {
        return name.to_string();
    }
    let mut out = String::new();
    for (i, &c) in chars.iter().enumerate() {
        if c.is_ascii_uppercase() {
            let prev = if i > 0 { Some(chars[i - 1]) } else { None };
            let next = chars.get(i + 1).copied();
            let boundary = match prev {
                Some(p) if p.is_ascii_lowercase() || p.is_ascii_digit() => true,
                Some(p) if p.is_ascii_uppercase() => next.is_some_and(|n| n.is_ascii_lowercase()),
                _ => false,
            };
            if boundary && !out.ends_with('_') {
                out.push('_');
            }
            out.push(c.to_ascii_lowercase());
        } else {
            out.push(c);
        }
    }
    out
}

/// J105-MSX (MSR B3): every name of Python's `builtins` module in Python 3.10 to 3.15 (the union of
/// `dir(builtins)` on 3.10.20, 3.12.13, 3.13.18, 3.14.10 and 3.15.2; 3.11's are all in 3.10's or
/// 3.12's), and the names every module's globals hold (`__file__`, `__cached__`,
/// `__builtins__`). An unbound module global of one of these names is not Python's `NameError`:
/// the read finds the builtin. Listed from `sorted(dir(builtins))` run on each of those Pythons.
const PY_BUILTINS: &[&str] = &[
    "ArithmeticError",
    "AssertionError",
    "AttributeError",
    "BaseException",
    "BaseExceptionGroup",
    "BlockingIOError",
    "BrokenPipeError",
    "BufferError",
    "BytesWarning",
    "ChildProcessError",
    "ConnectionAbortedError",
    "ConnectionError",
    "ConnectionRefusedError",
    "ConnectionResetError",
    "DeprecationWarning",
    "EOFError",
    "Ellipsis",
    "EncodingWarning",
    "EnvironmentError",
    "Exception",
    "ExceptionGroup",
    "False",
    "FileExistsError",
    "FileNotFoundError",
    "FloatingPointError",
    "FutureWarning",
    "GeneratorExit",
    "IOError",
    "ImportCycleError",
    "ImportError",
    "ImportWarning",
    "IndentationError",
    "IndexError",
    "InterruptedError",
    "IsADirectoryError",
    "KeyError",
    "KeyboardInterrupt",
    "LookupError",
    "MemoryError",
    "ModuleNotFoundError",
    "NameError",
    "None",
    "NotADirectoryError",
    "NotImplemented",
    "NotImplementedError",
    "OSError",
    "OverflowError",
    "PendingDeprecationWarning",
    "PermissionError",
    "ProcessLookupError",
    "PythonFinalizationError",
    "RecursionError",
    "ReferenceError",
    "ResourceWarning",
    "RuntimeError",
    "RuntimeWarning",
    "StopAsyncIteration",
    "StopIteration",
    "SyntaxError",
    "SyntaxWarning",
    "SystemError",
    "SystemExit",
    "TabError",
    "TimeoutError",
    "True",
    "TypeError",
    "UnboundLocalError",
    "UnicodeDecodeError",
    "UnicodeEncodeError",
    "UnicodeError",
    "UnicodeTranslateError",
    "UnicodeWarning",
    "UserWarning",
    "ValueError",
    "Warning",
    "ZeroDivisionError",
    "_IncompleteInputError",
    "__build_class__",
    "__builtins__",
    "__cached__",
    "__debug__",
    "__doc__",
    "__file__",
    "__import__",
    "__lazy_import__",
    "__loader__",
    "__name__",
    "__package__",
    "__spec__",
    "abs",
    "aiter",
    "all",
    "anext",
    "any",
    "ascii",
    "bin",
    "bool",
    "breakpoint",
    "bytearray",
    "bytes",
    "callable",
    "chr",
    "classmethod",
    "compile",
    "complex",
    "copyright",
    "credits",
    "delattr",
    "dict",
    "dir",
    "divmod",
    "enumerate",
    "eval",
    "exec",
    "exit",
    "filter",
    "float",
    "format",
    "frozendict",
    "frozenset",
    "getattr",
    "globals",
    "hasattr",
    "hash",
    "help",
    "hex",
    "id",
    "input",
    "int",
    "isinstance",
    "issubclass",
    "iter",
    "len",
    "license",
    "list",
    "locals",
    "map",
    "max",
    "memoryview",
    "min",
    "next",
    "object",
    "oct",
    "open",
    "ord",
    "pow",
    "print",
    "property",
    "quit",
    "range",
    "repr",
    "reversed",
    "round",
    "sentinel",
    "set",
    "setattr",
    "slice",
    "sorted",
    "staticmethod",
    "str",
    "sum",
    "super",
    "tuple",
    "type",
    "vars",
    "zip",
];

/// `name` is, as Python reads it (`py_key`), a name a read of an unbound module global finds
/// anyway (`PY_BUILTINS`).
pub fn is_py_builtin(name: &str) -> bool {
    PY_BUILTINS.contains(&py_key(name).as_str())
}

/// `name` is a Python keyword (so it cannot be an attribute spelled `obj.name`). J105-NK1: as Python
/// reads it, in NFKC (`py_key`): a class `Ｎｏｎｅ` is `None` to Python.
pub fn is_py_keyword(name: &str) -> bool {
    KEYWORDS.contains(&py_key(name).as_str())
}

/// The Python name for a source binding. `module_level` adds the builtin guard; `private` adds the
/// leading underscore a non-exported module-level name carries.
///
/// J105-MA2 (C09): a source name with the compiler's reserved `_js` prefix (any case) is spelled
/// `_jsv<snake>` (`_jsFoo` -> `_jsv_js_foo`): every runtime and compiler name starts `_js_`,
/// `_Js`, `_JS`, `_jsu_`, `_jsn`, `_jsd_` or `_jsb`, and no other source name lowers to `_jsv`.
///
/// J105-NK1: each test reads the name as Python does, in NFKC (`py_key`): `_ｊｓ_get` is `_js_get`
/// to Python, `ｌｅｎ` is `len` and `Ｎｏｎｅ` is `None`. An ASCII name is its own key.
pub fn py_name(name: &str, module_level: bool, private: bool) -> String {
    if !py_spellable(name) {
        return hex_name(name);
    }
    let mut out = snake_case(name);
    if py_key(name).to_ascii_lowercase().starts_with("_js") {
        out.insert_str(0, "_jsv");
    }
    if private && !out.starts_with('_') {
        out.insert(0, '_');
    }
    let _ = module_level;
    reserve(&mut out);
    let key = py_key(&out);
    if KEYWORDS.contains(&key.as_str())
        || RUNTIME_BUILTINS.contains(&key.as_str())
        || RESERVED.contains(&key.as_str())
    {
        out.push('_');
    }
    out
}

/// J105-NGX (driver gate, semver `($0, from, ...) => ...`): `$` is a JavaScript identifier character and no
/// Python one. A name holding one is spelled `_jsx_` and the hex of its UTF-8 bytes (`$0` -> `_jsx_2430`):
/// one spelling per name, in the reserved `_js` space no other source name reaches.
fn hex_name(name: &str) -> String {
    let hex: String = name.bytes().map(|b| format!("{b:02x}")).collect();
    format!("_jsx_{hex}")
}

/// J105-LMF7: every character of the source name `name` is one the floor Python (3.11) takes in an
/// identifier. `$`, U+200D, `゛` and the letters of a Unicode newer than 14.0 are not: written as they
/// stand they were a Python SyntaxError. The characters come from `scripts/gen-idchars.mjs`.
fn py_spellable(name: &str) -> bool {
    if name.is_ascii() {
        return !name.contains('$');
    }
    let table = idchars();
    let held =
        |ranges: &[(char, char)], c: char| ranges.iter().any(|(a, b)| (*a..=*b).contains(&c));
    !name.contains('$')
        && !name.chars().any(|c| held(&table.1, c))
        && !name.chars().next().is_some_and(|c| held(&table.0, c))
}

/// The ranges of `src/pyfmt/idchars.txt`: rejected as the first character, rejected after it.
type IdChars = (Vec<(char, char)>, Vec<(char, char)>);

fn idchars() -> &'static IdChars {
    static TABLE: std::sync::OnceLock<IdChars> = std::sync::OnceLock::new();
    TABLE.get_or_init(|| {
        let mut table = (Vec::new(), Vec::new());
        let ch = |t: &str| {
            u32::from_str_radix(t, 16)
                .ok()
                .and_then(char::from_u32)
                .expect("a code point in idchars.txt")
        };
        for line in include_str!("pyfmt/idchars.txt").lines() {
            match line.split(' ').collect::<Vec<_>>()[..] {
                ["s", first, last] => table.0.push((ch(first), ch(last))),
                ["c", first, last] => table.1.push((ch(first), ch(last))),
                _ => {}
            }
        }
        table
    })
}

/// The runtime's names that do not start `_js` (in any case). `reserve` reads them here, so that a program with no
/// `_js` name does not pay for the scan of the runtime's text (`runtime_names`).
const RUNTIME_PLAIN: &[&str] = &["_ClassVar", "_Final", "_mypyc_attr"];

/// J105-LMF7: moves the Python name `out` into the reserved `_jsv` space when, as written, it is not the
/// source name's own to every reader:
/// - a name of the runtime (`const js_get` is `_js_get`, `class ClassVar` is `_ClassVar`), which the
///   generated code (and, in a one-file output, the runtime itself) would read instead of its own;
/// - a name with two leading underscores: inside a `class` body Python reads `__x` as `_C__x`
///   (`class _Node` was `__Node`), and `__name__`, `__all__`, `__class__`, `__debug__` are Python's.
fn reserve(out: &mut String) {
    let key = py_key(out);
    if key.starts_with("__")
        || RUNTIME_PLAIN.contains(&key.as_str())
        || (key.len() > 3
            && key.is_char_boundary(3)
            && key[..3].eq_ignore_ascii_case("_js")
            && crate::is_runtime_name(&key))
    {
        out.insert_str(0, "_jsv");
    }
}

/// A class's Python name: as written when exported, `_` + name otherwise (J86). J105-LMF7: a name Python
/// cannot spell, or reads as something else, is respelled as a function's is (`py_name`): `$Reg` is
/// `_jsx_24526567`, an exported `None`, `len` or `self` is `None_`, `len_`, `self_`. What JS sees
/// (`_js_name`) stays the source's name.
pub fn class_py_name(name: &str, exported: bool) -> String {
    if !py_spellable(name) {
        return hex_name(name);
    }
    let mut out = if exported {
        name.to_string()
    } else {
        format!("_{name}")
    };
    reserve(&mut out);
    let key = py_key(&out);
    if KEYWORDS.contains(&key.as_str())
        || PY_BUILTINS.contains(&key.as_str())
        || RESERVED.contains(&key.as_str())
    {
        out.push('_');
    }
    out
}

/// J105-NK1: the name Python reads for the identifier `py`, as a key. Python reads every identifier
/// in NFKC, so `ﬁx` and `fix`, `ｘ`, `𝐱` and `x`, `ſ` and `s`, `K` (U+212A) and `K`, `é` and `e` +
/// U+0301 each name one variable, where JavaScript keeps them apart. Two spellings name one Python
/// variable exactly when their keys are equal. The key is NFKD in the canonical order (two strings
/// have one NFKC exactly when they have one NFKD), from the table `scripts/gen-nfkc.py` writes out of
/// Python 3.15's `unicodedata` (Unicode 17.0) at build time; no Python runs. An ASCII name is its
/// own key.
pub fn py_key(py: &str) -> String {
    if py.is_ascii() {
        return py.to_string();
    }
    let tables = nfkc_tables();
    let mut out: Vec<char> = Vec::with_capacity(py.len());
    for c in py.chars() {
        let cp = c as u32;
        if (0xAC00..0xD7A4).contains(&cp) {
            // Unicode 3.12: a Hangul syllable is its leading, vowel and (if any) trailing jamo.
            let s = cp - 0xAC00;
            out.push(char::from_u32(0x1100 + s / 588).expect("a jamo"));
            out.push(char::from_u32(0x1161 + (s % 588) / 28).expect("a jamo"));
            if !s.is_multiple_of(28) {
                out.push(char::from_u32(0x11A7 + s % 28).expect("a jamo"));
            }
        } else if let Some(d) = tables.decomposition.get(&c) {
            out.extend_from_slice(d);
        } else {
            out.push(c);
        }
    }
    // The canonical order: each run of non-starters sorted, stably, by combining class.
    let class = |c: char| tables.combining_class(c);
    let mut i = 0;
    while i < out.len() {
        if class(out[i]) == 0 {
            i += 1;
            continue;
        }
        let start = i;
        while i < out.len() && class(out[i]) != 0 {
            i += 1;
        }
        out[start..i].sort_by_key(|c| class(*c));
    }
    out.into_iter().collect()
}

/// J105-LMX3: the identifier `py` as Python keeps it, in NFKC (a function's `__qualname__`): `py_key` with every
/// pair composed that Unicode composes.
pub fn py_nfkc(py: &str) -> String {
    if py.is_ascii() {
        return py.to_string();
    }
    let tables = nfkc_tables();
    let mut out: Vec<char> = Vec::with_capacity(py.len());
    // The last starter in `out`, and the class of the character after it that was kept last (0: none is between).
    let mut starter: Option<usize> = None;
    let mut before = 0;
    for c in py_key(py).chars() {
        let class = tables.combining_class(c);
        if let Some(at) = starter
            && (before < class || before == 0 && at + 1 == out.len())
            && let Some(composed) = tables.compose(out[at], c)
        {
            out[at] = composed;
            continue;
        }
        if class == 0 {
            starter = Some(out.len());
        }
        before = class;
        out.push(c);
    }
    out.into_iter().collect()
}

struct NfkcTables {
    decomposition: std::collections::HashMap<char, Vec<char>>,
    /// The pairs that compose.
    pairs: std::collections::HashMap<(char, char), char>,
    /// `(first, last, class)`, sorted, for every code point whose combining class is not 0.
    classes: Vec<(u32, u32, u8)>,
}

impl NfkcTables {
    fn compose(&self, first: char, second: char) -> Option<char> {
        // Unicode 3.12: a leading and a vowel jamo, or a syllable without a trailing one and that.
        let (a, b) = (first as u32, second as u32);
        if (0x1100..0x1113).contains(&a) && (0x1161..0x1176).contains(&b) {
            return char::from_u32(0xAC00 + ((a - 0x1100) * 21 + b - 0x1161) * 28);
        }
        let open = (0xAC00..0xD7A4).contains(&a) && (a - 0xAC00).is_multiple_of(28);
        if open && (0x11A8..0x11C3).contains(&b) {
            return char::from_u32(a + b - 0x11A7);
        }
        self.pairs.get(&(first, second)).copied()
    }

    fn combining_class(&self, c: char) -> u8 {
        let cp = c as u32;
        let i = self.classes.partition_point(|&(_, last, _)| last < cp);
        match self.classes.get(i) {
            Some(&(first, _, class)) if first <= cp => class,
            _ => 0,
        }
    }
}

/// The table `scripts/gen-nfkc.py` writes (`src/pyfmt/nfkc.txt`), read once.
fn nfkc_tables() -> &'static NfkcTables {
    static TABLES: std::sync::OnceLock<NfkcTables> = std::sync::OnceLock::new();
    TABLES.get_or_init(|| {
        let hex = |t: &str| u32::from_str_radix(t, 16).expect("a hex code point in nfkc.txt");
        let ch = |t: &str| char::from_u32(hex(t)).expect("a code point in nfkc.txt");
        let mut tables = NfkcTables {
            decomposition: std::collections::HashMap::new(),
            pairs: std::collections::HashMap::new(),
            classes: Vec::new(),
        };
        for line in include_str!("pyfmt/nfkc.txt").lines() {
            let mut fields = line.split(' ');
            match fields.next() {
                Some("d") => {
                    let key = ch(fields.next().expect("a code point"));
                    tables.decomposition.insert(key, fields.map(ch).collect());
                }
                Some("c") => {
                    let first = hex(fields.next().expect("a first code point"));
                    let last = hex(fields.next().expect("a last code point"));
                    let class = fields.next().expect("a class").parse().expect("a class");
                    tables.classes.push((first, last, class));
                }
                Some("p") => {
                    let mut next = || ch(fields.next().expect("a code point"));
                    let pair = (next(), next());
                    tables.pairs.insert(pair, next());
                }
                _ => {}
            }
        }
        tables
    })
}

/// J105-NK1: the Unicode version of `py_key`'s table.
pub fn py_key_unicode() -> &'static str {
    include_str!("pyfmt/nfkc.txt")
        .lines()
        .find_map(|line| line.strip_prefix("unicode "))
        .expect("nfkc.txt names its Unicode version")
}

/// A double-quoted Python string literal from UTF-16 code units, so a lone surrogate survives as
/// `\udxxx`. Non-ASCII printable characters are written as themselves (the file is UTF-8).
pub fn py_str_utf16(units: impl IntoIterator<Item = u16>) -> String {
    let mut out = String::from("\"");
    for decoded in char::decode_utf16(units) {
        match decoded {
            Ok(c) => push_char(&mut out, c),
            Err(err) => out.push_str(&format!("\\u{:04x}", err.unpaired_surrogate())),
        }
    }
    out.push('"');
    out
}

/// A double-quoted Python string literal from a Rust string.
pub fn py_str(text: &str) -> String {
    py_str_utf16(text.encode_utf16())
}

pub(crate) fn push_char(out: &mut String, c: char) {
    match c {
        '\\' => out.push_str("\\\\"),
        '"' => out.push_str("\\\""),
        '\n' => out.push_str("\\n"),
        '\r' => out.push_str("\\r"),
        '\t' => out.push_str("\\t"),
        c if (c as u32) < 0x20 || c as u32 == 0x7f => out.push_str(&format!("\\x{:02x}", c as u32)),
        c if matches!(c as u32, 0x80..=0x9f | 0x2028 | 0x2029 | 0xfeff) => {
            out.push_str(&format!("\\u{:04x}", c as u32))
        }
        c => out.push(c),
    }
}

/// A JS number literal as a Python literal: an integral value within 2^53 (2^53 itself included,
/// the number model's int range: `9007199254740993` rounds to it) is an `int`, -0 and anything
/// else a float spelled by Rust's shortest round-trip formatting. `None` for a non-finite value.
pub fn py_number(value: f64) -> Option<String> {
    if !value.is_finite() {
        return None;
    }
    if value.fract() == 0.0 && value.abs() <= 9_007_199_254_740_992.0 {
        if value == 0.0 && value.is_sign_negative() {
            return Some("-0.0".to_string());
        }
        return Some(format!("{}", value as i64));
    }
    let text = format!("{value:?}");
    Some(text)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn runtime_plain_lists_every_runtime_name_without_the_prefix() {
        let plain: Vec<&str> = crate::runtime_names()
            .into_iter()
            .filter(|n| !n.to_ascii_lowercase().starts_with("_js"))
            .collect();
        assert_eq!(plain, [RUNTIME_PLAIN, &RESERVED[1..]].concat());
    }

    #[test]
    fn class_names() {
        for (name, exported, private) in [
            ("Store", "Store", "_Store"),
            ("$Reg", "_jsx_24526567", "_jsx_24526567"),
            ("None", "None_", "_None"),
            ("Ｎｏｎｅ", "Ｎｏｎｅ_", "_Ｎｏｎｅ"),
            ("len", "len_", "_len"),
            ("TimeoutError", "TimeoutError_", "_TimeoutError"),
            ("self", "self_", "_self"),
            ("match", "match", "_match"),
            ("_Node", "_Node", "_jsv__Node"),
            ("__x", "_jsv__x", "_jsv___x"),
            ("JsObject", "JsObject", "_jsv_JsObject"),
            ("_JsObject", "_jsv_JsObject", "_jsv__JsObject"),
            ("ClassVar", "ClassVar", "_jsv_ClassVar"),
            ("JsonStore", "JsonStore", "_JsonStore"),
            ("JsRejected", "JsRejected_", "_JsRejected"),
        ] {
            assert_eq!(class_py_name(name, true), exported);
            assert_eq!(class_py_name(name, false), private);
        }
    }

    #[test]
    fn snake() {
        assert_eq!(snake_case("touchesRefusal"), "touches_refusal");
        assert_eq!(snake_case("plan"), "plan");
        assert_eq!(snake_case("parseJSONValue"), "parse_json_value");
        assert_eq!(snake_case("MAX_WIDTH"), "MAX_WIDTH");
        assert_eq!(snake_case("depends_on"), "depends_on");
        assert_eq!(snake_case("PlanNode"), "plan_node");
        assert_eq!(snake_case("v2Name"), "v2_name");
    }

    #[test]
    fn names() {
        assert_eq!(py_name("refuse", true, true), "_refuse");
        assert_eq!(py_name("isInteger", true, true), "_is_integer");
        assert_eq!(py_name("lambda", false, false), "lambda_");
        assert_eq!(py_name("len", true, false), "len_");
        // J89-2: a local is guarded too (a generated body calls `type(...)` itself).
        assert_eq!(py_name("id", false, false), "id_");
        assert_eq!(py_name("type", false, false), "type_");
        assert_eq!(py_name("node", false, false), "node");
        assert_eq!(py_name("_jsFoo", false, false), "_jsv_js_foo");
        assert_eq!(py_name("_JS_MAX", true, true), "_jsv_JS_MAX");
        // J105-NK1: Python reads the name in NFKC.
        assert_eq!(py_name("_ｊｓ_get", false, false), "_jsv_ｊｓ_get");
        assert_eq!(py_name("ｌｅｎ", false, false), "ｌｅｎ_");
        assert_eq!(py_name("Ｎｏｎｅ", false, false), "Ｎｏｎｅ_");
        assert_eq!(py_name("ﬁx", false, false), "ﬁx");
        // J105-LMF7: what Python cannot spell, mangles in a class body, or finds in the runtime.
        assert_eq!(py_name("$0", false, false), "_jsx_2430");
        assert_eq!(py_name("x\u{200d}y", false, false), "_jsx_78e2808d79");
        assert_eq!(py_name("\u{309b}x", true, true), "_jsx_e3829b78");
        assert_eq!(py_name("ำ", false, false), "_jsx_e0b8b3");
        assert_eq!(py_name("คำ", false, false), "คำ");
        assert_eq!(py_name("__x", false, false), "_jsv__x");
        assert_eq!(py_name("__name__", true, false), "_jsv__name__");
        assert_eq!(py_name("js_get", true, true), "_jsv_js_get");
        assert_eq!(py_name("js_get", true, false), "js_get");
        assert_eq!(py_name("mypyc_attr", true, true), "_jsv_mypyc_attr");
        assert_eq!(py_name("jsonStore", true, true), "_json_store");
    }

    #[test]
    fn keys() {
        assert_eq!(py_key("fix"), "fix");
        assert_eq!(py_key("ﬁx"), "fix");
        assert_eq!(py_key("ｘ"), "x");
        assert_eq!(py_key("𝐱"), "x");
        assert_eq!(py_key("zⁱ"), "zi");
        assert_eq!(py_key("ſt"), "st");
        assert_eq!(py_key("\u{212a}"), "K");
        assert_eq!(py_key("\u{e9}"), py_key("e\u{301}"));
        assert_ne!(py_key("\u{e9}"), "e");
        // The canonical order: U+0323 (class 220) before U+0307 (class 230), whichever is written first.
        assert_eq!(py_key("a\u{307}\u{323}"), py_key("a\u{323}\u{307}"));
        // A Hangul syllable is its jamo.
        assert_eq!(py_key("\u{d55c}"), "\u{1112}\u{1161}\u{11ab}");
        assert_eq!(py_key_unicode(), "17.0.0");
        assert!(is_py_keyword("Ｎｏｎｅ"));
        assert!(is_py_keyword("None"));
        assert!(!is_py_keyword("ﬁx"));
    }

    #[test]
    fn strings() {
        assert_eq!(py_str("a\"b\\c\n"), "\"a\\\"b\\\\c\\n\"");
        assert_eq!(py_str("é"), "\"é\"");
        assert_eq!(py_str_utf16([0xd800u16]), "\"\\ud800\"");
    }

    #[test]
    fn numbers() {
        assert_eq!(py_number(3.0).unwrap(), "3");
        assert_eq!(py_number(0.5).unwrap(), "0.5");
        assert_eq!(py_number(1e-7).unwrap(), "1e-7");
        assert!(py_number(f64::INFINITY).is_none());
    }
}
