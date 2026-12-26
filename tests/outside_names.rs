//! Names and texts from outside the source (paths, folder names, the host file, arguments) in a generated module: it
//! parses to the same tree whatever they are, and its docstring reads back the path. And in a message: one line, no
//! control character.
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn python() -> String {
    std::env::var("CRABPOT_PYTHON").unwrap_or_else(|_| "python3".into())
}

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("crabpot-outside-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn crabpot(dir: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_crabpot"))
        .current_dir(dir)
        .args(args)
        .output()
        .unwrap()
}

/// Parts a file system accepts in a name, alone and joined: each may stand at the start, inside or at the end.
fn parts(nul: bool) -> Vec<String> {
    let mut atoms = vec![
        "\"",
        "'",
        "\"\"\"",
        "'''",
        "\\",
        "\\\\",
        "\n",
        "\r",
        "\r\n",
        "\t",
        "\u{b}",
        "\u{c}",
        "\u{1b}[31m",
        "\u{7f}",
        "\u{85}",
        "\u{2028}",
        "\u{2029}",
        "\u{202e}",
        "\u{feff}",
        "#",
        "# noqa",
        "# type: ignore",
        "coding:latin-1",
        "coding=utf-7",
        "-*- coding: ascii -*-",
        "vim: set fileencoding=utf-16 :",
        "\\N{x}",
        "\\u12",
        "\\x0",
        "{x}",
        "%s",
        "`",
        "$(x)",
        "; x = 1",
        "\nx = 1\n#",
        "\rx = 1\r#",
        "\"\"\"\nx = 1\n\"\"\"",
        "\"\"\"+x+\"\"\"",
        "ปู",
        "+ACIAIgAi-",
    ];
    if nul {
        atoms.push("\0");
    }
    let mut out: Vec<String> = Vec::new();
    for a in &atoms {
        out.extend([a.to_string(), format!("d{a}"), format!("d{a}e")]);
    }
    // Pairs, by a fixed walk through the list.
    for (i, a) in atoms.iter().enumerate() {
        for step in [1, 5, 11] {
            out.push(format!("{a}{}", atoms[(i + step) % atoms.len()]));
        }
    }
    out.push("\"".repeat(7));
    out.push("\\".repeat(5));
    out
}

/// A module that throws, and has functions and a class.
const SOURCE: &str = "\
    export function add(a: number, b: number): number { if (a < 0) { throw new RangeError('low'); } return a + b; }\n\
    export class Box { size = 1; grow(by: number): number { this.size += by; return this.size; } }\n";

/// Reads a JSON list of [file, path, generator]; the first is the plain one. Prints each that differs.
const SAME: &str = r##"
import ast, io, json, sys, tokenize
def read(file, path, generator):
    data = open(file, "rb").read()
    tree = ast.parse(data)
    doc = tree.body.pop(0).value.value
    want = f"Generated from `{path}` by {generator}; the TypeScript source is the documentation."
    strings = [n for n in ast.walk(tree) if isinstance(n, ast.Constant) and isinstance(n.value, str)]
    paths = 0
    for n in strings:
        if n.value == path:
            n.value, paths = "PATH", paths + 1
    comments = [t for t in tokenize.tokenize(io.BytesIO(data).readline) if t.type == tokenize.COMMENT]
    encoding = tokenize.detect_encoding(io.BytesIO(data).readline)[0]
    head = comments[0].string.isprintable() and "#" not in comments[0].string[1:]
    return doc == want, ast.dump(tree), paths, len(comments), encoding, head
cases = json.load(open(sys.argv[1], encoding="utf-8"))
plain = read(*cases[0])
assert plain[0] and plain[2] == int(sys.argv[2]) and plain[4] == "utf-8" and plain[5], plain[2:]
bad = 0
for case in cases[1:]:
    try:
        same = read(*case) == plain
    except (SyntaxError, ValueError, AssertionError) as e:
        same = repr(e)
    if same is not True:
        bad += 1
        print(ascii(case[1:]), same)
print(len(cases) - 1, "read,", bad, "differ")
"##;

fn json(text: &str) -> String {
    let units = text.encode_utf16().map(|u| format!("\\u{u:04x}"));
    format!("\"{}\"", units.collect::<String>())
}

