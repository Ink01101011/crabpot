//! J105-NK1: `pyfmt::py_key`, the name Python reads for an identifier (NFKD in the canonical order; two
//! strings have one NFKC exactly when they have one NFKD), equals Python's own `unicodedata.normalize`
//! on every code point the Python assigns and on sequences of combining marks, on `CRABPOT_PYTHON`,
//! the floor Python (`CRABPOT_FLOOR_PYTHON`, when set) and Python 3.15. The table it reads,
//! `src/pyfmt/nfkc.txt`, is what `scripts/gen-nfkc.py` writes on Python 3.15 (Unicode 17.0.0). A
//! missing Python 3.15 FAILS, unless `CRABPOT_UNIDATA_SKIP=1` opts out (as for `dr_unidata`).
use std::fmt::Write as _;
use std::path::Path;
use std::process::Command;

use crabpot::pyfmt::{py_key, py_key_unicode, py_nfkc};

/// The Python 3.15 that checks the table: `CRABPOT_B3_PYTHON`, else `python3.15` on `PATH`.
fn python_315() -> Option<std::ffi::OsString> {
    if let Some(python) = std::env::var_os("CRABPOT_B3_PYTHON").filter(|p| !p.is_empty()) {
        return Some(python);
    }
    let path = std::env::var_os("PATH")?;
    std::env::split_paths(&path)
        .map(|dir| dir.join("python3.15"))
        .find(|candidate| candidate.is_file())
        .map(Into::into)
}

fn skip_without_315() -> bool {
    if std::env::var_os("CRABPOT_UNIDATA_SKIP").is_some_and(|v| v == "1") {
        eprintln!(
            "*** SKIPPED nk1_py_key on Python 3.15: CRABPOT_UNIDATA_SKIP=1, so py_key's table was NOT checked against Python 3.15's unicodedata ***"
        );
        return true;
    }
    panic!(
        "nk1_py_key needs a Python 3.15 (Unicode 17.0.0): set CRABPOT_B3_PYTHON to one, or put python3.15 on PATH; CRABPOT_UNIDATA_SKIP=1 opts out of the check"
    );
}

