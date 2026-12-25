//! J105-NGX: the review findings of J105-NGR on the Node globals, each a fixture `tests/fixtures/ngx/<name>.ts`
//! whose Node v26.13.0 answer is `<name>.node.txt` (stdout, `--stderr--`, stderr, `--exit <status>`), recorded in
//! the environment its header names: `// env: K=V ...` beside PATH, HOME and LANG, `// python: <args>` for the
//! Python side only (`-X cpu_count=2` stands for what a Node process does not read), `// program: <args>` for a
//! program entry (`node file.ts args` / `python -m pkg.<module> args`: its top-level statements run, no `probe()`). Python runs WITHOUT `-I`, as a
//! host program does, so a `PYTHON*` variable reaches it (J105-NGR's B4 blind spot).
use std::path::{Path, PathBuf};
use std::process::Command;

fn options() -> crabpot::Options {
    crabpot::Options {
        runtime_module: Some("._crabpot_runtime".to_string()),
        ..crabpot::Options::default()
    }
}

fn fixtures() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/ngx")
}

fn header<'a>(source: &'a str, key: &str) -> Vec<&'a str> {
    let prefix = format!("// {key}: ");
    source
        .lines()
        .filter_map(|line| line.strip_prefix(prefix.as_str()))
        .flat_map(str::split_whitespace)
        .collect()
}

/// Compiles fixture `name` (with `extra` sources beside it), runs its `probe()` and returns the recorded-form text.
pub fn run_fixture(name: &str) -> String {
    // A `<name>.js` fixture is a JavaScript module (no type checker held its calls), else `<name>.ts`.
    let ext = if fixtures().join(format!("{name}.js")).is_file() {
        "js"
    } else {
        "ts"
    };
    let source = std::fs::read_to_string(fixtures().join(format!("{name}.{ext}"))).unwrap();
    let path = format!("src/{name}.{ext}");
    let modules = match crabpot::compile_modules(&[(path.as_str(), source.as_str())], &options()) {
        Ok(modules) => modules,
        Err(lines) => return format!("REFUSED\n{}\n", lines.join("\n")),
    };
    let dir = std::env::temp_dir().join(format!(
        "crabpot-ngx-{name}-{}-{:?}",
        std::process::id(),
        std::thread::current().id()
    ));
    let _ = std::fs::remove_dir_all(&dir);
    let package = dir.join("pkg");
    std::fs::create_dir_all(&package).unwrap();
    std::fs::write(package.join("__init__.py"), "").unwrap();
    for module in &modules {
        std::fs::write(
            package.join(format!("{}.py", module.py_module)),
            &module.code,
        )
        .unwrap();
    }
    let status = Command::new(env!("CARGO_BIN_EXE_crabpot"))
        .arg("--emit-runtime")
        .arg(package.join("_crabpot_runtime.py"))
        .status()
        .unwrap();
    assert!(status.success());
    let python = std::env::var("CRABPOT_PYTHON").unwrap_or_else(|_| "python3".into());
    let mut command = Command::new(python);
    command
        .current_dir(&dir)
        .env_clear()
        .env("PATH", "/usr/bin:/bin")
        .env("HOME", "/tmp/ngxhome")
        .env("LANG", "en_US.UTF-8");
    for pair in header(&source, "env") {
        let (key, value) = pair.split_once('=').unwrap();
        command.env(key, value);
    }
    for key in header(&source, "unset") {
        command.env_remove(key);
    }
    command.args(header(&source, "python"));
    if source.lines().any(|line| line.starts_with("// program:")) {
        // A program entry: `python -m pkg.<module> args`, as `node file.ts args` (its top-level statements run).
        command.args(["-m", &format!("pkg.{}", modules[0].py_module)]);
        command.args(header(&source, "program"));
    } else {
        command.args([
            "-c",
            &format!("from pkg.{} import probe; probe()", modules[0].py_module),
        ]);
    }
    let out = command.output().unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
    let err = String::from_utf8(out.stderr).unwrap();
    let err = match err.find("(node:") {
        Some(at) => {
            let end = err[at..].find(')').unwrap() + at;
            format!("{}(node:PID{}", &err[..at], &err[end..])
        }
        None => err,
    };
    format!(
        "{}--stderr--\n{}--exit {}\n",
        String::from_utf8(out.stdout).unwrap(),
        err,
        out.status.code().unwrap_or(-1)
    )
}

