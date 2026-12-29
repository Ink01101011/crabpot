//! J105-HP3 (owner ruling Q1): the runtime is a core plus submodules the core imports on first use
//! (docs/compiler/architecture.md, "The runtime's submodules"). These tests hold the index, the
//! `__all__` lists and the routing to the files, show that a module without a regex never loads
//! `_regex` while one with a regex answers as Node 26.13.0 does (`tests/fixtures/runtime_split`), in
//! the embedded layout `--emit-runtime` writes, inlined, and top-level; and, with a made-up `_probe`
//! submodule, that a new submodule needs only its file and an index entry.
mod b3_support;

use std::path::{Path, PathBuf};
use std::process::Command;

const WITHRE: &str = include_str!("fixtures/runtime_split/withre.ts");
const PLAIN: &str = include_str!("fixtures/runtime_split/plain.ts");
const NODE: &str = include_str!("fixtures/runtime_split/probe.node.txt");

fn python() -> String {
    std::env::var("CRABPOT_PYTHON").unwrap_or_else(|_| "python3".into())
}

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("crabpot-split-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn py(dir: &Path, code: &str) -> String {
    let out = Command::new(python())
        .current_dir(dir)
        .args([
            "-I",
            "-c",
            &format!("import sys; sys.path.insert(0, '.')\n{code}"),
        ])
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).unwrap()
}

/// The two fixtures compiled into `<dir>/pkg` against `runtime_module`.
fn compile_into(dir: &Path, runtime_module: Option<&str>) {
    let options = crabpot::Options {
        runtime_module: runtime_module.map(str::to_string),
        ..crabpot::Options::default()
    };
    let modules = crabpot::compile_modules(&[("withre.ts", WITHRE), ("plain.ts", PLAIN)], &options)
        .unwrap_or_else(|lines| panic!("refused:\n{}", lines.join("\n")));
    let package = dir.join("pkg");
    std::fs::create_dir_all(&package).unwrap();
    std::fs::write(package.join("__init__.py"), "").unwrap();
    for module in modules {
        std::fs::write(
            package.join(format!("{}.py", module.py_module)),
            &module.code,
        )
        .unwrap();
    }
}

/// Python that imports `plain` then `withre` from `pkg`, printing each probe's JSON and whether the
/// `_regex` submodule (`sub`) is loaded at that point.
fn probe_script(sub: &str) -> String {
    format!(
        "import json, sys\n\
         loaded = lambda: '{sub}' in sys.modules\n\
         import pkg.plain as p\n\
         print(json.dumps(p.probe(), separators=(',', ':')), loaded())\n\
         import pkg.withre as w\n\
         print(json.dumps(w.probe(), separators=(',', ':')), loaded())\n"
    )
}

fn expected(first: bool, second: bool) -> String {
    let node: Vec<&str> = NODE.lines().collect();
    let py_bool = |b: bool| if b { "True" } else { "False" };
    format!(
        "{} {}\n{} {}\n",
        node[1],
        py_bool(first),
        node[0],
        py_bool(second)
    )
}

fn python_names(code: &str, path: &Path) -> String {
    py(
        path.parent().unwrap(),
        &format!(
            "import ast\ntree = ast.parse(open({:?}).read())\n{code}",
            path.to_str().unwrap()
        ),
    )
}

#[test]
fn the_index_names_every_submodule_file() {
    // The Rust list, the core's `_JS_SUBMODULES` and the files `python/crabpot/_*.py` agree.
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("python/crabpot");
    let core = python_names(
        "for n in tree.body:\n    if isinstance(n, ast.AnnAssign) and getattr(n.target, 'id', '') == '_JS_SUBMODULES':\n        print(' '.join(k.value for k in n.value.keys))",
        &root.join("runtime.py"),
    );
    let rust: Vec<&str> = crabpot::RUNTIME_SUBMODULES
        .iter()
        .map(|(n, _)| *n)
        .collect();
    assert_eq!(core.trim(), rust.join(" "));
    let mut files: Vec<String> = std::fs::read_dir(&root)
        .unwrap()
        .filter_map(|e| e.ok()?.file_name().into_string().ok())
        .filter(|n| n.starts_with('_') && n.ends_with(".py") && n != "__init__.py")
        .map(|n| n.trim_end_matches(".py").to_string())
        .collect();
    files.sort();
    let mut sorted = rust.clone();
    sorted.sort();
    assert_eq!(files, sorted);
    for (name, text) in crabpot::RUNTIME_SUBMODULES {
        assert_eq!(
            *text,
            std::fs::read_to_string(root.join(format!("{name}.py"))).unwrap()
        );
    }
}