/// `cases` are (file, path, generator).
/// `reads`: how often the code itself holds the path.
fn same_tree(dir: &Path, cases: &[(PathBuf, String, String)], reads: usize) {
    let rows: Vec<String> = cases
        .iter()
        .map(|(f, p, g)| format!("[{},{},{}]", json(f.to_str().unwrap()), json(p), json(g)))
        .collect();
    let list = dir.join("cases.json");
    std::fs::write(&list, format!("[{}]", rows.join(","))).unwrap();
    let out = Command::new(python())
        .args(["-c", SAME])
        .arg(&list)
        .arg(reads.to_string())
        .output()
        .unwrap();
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(
        out.status.success() && text.ends_with(&format!("{} read, 0 differ\n", cases.len() - 1)),
        "{text}{}",
        String::from_utf8_lossy(&out.stderr)
    );
}

fn split() -> crabpot::Options {
    crabpot::Options {
        runtime_module: Some("._crabpot_runtime".to_string()),
        ..crabpot::Options::default()
    }
}

#[test]
fn a_module_is_the_same_whatever_its_path_is() {
    let dir = scratch("path");
    std::fs::write(dir.join("adapters.py"), "def meta_url(path): return path\n").unwrap();
    let host = "adapter_source = \"adapters.py\"\n[[adapter]]\nname = \"import.meta.url\"\npy_name = \"meta_url\"\nkind = \"function\"\nwhy = \"test\"\n";
    let mut options = split();
    options.host = std::sync::Arc::new(crabpot::Host::parse(host, &dir).unwrap());
    let source = format!("{SOURCE}export const url: string = import.meta.url;\n");
    let mut cases = Vec::new();
    let mut paths = vec!["src/ok.ts".to_string()];
    for part in parts(true) {
        // As a folder, and as what follows the module's name in the file's own.
        paths.push(format!("{part}/ok.ts"));
        paths.push(format!("a/{part}/b/ok.ts"));
        paths.push(format!("src/ok.{part}.ts"));
    }
    for (i, path) in paths.into_iter().enumerate() {
        let code = crabpot::compile(&source, &path, &options)
            .unwrap_or_else(|e| panic!("{path:?}: {e:?}"));
        let file = dir.join(format!("m{i}.py"));
        std::fs::write(&file, code).unwrap();
        cases.push((file, path, "crabpot".to_string()));
    }
    assert!(cases.len() > 700);
    same_tree(&dir, &cases, 1);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_module_is_the_same_whatever_the_generator_is_called() {
    let dir = scratch("generator");
    let mut cases = Vec::new();
    for (i, name) in ["crabpot".to_string()]
        .into_iter()
        .chain(parts(true))
        .enumerate()
    {
        let mut options = split();
        options.host = std::sync::Arc::new(crabpot::Host {
            generator: name.clone(),
            ..crabpot::Host::default()
        });
        let code = crabpot::compile(SOURCE, "src/ok.ts", &options).unwrap();
        let file = dir.join(format!("g{i}.py"));
        std::fs::write(&file, code).unwrap();
        cases.push((file, "src/ok.ts".to_string(), name));
    }
    same_tree(&dir, &cases, 0);
    let _ = std::fs::remove_dir_all(&dir);
}

/// Every layout of the command line, from folders that are really there: `-o`, `--out-dir`, `--package-root` below
/// such a folder, `--package`; each output loads and answers.
#[test]
fn the_command_line_from_such_folders() {
    let dir = scratch("cli");
    // Folders up to a `.git` are the path a module prints.
    std::fs::create_dir(dir.join(".git")).unwrap();
    let mut files: Vec<Vec<(PathBuf, String, String)>> = vec![Vec::new(); 4];
    let mut runs = vec!["plain".to_string()];
    runs.extend(
        parts(false)
            .into_iter()
            .filter(|p| !p.contains('/'))
            .step_by(4),
    );
    for (i, part) in runs.iter().enumerate() {
        let folder = dir.join(part);
        // A file system may refuse the name, or read two of them as one.
        if std::fs::create_dir_all(folder.join("pkg")).is_err() {
            continue;
        }
        for name in ["ok.ts", "pkg/ok.ts"] {
            std::fs::write(folder.join(name), SOURCE).unwrap();
        }
        let ok = format!("./{part}/ok.ts");
        let deep = format!("./{part}/pkg/ok.ts");
        let root = format!("{part}/pkg");
        let map = format!("lib={part}/pkg");
        let out = |kind: &str| format!("out{i}/{kind}");
        let calls: [(Vec<&str>, String, String, String); 4] = [
            (
                vec![&ok, "-o"],
                out("o.py"),
                out("o.py"),
                ok[2..].to_string(),
            ),
            (
                vec![&ok, "--out-dir"],
                out("d"),
                out("d/ok.py"),
                ok[2..].to_string(),
            ),
            (
                vec![&deep, "--package-root", &root, "--out-dir"],
                out("p"),
                out("p/ok.py"),
                deep[2..].to_string(),
            ),
            (
                vec![
                    &deep,
                    "--package-root",
                    &root,
                    "--package",
                    &map,
                    "--out-dir",
                ],
                out("m"),
                out("m/lib/ok.py"),
                "lib/ok.ts".to_string(),
            ),
        ];
        for (kind, (mut args, to, file, shown)) in calls.into_iter().enumerate() {
            args.extend([to.as_str(), "--runtime-module", "rt"]);
            let run = crabpot(&dir, &args);
            assert!(
                run.status.success(),
                "{part:?}: {}",
                String::from_utf8_lossy(&run.stderr)
            );
            files[kind].push((dir.join(file), shown, "crabpot".to_string()));
        }
    }
    for cases in &files {
        assert!(cases.len() > 40, "{}", cases.len());
        same_tree(&dir, cases, 0);
    }
    let last = files[0].last().unwrap();
    let run = crabpot(
        last.0.parent().unwrap(),
        &["--emit-runtime", "rt.py", "--runtime-module", "rt"],
    );
    assert!(run.status.success());
    let run = Command::new(python())
        .current_dir(last.0.parent().unwrap())
        .args(["-c", "import o; print(o.add(2, 3), o.Box().grow(4))"])
        .output()
        .unwrap();
    assert_eq!(String::from_utf8_lossy(&run.stdout), "5 5\n");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_module_name_from_an_option_is_a_module_name() {
    let dir = scratch("option");
    std::fs::write(dir.join("a.ts"), "export const x = [1].map((n) => n);\n").unwrap();
    for name in ["a b", "a;b", "x\ny", "a.", "1a", ".a-b", "", "a import b #"] {
        for flag in ["--runtime-module", "--adapter-module"] {
            let run = crabpot(&dir, &["a.ts", "-o", "a.py", flag, name]);
            let err = String::from_utf8_lossy(&run.stderr);
            assert_eq!(run.status.code(), Some(2), "{name:?}: {err}");
            assert!(err.contains("is not the name of a Python module"), "{err}");
            assert_eq!(err.lines().count(), 1, "{err}");
        }
        let run = crabpot(&dir, &["--emit-runtime", "rt.py", "--runtime-module", name]);
        assert_eq!(run.status.code(), Some(2), "{name:?}");
        let options = crabpot::Options {
            runtime_module: Some(name.to_string()),
            ..crabpot::Options::default()
        };
        assert!(crabpot::compile("export const x = 1;\n", "a.ts", &options).is_err());
    }
    let run = crabpot(&dir, &["--emit-runtime", "a b.py"]);
    assert_eq!(run.status.code(), Some(2));
    // A core the submodules import by another name may have any file name.
    let run = crabpot(
        &dir,
        &["--emit-runtime", "a b.py", "--runtime-module", "rt"],
    );
    assert!(run.status.success());
    let mut names: Vec<String> = std::fs::read_dir(&dir)
        .unwrap()
        .map(|e| e.unwrap().file_name().into_string().unwrap())
        .filter(|n| !n.starts_with('_'))
        .collect();
    names.sort();
    assert_eq!(names, ["a b.py", "a.ts"]);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_host_file_gives_names_and_one_comment_line() {
    let base = scratch("host");
    std::fs::write(base.join("adapters.py"), "def f(): pass\n").unwrap();
    let adapter = |py_name: &str, more: &str| {
        format!(
            "adapter_source = \"adapters.py\"\n[[adapter]]\nmodule = \"m\"\nname = \"F\"\npy_name = {}\n{more}why = \"w\"\n",
            json(py_name)
        )
    };
    let function = "kind = \"function\"\n";
    let load = |text: &str| crabpot::Host::parse(text, &base).map(|_| ());
    assert_eq!(load(&adapter("f", function)), Ok(()));
    for name in ["f\nx = 1", "f, g", "a.b", "", "f #", "class"] {
        assert!(
            load(&adapter(name, function))
                .unwrap_err()
                .contains("is not a Python name"),
            "{name:?}"
        );
    }
    for name in ["tag\n", "a b", "x)"] {
        let more = format!(
            "kind = \"imported-class\"\nmethods = []\nplain = [{{ name = {}, none = \"never\" }}]\n",
            json(name)
        );
        assert!(
            load(&adapter("f", &more))
                .unwrap_err()
                .contains("not a Python name"),
            "{name:?}"
        );
    }
    let more = "kind = \"imported-class\"\nmethods = []\nplain = [{ name = \"tag\", py = \"{o}.a\\r+1\", none = \"never\" }]\n";
    assert!(
        load(&adapter("f", more))
            .unwrap_err()
            .contains("one Python expression")
    );
    assert_eq!(load("shipped_note = \"# \\\"a\\\" # b: 'c'\"\n"), Ok(()));
    for note in [
        "# a\rx = 1",
        "# a\nx = 1",
        "# coding: latin-1",
        "# coding=utf-7",
        "# a\u{c}",
        "x = 1",
    ] {
        assert!(
            load(&format!("shipped_note = {}\n", json(note))).is_err(),
            "{note:?}"
        );
    }
    let _ = std::fs::remove_dir_all(&base);
}

#[test]
fn a_message_shows_control_characters_as_escapes() {
    let dir = scratch("message");
    let line = "import { x } from './\u{1b}]0;t\u{7}\u{1b}[2J\u{202e}\u{9b}A';\n";
    std::fs::write(dir.join("a.ts"), line).unwrap();
    std::fs::write(dir.join("cr.ts"), "import { x } from\r'./\u{8}';\n").unwrap();
    std::fs::write(dir.join("bad.ts"), "let \u{1b}[31m = 1;\n").unwrap();
    std::fs::create_dir_all(dir.join("d\u{1b}[31m\nx")).unwrap();
    std::fs::write(dir.join("d\u{1b}[31m\nx/a.ts"), line).unwrap();
    std::fs::write(dir.join("c.toml"), "generator = 1 # \u{1b}[31m\n").unwrap();
    let says = |args: &[&str], code: i32, want: &str| {
        let run = crabpot(&dir, args);
        let err = String::from_utf8(run.stderr).unwrap();
        assert_eq!(run.status.code(), Some(code), "{args:?}: {err}");
        assert!(err.contains(want), "{args:?}: {err:?}");
        let raw = |c: char| c != '\n' && c.is_control() || c == '\u{202e}';
        assert!(!err.contains(raw), "{args:?}: {err:?}");
        err.lines().count()
    };
    let lines = says(
        &["a.ts", "-o", "o.py"],
        1,
        r"\x1b]0;t\x07\x1b[2J\u202e\u009bA",
    );
    assert_eq!(
        says(
            &["d\u{1b}[31m\nx/a.ts", "-o", "o.py"],
            1,
            r"d\x1b[31m\nx/a.ts:1:"
        ),
        lines
    );
    says(&["cr.ts", "-o", "o.py"], 1, r"./\x08");
    says(&["bad.ts", "-o", "o.py"], 1, "syntax error");
    says(
        &["no\u{1b}[31m.ts", "-o", "o.py"],
        2,
        r"cannot read no\x1b[31m.ts",
    );
    says(
        &["a.ts", "-o", "o.py", "--config", "c.toml"],
        2,
        "generator",
    );
    says(
        &["a.ts", "-o", "o.py", "--config", "\u{1b}.toml"],
        2,
        r"\x1b.toml",
    );
    says(&["--\u{1b}"], 2, r"unexpected argument --\x1b");
    says(
        &["--emit-runtime", "no\u{1b}/r.py"],
        2,
        r"cannot write no\x1b/r.py",
    );
    let _ = std::fs::remove_dir_all(&dir);
}