/// The fixture prints what Node printed.
pub fn assert_node(name: &str) {
    let expect = std::fs::read_to_string(fixtures().join(format!("{name}.node.txt"))).unwrap();
    assert_eq!(run_fixture(name), expect, "{name}");
}

/// The fixture stops at run time with a crabpot refusal (`... is outside the subset`), status 1.
pub fn assert_loud(name: &str) {
    let got = run_fixture(name);
    assert!(
        got.contains("is outside the subset") && got.ends_with("--exit 1\n"),
        "{name}: {got}"
    );
}

#[test]
fn b1_env_answers_object_prototype_names_as_node() {
    assert_node("b1_env_proto_names");
    assert_loud("b1_env_inherited_read");
}

#[test]
fn b2_m2_numeric_inspect_options_at_their_edges_print_as_node() {
    assert_node("b2_m2_option_edges");
}

#[test]
fn b3_force_color_beside_no_color_is_refused_for_strings_too() {
    // Node prints `hi`, `a b` and its warning (the `.node.txt`); crabpot stops before printing either.
    let got = run_fixture("b3_force_no_color_strings");
    assert!(
        got.starts_with("--stderr--\n") && got.contains("FORCE_COLOR beside NO_COLOR"),
        "{got}"
    );
    assert_loud("b3_force_no_color_strings");
}

#[test]
fn m5_console_primitives_print_as_node() {
    assert_node("m5_console_primitives");
}

#[test]
fn b4_hardware_concurrency_ignores_pythons_cpu_override() {
    // The recorded Node answer is this machine's count, so the test compares with the count libuv reads on macOS
    // (`sysconf(_SC_NPROCESSORS_ONLN)`, which Rust's `available_parallelism` also reads there).
    if !cfg!(target_os = "macos") {
        assert_loud("b4_hardware_concurrency");
        return;
    }
    let cpus = std::thread::available_parallelism().unwrap().get();
    assert_eq!(
        run_fixture("b4_hardware_concurrency"),
        format!("{cpus}\n--stderr--\n--exit 0\n")
    );
}

/// Runs `scripts/corpus/classify.py` on refusal lines and returns each line's class.
pub fn classify(lines: &[String]) -> Vec<String> {
    let python = std::env::var("CRABPOT_PYTHON").unwrap_or_else(|_| "python3".into());
    let script = format!(
        "import importlib.util, sys\nsys.dont_write_bytecode = True\n\
         spec = importlib.util.spec_from_file_location('c', {:?})\n\
         c = importlib.util.module_from_spec(spec); spec.loader.exec_module(c)\n\
         for line in sys.stdin.read().splitlines():\n    print(c.classify_line(line)[0])\n",
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("scripts/corpus/classify.py")
            .to_str()
            .unwrap()
    );
    let mut child = Command::new(python)
        .args(["-I", "-c", &script])
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    use std::io::Write;
    child
        .stdin
        .take()
        .unwrap()
        .write_all(lines.join("\n").as_bytes())
        .unwrap();
    let out = child.wait_with_output().unwrap();
    assert!(out.status.success());
    String::from_utf8(out.stdout)
        .unwrap()
        .lines()
        .map(str::to_string)
        .collect()
}

/// J105-NGX B5 refused `__proto__: v` in an object literal (C06b) until the prototype model.
/// J105-PMX: since J105-PM1 it links the new object's prototype (`pmx_review::proto_literal_key`
/// proves the forms against Node); a computed `['__proto__']` stays an own key.
#[test]
fn b5_a_proto_key_in_an_object_literal_links_the_prototype() {
    for source in [
        "{ __proto__: null, a: 1 }",
        "{ a: 1, '__proto__': { inherited: 1 } }",
    ] {
        let src = format!("export function f(): unknown {{\n  return {source};\n}}\n");
        match crabpot::compile(&src, "t.ts", &options()) {
            Ok(code) => assert!(code.contains("_JS_OB_PROTO_KEY"), "{source}:\n{code}"),
            Err(lines) => panic!("{source} refused: {lines:?}"),
        }
    }
    assert_node("b5_computed_proto_key");
}