/// J105-NG1: no top-level name of a runtime file is bound twice. A second binding replaces the
/// first for every function that reads it, silently: `_JS_HEX_DIGITS` bound again as a frozenset
/// broke `parseInt`'s `str.strip` of it before this held.
#[test]
fn no_top_level_name_is_bound_twice() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("python/crabpot");
    let check = r#"
import ast, collections, glob
for path in sorted(glob.glob('*.py')):
    seen = collections.Counter()
    for n in ast.parse(open(path).read()).body:
        if isinstance(n, (ast.FunctionDef, ast.AsyncFunctionDef, ast.ClassDef)):
            seen[n.name] += 1
        elif isinstance(n, ast.Assign):
            for t in n.targets:
                if isinstance(t, ast.Name):
                    seen[t.id] += 1
        elif isinstance(n, ast.AnnAssign) and isinstance(n.target, ast.Name):
            seen[n.target.id] += 1
    twice = sorted(k for k, v in seen.items() if v > 1)
    assert not twice, (path, twice)
print('ok')
"#;
    assert_eq!(py(&root, check), "ok\n");
}

#[test]
fn each_all_is_the_files_names_and_routes_to_it() {
    // `__all__` is exactly what the file defines at top level (its import from the core aside), no
    // name is also a core name, and each starts with one of its own index entry's prefixes and with
    // none of another entry's (so the core's `__getattr__` finds it in its own file).
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("python/crabpot");
    let check = r#"
import ast
core = ast.parse(open('runtime.py').read())
index = next(n.value for n in core.body if isinstance(n, ast.AnnAssign) and getattr(n.target, 'id', '') == '_JS_SUBMODULES')
index = {k.value: tuple(e.value for e in v.elts) for k, v in zip(index.keys, index.values)}
def defined(tree):
    out = []
    for n in tree.body:
        if isinstance(n, (ast.FunctionDef, ast.AsyncFunctionDef, ast.ClassDef)):
            out.append(n.name)
        elif isinstance(n, ast.Assign):
            out += [t.id for t in n.targets if isinstance(t, ast.Name) and t.id != '__all__']
        elif isinstance(n, ast.AnnAssign):
            out.append(n.target.id)
    return out
core_names = set(defined(core))
for name, prefixes in index.items():
    tree = ast.parse(open(name + '.py').read())
    names = defined(tree)
    listed = next(n.value for n in tree.body if isinstance(n, ast.Assign) and n.targets[0].id == '__all__')
    listed = [e.value for e in listed.elts]
    assert listed == names, (name, sorted(set(listed) ^ set(names)))
    assert not core_names & set(names), sorted(core_names & set(names))
    others = tuple(p for n, ps in index.items() if n != name for p in ps)
    bad = [n for n in names if not n.startswith(prefixes) or (others and n.startswith(others))]
    assert not bad, bad
    print(name, len(names))
"#;
    let out = py(&root, check);
    let order: Vec<&str> = out
        .lines()
        .map(|line| line.split(' ').next().unwrap())
        .collect();
    let rust: Vec<&str> = crabpot::RUNTIME_SUBMODULES
        .iter()
        .map(|(n, _)| *n)
        .collect();
    assert_eq!(order, rust, "{out}");
}

