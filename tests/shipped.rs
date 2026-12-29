//! J90-P2 (#316 G4): the support modules ship without their comments and docstrings
//! (`crabpot::shipped`), and that changes no statement: Python's `ast.dump` of the shipped runtime
//! is the source's (a host's adapter module is held to the same in the host's own tests), once each function's and class's docstring (which `shipped`
//! drops when the body goes on) is set aside. A rule that cut a code line, or a line inside a
//! string, is red here.

use std::process::Command;

const NOTE: &str = crabpot::host::DEFAULT_SHIPPED_NOTE;

const SAME_CODE: &str = r#"
import ast, sys
def without_docstrings(text):
    tree = ast.parse(text)
    for node in ast.walk(tree):
        if isinstance(node, (ast.FunctionDef, ast.AsyncFunctionDef, ast.ClassDef)):
            b = node.body
            if len(b) > 1 and isinstance(b[0], ast.Expr) and isinstance(b[0].value, ast.Constant) and isinstance(b[0].value.value, str):
                del b[0]
    return ast.dump(tree)
source, shipped = open(sys.argv[1]).read(), open(sys.argv[2]).read()
print(without_docstrings(source) == without_docstrings(shipped), len(source), len(shipped))
"#;

#[test]
fn shipped_support_modules_are_the_source_statement_for_statement() {
    let python = std::env::var("CRABPOT_PYTHON").unwrap_or_else(|_| "python3".to_string());
    let dir = std::env::temp_dir().join(format!("crabpot-shipped-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    // J105-HP3: the core and each of its submodules.
    let modules = std::iter::once(("runtime", crabpot::RUNTIME)).chain(
        crabpot::RUNTIME_SUBMODULES
            .iter()
            .map(|(name, text)| (*name, *text)),
    );
    // The files `--emit-runtime` writes, which have no blank lines either, are held to the same.
    let emitted = crabpot::runtime_files("runtime", Some(".runtime"), &crabpot::Host::default());
    for ((name, source), (file, emitted)) in modules.zip(emitted) {
        assert_eq!(file, format!("{name}.py"));
        let shipped = crabpot::shipped(source, NOTE);
        assert!(emitted.len() < shipped.len(), "{name}");
        assert!(shipped.contains(NOTE));
        // The core drops a quarter at least; a submodule (J105-HP3) drops its comments too, though
        // the engine's tables leave less to drop.
        let most = if name == "runtime" {
            source.len() * 3 / 4
        } else {
            source.len()
        };
        assert!(
            shipped.len() < most,
            "{name}: {} of {}",
            shipped.len(),
            source.len()
        );
        let (a, b) = (
            dir.join(format!("{name}.py")),
            dir.join(format!("{name}-shipped.py")),
        );
        std::fs::write(&a, source).unwrap();
        std::fs::write(&b, &shipped).unwrap();
        let c = dir.join(format!("{name}-emitted.py"));
        std::fs::write(&c, &emitted).unwrap();
        for form in [&b, &c] {
            let run = Command::new(&python)
                .arg("-c")
                .arg(SAME_CODE)
                .arg(&a)
                .arg(form)
                .output()
                .unwrap_or_else(|err| panic!("cannot run {python}: {err} (set CRABPOT_PYTHON)"));
            assert!(
                run.status.success(),
                "{}",
                String::from_utf8_lossy(&run.stderr)
            );
            let out = String::from_utf8(run.stdout).unwrap();
            assert!(out.starts_with("True "), "{name}: {out}");
        }
    }
    std::fs::remove_dir_all(&dir).unwrap();
}

/// J105-SZ3: `_url`'s domain-to-ASCII is ported from Ada (MIT), whose notice stays in all copies: in the file
/// `--emit-runtime` writes and in a module with the runtime inlined.
#[test]
fn adas_mit_notice_is_in_every_shipped_form() {
    let words = |text: &str| {
        text.split_whitespace()
            .filter(|w| *w != "#")
            .collect::<Vec<_>>()
            .join(" ")
    };
    let files = crabpot::runtime_files("_rt", None, &crabpot::Host::default());
    let emitted = &files.iter().find(|(name, _)| name == "_url.py").unwrap().1;
    let options = crabpot::Options::default();
    let source = "console.log(new URL('http://a.b/').host);\n";
    let inlined = crabpot::compile_modules(&[("m.ts", source)], &options);
    let inlined = &inlined.unwrap()[0].code;
    for (form, text) in [("_url.py", emitted), ("inlined", inlined)] {
        let text = words(text);
        // The notice is 1,067 bytes: looked for in that much, so another file's MIT notice does not stand in for it.
        let at = text
            .find("Copyright 2023 Yagiz Nizipli and Daniel Lemire Permission is hereby granted");
        let notice = &text[at.unwrap_or_else(|| panic!("{form}: no Ada notice"))..][..1_067];
        for part in [
            "The above copyright notice and this permission notice shall be included in all",
            "OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.",
        ] {
            assert!(notice.contains(part), "{form}: no {part:?}");
        }
    }
}

/// The rule itself: a comment line goes, a comment-like line inside a string stays, a docstring
/// goes only where the body goes on after it.
#[test]
fn shipped_keeps_strings_and_lone_docstrings() {
    let source = "# head\n# more\nimport os\n# gone\nX = \"\"\"\n# kept: in a string\n\"\"\"\n\n\ndef f(\n    a,\n):\n    \"\"\"Gone.\n\n    # still gone\n    \"\"\"\n    return a  # trailing kept\n\n\ndef g():\n    \"\"\"Kept: the only statement.\"\"\"\n\n\nclass C:\n    r\"\"\"Gone.\"\"\"\n\n    x = 1\n";
    let want = format!(
        "# head\n# more\n{}\nimport os\nX = \"\"\"\n# kept: in a string\n\"\"\"\n\n\ndef f(\n    a,\n):\n    return a  # trailing kept\n\n\ndef g():\n    \"\"\"Kept: the only statement.\"\"\"\n\n\nclass C:\n\n    x = 1\n",
        NOTE
    );
    assert_eq!(crabpot::shipped(source, NOTE), want);
}

/// J105-OC4: `_math` is adapted from V8's code, itself from fdlibm. Both licences ask that their notice stays with the
/// code: in the file `--emit-runtime` writes, in a module with the runtime inlined, and in THIRD_PARTY_NOTICES.md.
#[test]
fn the_notices_of_adapted_code_are_in_every_shipped_form() {
    let words = |text: &str| {
        text.split_whitespace()
            .filter(|w| !["#", ">", "*", "-"].contains(w))
            .collect::<Vec<_>>()
            .join(" ")
    };
    let files = crabpot::runtime_files("_rt", None, &crabpot::Host::default());
    let emitted = &files.iter().find(|(name, _)| name == "_math.py").unwrap().1;
    let options = crabpot::Options::default();
    let inlined = crabpot::compile_modules(&[("m.ts", "console.log(Math.sqrt(2));\n")], &options);
    let inlined = &inlined.unwrap()[0].code;
    for (form, text) in [
        ("--emit-runtime", emitted.as_str()),
        ("inlined", inlined.as_str()),
        ("notices", include_str!("../THIRD_PARTY_NOTICES.md")),
    ] {
        let text = words(text);
        for part in [
            "Copyright (C) 1993 by Sun Microsystems, Inc. All rights reserved.",
            "is freely granted, provided that this notice is preserved.",
            "Copyright 2016 the V8 project authors. All rights reserved.",
            "Redistributions of source code must retain the above copyright notice",
            "Redistributions in binary form must reproduce the above copyright notice",
            "Neither the name of Google Inc. nor the names of its contributors",
            "OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.",
        ] {
            assert!(text.contains(part), "{form}: no {part:?}");
        }
    }
}

/// J105-GTXa: `_inspect` is ported from Node's inspect.js and `_binary`'s base64 decoder from simdutf, both MIT, whose
/// notice stays in all copies: in the files `--emit-runtime` writes, in a module with the runtime inlined, and in
/// THIRD_PARTY_NOTICES.md.
#[test]
fn the_mit_notices_of_two_ports_are_in_every_shipped_form() {
    let words = |text: &str| {
        text.split_whitespace()
            .filter(|w| !["#", ">", "*", "-"].contains(w))
            .collect::<Vec<_>>()
            .join(" ")
    };
    let files = crabpot::runtime_files("_rt", None, &crabpot::Host::default());
    let emitted = |file: &str| &files.iter().find(|(name, _)| name == file).unwrap().1;
    let options = crabpot::Options::default();
    let inlined = crabpot::compile_modules(&[("m.ts", "console.log([1]);\n")], &options);
    let inlined = &inlined.unwrap()[0].code;
    let node = [
        "Copyright Node.js contributors. All rights reserved.",
        "Copyright Joyent, Inc. and other Node contributors.",
    ];
    let simdutf = ["Copyright 2021 The simdutf authors"];
    let notices = include_str!("../THIRD_PARTY_NOTICES.md");
    for (form, text, holders) in [
        ("_inspect.py", emitted("_inspect.py").as_str(), &node[..]),
        ("_binary.py", emitted("_binary.py").as_str(), &simdutf[..]),
        ("inlined", inlined.as_str(), &node[..]),
        ("inlined", inlined.as_str(), &simdutf[..]),
        ("notices", notices, &node[..]),
        ("notices", notices, &simdutf[..]),
    ] {
        let text = words(text);
        for part in holders.iter().copied().chain([
            "Permission is hereby granted, free of charge, to any person obtaining a copy",
            "The above copyright notice and this permission notice shall be included in all",
            "OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.",
        ]) {
            assert!(text.contains(part), "{form}: no {part:?}");
        }
    }
}