#[test]
fn m1_block_bindings_named_like_ng1_globals_are_ordinary_scoping() {
    assert_node("m1_block_shadows");
    // The one case that stays refused: the module also names the global outside the binding's scope (in the
    // same function, or in a function nested in it, the Python local would answer for the global), with a
    // sentence classify.py names (C09), never C14.
    for (body, line) in [
        (
            "if (x > 0) { const escape = 'e'; return escape; }\n  return escape('a b');",
            2,
        ),
        (
            "{ const self = 1; x += self; }\n  const g = (): unknown => navigator;\n  { const navigator = 2; x += navigator; }\n  return String(g()) + x;",
            4,
        ),
    ] {
        let src = format!("export function f(x: number): string {{\n  {body}\n}}\n");
        match crabpot::compile(&src, "t.ts", &options()) {
            Ok(code) => panic!("compiled:\n{code}"),
            Err(lines) => {
                assert_eq!(lines.len(), 1, "{lines:?}");
                assert!(
                    lines[0].starts_with(&format!("t.ts:{line}:"))
                        && lines[0].contains(
                            "unsupported local binding that shadows a global the module also reads"
                        ),
                    "{lines:?}"
                );
                let class = classify(&lines);
                assert!(class[0].starts_with("C09 "), "{class:?}");
            }
        }
    }
}

#[test]
fn m1_m3_env_stores_to_string_and_answers_own_names() {
    assert_node("m1_m3_env_write_has_own");
}

#[test]
fn m4_the_global_object_answers_the_node_globals_as_node() {
    assert_node("m4_global_identity");
}

/// Runs `code` with the emitted runtime importable as `pkg._crabpot_runtime` and returns its stdout.
fn runtime_python(tag: &str, code: &str) -> String {
    let dir = std::env::temp_dir().join(format!(
        "crabpot-ngx-rt-{tag}-{}-{:?}",
        std::process::id(),
        std::thread::current().id()
    ));
    let _ = std::fs::remove_dir_all(&dir);
    let package = dir.join("pkg");
    std::fs::create_dir_all(&package).unwrap();
    std::fs::write(package.join("__init__.py"), "").unwrap();
    let status = Command::new(env!("CARGO_BIN_EXE_crabpot"))
        .arg("--emit-runtime")
        .arg(package.join("_crabpot_runtime.py"))
        .status()
        .unwrap();
    assert!(status.success());
    let python = std::env::var("CRABPOT_PYTHON").unwrap_or_else(|_| "python3".into());
    let out = Command::new(python)
        .current_dir(&dir)
        .args(["-I", "-c", code])
        .output()
        .unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).unwrap()
}

/// m2: the hook `_binary`'s Crypto object calls for a member it does not hold (integration item for BYX):
/// `randomUUID` called is a v4 UUID, read as a value the detached function, anything else None.
#[test]
fn m2_the_crypto_member_hook_answers_random_uuid() {
    let got = runtime_python(
        "m2",
        "import re, sys\nsys.path.insert(0, '.')\nimport pkg._crabpot_runtime as r\n\
         h = r._js_module_getattr('_js_node_crypto_member')\n\
         u = h('randomUUID', True)()\n\
         print(bool(re.fullmatch('[0-9a-f]{8}-[0-9a-f]{4}-4[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}', u)))\n\
         try:\n    h('randomUUID', False)()\nexcept Exception as e:\n    print(type(e).__name__, e)\n\
         print(h('subtle', True), h('getRandomValues', True))\n",
    );
    assert_eq!(
        got,
        "True\n_JsTypeError Value of \"this\" must be of type Crypto\nNone None\n"
    );
}

/// Q-NGR-1 = (A): a compiled program entry answers argv in Node's shape and exits with exitCode; a package refuses
/// both loudly.
#[test]
fn q1_argv_and_exit_code_by_mode() {
    assert_node("q1_program_argv_exit");
    assert_loud("q1_package_argv");
    assert_loud("q1_package_exit_code");
}

/// Q-P6-4: process.versions / process.release are the pinned Node's.
#[test]
fn p64_versions_and_release_are_the_pinned_nodes() {
    assert_node("p64_versions_release");
}