#[test]
fn table_is_what_gen_nfkc_writes_on_python_315() {
    assert_eq!(py_key_unicode(), "17.0.0");
    let Some(python) = python_315() else {
        if skip_without_315() {
            return;
        }
        unreachable!();
    };
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let out = Command::new(&python)
        .arg("-I")
        .arg(root.join("scripts/gen-nfkc.py"))
        .arg("--check")
        .output()
        .expect("Python 3.15 runs");
    assert!(
        out.status.success(),
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
}

fn hex(s: &str) -> String {
    s.chars()
        .map(|c| format!("{:X}", c as u32))
        .collect::<Vec<_>>()
        .join(" ")
}

/// Every code point whose key is not itself, then base + mark + mark sequences: `<string>\t<key>\t<NFKC>` (`py_nfkc`,
/// J105-LMX3).
fn keys() -> String {
    let mut out = String::new();
    for cp in (0..0x11_0000u32).filter(|cp| !(0xD800..0xE000).contains(cp)) {
        let c = char::from_u32(cp).unwrap().to_string();
        let (key, name) = (py_key(&c), py_nfkc(&c));
        if key != c || name != c {
            writeln!(out, "{}\t{}\t{}", hex(&c), hex(&key), hex(&name)).unwrap();
        }
    }
    // Marks of many combining classes (230, 220, 202, 216, 1, 240, Hebrew 10..26, Thai 103, 8, 9,
    // musical 216/226), some with decompositions of their own (U+0340, U+0344, U+0F73).
    let marks = [
        0x300, 0x301, 0x303, 0x307, 0x308, 0x316, 0x323, 0x327, 0x328, 0x334, 0x340, 0x344, 0x345,
        0x35C, 0x5B0, 0x5B9, 0x5BF, 0xE38, 0xF73, 0x3099, 0x94D, 0x1D165, 0x1D16D, 0x20D2,
    ];
    let bases = [
        "a", "e", "o", "u", "ﬁ", "\u{212a}", "\u{d55c}", "\u{1100}", "ſ", "Α",
    ];
    for base in bases {
        for m1 in marks {
            for m2 in marks {
                let s = format!(
                    "{base}{}{}",
                    char::from_u32(m1).unwrap(),
                    char::from_u32(m2).unwrap()
                );
                writeln!(
                    out,
                    "{}\t{}\t{}",
                    hex(&s),
                    hex(&py_key(&s)),
                    hex(&py_nfkc(&s))
                )
                .unwrap();
            }
        }
    }
    // Hangul: a syllable with and without a trailing jamo, an LV syllable and a trailing jamo apart.
    for s in [
        "\u{ac00}",
        "\u{ac01}",
        "\u{d7a3}",
        "\u{ac00}\u{11a8}",
        "\u{1100}\u{1161}",
        "\u{1100}\u{1161}\u{11a8}",
        "\u{1100}\u{1161}\u{11a7}",
        "\u{ac01}\u{11a8}",
        "\u{9c7}\u{9be}",
        "\u{9c7}\u{300}\u{9be}",
        "\u{1100}\u{300}\u{1161}",
    ] {
        writeln!(out, "{}\t{}\t{}", hex(s), hex(&py_key(s)), hex(&py_nfkc(s))).unwrap();
    }
    out
}

const CHECK: &str = r#"
import sys, unicodedata
listed = {}
sequences = []
for line in open(sys.argv[1], encoding="ascii"):
    src, key, name = line.rstrip("\n").split("\t")
    s = "".join(chr(int(t, 16)) for t in src.split())
    k = "".join(chr(int(t, 16)) for t in key.split())
    c = "".join(chr(int(t, 16)) for t in name.split())
    if len(s) == 1:
        listed[s] = (k, c)
    else:
        sequences.append((s, k, c))
assigned = lambda s: all(unicodedata.category(c) != "Cn" for c in s)
bad = []
n = 0
for cp in range(0x110000):
    c = chr(cp)
    if 0xD800 <= cp < 0xE000 or not assigned(c):
        continue
    n += 1
    if listed.get(c, (c, c)) != (unicodedata.normalize("NFKD", c), unicodedata.normalize("NFKC", c)):
        bad.append(hex(cp))
m = 0
for s, k, c in sequences:
    if not assigned(s):
        continue
    m += 1
    if (k, c) != (unicodedata.normalize("NFKD", s), unicodedata.normalize("NFKC", s)):
        bad.append(s.encode("unicode_escape").decode())
print(len(bad), bad[:20], n > 100000, m > 5000)
"#;

fn check_on(python: &std::ffi::OsStr, label: &str) {
    let dir = std::env::temp_dir().join(format!("crabpot-nk1-{label}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("keys.txt");
    std::fs::write(&file, keys()).unwrap();
    let out = Command::new(python)
        .args(["-I", "-c", CHECK, file.to_str().unwrap()])
        .output()
        .unwrap_or_else(|e| panic!("{label} Python runs: {e}"));
    let _ = std::fs::remove_dir_all(&dir);
    assert!(
        out.status.success(),
        "{label}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(
        String::from_utf8_lossy(&out.stdout),
        "0 [] True True\n",
        "{label}"
    );
}

#[test]
fn py_key_is_nfkd_on_crabpot_python() {
    let python = std::env::var_os("CRABPOT_PYTHON")
        .filter(|p| !p.is_empty())
        .unwrap_or_else(|| "python3".into());
    check_on(&python, "crabpot-python");
}

#[test]
fn py_key_is_nfkd_on_the_floor_python() {
    // The floor leg proper (its presence and version) is `dr_core_unicode`'s; here it is checked
    // where it is set.
    if let Some(python) = std::env::var_os("CRABPOT_FLOOR_PYTHON").filter(|p| !p.is_empty()) {
        check_on(&python, "floor");
    }
}

#[test]
fn py_key_is_nfkd_on_python_315() {
    let Some(python) = python_315() else {
        if skip_without_315() {
            return;
        }
        unreachable!();
    };
    check_on(&python, "315");
}

/// Two names have one key exactly when Python reads them as one: a compiled module that assigns
/// both and reads them back.
#[test]
fn equal_keys_are_one_python_variable() {
    let pairs = [
        ("ﬁx", "fix"),
        ("ｘ", "x"),
        ("𝐱", "x"),
        ("zⁱ", "zi"),
        ("ſt", "st"),
        ("\u{212a}", "K"),
        ("\u{e9}", "e\u{301}"),
        ("\u{d55c}", "\u{1112}\u{1161}\u{11ab}"),
        ("é", "e"),
        ("a\u{212a}", "a_k"),
        ("ｆｏｏＢａｒ", "foo_bar"),
    ];
    let python = std::env::var_os("CRABPOT_PYTHON")
        .filter(|p| !p.is_empty())
        .unwrap_or_else(|| "python3".into());
    let mut program = String::from("out = []\n");
    for (a, b) in pairs {
        writeln!(program, "{a} = 1\n{b} = 2\nout.append({a} == {b})").unwrap();
    }
    program.push_str("print(out)\n");
    let out = Command::new(&python)
        .args(["-I", "-c", &program])
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let expected: Vec<&str> = pairs
        .iter()
        .map(|(a, b)| {
            if py_key(a) == py_key(b) {
                "True"
            } else {
                "False"
            }
        })
        .collect();
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        format!("[{}]", expected.join(", "))
    );
    assert_eq!(&expected[..8], ["True"; 8]);
}