#[test]
fn emitted_layout_loads_regex_only_when_a_module_needs_it() {
    // `--emit-runtime` writes the core and `_regex.py` beside it (importing `._crabpot_runtime`);
    // `plain` loads no regex; `withre` does, answers as Node, and holds the submodule's own
    // function (no wrapper between it and the engine).
    let dir = scratch("emitted");
    compile_into(&dir, Some("._crabpot_runtime"));
    let status = Command::new(env!("CARGO_BIN_EXE_crabpot"))
        .arg("--emit-runtime")
        .arg(dir.join("pkg/_crabpot_runtime.py"))
        .status()
        .unwrap();
    assert!(status.success());
    let sub = std::fs::read_to_string(dir.join("pkg/_regex.py")).unwrap();
    assert!(sub.contains("from ._crabpot_runtime import (  # noqa: F401\n"));
    let shipped = crabpot::Options::default()
        .host
        .shipped(&crabpot::runtime_submodule(
            crabpot::RUNTIME_SUBMODULES[0].1,
            "._crabpot_runtime",
        ));
    // The emitted file is that form without its blank lines (none of `_regex`'s stand in a string).
    let lines: Vec<&str> = shipped.lines().filter(|l| !l.trim().is_empty()).collect();
    assert_eq!(sub, lines.join("\n") + "\n");
    assert_eq!(py(&dir, &probe_script("pkg._regex")), expected(false, true));
    let same = py(
        &dir,
        "import pkg.withre as w, pkg._regex as r, pkg._crabpot_runtime as c\n\
         print(w._js_regexp_new is r._js_regexp_new, c._js_regexp_new is r._js_regexp_new)\n\
         for name in ('_js_regexp_nothing', '_js_nothing'):\n\
         \x20   try:\n\
         \x20       getattr(c, name)\n\
         \x20   except AttributeError as error:\n\
         \x20       print(error)\n",
    );
    assert_eq!(
        same,
        "True True\nmodule 'pkg._crabpot_runtime' has no attribute '_js_regexp_nothing'\nmodule 'pkg._crabpot_runtime' has no attribute '_js_nothing'\n"
    );
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn unidata_loads_at_the_first_non_ascii_fold_or_group_name() {
    // J105-PYX: the Unicode 17.0 tables are the `_unidata` submodule, loaded by `_regex` when a table is first
    // asked for. ASCII regexes (also with `i`, and an ASCII group name) never load it; a non-ASCII fold or
    // group name does, in the emitted layout, inlined and with a top-level core, and answers as Node does.
    let script = "import pkg._crabpot_runtime as c\n\
         state = lambda: ('pkg._regex' in sys.modules, 'pkg._unidata' in sys.modules)\n\
         print(c._js_m_replace('xAAb', c._js_regexp_new('a+b', 'gi'), '-'), c._js_m_replace('x', c._js_regexp_new('(?<n>x)', 'u'), '[$<n>]'), state())\n\
         print(c._js_m_replace('xÉy', c._js_regexp_new('é', 'gi'), '-'), state())\n\
         print(c._js_m_replace('x', c._js_regexp_new('(?<é>x)', 'u'), '[$<é>]'), state())\n";
    let dir = scratch("unidata");
    let package = dir.join("pkg");
    std::fs::create_dir_all(&package).unwrap();
    std::fs::write(package.join("__init__.py"), "").unwrap();
    let status = Command::new(env!("CARGO_BIN_EXE_crabpot"))
        .arg("--emit-runtime")
        .arg(package.join("_crabpot_runtime.py"))
        .status()
        .unwrap();
    assert!(status.success());
    assert!(package.join("_unidata.py").is_file());
    assert_eq!(
        py(&dir, script),
        "x- [x] (True, False)\nx-y (True, True)\n[x] (True, True)\n"
    );
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn unidata_loads_for_the_core_only_where_cpython_is_not_unicode_17() {
    // J105-PY2: the core's lowercase and combining-class tables are `_unidata`'s too. On a Python whose Unicode is
    // 17.0.0 a non-ASCII `toLowerCase()` without U+03A3 and a non-ASCII `normalize()` load nothing; the Final_Sigma
    // of a U+03A3 loads it on every Python. On an older Python the first non-ASCII `toLowerCase()` loads it. ASCII
    // never does. The answers are Node's.
    let script = "import unicodedata, pkg._crabpot_runtime as c\n\
         new = unicodedata.unidata_version == '17.0.0'\n\
         loaded = lambda: 'pkg._unidata' in sys.modules\n\
         print(c._js_m_toLowerCase('ABC'), c._js_m_normalize('abc'), loaded())\n\
         print(c._js_m_toLowerCase('\\u2c2f\\u00c9'), loaded() != new)\n\
         print(c._js_m_normalize('a\\u1ac1\\u0316').encode('unicode_escape').decode(), loaded() != new)\n\
         print(c._js_m_toLowerCase('\\u039f\\u0394\\u039f\\u03a3'), loaded())\n";
    let dir = scratch("unidata-core");
    let package = dir.join("pkg");
    std::fs::create_dir_all(&package).unwrap();
    std::fs::write(package.join("__init__.py"), "").unwrap();
    let status = Command::new(env!("CARGO_BIN_EXE_crabpot"))
        .arg("--emit-runtime")
        .arg(package.join("_crabpot_runtime.py"))
        .status()
        .unwrap();
    assert!(status.success());
    assert_eq!(
        py(&dir, script),
        "abc abc False\n\u{2c5f}\u{e9} True\na\\u0316\\u1ac1 True\n\u{3bf}\u{3b4}\u{3bf}\u{3c2} True\n"
    );
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn generated_modules_import_regex_names_from_the_core() {
    // The generated text is the one-module form: every runtime name comes from the core.
    let options = crabpot::Options {
        runtime_module: Some("._crabpot_runtime".to_string()),
        ..crabpot::Options::default()
    };
    let modules = crabpot::compile_modules(&[("withre.ts", WITHRE)], &options).unwrap();
    let code = &modules[0].code;
    assert!(code.contains("from ._crabpot_runtime import (  # noqa: F401\n"));
    assert!(code.contains("    _js_regexp_program_literal,\n"), "{code}");
    assert!(!code.contains("_regex import"), "{code}");
}

#[test]
fn inlined_and_single_file_runtimes_answer_alike() {
    // Inlined: the whole runtime is in the module (`runtime_single`), nothing else is imported.
    let dir = scratch("inlined");
    compile_into(&dir, None);
    assert_eq!(
        py(&dir, &probe_script("pkg._regex")),
        expected(false, false)
    );
    std::fs::remove_dir_all(&dir).unwrap();
    // One runtime file (what most tests write), top level and in a package.
    let dir = scratch("single");
    compile_into(&dir, Some("._crabpot_runtime"));
    std::fs::write(
        dir.join("pkg/_crabpot_runtime.py"),
        crabpot::runtime_single(),
    )
    .unwrap();
    assert_eq!(
        py(&dir, &probe_script("pkg._regex")),
        expected(false, false)
    );
    std::fs::remove_dir_all(&dir).unwrap();
    // A top-level core (no package) finds a top-level `_regex` beside it.
    let dir = scratch("toplevel");
    std::fs::write(dir.join("rt.py"), crabpot::RUNTIME).unwrap();
    std::fs::write(
        dir.join("_regex.py"),
        crabpot::runtime_submodule(crabpot::RUNTIME_SUBMODULES[0].1, "rt"),
    )
    .unwrap();
    let out = py(
        &dir,
        "import rt\nprint('_regex' in sys.modules)\nr = rt._js_regexp_new('b+', 'g')\nprint(rt._js_m_replace('abbc', r, '-'), '_regex' in sys.modules)\n",
    );
    assert_eq!(out, "False\na-c True\n");
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn a_new_submodule_needs_only_its_file_and_an_index_entry() {
    // A made-up `_probe` submodule: its file (import from the core, `__all__`, one helper) and its
    // entry in the core's `_JS_SUBMODULES`; the emitted, inlined and routed forms all work.
    let probe = "# A made-up submodule.\nfrom .runtime import (  # noqa: F401\n    _js_str,\n)\n\n__all__ = [\n    \"_JS_PROBE_N\",\n    \"_js_probe_twice\",\n]\n\n\n_JS_PROBE_N = 2\n\n\ndef _js_probe_twice(value):\n    return _js_str(value) * _JS_PROBE_N\n";
    let index = "_JS_SUBMODULES: _Final = {\n";
    assert_eq!(crabpot::RUNTIME.matches(index).count(), 1);
    let core = crabpot::RUNTIME.replacen(
        index,
        &format!("{index}    \"_probe\": (\"_js_probe_\", \"_JS_PROBE_\"),\n"),
        1,
    );
    let script = "import pkg.core as c\nprint('pkg._probe' in sys.modules)\nprint(c._js_probe_twice(21), c._JS_PROBE_N, 'pkg._probe' in sys.modules, 'pkg._regex' in sys.modules)\n";
    let dir = scratch("probe");
    let package = dir.join("pkg");
    std::fs::create_dir_all(&package).unwrap();
    std::fs::write(package.join("__init__.py"), "").unwrap();
    std::fs::write(package.join("core.py"), &core).unwrap();
    std::fs::write(
        package.join("_probe.py"),
        crabpot::runtime_submodule(probe, ".core"),
    )
    .unwrap();
    assert_eq!(py(&dir, script), "False\n2121 2 True False\n");
    let single = crabpot::runtime_single_of(&core, &[("_probe", probe)]);
    std::fs::remove_file(package.join("_probe.py")).unwrap();
    std::fs::write(package.join("core.py"), single).unwrap();
    assert_eq!(py(&dir, script), "False\n2121 2 False False\n");
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn cli_top_level_runtime_runs_a_regex_program() {
    // J105-HPX (F-HPR-1): through the CLI, `--emit-runtime <dir>/rt.py --runtime-module rt` writes a
    // top-level core and a `_regex.py` that imports it as `rt` (absolute); a module compiled with
    // `--runtime-module rt` into the same directory imports top level and answers as Node.
    let dir = scratch("cli-toplevel");
    let crabpot = |args: &[&std::ffi::OsStr]| {
        let out = Command::new(env!("CARGO_BIN_EXE_crabpot"))
            .args(args)
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
    };
    let fixture =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/runtime_split/withre.ts");
    let rt = dir.join("rt.py");
    let module = dir.join("withre.py");
    crabpot(&[
        "--emit-runtime".as_ref(),
        rt.as_os_str(),
        "--runtime-module".as_ref(),
        "rt".as_ref(),
    ]);
    crabpot(&[
        fixture.as_os_str(),
        "-o".as_ref(),
        module.as_os_str(),
        "--runtime-module".as_ref(),
        "rt".as_ref(),
    ]);
    let out = py(
        &dir,
        "import json, withre\nprint(json.dumps(withre.probe(), separators=(',', ':')), '_regex' in sys.modules)\n",
    );
    assert_eq!(out, format!("{} True\n", NODE.lines().next().unwrap()));
    // Written without the flag, `_regex.py` imports `.rt`: the first regex name is refused by name.
    crabpot(&["--emit-runtime".as_ref(), rt.as_os_str()]);
    let out = Command::new(python())
        .current_dir(&dir)
        .args([
            "-I",
            "-c",
            "import sys; sys.path.insert(0, '.')\nimport withre",
        ])
        .output()
        .unwrap();
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(!out.status.success());
    assert!(
        stderr.contains("ImportError: crabpot: the top-level runtime rt cannot load _regex.py beside it (attempted relative import with no known parent package); write it with --emit-runtime <dir>/rt.py --runtime-module rt"),
        "{stderr}"
    );
    std::fs::remove_dir_all(dir).unwrap();
}

/// J105-RFX (RFR M3a, from RF2's F-split-only gap): every name a submodule reads is bound in it (an
/// import from the core, a definition, an assignment) or is a builtin, checked on the files
/// `--emit-runtime` writes. A name the core has but a submodule forgot to import passes every test
/// that runs `runtime_single()` and fails for a user at the first call.
#[test]
fn each_submodule_resolves_every_free_name() {
    let dir = scratch("freenames");
    let host = crabpot::Host::default();
    let files = crabpot::runtime_files("_crabpot_runtime", Some("._crabpot_runtime"), &host);
    assert!(files.len() > 2);
    for (file, text) in &files {
        std::fs::write(dir.join(file), text).unwrap();
    }
    let out = py(
        &dir,
        r#"
import ast, builtins, pathlib
for f in sorted(pathlib.Path('.').glob('_*.py')):
    if f.name == '_crabpot_runtime.py':
        continue
    tree = ast.parse(f.read_text())
    bound = set(dir(builtins))
    for node in ast.walk(tree):
        if isinstance(node, (ast.FunctionDef, ast.AsyncFunctionDef, ast.ClassDef)):
            bound.add(node.name)
        elif isinstance(node, ast.Name) and isinstance(node.ctx, (ast.Store, ast.Del)):
            bound.add(node.id)
        elif isinstance(node, ast.alias):
            bound.add((node.asname or node.name).split('.')[0])
        elif isinstance(node, ast.arg):
            bound.add(node.arg)
        elif isinstance(node, ast.ExceptHandler) and node.name:
            bound.add(node.name)
    for node in ast.walk(tree):
        if isinstance(node, ast.Name) and isinstance(node.ctx, ast.Load) and node.id not in bound:
            print(f'{f.name}:{node.lineno}: {node.id}')
print('checked')
"#,
    );
    std::fs::remove_dir_all(&dir).unwrap();
    assert_eq!(out, "checked\n", "{out}");
}

/// J105-RTS: the free-name check of every runtime file (`tests/fixtures/runtime_split/names.py`): no
/// submodule reads a name it lacks (RF2's six F-split-only NameErrors were that), none reads its own
/// `globals()` for a core name, no code that runs at import reads a name of a later submodule, and the
/// core reads a submodule name only on the pinned lines (`names.txt`): a new one is a decision.
#[test]
fn every_runtime_file_reads_only_names_it_has() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let out = Command::new(python())
        .args(["-I"])
        .arg(root.join("tests/fixtures/runtime_split/names.py"))
        .arg(root.join("python/crabpot"))
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let got = String::from_utf8(out.stdout).unwrap();
    assert!(!got.contains("BAD "), "{got}");
    assert_eq!(
        got, PINNED_NAMES,
        "the pinned eager and unguarded reads changed"
    );
}

const PINNED_NAMES: &str = include_str!("fixtures/runtime_split/names.txt");

/// J105-RTS: the check above is a real check. A submodule that forgets an import, reads
/// `globals()`, or runs code at import that reads a later submodule's name is reported.
#[test]
fn the_free_name_check_reports_a_missing_import() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let dir = scratch("names-red");
    for (name, text) in std::iter::once(("runtime", crabpot::RUNTIME))
        .chain(crabpot::RUNTIME_SUBMODULES.iter().copied())
    {
        std::fs::write(dir.join(format!("{name}.py")), text).unwrap();
    }
    let (sub, text) = crabpot::RUNTIME_SUBMODULES
        .iter()
        .find(|(name, _)| *name == "_numeric")
        .unwrap();
    let broken = text.replacen(" _js_to_numeric,", "", 1).replacen(
        "\n__all__ = [",
        "\n_JS_NUMERIC_PROBE = globals()\n_JS_NUMERIC_RAISE = _JsReferenceError(\"x\")\n__all__ = [",
        1,
    );
    assert_ne!(&broken, text);
    std::fs::write(dir.join(format!("{sub}.py")), broken).unwrap();
    let regex = crabpot::RUNTIME_SUBMODULES[0].1;
    let early = regex.replacen(
        "\n__all__ = [",
        "\n_JS_RE_PROBE = _js_console_log\n__all__ = [",
        1,
    );
    assert_ne!(early, regex);
    std::fs::write(dir.join("_regex.py"), early).unwrap();
    let out = Command::new(python())
        .arg("-I")
        .arg(root.join("tests/fixtures/runtime_split/names.py"))
        .arg(&dir)
        .output()
        .unwrap();
    let got = String::from_utf8(out.stdout).unwrap();
    assert!(
        got.contains(
            "BAD _numeric: reads _js_to_numeric, which it neither defines nor imports from the core"
        ),
        "{got}"
    );
    assert!(
        got.contains("BAD _numeric: reads globals(), its own namespace"),
        "{got}"
    );
    // J105-RTS: a new `_JsReferenceError` raise site in a submodule is pinned (3.14+'s "Did you mean").
    assert!(got.contains("nameerror _numeric module-level"), "{got}");
    assert!(
        got.contains("BAD _regex: its module-level code reads _js_console_log of _console, which comes after it"),
        "{got}"
    );
    std::fs::remove_dir_all(dir).unwrap();
}

/// The probe fixtures (`tests/fixtures/<dir>/<name>.ts` with an exported `probe()` and a `.node.txt`) of
/// these directories: what `fixtures_answer_alike_in_both_layouts` runs.
const PROBE_DIRS: &[&str] = &[
    "b3", "bi1", "cf1", "cfx", "cfx2", "dr", "ex1", "fm2", "fm2b", "fm4", "fmx", "fx1", "fx3",
    "holey", "ma3", "ngx", "nk1", "nkx", "op1", "op2", "opx", "sc1", "scx", "tf1",
];

/// J105-RTS (brief step 3): every probe fixture runs in the SHIPPED split layout (the core and each
/// submodule as `--emit-runtime` writes them, stripped) and answers there exactly as in
/// `runtime_single()`, its error included. The whole suite runs in that layout too with
/// `CRABPOT_TEST_LAYOUT=split` (`tests/b3_support`, `tests/dr_support`): each fixture's own test then compares
/// the split layout with Node, so this test has nothing left to show there and does not run (J105-TST).
///
/// J105-TST: a fixture that answers what Node answered is done after its split run (its own test holds the
/// single layout to the same text); only another answer, or an error, needs the single run beside it.
#[test]
fn fixtures_answer_alike_in_both_layouts() {
    if std::env::var("CRABPOT_TEST_LAYOUT").is_ok_and(|v| v == "split") {
        eprintln!("skipped: every fixture's own test runs split here");
        return;
    }
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
    let mut probes = Vec::new();
    for dir in PROBE_DIRS {
        let mut names: Vec<PathBuf> = std::fs::read_dir(root.join(dir))
            .unwrap()
            .map(|e| e.unwrap().path())
            .filter(|p| p.extension().is_some_and(|x| x == "ts"))
            .filter(|p| p.with_extension("node.txt").is_file())
            .filter(|p| {
                std::fs::read_to_string(p)
                    .unwrap()
                    .contains("\nexport function probe()")
            })
            .collect();
        names.sort();
        probes.extend(names);
    }
    assert!(probes.len() >= 440, "{}", probes.len());
    let last_line = |stderr: &str| stderr.trim_end().lines().last().unwrap_or("").to_string();
    let failures: Vec<String> = std::thread::scope(|scope| {
        let chunks: Vec<&[PathBuf]> = probes.chunks(probes.len().div_ceil(8)).collect();
        let handles: Vec<_> = chunks
            .into_iter()
            .map(|chunk| {
                scope.spawn(move || {
                    let mut bad = Vec::new();
                    for path in chunk {
                        let source = std::fs::read_to_string(path).unwrap();
                        let name = format!(
                            "rts-{}-{}",
                            path.parent()
                                .unwrap()
                                .file_name()
                                .unwrap()
                                .to_str()
                                .unwrap(),
                            path.file_stem().unwrap().to_str().unwrap()
                        );
                        if crabpot::compile_modules(
                            &[("src/main.ts", source.as_str())],
                            &b3_support::options(),
                        )
                        .is_err()
                        {
                            continue;
                        }
                        let split =
                            b3_support::try_run_split(&name, &[("src/main.ts", &source)], "main");
                        let node =
                            std::fs::read_to_string(path.with_extension("node.txt")).unwrap();
                        if split
                            .as_ref()
                            .is_ok_and(|s| s.trim_end() == node.trim_end())
                        {
                            continue;
                        }
                        let single =
                            b3_support::try_run_single(&name, &[("src/main.ts", &source)], "main");
                        let same = match (&single, &split) {
                            (Ok(a), Ok(b)) => a == b,
                            (Err(a), Err(b)) => last_line(a) == last_line(b),
                            _ => false,
                        };
                        if !same {
                            bad.push(format!(
                                "{}: single {single:?}\nsplit {split:?}",
                                path.display()
                            ));
                        }
                    }
                    bad
                })
            })
            .collect();
        handles
            .into_iter()
            .flat_map(|h| h.join().unwrap())
            .collect()
    });
    assert!(failures.is_empty(), "{}", failures.join("\n\n"));
}