/// Q-NGR-1 = (A): a host file may declare `process.argv` for a package (a function row, as `process.pid`).
#[test]
fn q1_a_host_row_declares_argv_for_a_package() {
    let dir = std::env::temp_dir().join(format!("crabpot-ngx-argv-host-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("adapters.py"),
        "def process_argv():\n    return ['node', '/app/main.js']\n",
    )
    .unwrap();
    let toml = "generator = \"crabpot (test host)\"\nadapter_source = \"adapters.py\"\n\n[[adapter]]\nname = \"process.argv\"\npy_name = \"process_argv\"\nkind = \"function\"\nwhy = \"test: the host's own command line\"\n";
    let host = crabpot::Host::parse_named(toml, &dir, "crabpot.toml", false)
        .unwrap_or_else(|e| panic!("{e}"));
    let hosted = crabpot::Options {
        host: std::sync::Arc::new(host),
        ..options()
    };
    let py = crabpot::compile(
        "export function args(): string[] {\n  return process.argv.slice(2);\n}\n",
        "src/args.ts",
        &hosted,
    )
    .unwrap_or_else(|e| panic!("{e:?}"));
    std::fs::remove_dir_all(&dir).unwrap();
    assert!(py.contains("process_argv()"), "{py}");
    assert!(!py.contains("_JS_NODE_PROCESS"), "{py}");
}

/// Q-NGR-2 = (A): ICU's default locale, against Node v26.13.0 under 1,969 environments (every locale ICU ships as
/// `LANG=<locale>` with and without `.UTF-8`, precedence of LC_ALL / LC_MESSAGES / LANG, odd forms): each answer
/// is Node's or a loud refusal, never another tag; every shipped locale answers.
#[test]
fn q2_navigator_language_is_icus_default_locale() {
    let matrix =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/ngx/q2_locale_matrix.jsonl");
    let code = format!(
        "import json, sys\nsys.path.insert(0, '.')\nimport pkg._crabpot_runtime as r\n\
         f = r._js_module_getattr('_js_node_default_locale')\n\
         tags = set()\n\
         for group in r._js_module_getattr('_JS_NODE_LOCALES').split(','):\n    base, *words = group.split()\n    \
         language = base\n    tags.add(base)\n    for word in words:\n        \
         base = language if len(word) == 4 else base\n        tags.add(base + '-' + word)\n        \
         base = base + '-' + word if len(word) == 4 else base\n\
         assert len(tags) == 949 and {{'az', 'az-AZ', 'az-Cyrl', 'az-Cyrl-AZ', 'ar-001'}} <= tags, len(tags)\n\
         same = loud = 0\n\
         for line in open({:?}):\n    env, node = json.loads(line)\n    \
         try:\n        got = f(env)\n    except TypeError as e:\n        \
         assert 'outside the subset' in str(e), e\n        \
         base = env.get('LANG', '').split('.')[0]\n        \
         assert not (len(env) == 1 and '-' not in base and base.replace('_', '-') in tags), env\n        \
         loud += 1\n        continue\n    \
         assert got == node, (env, got, node)\n    same += 1\n\
         print(same, loud)\n",
        matrix.to_str().unwrap()
    );
    assert_eq!(runtime_python("q2", &code), "1935 34\n");
    assert_node("q2_navigator_language");
    assert_loud("q2_navigator_language_alias");
}

/// NGR L1: `process.stdout.write(chunk)` as a whole statement writes as Node; read as a value it stays refused.
#[test]
fn l1_stdout_write_in_statement_position() {
    assert_node("l1_stdout_write");
}

/// NGR L6: a RegExp in color prints Node's highlighted pattern.
#[test]
fn l6_regexp_in_color_is_nodes_highlighter() {
    assert_node("l6_regexp_color");
}

/// NGR L4: `_unidata`'s column widths are ICU's over every code point from U+007F (Node's dump,
/// `l4_icu_width.txt`: `start end width` ranges of the 0s and 2s), and inspect's grouping by width prints as Node.
#[test]
fn l4_column_widths_are_icus() {
    let dump = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/ngx/l4_icu_width.txt");
    let code = format!(
        "import sys\nsys.path.insert(0, '.')\nimport pkg._crabpot_runtime as r\n\
         t = r._js_module_getattr('_js_unidata_table')\n\
         def ranges(bounds):\n    return [(bounds[k], bounds[k + 1] - 1) for k in range(0, len(bounds), 2)]\n\
         got = sorted([(a, b, 0) for a, b in ranges(t(8))] + [(a, b, 2) for a, b in ranges(t(9))])\n\
         node = []\n\
         for line in open({:?}):\n    a, b, w = line.split()\n    a, b, w = int(a, 16), int(b, 16), int(w)\n    \
         if node and node[-1][2] == w and node[-1][1] + 1 == a:\n        node[-1] = (node[-1][0], b, w)\n    \
         elif node and node[-1][2] == w and node[-1][1] == 0xD7FF and a == 0xE000:\n        node[-1] = (node[-1][0], b, w)\n    \
         else:\n        node.append((a, b, w))\n\
         merged = []\n\
         for a, b, w in got:\n    \
         if merged and merged[-1][2] == w and (merged[-1][1] + 1 == a or (merged[-1][1] == 0xD7FF and a == 0xE000)):\n        merged[-1] = (merged[-1][0], b, w)\n    \
         else:\n        merged.append((a, b, w))\n\
         print(merged == node, len(node))\n",
        dump.to_str().unwrap()
    );
    let got = runtime_python("l4", &code);
    assert!(got.starts_with("True "), "{got}");
    assert_node("l4_column_width");
}

/// NGR L5 (integration item for AS): with the event loop's tick queue (`_js_p_next_tick`; J105-ASX: where a later
/// tick will run, `_js_p_tick_queue`, which a synchronous Python call like this one has not, so it is faked here;
/// the real one in a compiled program: `as1_promises::emit_warning_prints_on_a_later_tick`) emitWarning
/// and the FORCE_COLOR warning are scheduled, and the lines are Node's (recorded: `emitWarning('w1')`,
/// `('w2', 'DeprecationWarning', 'DEP0001')`, `('w3', { type: 'CustomWarning', code: 'X1', detail: 'more' })`);
/// without it both stay refusals (`b3_...`, ng1's loud cases).
#[test]
fn l5_warnings_are_scheduled_on_the_tick_queue_when_there_is_one() {
    let code = "import sys, io\nsys.path.insert(0, '.')\nimport pkg._crabpot_runtime as r\n\
        node = sys.modules['pkg._node'] if 'pkg._node' in sys.modules else None\n\
        r._js_module_getattr('_js_node_pid')\nnode = sys.modules['pkg._node']\n\
        jobs = []\n\
        real = node._js_module_getattr\n\
        def fake(name):\n    if name == '_js_p_tick_queue':\n        return lambda: lambda f, a, b: jobs.append((f, a, b))\n    return real(name)\n\
        before = node._js_node_next_tick()\n\
        node._js_module_getattr = fake\n\
        err = io.StringIO()\nsys.stderr = err\n\
        node._js_node_emit_warning('w1')\n\
        node._js_node_emit_warning('w2', 'DeprecationWarning', 'DEP0001')\n\
        node._js_node_emit_warning('w3', {'type': 'CustomWarning', 'code': 'X1', 'detail': 'more'})\n\
        print('sync', len(jobs), repr(err.getvalue()))\n\
        for f, a, b in jobs:\n    f(a, b)\n\
        sys.stderr = sys.__stderr__\n\
        import os, re\nprint(before is None)\n\
        print(re.sub(r'\\(node:\\d+\\)', '(node:PID)', err.getvalue()), end='')\n";
    assert_eq!(
        runtime_python("l5", code),
        "sync 3 ''\nTrue\n(node:PID) Warning: w1\n(Use `node --trace-warnings ...` to show where the warning was created)\n\
         (node:PID) [DEP0001] DeprecationWarning: w2\n(node:PID) [X1] CustomWarning: w3\nmore\n"
    );
}

/// J105-NGR's rule (B1): every host object answers `in` for Object.prototype's names as Node; reading one off a host
/// object is an inherited read, refused loudly.
#[test]
fn r_every_host_object_answers_object_prototype_names() {
    assert_node("r_host_proto_names");
    assert_loud("r_host_proto_read");
}

/// J105-NGR's C14 rule (M1): a refusal sentence the lowering writes must classify outside C14 ("other") under the gate
/// rules of `scripts/corpus/classify.py`. Every literal sentence of `src/lower.rs` and `src/lower/*.rs` is classified;
/// the ones still C14 are pinned (`c14_sentences.txt`, older than this rule), so a new C14 sentence fails here. The
/// sentences built with `format!` that NG touches are checked by name.
#[test]
fn c14_no_new_lowering_sentence_reads_as_other() {
    let root = env!("CARGO_MANIFEST_DIR");
    let code = format!(
        "import glob, importlib.util, os, re\nroot = {root:?}\n\
         spec = importlib.util.spec_from_file_location('c', os.path.join(root, 'scripts/corpus/classify.py'))\n\
         c = importlib.util.module_from_spec(spec); spec.loader.exec_module(c)\n\
         files = [os.path.join(root, 'src/lower.rs')] + sorted(glob.glob(os.path.join(root, 'src/lower/*.rs')))\n\
         text = ''.join(open(f, encoding='utf-8').read() for f in files)\n\
         pat = re.compile(r'\\.refuse\\(\\s*[^,;]*?,\\s*\"((?:[^\"\\\\]|\\\\.)*)\"\\s*,?\\s*\\)', re.S)\n\
         consts = dict(re.findall(r'const ([A-Z_]+): &str =\\s*\"((?:[^\"\\\\]|\\\\.)*)\";', text, re.S))\n\
         pat2 = re.compile(r'\\.refuse\\(\\s*[^,;]*?,\\s*([A-Z_]+)\\s*,?\\s*\\)', re.S)\n\
         sents = set(m.group(1) for m in pat.finditer(text)) | set(consts[m.group(1)] for m in pat2.finditer(text) if m.group(1) in consts)\n\
         c14 = sorted(s for s in sents if c.classify_line(f't.ts:1:1: unsupported {{s}}: x')[0].startswith('C14'))\n\
         pinned = open(os.path.join(root, 'tests/fixtures/ngx/c14_sentences.txt'), encoding='utf-8').read().split('\\n')\n\
         print(len(sents) > 100, [s for s in c14 if s not in pinned])\n\
         for s in ['block-scoped binding `escape` shadows a global the compiler maps to a runtime helper (declare it at the function\\'s own level or rename it)',\n\
                   'local binding that shadows a global the module also reads (`self`): one Python local per name per function',\n\
                   'object literal __proto__ (a prototype link)', 'global process']:\n    \
         print(c.classify_line(f't.ts:1:1: unsupported {{s}}: x')[0][:4])\n"
    );
    let python = std::env::var("CRABPOT_PYTHON").unwrap_or_else(|_| "python3".into());
    let out = Command::new(python)
        .args(["-I", "-c", &code])
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(
        String::from_utf8(out.stdout).unwrap(),
        "True []\nC09 \nC09 \nC06b\nC12c\n"
    );
}

/// Merge of main 8eccb66 (G6): only a module that reads `process.argv` or names `process.exitCode` is a program
/// entry with the trailer; a package module that reads `process.env` (28 of G6's member modules at the pin) keeps none.
#[test]
fn q1_only_an_argv_or_exit_code_module_gets_the_program_trailer() {
    let trailer = "if __name__ == \"__main__\":\n    _js_program_end()";
    let cases = [
        (
            "export function f(): string {\n  return process.env.HOME ?? '';\n}\n",
            false,
        ),
        (
            "export function f(): string {\n  return process.platform;\n}\n",
            false,
        ),
        (
            "export function f(): void {\n  process.exitCode = 2;\n}\n",
            true,
        ),
        (
            "export function f(): string[] {\n  return process.argv;\n}\n",
            true,
        ),
        (
            "export function f(): string[] {\n  return process . argv;\n}\n",
            true,
        ),
        (
            "export function f(o: { argvx: number }): number {\n  return o.argvx + process.pid;\n}\n",
            false,
        ),
    ];
    for (source, expected) in cases {
        let out = crabpot::compile(source, "t.ts", &options())
            .unwrap_or_else(|e| panic!("{source}: {e:?}"));
        assert_eq!(out.contains(trailer), expected, "{source}");
    }
}

/// Merge of main 747a7a4 (BI): the console's primitive path and `_inspect` print a BigInt in base 10 past CPython's
/// `str(int)` digit cap (`_js_int_to_radix`), as BI's core does.
#[test]
fn bi_console_prints_a_bigint_past_the_digit_cap() {
    assert_node("bi_console_big");
}

/// J105-NGX (driver gate RED at 5e79844, semver: `_create_token() missing 1 required positional argument`): a direct
/// call in a JavaScript module passing fewer arguments than the function declares reads each missing one as
/// `undefined` (function, arrow, nested arrow, constructor, method); a `$` in a name is spelled so Python parses
/// it (semver's `($0, from, ...) =>`, a TypeScript `$a`).
#[test]
fn g1_g2_js_missing_arguments_and_dollar_names_run_as_node() {
    assert_node("g1_js_missing_arguments");
    assert_node("g2_dollar_names");
}

/// J105-NGX (driver gate, semver's six `satisfies` cases: `new SemVer(version)` answering `version` was the run-time
/// refusal `a constructor's return of an object other than this`): `new` of a class that extends no other answers
/// the object its constructor returned (metaclass `_JsClsNew`); a `catch` does not take that return, a `finally`
/// runs. J105-SY3: a class extending such a class takes the object as its `this` in `super()` and answers
/// it from `new` too.
#[test]
fn g3_g4_a_base_constructor_returning_an_object_answers_it_from_new() {
    assert_node("g3_ctor_returns_object");
    assert_node("g4_derived_ctor_return");
}
