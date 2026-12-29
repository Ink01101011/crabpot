//! crabpot: compile a TypeScript module, in the subset `SUBSET.md` lists, into a Python module.
//!
//! The parser is `oxc_parser`; this crate only lowers its AST. Anything outside the subset is a
//! compile-time refusal with a source location, never a best-effort translation.

pub mod adapters;
pub mod cjs;
pub mod cli;
pub mod dictionary;
pub mod dictverify;
pub mod esm;
pub mod fnsrc;
pub mod host;
mod lines;
pub mod lower;
mod nesting;
mod output;
mod outside;
mod proxies;
pub mod pyfmt;
pub mod reflect;
mod symbols;
pub mod types;

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::sync::Arc;

use oxc_allocator::Allocator;
use oxc_parser::{ParseOptions, Parser};
use oxc_span::{SourceType, Span};
use sha2::{Digest, Sha256};

pub use host::{Host, PythonArgs, Rebound};
pub use lower::Package;

/// The runtime support module, pure stdlib (`python/crabpot/runtime.py`). Inlined into the output
/// unless `runtime_module` names a module to import it from (`--emit-runtime` writes this text to
/// that module's file).
pub const RUNTIME: &str = include_str!("../python/crabpot/runtime.py");

/// J105-HP1 (crabpot #4): the import name of the runtime as a Python package (`python/pyproject.toml`).
/// A module compiled with `--runtime-module crabpot_runtime` checks, when it is imported, that the
/// installed package is the runtime this compiler embeds.
pub const RUNTIME_PACKAGE: &str = "crabpot_runtime";

/// J105-HP3 (owner ruling Q1): the runtime's submodules, which the core ([`RUNTIME`]) imports on first
/// use, in the order of the core's index (`_JS_SUBMODULES`): `(name, source)`. A submodule's source
/// starts with its import from the core, `from .runtime import (`, and its `__all__`
/// (docs/compiler/architecture.md, "The runtime's submodules"). Adding one takes its file, this entry
/// and the core's index entry.
pub const RUNTIME_SUBMODULES: &[(&str, &str)] = &[
    ("_regex", include_str!("../python/crabpot/_regex.py")),
    ("_unidata", include_str!("../python/crabpot/_unidata.py")),
    ("_binary", include_str!("../python/crabpot/_binary.py")),
    ("_date", include_str!("../python/crabpot/_date.py")),
    ("_inspect", include_str!("../python/crabpot/_inspect.py")),
    ("_console", include_str!("../python/crabpot/_console.py")),
    ("_node", include_str!("../python/crabpot/_node.py")),
    ("_url", include_str!("../python/crabpot/_url.py")),
    ("_class", include_str!("../python/crabpot/_class.py")),
    ("_async", include_str!("../python/crabpot/_async.py")),
    ("_object", include_str!("../python/crabpot/_object.py")),
    ("_proxy", include_str!("../python/crabpot/_proxy.py")),
    ("_hostloop", include_str!("../python/crabpot/_hostloop.py")),
    ("_scope", include_str!("../python/crabpot/_scope.py")),
    ("_pattern", include_str!("../python/crabpot/_pattern.py")),
    ("_rare", include_str!("../python/crabpot/_rare.py")),
    ("_numeric", include_str!("../python/crabpot/_numeric.py")),
    ("_math", include_str!("../python/crabpot/_math.py")),
    ("_modern", include_str!("../python/crabpot/_modern.py")),
];

/// The line a submodule's source imports the core with; [`runtime_submodule`] rewrites it.
pub const SUBMODULE_IMPORT: &str = "from .runtime import (";

/// The sha256 (lower-case hex) of the core's source followed by each submodule's source, in index
/// order: the `RUNTIME_SHA256` the package module carries.
pub fn runtime_sha256() -> String {
    let mut hash = Sha256::new();
    hash.update(RUNTIME.as_bytes());
    for (_, text) in RUNTIME_SUBMODULES {
        hash.update(text.as_bytes());
    }
    format!("{:x}", hash.finalize())
}

/// J105-HP3: the submodule `text` as a file beside its core, importing the core from `core` (`._x`
/// for an embedded core `_x.py` in the same package, `.` for the package `crabpot_runtime`, `x` for
/// a top-level one).
pub fn runtime_submodule(text: &str, core: &str) -> String {
    assert!(
        text.contains(SUBMODULE_IMPORT),
        "a runtime submodule imports the core with `{SUBMODULE_IMPORT}`"
    );
    text.replacen(SUBMODULE_IMPORT, &format!("from {core} import ("), 1)
}

/// J105-HP3: the body of a submodule's source: what follows its import from the core and its
/// `__all__` (the list that ends at the first line `]`).
pub fn runtime_submodule_body(text: &str) -> &str {
    let all = text
        .find("\n__all__ = [\n")
        .expect("a runtime submodule has an `__all__` list");
    let end = all
        + text[all..]
            .find("\n]\n")
            .expect("a runtime submodule's `__all__` ends with a line `]`");
    text[end + 3..].trim_start_matches('\n')
}

/// J105-OC4: the licence notice at the head of a submodule's source (its leading comment, when that names a copyright
/// holder), which every form that holds the submodule's code keeps; else empty.
fn runtime_submodule_notice(text: &str) -> &str {
    let end = text
        .split_inclusive('\n')
        .take_while(|line| line.starts_with('#'))
        .map(str::len)
        .sum();
    let head = &text[..end];
    if head.contains("Copyright") { head } else { "" }
}

/// J105-HP3: the whole runtime as one module (what an inlined module holds, and what a test that
/// writes one runtime file writes): the core, then each submodule's body, then the line that marks
/// it loaded, so the core never imports it.
pub fn runtime_single() -> &'static str {
    static SINGLE: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    SINGLE.get_or_init(|| runtime_single_of(RUNTIME, RUNTIME_SUBMODULES))
}

/// [`runtime_single`] of another core and index (a test's made-up submodule).
#[doc(hidden)]
pub fn runtime_single_of(core: &str, submodules: &[(&str, &str)]) -> String {
    let mut out = core.to_string();
    for (name, text) in submodules {
        out.push_str("\n\n");
        out.push_str(runtime_submodule_notice(text));
        out.push_str(runtime_submodule_body(text));
        out.push_str(&format!(
            "\n\n_JS_LOADED[\"{name}\"] = None  # J105-HP3: inlined above\n"
        ));
    }
    out
}

/// J105-HP3: the files `--emit-runtime <path>` writes: `(file name, text)`, the core as `path`'s own
/// name, each submodule as `<name>.py` beside it, importing the core as `.<path's stem>`, or, when
/// `runtime_module` is absolute (`--runtime-module rt`, no leading dot: a top-level core, or one a
/// host names in full), as `runtime_module` (J105-HPX, F-HPR-1). Each is the host's shipped form.
pub fn runtime_files(
    core_stem: &str,
    runtime_module: Option<&str>,
    host: &Host,
) -> Vec<(String, String)> {
    let core = match runtime_module {
        Some(module) if !module.starts_with('.') => module.to_string(),
        _ => format!(".{core_stem}"),
    };
    let runtime = |text: &str| strip(text, &host.shipped_note, true);
    let mut files = vec![(format!("{core_stem}.py"), runtime(RUNTIME))];
    for (name, text) in RUNTIME_SUBMODULES {
        files.push((
            format!("{name}.py"),
            runtime(&runtime_submodule(text, &core)),
        ));
    }
    files
}

/// The import-time check of package mode: one `if` line that raises `ImportError` unless the
/// installed `crabpot_runtime` has this compiler's version and `RUNTIME_SHA256`. It reads the two
/// names with `getattr`, so a runtime that predates them is refused with the same message.
fn package_check() -> String {
    let (version, sha) = (env!("CARGO_PKG_VERSION"), runtime_sha256());
    let pkg = "_js_package";
    format!(
        "import {RUNTIME_PACKAGE} as {pkg}\nif (getattr({pkg}, \"__version__\", None), getattr({pkg}, \"RUNTIME_SHA256\", None)) != (\"{version}\", \"{sha}\"): raise ImportError(f\"crabpot: generated by crabpot {version} (runtime sha256 {sha}) but {RUNTIME_PACKAGE} {{getattr({pkg}, '__version__', '(no version)')}} is installed\" + (f\" with runtime sha256 {{getattr({pkg}, 'RUNTIME_SHA256', '(none)')}}; pip install --force-reinstall crabpot-runtime=={version}\" if getattr({pkg}, \"__version__\", None) == \"{version}\" else \"; pip install crabpot-runtime=={version}\"))  # noqa: E701\n"
    )
}

/// ADLC DR (#48), DR7: what the compiler would emit for a RegExp literal's pattern under `flags`
/// (the flag rule of `Lowerer::regex`: `g`, and `i` on an all-ASCII pattern, with a `(?i)` prefix),
/// or `None` where it refuses. The runtime's fast translator is checked against this
/// (`tests/dr_agreement_fast.rs`).
#[doc(hidden)]
pub fn regex_fast_translation(pattern: &str, flags: &str) -> Option<String> {
    if flags.chars().any(|c| c != 'g' && c != 'i') {
        return None;
    }
    let ignore_case = flags.contains('i');
    if ignore_case && !lower::ascii_pattern(pattern) {
        return None;
    }
    let text = lower::translate_regex(pattern).ok()?;
    Some(if ignore_case {
        format!("(?i){text}")
    } else {
        text
    })
}

/// J90-P2: the form of a support module `--emit-runtime` / `--emit-adapters` write (and a host
/// ships): its leading comment block and `note` (the host's `shipped_note`), then every line but
/// the full-line comments and the docstring of each function or class whose body goes on after
/// it. Nothing inside a triple-quoted string is touched, so the code is the source's statement for
/// statement (`tests/shipped.rs` holds the two to one `ast.dump`, docstrings aside), and only the
/// documentation stays behind in the source.
pub fn shipped(text: &str, note: &str) -> String {
    strip(text, note, false)
}

/// `shipped`, and without the blank lines where `tight` says so: the runtime's files, which every project carries.
/// A host's adapters keep theirs, as projects commit that file.
fn strip(text: &str, note: &str, tight: bool) -> String {
    let lines: Vec<&str> = text.split('\n').collect();
    let mut out: Vec<&str> = Vec::new();
    let mut i = 0;
    while i < lines.len() && lines[i].starts_with('#') {
        out.push(lines[i]);
        i += 1;
    }
    out.push(note);
    let quotes = |l: &str| l.matches("\"\"\"").count();
    let indent = |l: &str| l.len() - l.trim_start().len();
    let header = |l: &str| {
        let t = l.trim_start();
        t.starts_with("def ") || t.starts_with("async def ") || t.starts_with("class ")
    };
    let mut in_string = false;
    let mut depth: Option<i64> = None;
    while i < lines.len() {
        let line = lines[i];
        let stripped = line.trim();
        if in_string {
            out.push(line);
            if quotes(line) % 2 == 1 {
                in_string = false;
            }
            i += 1;
            continue;
        }
        if depth.is_none() && header(line) {
            depth = Some(0);
        }
        if let Some(d) = depth {
            let open = line.chars().filter(|c| "([{".contains(*c)).count() as i64;
            let close = line.chars().filter(|c| ")]}".contains(*c)).count() as i64;
            let d = d + open - close;
            out.push(line);
            i += 1;
            if d == 0 && stripped.ends_with(':') {
                depth = None;
                if i < lines.len() {
                    let first = lines[i];
                    let body = first.trim_start();
                    if body.starts_with("\"\"\"") || body.starts_with("r\"\"\"") {
                        let opener = if body.starts_with('r') { 4 } else { 3 };
                        let end = if body[opener..].contains("\"\"\"") {
                            Some(i)
                        } else {
                            (i + 1..lines.len()).find(|&k| lines[k].contains("\"\"\""))
                        };
                        if let Some(end) = end {
                            let after =
                                (end + 1..lines.len()).find(|&k| !lines[k].trim().is_empty());
                            if after.is_some_and(|k| indent(lines[k]) >= indent(first)) {
                                i = end + 1;
                            }
                        }
                    }
                }
            } else {
                depth = Some(d);
            }
            continue;
        }
        if stripped.starts_with('#') || (tight && stripped.is_empty() && i + 1 < lines.len()) {
            i += 1;
            continue;
        }
        out.push(line);
        if quotes(line) % 2 == 1 {
            in_string = true;
        }
        i += 1;
    }
    out.join("\n")
}

#[derive(Clone, Default)]
pub struct Options {
    /// Import the runtime helpers from this module (e.g. `._crabpot_runtime`) instead of inlining them.
    pub runtime_module: Option<String>,
    /// J105-GF1 (owner ruling 2026-12-24): with no `runtime_module`, the module that the modules of the call which
    /// import each other take one runtime from (`Compiled::shares_runtime`; the CLI writes it into `--out-dir`), so
    /// `undefined`, a class of the runtime and an object's identity are the same in each. `None`: every module
    /// holds a runtime of its own.
    pub shared_runtime: Option<String>,
    /// J86: import adapters from this module (default `._crabpot_adapters`).
    pub adapter_module: Option<String>,
    /// #337: what the project being compiled supplies (`host.rs`); empty by default.
    pub host: Arc<Host>,
    /// ADLC B3 (#27, owner ruling 2026-12-17): opt-in package layout. Every input must lie under
    /// this directory (as its path is printed); each compiles to the Python module its path below
    /// it names (`Compiled::file`), `index.ts` to its directory's `__init__.py`, and imports
    /// between them are relative across packages. `None` keeps the flat layout (one module per
    /// input, named after its stem).
    pub package_root: Option<String>,
    /// ADLC B3 (#27, owner ruling 2026-12-18): packages mapped opt-in for bare specifiers
    /// (`--package`). A module whose path, as printed, starts `<name>/` belongs to package `name`
    /// and compiles to the Python package `<name>` beside the root's modules (the package layout
    /// only). Empty: a bare specifier names no compiled module.
    pub packages: Vec<Package>,
    /// J105-MS2 (C01): each module's nearest `package.json` as the CLI found it on disk (`None`:
    /// none up to the file system's root), which decides whether a `.js` file is CommonJS. A
    /// module not listed here takes the nearest `package.json` given among the sources (a
    /// source named `package.json` is that directory's, not a module), else none.
    pub module_scopes: Vec<(String, Option<cjs::Scope>)>,
    /// J105-MSX (MSR B2): whether a file exists at a path, spelled as the sources' paths are
    /// (the CLI looks on disk). `require('./x')` walks Node's CommonJS order against it, so a
    /// `x.json`, `x.node` or uncompiled `x` that Node loads first is refused, never passed over
    /// for a later candidate (`cjs::resolve_require`). `None`: only the call's modules exist.
    pub exists: Option<FileExists>,
}

/// J105-MSX: [`Options::exists`].
pub type FileExists = Arc<dyn Fn(&str) -> bool + Send + Sync>;

/// One compiled module (J86).
pub struct Compiled {
    /// J105-GF1: it takes its runtime from `Options::shared_runtime`.
    pub shares_runtime: bool,
    /// The TypeScript path, as printed.
    pub path: String,
    /// The Python module name (the file's stem): `<py_module>.py`. ADLC B3 (#27): in the package
    /// layout, its dotted path below the package root (empty for the root's `__init__`).
    pub py_module: String,
    /// ADLC B3 (#27): the file to write it to, relative to the output directory: `<stem>.py`, or
    /// in the package layout `a/b/name.py` / `a/b/__init__.py`.
    pub file: String,
    pub code: String,
    /// ADLC DR (#48, DR20.3): the sidecar of function source texts (JSON), when at least one
    /// function or class of the module has a text the runtime can answer `String(f)` with.
    pub sidecar: Option<String>,
    /// The sidecar's file, relative to the output directory, beside `file`:
    /// `<stem>.crabpot-src.json`.
    pub sidecar_file: String,
    /// J105-GE1: one `<path>:<line>:<col>: warning: <warn>` line per site a dictionary row with a
    /// `warn` translated (docs/compiler/dictionary.md 2.1), in source order, each site once. The
    /// CLI prints them on stderr; they do not change the exit status.
    pub warnings: Vec<String>,
    /// J105-GEX (GER B1): each site where a dictionary row was chosen, as `(line, column, row id)`
    /// (1-based), in source order, each once. `dict verify` proves with it that a case selected the
    /// row under test (docs/compiler/dictionary.md 5.4d).
    pub selected_rows: Vec<(usize, usize, String)>,
    /// J105-LMF3: the site of each of `selected_rows`, in the same order: its byte offsets in the
    /// source, `[start, end)`.
    pub selected_spans: Vec<(usize, usize)>,
}

/// ADLC B3 (#27): where a module lands in the package layout.
struct Layout {
    /// Its dotted path below the package root (`utils.assertion` for `utils/assertion/index.ts`).
    dotted: Vec<String>,
    /// It is a package's `__init__` (an `index.ts`).
    init: bool,
}

impl Layout {
    /// The package its relative imports start from.
    fn package(&self) -> Vec<String> {
        if self.init {
            self.dotted.clone()
        } else {
            self.dotted[..self.dotted.len() - 1].to_vec()
        }
    }

    fn file(&self) -> String {
        let mut parts = self.dotted.clone();
        if self.init {
            parts.push("__init__".to_string());
        }
        format!("{}.py", parts.join("/"))
    }
}

/// J105-MA1 (Finding 0): how a module source is parsed: a `.js` or `.mjs` file as a JavaScript
/// module (so TypeScript-only syntax in it is a syntax error, as Node gives), anything else as
/// TypeScript.
pub fn source_type(display_path: &str) -> SourceType {
    if display_path.ends_with(".js")
        || display_path.ends_with(".mjs")
        || display_path.ends_with(".cjs")
    {
        SourceType::mjs()
    } else {
        SourceType::ts()
    }
}

/// ADLC B3 (#27): the package layout of `display_path` below `root`: each directory a package, the
/// file a module, an `index.ts` its directory's `__init__`. A segment is spelled as a binding is
/// (`mergeSort` -> `merge_sort`, `function-type` -> `function_type`); one that is still not a
/// Python identifier, or a path outside the root, is an error line. J105-GY3: a Python keyword cannot be written in
/// an import (`x.import`), so a file or folder named one has another name (`importable`); `call` are the paths of all
/// the sources, which that name has to keep clear of.
fn package_layout(
    display_path: &str,
    root: &str,
    packages: &[Package],
    call: &[&str],
) -> Result<Layout, String> {
    // ADLC B3 (#27): a mapped package's module is `<name>/...`, its own Python package `<name>`.
    if let Some(package) = packages
        .iter()
        .find(|p| display_path.starts_with(&format!("{}/", p.name)))
    {
        let prefix = format!("{}/", package.name);
        let own: Vec<&str> = call
            .iter()
            .filter_map(|p| p.strip_prefix(&prefix))
            .collect();
        let mut layout = package_layout(&display_path[prefix.len()..], ".", &[], &own)
            .map_err(|_| {
                format!(
                    "{display_path}:1:1: unsupported module name: {display_path} is not a .ts file whose path is Python identifiers"
                )
            })?;
        let name = importable(&package.name, "", &[]);
        if !is_identifier(&name) {
            return Err(format!(
                "{display_path}:1:1: unsupported module name: package {} is not a Python identifier ({name})",
                package.name
            ));
        }
        layout.dotted.insert(0, name);
        return Ok(layout);
    }
    let root = root.trim_end_matches('/');
    let below = if root.is_empty() || root == "." {
        Some(display_path)
    } else {
        display_path.strip_prefix(&format!("{root}/"))
    };
    // J105-MA1 (Finding 0): a JavaScript module (`.js`, `.mjs`) is a module source as a `.ts`
    // one is. J105-MS2: a `.cjs` one too (CommonJS, `cjs.rs`).
    let Some(below) = below.and_then(|b| {
        b.strip_suffix(".ts")
            .or_else(|| b.strip_suffix(".mjs"))
            .or_else(|| b.strip_suffix(".cjs"))
            .or_else(|| b.strip_suffix(".js"))
    }) else {
        return Err(format!(
            "{display_path}:1:1: unsupported module name: {display_path} is not a .ts, .js, .mjs or .cjs file below the package root {root}"
        ));
    };
    let mut dotted = Vec::new();
    // Where the segment starts in `display_path`: `below` is what follows the root.
    let mut at = match root {
        "" | "." => 0,
        _ => root.len() + 1,
    };
    for segment in below.split('/') {
        let py = importable(segment, &display_path[..at], call);
        at += segment.len() + 1;
        if !is_identifier(&py) {
            return Err(format!(
                "{display_path}:1:1: unsupported module name: {segment} is not a Python identifier ({py})"
            ));
        }
        dotted.push(py);
    }
    let init = dotted.last().is_some_and(|last| last == "index");
    if init {
        dotted.pop();
    }
    Ok(Layout { dotted, init })
}

/// J105-GY3: the Python name of the file or folder `segment` (no extension): spelled as a binding is, and with `_`
/// after it when that is a keyword (`import` -> `import_`), as often as it takes to be no neighbour's name. The
/// neighbours are what the paths `call` hold in the same `folder` (its path with the `/`). A soft keyword (`match`,
/// `type`) is a name in an import, and keeps its own.
fn importable(segment: &str, folder: &str, call: &[&str]) -> String {
    let spelled = |segment: &str| pyfmt::snake_case(&segment.replace(['-', '.'], "_"));
    let mut py = spelled(segment);
    if !pyfmt::is_py_keyword(&py) {
        return py;
    }
    let neighbours: HashSet<String> = call
        .iter()
        .filter_map(|path| {
            let next = path.strip_prefix(folder)?.split('/').next()?;
            let stem = [".ts", ".mjs", ".cjs", ".js"]
                .iter()
                .find_map(|e| next.strip_suffix(e));
            Some(spelled(stem.unwrap_or(next)))
        })
        .collect();
    while pyfmt::is_py_keyword(&py) || neighbours.contains(&py) {
        py.push('_');
    }
    py
}

/// J105-GF1: the modules of the call (`places`: each by its dotted path below the output directory) that
/// `from <module> import <names>` binds something of, written in the package `package`: the module itself, or
/// a module of it that `names` names (`from . import b`). An absolute module is none.
fn imported_places<'p>(
    package: &[String],
    module: &str,
    names: &BTreeSet<String>,
    places: &HashMap<Vec<String>, &'p str>,
) -> Vec<&'p str> {
    let rest = module.trim_start_matches('.');
    let up = (module.len() - rest.len()).checked_sub(1);
    let Some(base) = up.and_then(|up| package.len().checked_sub(up)) else {
        return Vec::new();
    };
    let mut at = package[..base].to_vec();
    at.extend(
        rest.split('.')
            .filter(|s| !s.is_empty())
            .map(str::to_string),
    );
    let mut found: Vec<&'p str> = places.get(&at).copied().into_iter().collect();
    for name in names {
        let mut inner = at.clone();
        inner.push(name.split(" as ").next().unwrap_or(name).to_string());
        found.extend(places.get(&inner).copied());
    }
    found
}

/// ADLC B3 (#27): a relative module (`._crabpot_runtime`) as seen from a package `depth` levels
/// below the output directory; an absolute one unchanged.
fn deepen(module: &str, depth: usize) -> String {
    if module.starts_with('.') {
        format!("{}{module}", ".".repeat(depth))
    } else {
        module.to_string()
    }
}

/// oxc's regex parser recurses per group and overflows the stack on a pathologically nested
/// literal. The runtime parser stops at 256 nested groups and the lowering refuses such a literal,
/// so a literal nested deeper than this is not handed to oxc's regex check.
const MAX_REGEX_DEPTH: usize = 256;

/// oxc's diagnostics for the regex literal `/<pattern>/<flags>;`, parsed on its own with its regex
/// check on, as `(offset into the literal, message)`.
fn oxc_regex_diagnostics(pattern: &str, flags: &str) -> Vec<(u32, String)> {
    let text = format!("/{pattern}/{flags};");
    let allocator = Allocator::default();
    let parsed = Parser::new(&allocator, &text, SourceType::ts())
        .with_options(ParseOptions {
            parse_regular_expression: true,
            ..ParseOptions::default()
        })
        .parse();
    let mut found: Vec<(u32, String)> = parsed
        .diagnostics
        .iter()
        .map(|d| {
            (
                d.labels.first().map_or(0, |label| label.offset()),
                d.message.to_string(),
            )
        })
        .collect();
    if found.is_empty() && parsed.fatal_error {
        found.push((0, "the parser gave up".to_string()));
    }
    found
}

/// ADLC DR (#48, DR9): the compiler's diagnostics for one regex literal `/<pattern>/<flags>`, as
/// `(offset into the literal, message)`: oxc's, corrected where oxc and Node 26.13 disagree (Node
/// wins; see [`v8_regex_error`] and [`spell_class_controls`]). The literal is parsed on its own, so
/// its verdict does not depend on the rest of its source. A pattern nested past
/// [`MAX_REGEX_DEPTH`] is not parsed (the lowering refuses it).
fn regex_literal_diagnostics(pattern: &str, flags: &str) -> Vec<(u32, String)> {
    if lower::group_depth(pattern) > MAX_REGEX_DEPTH {
        return Vec::new();
    }
    let unicode = flags.contains(['u', 'v']);
    let mut found = oxc_regex_diagnostics(&spell_class_controls(pattern, unicode), flags);
    if found.is_empty()
        && let Some(reason) = v8_regex_error(pattern, unicode)
    {
        found.push((1, reason.to_string()));
    }
    found
}

/// ADLC DR (#48, DR9): oxc's verdict on the regex literal `/<pattern>/<flags>;` with its regex
/// check on: `Ok` if it accepts it, else its first message. oxc as it is: it accepts `\A` under
/// `u` and refuses `[\ca-\ca]`, where Node does the opposite (`regex_literal_check` is the
/// compiler's, corrected, verdict). A pattern nested deeper than 256 groups is answered `Err`
/// without parsing it (oxc's regex parser would overflow the stack; the compiler refuses such a
/// literal anyway). The pattern must be writable as a literal: no `/` that is not escaped, no line
/// terminator, and not starting with `*`.
#[doc(hidden)]
pub fn regex_literal_verdict(pattern: &str, flags: &str) -> Result<(), String> {
    if lower::group_depth(pattern) > MAX_REGEX_DEPTH {
        return Err("regex nesting deeper than 256 groups".to_string());
    }
    match oxc_regex_diagnostics(pattern, flags).into_iter().next() {
        None => Ok(()),
        Some((_, message)) => Err(message),
    }
}

/// ADLC DR (#48, DR9): the compiler's verdict on the regex literal `/<pattern>/<flags>`: `Ok` if
/// Node 26.13 accepts it (as far as its syntax goes), else the first message of the syntax error
/// the compiler reports. It is oxc's verdict with the corrections of [`regex_literal_diagnostics`].
/// Same limits as [`regex_literal_verdict`].
#[doc(hidden)]
pub fn regex_literal_check(pattern: &str, flags: &str) -> Result<(), String> {
    if lower::group_depth(pattern) > MAX_REGEX_DEPTH {
        return Err("regex nesting deeper than 256 groups".to_string());
    }
    match regex_literal_diagnostics(pattern, flags).into_iter().next() {
        None => Ok(()),
        Some((_, message)) => Err(message),
    }
}

/// oxc takes the value of a class control escape `[\cA]` for the value of its letter, so it
/// accepts `[--\cA]` and refuses `[\ca-\ca]`; V8 gives the escape the value `& 0x1f`. The patterns
/// are spelled with `\xHH` instead, for oxc: `\c` and a letter, in a class; without `u`, a digit
/// or `_` too (Annex B's ClassControlLetter).
fn spell_class_controls(pattern: &str, unicode: bool) -> String {
    if !pattern.contains("\\c") {
        return pattern.to_string();
    }
    let chars: Vec<char> = pattern.chars().collect();
    let mut out = String::with_capacity(pattern.len() + 8);
    let (mut i, mut class) = (0, false);
    while i < chars.len() {
        let c = chars[i];
        match c {
            '\\' => {
                let next = chars.get(i + 1).copied();
                let letter = chars.get(i + 2).copied();
                match (next, letter) {
                    (Some('c'), Some(l))
                        if class
                            && (l.is_ascii_alphabetic()
                                || (!unicode && (l.is_ascii_digit() || l == '_'))) =>
                    {
                        out.push_str(&format!("\\x{:02x}", l as u32 & 0x1f));
                        i += 3;
                    }
                    (Some(n), _) => {
                        out.push('\\');
                        out.push(n);
                        i += 2;
                    }
                    (None, _) => {
                        out.push('\\');
                        i += 1;
                    }
                }
                continue;
            }
            '[' => class = true,
            ']' => class = false,
            _ => {}
        }
        out.push(c);
        i += 1;
    }
    out
}

/// Syntax errors of V8 (Node 26.13) that oxc 0.156 does not report, found by the differential fuzz
/// of `tests/dr_agreement_syntax.rs`; each is an error wherever it stands in the pattern, so the
/// first one found is the answer:
/// - under `u`: `\A`, `\Z` and `\z` are identity escapes of a letter (Invalid escape);
/// - under `u`: `\c` before anything but a letter (Invalid Unicode escape);
/// - under `u`: `\0` before a digit (Invalid decimal escape);
/// - under `u`: a decimal escape `\N` outside a class above the number of capture groups
///   (Invalid escape; oxc counts a modifier group `(?i:...)` as one);
/// - a group name used twice unless the two groups are in different alternatives of a common
///   disjunction (Duplicate capture group name).
fn v8_regex_error(pattern: &str, unicode: bool) -> Option<&'static str> {
    if unicode && lower::has_bad_control_escape(pattern) {
        return Some("Invalid Unicode escape");
    }
    let chars: Vec<char> = pattern.chars().collect();
    // the open groups, as (disjunction id, current alternative); id 0 is the pattern itself
    let mut stack: Vec<(usize, usize)> = vec![(0, 0)];
    let mut next_id = 1;
    let mut names: Vec<(String, Vec<(usize, usize)>)> = Vec::new();
    let (mut caps, mut references) = (0u64, Vec::new());
    let (mut i, mut class) = (0, false);
    while i < chars.len() {
        match chars[i] {
            '\\' => {
                let next = chars.get(i + 1).copied();
                if unicode && !class && matches!(next, Some('A' | 'Z' | 'z')) {
                    return Some("Invalid escape");
                }
                if unicode
                    && next == Some('0')
                    && chars.get(i + 2).is_some_and(char::is_ascii_digit)
                {
                    return Some("Invalid decimal escape");
                }
                if unicode && !class && next.is_some_and(|d| ('1'..='9').contains(&d)) {
                    let mut end = i + 1;
                    let mut value = 0u64;
                    while let Some(d) = chars.get(end).and_then(|d| d.to_digit(10)) {
                        value = value.saturating_mul(10).saturating_add(u64::from(d));
                        end += 1;
                    }
                    references.push(value);
                    i = end;
                    continue;
                }
                i += 2;
                continue;
            }
            '[' => class = true,
            ']' => class = false,
            '|' if !class => {
                if let Some(top) = stack.last_mut() {
                    top.1 += 1;
                }
            }
            ')' if !class => {
                if stack.len() > 1 {
                    stack.pop();
                }
            }
            '(' if !class => {
                let rest = &chars[i + 1..];
                let named =
                    rest.starts_with(&['?', '<']) && !matches!(rest.get(2), Some('=' | '!'));
                if named {
                    caps += 1;
                    let name: String = rest[2..].iter().take_while(|c| **c != '>').collect();
                    let path = stack.clone();
                    for (other, other_path) in &names {
                        if *other == name && !exclusive(&path, other_path) {
                            return Some("Duplicate capture group name");
                        }
                    }
                    names.push((name, path));
                } else if rest.first() != Some(&'?') {
                    caps += 1;
                }
                stack.push((next_id, 0));
                next_id += 1;
            }
            _ => {}
        }
        i += 1;
    }
    references
        .iter()
        .any(|n| *n > caps)
        .then_some("Invalid escape")
}

/// Whether two groups (as their paths of `(disjunction, alternative)`) are in different
/// alternatives of the same disjunction.
fn exclusive(a: &[(usize, usize)], b: &[(usize, usize)]) -> bool {
    for (x, y) in a.iter().zip(b) {
        if x != y {
            return x.0 == y.0;
        }
    }
    false
}

/// The regex literals of a parse, as `(start, pattern, flags)`: the lexer's `RegExp` tokens, so
/// that a literal inside a string or a comment is not one.
fn regex_literals<'s>(
    source: &'s str,
    tokens: &[oxc_parser::Token],
) -> Vec<(u32, &'s str, &'s str)> {
    tokens
        .iter()
        .filter(|t| t.kind() == oxc_parser::Kind::RegExp)
        .filter_map(|t| {
            let text = source.get(t.start() as usize..t.end() as usize)?;
            let close = text.rfind('/')?;
            (close > 0).then(|| (t.start(), &text[1..close], &text[close + 1..]))
        })
        .collect()
}

/// Compile `source` (whose path, as printed in the header and in diagnostics, is `display_path`).
///
/// `Ok` is the whole Python module. `Err` is one line per offence:
/// `<path>:<line>:<col>: unsupported <construct>: <snippet>` (or `syntax error` for a parse error).
/// J87: rounds of the type-fact fixpoint before a module is refused as not settling.
const MAX_ROUNDS: usize = 64;
/// J91-3 (#341): rounds of the whole compile (`compile_modules`).
const MAX_COMPILE_ROUNDS: usize = 4;

pub fn compile(source: &str, display_path: &str, options: &Options) -> Result<String, Vec<String>> {
    compile_modules(&[(display_path, source)], options).map(|mut modules| modules.remove(0).code)
}

/// Compile several modules together (J86): each TypeScript module becomes one Python module, and an
/// import of one of them from another is a relative import of the generated module. An import of
/// anything else goes through the host's adapter seam (`adapters.rs`, `host.rs`) or is refused.
/// Each refusal and each warning is one line, its control characters written as escapes.
pub fn compile_modules(
    sources: &[(&str, &str)],
    options: &Options,
) -> Result<Vec<Compiled>, Vec<String>> {
    let show = |lines: &mut Vec<String>| {
        for line in lines {
            *line = outside::shown(line);
        }
    };
    let named = [
        ("--runtime-module", &options.runtime_module),
        ("--runtime-module", &options.shared_runtime),
        ("--adapter-module", &options.adapter_module),
    ];
    for (flag, module) in named {
        if let Some(module) = module.as_deref().filter(|m| !outside::is_module(m)) {
            let module = outside::shown(module);
            return Err(vec![format!(
                "crabpot: {flag} {module} is not the name of a Python module"
            )]);
        }
    }
    match compile_unit(sources, options) {
        Ok(mut modules) => {
            modules.iter_mut().for_each(|m| show(&mut m.warnings));
            Ok(modules)
        }
        Err(mut lines) => {
            show(&mut lines);
            Err(lines)
        }
    }
}

fn compile_unit(sources: &[(&str, &str)], options: &Options) -> Result<Vec<Compiled>, Vec<String>> {
    // The TypeScript files the host's rows name are parsed too.
    let mut read: BTreeMap<&str, String> = BTreeMap::new();
    for module in (options.host.adapters.rows.iter()).filter_map(|r| r.module.as_deref()) {
        if module.ends_with(".ts")
            && !read.contains_key(module)
            && !sources.iter().any(|(path, _)| *path == module)
            && let Ok(text) = std::fs::read_to_string(module)
        {
            read.insert(module, text);
        }
    }
    let parsed: Vec<(&str, &str)> = (sources.iter().copied())
        .chain(read.iter().map(|(path, text)| (*path, text.as_str())))
        .collect();
    let depths: Vec<_> = (parsed.iter())
        .map(|(_, source)| nesting::Depth::of(source))
        .collect();
    let too_deep: Vec<String> = (parsed.iter().zip(&depths))
        .filter_map(|((path, source), depth)| Some(nested_line(path, source, depth.refused()?)))
        .collect();
    if !too_deep.is_empty() {
        return Err(too_deep);
    }
    nesting::with_room(&depths, || compile_all(sources, options))
}

/// The line that refuses what nests too deep in `source`.
fn nested_line(path: &str, source: &str, (at, construct): (usize, String)) -> String {
    let (line, col) = line_col(source, at as u32);
    let text = source[at..].lines().next().unwrap_or_default();
    let end = at + text.char_indices().nth(80).map_or(text.len(), |(i, _)| i);
    let snippet = snippet(source, Span::new(at as u32, end as u32));
    format!("{path}:{line}:{col}: unsupported {construct}: {snippet}")
}

fn compile_all(sources: &[(&str, &str)], options: &Options) -> Result<Vec<Compiled>, Vec<String>> {
    // J105-DX4: the lowering reads the host's effective dictionary (host > core) while this runs.
    let _dictionary =
        dictionary::Active::set(options.host.dictionary.as_ref().map(|l| l.dictionary));
    let mut profile = CompileProfile::new();
    // ADLC B3 (#27): a mapped package compiles to a Python package: the package layout only.
    if !options.packages.is_empty() && options.package_root.is_none() {
        return Err(vec![
            "crabpot: a mapped package (--package) needs the package layout (--package-root)"
                .to_string(),
        ]);
    }
    // J105-MS2 (C01): a source named `package.json` is its directory's package scope, not a
    // module; each module's kind (ES module or CommonJS) is decided as Node 26 decides it.
    let is_scope = |p: &str| p == "package.json" || p.ends_with("/package.json");
    let scope_files: Vec<cjs::Scope> = sources
        .iter()
        .filter(|(p, _)| is_scope(p))
        .map(|(p, text)| cjs::Scope {
            dir: p
                .strip_suffix("package.json")
                .unwrap_or_default()
                .trim_end_matches('/')
                .to_string(),
            text: text.to_string(),
        })
        .collect();
    let module_sources: Vec<(&str, &str)> = sources
        .iter()
        .filter(|(p, _)| !is_scope(p))
        .copied()
        .collect();
    let sources = &module_sources[..];
    let mut errors = Vec::new();
    let scope_of = |path: &str| -> Option<cjs::Scope> {
        match options.module_scopes.iter().find(|(m, _)| m == path) {
            Some((_, scope)) => scope.clone(),
            None => cjs::nearest_scope(path, &scope_files).cloned(),
        }
    };
    let mut kinds: HashMap<String, cjs::ModuleKind> = HashMap::new();
    for (display_path, source) in sources {
        let scope = scope_of(display_path);
        let parses_as_script = || {
            let allocator = Allocator::default();
            let parsed = Parser::new(&allocator, source, SourceType::cjs()).parse();
            !parsed.fatal_error && parsed.diagnostics.is_empty()
        };
        match cjs::module_kind(display_path, scope.as_ref(), &parses_as_script) {
            Ok(kind) => {
                kinds.insert(display_path.to_string(), kind);
            }
            Err(line) => errors.push(line),
        }
    }
    // A directory whose own `package.json` names a `"main"`: `require('./dir')` is not its
    // `index.js` (`cjs::resolve_require`).
    // J105-MSX: one on disk whose text the call was not given may name one: refused too.
    let on_disk = |path: &str| options.exists.as_ref().is_some_and(|f| f(path));
    // J105-MO1: its main, when the call has the package.json's text (`Some(Some(main))`; a
    // `"main"` that is not a non-empty string is ignored, as Node ignores it); `Some(None)`: a
    // package.json on disk whose text the call was not given.
    let main_of = |dir: &str| -> Option<Option<String>> {
        let mut given = scope_files
            .iter()
            .chain(options.module_scopes.iter().filter_map(|(_, s)| s.as_ref()))
            .filter(|s| s.dir == dir)
            .peekable();
        if given.peek().is_none() {
            return on_disk(&format!("{dir}/package.json")).then_some(None);
        }
        given.find_map(|s| {
            let json = dictverify::Json::parse(s.text.trim_start_matches('\u{feff}')).ok()?;
            match json.get("main") {
                Some(dictverify::Json::Str(m)) if !m.is_empty() => Some(Some(m.clone())),
                _ => None,
            }
        })
    };
    let is_cjs = |path: &str| kinds.get(path) == Some(&cjs::ModuleKind::Cjs);
    // J105-MO1 (C02): each mapped package's own package.json, when the call has it (a source, or
    // the scope the CLI found above one of its modules), so a bare specifier of it resolves
    // through its `exports` / `main` as Node does (`cjs::package_entry`).
    let packages: Vec<lower::Package> = options
        .packages
        .iter()
        .map(|p| {
            let json = scope_files
                .iter()
                .chain(options.module_scopes.iter().filter_map(|(_, s)| s.as_ref()))
                .find(|s| s.dir == p.name)
                .map(|s| s.text.clone());
            lower::Package {
                json: p.json.clone().or(json),
                ..p.clone()
            }
        })
        .collect();
    let allocators: Vec<Allocator> = sources.iter().map(|_| Allocator::default()).collect();
    let mut programs = Vec::new();
    let mut desugared: HashMap<String, esm::Desugar> = HashMap::new();
    for ((display_path, source), allocator) in sources.iter().zip(&allocators) {
        let kind = kinds
            .get(*display_path)
            .copied()
            .unwrap_or(cjs::ModuleKind::Esm);
        // J105-MS2: a CommonJS module is parsed as Node parses it, a script (its syntax errors
        // are Node's), then rewritten as a module (`cjs::rewrite`) and parsed again.
        let first_type = match kind {
            cjs::ModuleKind::Cjs => SourceType::cjs(),
            cjs::ModuleKind::Esm => source_type(display_path),
        };
        // ADLC DR (#48, DR8.3): oxc validates every regex literal, so a literal Node rejects is a
        // compile-time syntax error.
        // The regex check is made per literal (`regex_literal_diagnostics`), not by the parse, so
        // that one deeply nested literal does not switch the check off for the others.
        let parsed = Parser::new(allocator, source, first_type)
            .with_options(ParseOptions {
                parse_regular_expression: false,
                ..ParseOptions::default()
            })
            .with_config(oxc_parser::config::TokensParserConfig)
            .parse();
        let mut found: Vec<(u32, String)> = parsed
            .diagnostics
            .iter()
            .map(|d| {
                (
                    d.labels.first().map_or(0, |label| label.offset()),
                    d.message.to_string(),
                )
            })
            .collect();
        for (start, pattern, flags) in regex_literals(source, &parsed.tokens) {
            for (offset, message) in regex_literal_diagnostics(pattern, flags) {
                // the flag errors are the lexer's, and already in `found`
                let at = start + offset;
                if !found.iter().any(|(o, m)| *o == at && *m == message) {
                    found.push((at, message));
                }
            }
        }
        found.sort_by_key(|(offset, _)| *offset);
        if parsed.fatal_error || !found.is_empty() {
            programs.push(parsed.program);
            let before = errors.len();
            for (offset, message) in &found {
                let (line, col) = line_col(source, *offset);
                errors.push(format!(
                    "{display_path}:{line}:{col}: syntax error: {message}"
                ));
            }
            if errors.len() == before {
                errors.push(format!(
                    "{display_path}:1:1: syntax error: the parser gave up"
                ));
            }
            continue;
        }
        // J105-MS2 (C01): a CommonJS module's forms, rewritten as module forms (`cjs.rs`).
        let mut cjs_info = None;
        let (base_text, base_program, base_tokens) = if kind == cjs::ModuleKind::Cjs {
            let (text, info) = cjs::rewrite(
                display_path,
                source,
                &parsed.program,
                &parsed.tokens,
                &packages,
                &|m| sources.iter().any(|(p, _)| *p == m),
                &on_disk,
                &main_of,
                &is_cjs,
            );
            // J105-MOX (owner ruling Q-MOR-1 (A)): a construct of a sloppy-mode module that strict
            // mode rejects is refused where it stands (the module is parsed as a strict module next,
            // which would refuse the whole file).
            if !info.sloppy_syntax.is_empty() {
                for (start, end, message) in &info.sloppy_syntax {
                    let (line, col) = line_col(source, *start);
                    let span = Span::new(*start, (*end).max(*start));
                    errors.push(format!(
                        "{display_path}:{line}:{col}: unsupported sloppy-mode syntax ({message}): {}",
                        snippet(source, span)
                    ));
                }
                programs.push(parsed.program);
                continue;
            }
            cjs_info = Some(info);
            let text: &str = allocator.alloc_str(text.as_deref().unwrap_or(source));
            let again = Parser::new(allocator, text, SourceType::mjs())
                .with_options(ParseOptions {
                    parse_regular_expression: false,
                    ..ParseOptions::default()
                })
                .with_config(oxc_parser::config::TokensParserConfig)
                .parse();
            if again.fatal_error || !again.diagnostics.is_empty() {
                let why = again.diagnostics.first().map_or_else(
                    || "the parser gave up".to_string(),
                    |d| d.message.to_string(),
                );
                errors.push(format!(
                    "{display_path}:1:1: unsupported global module (a CommonJS module the compiler cannot read as a module: {why}): {display_path}"
                ));
                programs.push(again.program);
                continue;
            }
            (text, again.program, again.tokens)
        } else {
            (*source, parsed.program, parsed.tokens)
        };
        // J105-MA1 (C02): the ESM forms compiled by a same-length rewrite (`esm.rs`), parsed
        // again; the source itself stays what diagnostics and function texts are read from.
        let mut desugar = esm::desugar(
            display_path,
            base_text,
            &base_program,
            &base_tokens,
            &packages,
            &|m| sources.iter().any(|(p, _)| *p == m),
        );
        // J105-MO1 (C01): an ES module for certain has no `module`, `exports` or `require`.
        if kind == cjs::ModuleKind::Esm {
            let typed_module = scope_of(display_path).is_some_and(
                |s| matches!(cjs::package_type(&s.text), Ok(Some(t)) if t == "module"),
            );
            desugar.esm_free = esm::esm_for_certain(display_path, &base_program, typed_module);
        }
        if let Some(info) = cjs_info {
            if info.default_name.is_some() {
                desugar.default_name = info.default_name.clone();
            }
            desugar.cjs = Some(info);
        }
        let program = match &desugar.text {
            Some(text) => {
                let text = allocator.alloc_str(text);
                let again = Parser::new(allocator, text, source_type(display_path))
                    .with_options(ParseOptions {
                        parse_regular_expression: false,
                        ..ParseOptions::default()
                    })
                    .parse();
                if again.fatal_error || !again.diagnostics.is_empty() {
                    errors.push(format!(
                        "{display_path}:1:1: unsupported ESM form the compiler could not rewrite: {display_path}"
                    ));
                }
                again.program
            }
            None => base_program,
        };
        desugared.insert(display_path.to_string(), desugar);
        programs.push(program);
    }
    // J103-CX (review F2): an adapter row's `promise` is held to its TypeScript export.
    check_promise_rows(&options.host, &mut errors);
    // J103-UM1: each `[[async_kept]]` / `[[async_boundary]]` row held to its module's function.
    let mut method_rows = MethodRows::default();
    let async_rows = check_async_rows(
        sources,
        &programs,
        &options.host,
        &mut method_rows,
        &mut errors,
    );
    if !errors.is_empty() {
        return Err(errors);
    }

    // What each module exports, before anything is lowered, so imports between them resolve.
    let proxies = proxies::made(sources, &options.host);
    let mut ctx = lower::ModuleCtx {
        adapter_module: options
            .adapter_module
            .clone()
            .unwrap_or_else(|| "._crabpot_adapters".to_string()),
        adapters: Arc::new(options.host.adapters.clone()),
        mixed: !options.host.async_kept.is_empty(),
        packages: packages.clone(),
        promise_model: !options.host.host_file,
        proxies,
        symbol_methods: symbols::made(&programs, &options.host, proxies),
        ..lower::ModuleCtx::default()
    };
    ctx.class_methods
        .extend(options.host.adapters.class_methods().map(str::to_string));
    // J103-UM1: the adapter functions kept async. J103-UM5: an adapter whose module ends with the
    // row's is the row's function seen from a call that does not compile its module.
    for row in &options.host.async_kept {
        for a in &options.host.adapters.rows {
            if a.kind == adapters::AdapterKind::Function
                && a.name == row.name
                && let Some(m) = a.module.as_deref()
                && host::path_ends(m, row.module.as_str())
            {
                ctx.kept_adapters.insert((m.to_string(), a.name.clone()));
            }
        }
    }
    // J103-UM4: the kept and boundary methods, and the kept ones declared `private`.
    ctx.kept_methods = method_rows.kept;
    ctx.boundary_methods = method_rows.boundary;
    ctx.private_kept = method_rows.private;
    // J103-UM5: the kept public methods of exported classes (their body is `_js_kept_<name>`).
    ctx.public_kept = method_rows.public;
    // J103-UM3: the registration adapters' host-callback parameters.
    for row in &options.host.async_callback {
        ctx.callback_adapters
            .entry((row.module.clone(), row.name.clone()))
            .or_default()
            .insert(row.param);
    }
    // J103-CX: every adapter class's methods, an imported class's too, are sync.
    for row in &options.host.adapters.rows {
        if let adapters::AdapterKind::Class(m) | adapters::AdapterKind::ImportedClass(m) = &row.kind
        {
            ctx.sync_methods.extend(m.iter().cloned());
        }
    }
    let mut stems = Vec::new();
    // ADLC B3 (#27): each module's place in the package layout, when one is asked for.
    let mut layouts: HashMap<String, Layout> = HashMap::new();
    let paths: Vec<&str> = sources.iter().map(|(path, _)| *path).collect();
    // J89-5a: each module's own non-exported classes' method names (`scan_module`).
    let mut private_methods: HashMap<String, HashSet<String>> = HashMap::new();
    let mut exported_methods: HashMap<String, HashSet<String>> = HashMap::new();
    for ((display_path, _), program) in sources.iter().zip(&programs) {
        let stem = match &options.package_root {
            None => {
                let stem = py_module_name(display_path);
                if !is_identifier(&stem) || stems.contains(&stem) {
                    errors.push(format!(
                        "{display_path}:1:1: unsupported module name: {stem} is not a distinct Python identifier"
                    ));
                } else if let Some(other) = stems.iter().find(|s| s.eq_ignore_ascii_case(&stem)) {
                    errors.push(format!(
                        "{display_path}:1:1: unsupported module name: {stem}.py and {other}.py differ only in case: they are one file where the file system ignores case"
                    ));
                }
                stem
            }
            Some(root) => match package_layout(display_path, root, &packages, &paths) {
                Ok(layout) => {
                    let dotted = layout.dotted.join(".");
                    // A module `a.b` and a package `a.b` (or a module inside it) are one name in
                    // Python: `a/b.py` and `a/b/` cannot both be imported.
                    let clash = layouts.iter().find(|(_, other)| {
                        let (short, long) = if other.dotted.len() <= layout.dotted.len() {
                            (*other, &layout)
                        } else {
                            (&layout, *other)
                        };
                        // J105-LMF7: `__init__.ts` beside `index.ts`: one file, the later one's.
                        long.file() == short.file()
                            || long.dotted.starts_with(&short.dotted)
                                && (short.dotted.len() == long.dotted.len() || !short.init)
                    });
                    if let Some((other, _)) = clash {
                        errors.push(format!(
                            "{display_path}:1:1: unsupported module name: {dotted} is not a distinct Python module (it collides with {other})"
                        ));
                    }
                    let file = layout.file();
                    if clash.is_none()
                        && let Some(other) = layouts
                            .values()
                            .map(Layout::file)
                            .find(|f| f.eq_ignore_ascii_case(&file))
                    {
                        errors.push(format!(
                            "{display_path}:1:1: unsupported module name: {file} and {other} differ only in case: they are one file where the file system ignores case"
                        ));
                    }
                    layouts.insert(display_path.to_string(), layout);
                    dotted
                }
                Err(line) => {
                    errors.push(line);
                    String::new()
                }
            },
        };
        stems.push(stem.clone());
        // J105-MA1 (C02): the `const` `export default <expression>` makes is `_jsd_<module>`.
        if let Some(d) = desugared.get_mut(*display_path)
            && d.default_is_fresh()
        {
            let at = if stem.is_empty() {
                "init".to_string()
            } else {
                stem.replace('.', "_")
            };
            d.default_py = Some(format!("_jsd_{at}"));
        }
        let rewritten = desugared.get(*display_path).cloned().unwrap_or_default();
        let default_name = rewritten
            .default_name
            .clone()
            .or_else(|| lower::default_export_name(program));
        let (mut names, methods, private) = lower::scan_module(
            program,
            default_name.as_deref(),
            rewritten.default_name.is_some(),
            rewritten.default_py.as_deref(),
        );
        // J105-MA1 (C02): `export * as ns` exports the namespace object `ns`.
        for ns in desugared
            .get(*display_path)
            .map(|d| &d.ns_exported)
            .into_iter()
            .flatten()
        {
            names.insert(ns.clone(), (pyfmt::py_name(ns, true, false), false));
        }
        // J105-MS2 (C01): a CommonJS module's `module.exports`, when it is the binding
        // `module$exports` (`cjs.rs`, the dynamic form), is what it exports as `default`.
        let cjs = desugared.get(*display_path).and_then(|d| d.cjs.clone());
        if cjs.as_ref().is_some_and(|c| c.dynamic) {
            names.insert(
                "default".to_string(),
                (lower::MODULE_EXPORTS_PY.to_string(), false),
            );
        }
        // J103-UM5: the exported functions kept async, each under its private Python name.
        let kept_exports: HashMap<String, String> = async_rows
            .get(*display_path)
            .map(|rows| {
                rows.public
                    .keys()
                    .filter_map(|name| {
                        let (py, _) = names.get(name)?;
                        Some((name.clone(), lower::kept_py_name(py)))
                    })
                    .collect()
            })
            .unwrap_or_default();
        // J103-U5 (row 4): the exported classes' method names, by module, for the reads.
        exported_methods.insert(display_path.to_string(), methods.clone());
        ctx.class_methods.extend(methods);
        // J105-SY1 (row 5): every generator method's name, for its calls in any module.
        ctx.generator_methods
            .extend(lower::generator_methods(program));
        private_methods.insert(display_path.to_string(), private);
        let decls = types::TypeDecls::read(program);
        ctx.promise_fns.extend(decls.promise_fns);
        // ADLC B3 (#27): `export default <name>` exports `default` when `name` is declared here.
        let default_of = default_name.filter(|_| names.contains_key("default"));
        ctx.modules.insert(
            display_path.to_string(),
            lower::ModuleExports {
                py_module: stem,
                dotted: layouts.get(*display_path).map(|l| l.dotted.clone()),
                type_names: lower::exported_type_names(program),
                re_exports: Default::default(),
                re_names: Default::default(),
                names,
                lets: lower::module_lets(program),
                generators: lower::generator_names(program),
                type_fields: decls.fields,
                rets: HashMap::new(),
                error_classes: HashSet::new(),
                asyncs: lower::async_names(program),
                kept: kept_exports,
                class_keys: Default::default(),
                fn_decls: HashMap::new(),
                default_of,
                aliases: lower::export_aliases(program),
                live: HashSet::new(),
                cjs: cjs.is_some(),
                // J105-G1A (row 3): each re-export's specifier resolved as its require is.
                cjs_names: cjs.as_ref().map(|c| {
                    let targets = c
                        .names
                        .reexports
                        .iter()
                        .map(|spec| spec.as_ref().and_then(|s| c.resolved.get(s).cloned()))
                        .collect();
                    (c.names.clone(), targets)
                }),
            },
        );
    }
    // ADLC B3 (#27): what each module exports through `export { a } from` and `export * from`.
    {
        let pairs: Vec<(&str, &oxc_ast::ast::Program<'_>)> = sources
            .iter()
            .zip(&programs)
            .map(|((path, _), program)| (*path, program))
            .collect();
        lower::close_re_exports(&mut ctx.modules, &pairs, &packages);
    }
    // ADLC B3 (#27, owner ruling 2026-12-18): the modules a barrel loads that nothing kept needs,
    // proved load-pure (`barrel_skips`), are left out: not lowered, not written, and the names
    // the kept modules re-export through them dropped (no kept module imports one).
    let skipped = {
        let pairs: Vec<(&str, &oxc_ast::ast::Program<'_>)> = sources
            .iter()
            .zip(&programs)
            .map(|((path, _), program)| (*path, program))
            .collect();
        lower::barrel_skips(&ctx.modules, &pairs, &packages)
    };
    let (sources, programs, stems) = {
        let mut kept_sources: Vec<(&str, &str)> = Vec::new();
        let mut kept_programs = Vec::new();
        let mut kept_stems = Vec::new();
        for ((source, program), stem) in sources.iter().zip(programs).zip(stems) {
            if !skipped.contains(source.0) {
                kept_sources.push(*source);
                kept_programs.push(program);
                kept_stems.push(stem);
            }
        }
        (kept_sources, kept_programs, kept_stems)
    };
    for path in &skipped {
        ctx.modules.remove(path);
    }
    for m in ctx.modules.values_mut() {
        let gone: Vec<String> = m
            .re_exports
            .iter()
            .filter(|(_, (via, origin, _))| skipped.contains(via) || skipped.contains(origin))
            .map(|(name, _)| name.clone())
            .collect();
        for name in gone {
            m.re_exports.remove(&name);
            m.re_names.remove(&name);
            m.names.remove(&name);
            m.generators.remove(&name);
            m.asyncs.remove(&name);
        }
    }
    ctx.skipped = skipped;
    // J103-U5: the declared types the read and async checks use (`class_registry`).
    class_registry(&mut ctx, &sources, &programs, &options.host.adapters);
    // J103-C1: what is called async in any module of the call, once every module's Promise
    // aliases are known (an interface member may be typed by another module's alias).
    for program in &programs {
        let promise_fns = &ctx.promise_fns;
        let members = lower::async_members(program, &|n| promise_fns.contains(n));
        let params = lower::promise_params(program, &|n| promise_fns.contains(n));
        ctx.async_members.extend(members);
        ctx.sync_methods.extend(lower::sync_methods(program));
        // J103-CX: a name declared twice keeps only the parameters both annotate so.
        for (name, flags) in params {
            let merged = match ctx.promise_params.get(&name) {
                Some(seen) => seen.iter().zip(&flags).map(|(a, b)| *a && *b).collect(),
                None => flags,
            };
            ctx.promise_params.insert(name, merged);
        }
    }
    // J103-UM4: the fields a class with kept methods holds a Promise-callable binding in, stored
    // by its constructor from a parameter (*held* fields), and those parameters.
    for ((display_path, _), program) in sources.iter().zip(&programs) {
        let promise_fns = &ctx.promise_fns;
        for (class, field, at) in lower::held_stores(program, &|n| promise_fns.contains(n)) {
            let key = format!("{display_path}#{class}");
            if !ctx.kept_methods.iter().any(|(k, _)| *k == key) {
                continue;
            }
            ctx.held_fields
                .entry(field)
                .or_default()
                .insert(key.clone());
            ctx.holder_params.entry(key).or_default().insert(at);
        }
    }
    if !errors.is_empty() {
        return Err(errors);
    }
    // J94-8: close each module's Error classes over the call: a class extending `Error`, or a
    // class of its own module or one it imports from a compiled module that does.
    let bases: Vec<(String, Vec<lower::ClassBase>)> = sources
        .iter()
        .zip(&programs)
        .map(|((display_path, _), program)| {
            (
                display_path.to_string(),
                lower::class_bases_in(program, display_path, &packages, &|m| {
                    sources.iter().any(|(path, _)| *path == m)
                }),
            )
        })
        .collect();
    loop {
        let mut grew = false;
        for (path, classes) in &bases {
            for (class, base, from) in classes {
                let is_error = match from {
                    Some((module, name)) => {
                        let (at, name) = lower::origin_of(&ctx.modules, module, name);
                        ctx.modules
                            .get(&at)
                            .is_some_and(|m| m.error_classes.contains(m.declared(&name)))
                    }
                    None => base == "Error" || ctx.modules[path].error_classes.contains(base),
                };
                if is_error
                    && let Some(m) = ctx.modules.get_mut(path)
                    && m.error_classes.insert(class.clone())
                {
                    grew = true;
                }
            }
        }
        if !grew {
            break;
        }
    }

    // J90-2: the import graph between the compiled modules of this call, and each module's
    // imports that lead back to it (a cycle): those are written after its body.
    let mut edges: HashMap<String, HashSet<String>> = HashMap::new();
    for ((display_path, _), program) in sources.iter().zip(&programs) {
        let mut targets = lower::compiled_imports(program, display_path, &ctx.modules, &packages);
        // J105-MS2: the modules a CommonJS module's requires inside a statement load.
        if let Some(c) = desugared.get(*display_path).and_then(|d| d.cjs.as_ref()) {
            targets.extend(
                c.targets
                    .iter()
                    .filter(|t| ctx.modules.contains_key(*t))
                    .cloned(),
            );
        }
        edges.insert(display_path.to_string(), targets);
    }
    let reaches = |from: &str, to: &str| -> bool {
        let mut seen: HashSet<&str> = HashSet::new();
        let mut stack = vec![from];
        while let Some(at) = stack.pop() {
            if at == to {
                return true;
            }
            if !seen.insert(at) {
                continue;
            }
            if let Some(next) = edges.get(at) {
                stack.extend(next.iter().map(String::as_str));
            }
        }
        false
    };

    // J103-U5 (row 4): the method names a property READ is held to, per module (J89-5a widened to
    // exported classes): the adapter classes' (as before), this module's own classes', and those
    // of the exported classes of every compiled module this one imports, directly or through
    // the call's other modules (type-only imports and re-exports too). A read elsewhere is
    // `_js_get`, which `_js_object_get` refuses at run time on an instance of such a class (an
    // instance can reach such a module only as a value handed to it), so the read answers as
    // Node does or is refused. Calls keep the whole call's `class_methods` (their dispatch).
    let mut read_methods: HashMap<String, HashSet<String>> = HashMap::new();
    {
        let mut every: HashMap<String, HashSet<String>> = HashMap::new();
        for ((display_path, _), program) in sources.iter().zip(&programs) {
            every.insert(
                display_path.to_string(),
                lower::imported_modules(program, display_path, &ctx.modules, &packages),
            );
        }
        let adapter_methods: HashSet<String> = options
            .host
            .adapters
            .class_methods()
            .map(str::to_string)
            .collect();
        for (display_path, _) in sources.iter() {
            let mut names = adapter_methods.clone();
            let mut seen: HashSet<&str> = HashSet::new();
            let mut stack = vec![*display_path];
            while let Some(at) = stack.pop() {
                if !seen.insert(at) {
                    continue;
                }
                if let Some(m) = exported_methods.get(at) {
                    names.extend(m.iter().cloned());
                }
                if let Some(next) = every.get(at) {
                    stack.extend(next.iter().map(String::as_str));
                }
            }
            if let Some(private) = private_methods.get(*display_path) {
                names.extend(private.iter().cloned());
            }
            read_methods.insert(display_path.to_string(), names);
        }
    }

    // J91-3 (#341): rounds of the whole compile. Each lowers every module with what the previous
    // round proved of the other modules' exported functions (`ModuleExports::rets`; none in the
    // first), until a round proves exactly what it was given. Every round's facts are sound: the
    // first assumes nothing of another module, and each later one only what an earlier, sound
    // round proved of the same JavaScript functions (each lowering answers what JS answers, so
    // what a function returns does not depend on how its body was lowered). A round that has not
    // settled by `MAX_COMPILE_ROUNDS` is still sound; its output is the one written.
    let rebound: Vec<&str> = options
        .host
        .rebound
        .iter()
        .map(|r| r.name.as_str())
        .collect();
    // Each module's context for a lowering, from the unit's `ctx` as it stands.
    // J105-MO1 (C02): `ordered` is the unit's ordered import cycles (`ModuleCtx::ordered_cycle`).
    let module_ctx_of = |ctx: &lower::ModuleCtx,
                         display_path: &str,
                         ordered: &HashSet<String>|
     -> lower::ModuleCtx {
        let cyclic_imports: HashSet<String> = edges
            .get(display_path)
            .map(|targets| {
                targets
                    .iter()
                    .filter(|t| reaches(t, display_path))
                    .cloned()
                    .collect()
            })
            .unwrap_or_default();
        let mut module_ctx = lower::ModuleCtx {
            path: display_path.to_string(),
            cyclic_imports,
            ordered_cycle: ordered.contains(display_path),
            esm: desugared.get(display_path).cloned().unwrap_or_default(),
            ..ctx.clone()
        };
        // ADLC B3 (#27): imports start from this module's package in the package layout.
        if let Some(layout) = layouts.get(display_path) {
            let package = layout.package();
            module_ctx.adapter_module = deepen(&ctx.adapter_module, package.len());
            module_ctx.package = Some(package);
        }
        if let Some(private) = private_methods.get(display_path) {
            module_ctx.class_methods.extend(private.iter().cloned());
        }
        module_ctx.read_methods = read_methods.get(display_path).cloned();
        // G8-2 (J96-X): the names this module's `[[rebound]]` rows name.
        module_ctx.rebound = options
            .host
            .rebound
            .iter()
            .filter(|r| host::path_ends(display_path, r.module.as_str()))
            .map(|r| r.name.clone())
            .collect();
        // J103-UM1: the functions of this module kept async or crossing into one.
        if let Some(rows) = async_rows.get(display_path) {
            module_ctx.kept_fns = rows.kept.clone();
            module_ctx.boundary_fns = rows.boundary.clone();
            module_ctx.kept_public = rows.public.clone();
        }
        // J103-U4: the classes of this module a `[[python_args]]` row names.
        module_ctx.python_args = options
            .host
            .python_args
            .iter()
            .filter(|r| host::path_ends(display_path, r.module.as_str()))
            .map(|r| (r.name.clone(), r.doc.clone()))
            .collect();
        module_ctx
    };
    // J105-RF2 (F1 of J105-RF1): the plan's first guess. Each module whose text names a reflective
    // write is lowered once, under the optimistic facts, only to take its notes (a site's receiver
    // is followed within its own module, so the others add nothing to the guess); the plan
    // they give is the one the first pass lowers with. The notes of the settled lowering decide as
    // before (`replan` below), so a guess that is wrong costs one more pass and changes no output;
    // a right one saves the second pass. A unit with no such module (a symbol-keyed write alone is
    // not looked for: `Symbol` is in too many units without one) starts from the empty plan.
    let reflective_text = |text: &str| {
        [
            "defineProperty",
            "defineProperties",
            "preventExtensions",
            "setPrototypeOf",
            "seal",
            "Proxy",
            "create(null)",
        ]
        .iter()
        .any(|word| text.contains(word))
    };
    // J105-CPU: each such module runs its own rounds of the type-fact fixpoint, as a pass does, so
    // a site only the settled facts reach (a branch the optimistic facts prove dead: yaml's
    // `addPairToJSMap`) is in the guess too. Once the notes so far promote every literal (rule P.3)
    // the guess is settled whatever the rest would add (two such plans lower alike), and the
    // pre-pass stops. When the guess is the plan the pre-pass lowered under (`reflect::expected`), each
    // module's last round is exactly the first pass's first lowering of it (the same context, the
    // same facts), so the first pass takes it from `prelowered` instead of lowering it again.
    // J105-G1CXa: where each module's literals and `Object` / `Reflect` values go (syntax only).
    let flows: BTreeMap<&str, lower::reflect_flow::Flow> = sources
        .iter()
        .zip(&programs)
        .map(|((path, _), program)| {
            let made = desugared.get(*path);
            let cjs = made.and_then(|d| d.cjs.as_ref());
            let exported: Vec<&str> = [
                made.and_then(|d| d.default_name.as_deref()),
                cjs.and_then(|c| c.default_name.as_deref()),
            ]
            .into_iter()
            .flatten()
            .collect();
            (*path, lower::reflect_flow::Flow::of(program, &exported))
        })
        .collect();
    ctx.short_ctors = short_constructors(&ctx, &sources, &programs, &flows);
    ctx.value_fns = value_functions(&ctx, &sources, &programs, &flows);
    ctx.class_calls = class_calls(&ctx, &sources, &programs, &flows);
    let mut prelowered: HashMap<&str, (lower::Lowerer<'_>, String, usize)> = HashMap::new();
    // The pass more a guess from unsettled notes may need.
    let mut hasty = 0;
    {
        let mut notes: Vec<(&str, Vec<reflect::Site>, reflect::Binds)> = Vec::new();
        let guess = |notes: &[(&str, Vec<reflect::Site>, reflect::Binds)]| {
            reflect::plan(
                notes
                    .iter()
                    .map(|(path, sites, binds)| (*path, &sites[..], binds)),
                &flows,
            )
        };
        // J105-G1CXd: lowered under the plan the syntax expects (the empty one in most units); one
        // that promotes every literal is settled as it is.
        let expected = reflect::expected(&flows);
        ctx.reflect = Arc::new(expected.clone());
        'modules: for ((display_path, source), program) in sources.iter().zip(&programs) {
            if expected.promote_all || !reflective_text(source) {
                continue;
            }
            let module_ctx = module_ctx_of(&ctx, display_path, &HashSet::new());
            let mut assume = types::Assume::default();
            let mut rounds = 0;
            loop {
                let at = profile.now();
                let mut lowerer =
                    lower::Lowerer::with_assume(source, module_ctx.clone(), assume.clone());
                let body = lowerer.program(program);
                if let Some(at) = at {
                    profile.prepass.0 += 1;
                    profile.prepass.1 += at.elapsed();
                }
                let next = lowerer.next_assume();
                rounds += 1;
                let done = next == *lowerer.assumed() || rounds >= MAX_ROUNDS;
                notes.push((
                    display_path,
                    lowerer.reflect_sites.clone(),
                    lowerer.reflect_binds.clone(),
                ));
                let plan = guess(&notes);
                if plan.promote_all {
                    break 'modules;
                }
                // J105-G1CXd: once the guess is neither, no round of the pre-pass is the first
                // pass's, so further rounds could only add a site the optimistic facts hide, at a
                // whole lowering each. A guess that lacks one costs a pass more, as any wrong
                // guess does.
                if !done && plan != expected && plan != reflect::Plan::default() {
                    hasty = 1;
                    break;
                }
                if done {
                    prelowered.insert(display_path, (lowerer, body, rounds));
                    break;
                }
                notes.pop();
                assume = next;
            }
        }
        let plan = guess(&notes);
        if plan != expected {
            prelowered.clear();
        }
        ctx.reflect = Arc::new(plan);
    }
    let mut settled: Vec<(lower::Lowerer<'_>, String, usize)> = Vec::new();
    // J105-MS1 (C03): a second pass when a module imports a `let`/`var` its module assigns: the
    // first finds which ones are assigned (`Lowerer::let_writes`), the second reads each through
    // its module object (`ModuleExports::live`). Writes are the declaring module's own, so they
    // do not depend on how an importer reads: two passes settle.
    // J105-RF1 (object model 2.3, rule P): a pass also notes every reflective write and its receiver;
    // when the unit's promotion plan they give differs from the one the pass was lowered with, the
    // unit is lowered again with it. A plan only grows from the empty one (the notes do not depend
    // on which literals are promoted), so one more pass settles it.
    // J105-MO1 (C02): the modules of an ordered import cycle (`ModuleCtx::ordered_cycle`): a
    // module whose lowering met a module-level read of a name imported in a cycle, and every
    // module of its cycle; the passes run again until no new one is found.
    let mut ordered: HashSet<String> = HashSet::new();
    loop {
        for _pass in 0..3 + hasty {
            profile.passes += 1;
            for _ in 0..MAX_COMPILE_ROUNDS {
                settled.clear();
                let mut proved: HashMap<String, HashMap<String, types::Fact>> = HashMap::new();
                for ((display_path, source), program) in sources.iter().zip(&programs) {
                    if let Some((lowerer, body, rounds)) = prelowered.remove(*display_path) {
                        proved.insert(display_path.to_string(), lowerer.export_rets(&rebound));
                        ctx.note_object_names(&lowerer, true);
                        settled.push((lowerer, body, rounds));
                        continue;
                    }
                    let mut module_ctx = module_ctx_of(&ctx, display_path, &ordered);
                    // J87: rounds of the type-fact fixpoint (`types.rs`): each lowers the whole module
                    // under the facts the last one left standing, until a round observes exactly what it
                    // assumed. Every fact only shrinks and every wrapper or escape only grows, so this ends.
                    let mut assume = types::Assume::default();
                    let mut rounds = 0;
                    let (lowerer, body) = loop {
                        let at = profile.now();
                        let mut lowerer =
                            lower::Lowerer::with_assume(source, module_ctx.clone(), assume.clone());
                        let body = lowerer.program(program);
                        if let Some(at) = at {
                            profile.lowerings.0 += 1;
                            profile.lowerings.1 += at.elapsed();
                        }
                        let next = lowerer.next_assume();
                        rounds += 1;
                        if next == *lowerer.assumed() || rounds >= MAX_ROUNDS {
                            break (lowerer, body);
                        }
                        module_ctx.note_object_names(&lowerer, false); // J105-LMF6
                        assume = next;
                    };
                    proved.insert(display_path.to_string(), lowerer.export_rets(&rebound));
                    // J105-LMF6: known to every module lowered from here on.
                    ctx.note_object_names(&lowerer, true);
                    settled.push((lowerer, body, rounds));
                }
                let same = ctx
                    .modules
                    .iter()
                    .all(|(path, m)| proved.get(path).cloned().unwrap_or_default() == m.rets);
                if same {
                    break;
                }
                for (path, m) in ctx.modules.iter_mut() {
                    m.rets = proved.remove(path).unwrap_or_default();
                }
            }

            // J105-MA3: a module-level `let` is offered to importers as a `const` is (`scan_module`); an
            // import copies it once, which is its live value only when its module assigns it nowhere
            // after its declaration. Every assignment to it is a module function's `global` write
            // (`Lowerer::let_writes`), any other one is refused in its own module, so an import of a
            // `let` its module writes is refused here, where it stands.
            let let_writes: HashMap<String, BTreeSet<String>> = sources
                .iter()
                .zip(&settled)
                .map(|((path, _), (lowerer, _, _))| (path.to_string(), lowerer.let_writes.clone()))
                .collect();
            let stale = settled.iter().any(|(lowerer, _, _)| {
                lowerer.let_imports.iter().any(|(origin, name, _)| {
                    let_writes.get(origin).is_some_and(|w| w.contains(name))
                        && !ctx
                            .modules
                            .get(origin)
                            .is_some_and(|m| m.live.contains(name))
                })
            });
            let plan = reflect::plan(
                sources
                    .iter()
                    .zip(&settled)
                    .map(|((path, _), (l, _, _))| (*path, &l.reflect_sites[..], &l.reflect_binds)),
                &flows,
            );
            let replan = !plan.lowers_as(&ctx.reflect);
            let prev_plan = ctx.reflect.clone();
            if plan != *ctx.reflect {
                ctx.reflect = Arc::new(plan);
            }
            if !stale && !replan {
                break;
            }
            profile.replans += usize::from(replan);
            if profile.on && replan {
                eprintln!(
                    "crabpot: profile: replan: plan was promote_all={} literals={} causes={:?}; now promote_all={} literals={} causes={:?}",
                    prev_plan.promote_all,
                    prev_plan.literals.len(),
                    prev_plan.causes,
                    ctx.reflect.promote_all,
                    ctx.reflect.literals.len(),
                    ctx.reflect.causes
                );
                for ((path, source), (l, _, _)) in sources.iter().zip(&settled) {
                    if !l.reflect_sites.is_empty() {
                        eprintln!(
                            "crabpot: profile: replan: {path} has {} reflective site(s){}",
                            l.reflect_sites.len(),
                            if reflective_text(source) {
                                ""
                            } else {
                                ", not in the pre-pass"
                            }
                        );
                    }
                }
            }
            for (path, m) in ctx.modules.iter_mut() {
                if let Some(writes) = let_writes.get(path) {
                    m.live = m
                        .lets
                        .iter()
                        .filter(|n| writes.contains(*n))
                        .cloned()
                        .collect();
                }
            }
        }
        // J105-LM7c (`lower/object_methods.rs`): a module lowered before the unit was known to declare
        // a builtin method name that a call of it depends on is lowered again. The names only
        // grow, so this ends.
        let late: Vec<bool> = settled
            .iter()
            .map(|(l, _, _)| {
                l.object_asks
                    .iter()
                    .any(|((name, plain), &seen)| ctx.owners_of(name, *plain).len() > seen)
            })
            .collect();
        if late.contains(&true) {
            for (((path, _), done), late) in sources.iter().zip(settled.drain(..)).zip(late) {
                if !late {
                    prelowered.insert(path, done);
                }
            }
            continue;
        }
        // GY1: a generator another module holds, or one whose loops must close it.
        let mut again = false;
        for (lowerer, _, _) in &settled {
            again |= ctx.note_generators(&lowerer.gen_notes);
        }
        if again {
            continue;
        }
        let mut grown: HashSet<String> = HashSet::new();
        for ((path, _), (lowerer, _, _)) in sources.iter().zip(&settled) {
            if !lowerer.cycle_eval_use || ordered.contains(*path) {
                continue;
            }
            for (other, _) in sources.iter() {
                if other == path || (reaches(path, other) && reaches(other, path)) {
                    grown.insert(other.to_string());
                }
            }
        }
        grown.retain(|m| !ordered.contains(m));
        if grown.is_empty() {
            break;
        }
        ordered.extend(grown);
    }
    // J105-RF1 (object model 2.3): the sites that put the unit on rule P.3, for TF2 to follow.
    if std::env::var_os("CRABPOT_EXPLAIN_REFLECT").is_some() {
        for cause in &ctx.reflect.causes {
            eprintln!(
                "crabpot: note: every object literal of this compile that can reach it is a _JsObj (rule P.3): a reflective write's receiver is not followed at {cause}"
            );
        }
    }
    let let_writes: HashMap<String, BTreeSet<String>> = sources
        .iter()
        .zip(&settled)
        .map(|((path, _), (lowerer, _, _))| (path.to_string(), lowerer.let_writes.clone()))
        .collect();
    for (lowerer, _, _) in settled.iter_mut() {
        let imports = std::mem::take(&mut lowerer.let_imports);
        for (origin, name, span) in imports {
            if let_writes.get(&origin).is_some_and(|w| w.contains(&name)) {
                lowerer.refusals.push(lower::Refusal {
                    span,
                    construct: format!(
                        "module-level let {name} imported from {origin}, which that module assigns (an import would copy the live binding once)"
                    ),
                });
            }
        }
    }

    // J105-MOX (MOR M3): the modules whose module-time code may raise the ReferenceError Node
    // decorates when it escapes a module's evaluation (`<g> is not defined` for a CommonJS global
    // in an ES module): one whose own code holds a site (a read of a CommonJS global in an ES
    // module, `_js_not_defined`, or the text `is not defined`, which an error it makes and throws
    // must spell), or that imports a module with a site in a function (which its module-time code
    // may call), transitively. Only those are wrapped (`emit`), so a module with no such site, as
    // every module of the G6 member, does not move.
    let site = |body: &str| uses(body, "_js_not_defined") || body.contains("is not defined");
    let fn_site: HashSet<&str> = sources
        .iter()
        .zip(&settled)
        .filter(|(_, (_, body, _))| body.lines().any(|l| l.starts_with([' ', '\t']) && site(l)))
        .map(|((path, _), _)| *path)
        .collect();
    let mut fn_site_reach: HashSet<String> = fn_site.iter().map(|p| p.to_string()).collect();
    loop {
        let grown: Vec<String> = edges
            .iter()
            .filter(|(path, targets)| {
                !fn_site_reach.contains(*path) && targets.iter().any(|t| fn_site_reach.contains(t))
            })
            .map(|(path, _)| path.clone())
            .collect();
        if grown.is_empty() {
            break;
        }
        fn_site_reach.extend(grown);
    }
    let esm_scope: HashSet<&str> = sources
        .iter()
        .zip(&settled)
        .filter(|((path, _), (_, body, _))| {
            site(body)
                || edges
                    .get(*path)
                    .is_some_and(|targets| targets.iter().any(|t| fn_site_reach.contains(t)))
        })
        .map(|((path, _), _)| *path)
        .collect();
    // J105-GF1: the modules that import a module of the call, or are imported by one.
    let shared = match (&options.runtime_module, &options.shared_runtime) {
        (None, Some(module)) => Some(Options {
            runtime_module: Some(module.clone()),
            ..options.clone()
        }),
        _ => None,
    };
    let mut linked: HashSet<String> = HashSet::new();
    if shared.is_some() {
        let place = |path: &str, stem: &str| match layouts.get(path) {
            Some(layout) => (layout.dotted.clone(), layout.package()),
            None => (vec![stem.to_string()], Vec::new()),
        };
        let places: HashMap<Vec<String>, &str> = (sources.iter().zip(&stems))
            .map(|((path, _), stem)| (place(path, stem).0, *path))
            .collect();
        for (((path, _), stem), (lowerer, ..)) in sources.iter().zip(&stems).zip(&settled) {
            let (_, package) = place(path, stem);
            let mut targets: HashSet<&str> = HashSet::new();
            for (module, names) in lowerer.imports.iter().chain(&lowerer.late_imports) {
                targets.extend(imported_places(&package, module, names, &places));
            }
            if let Some(c) = desugared.get(*path).and_then(|d| d.cjs.as_ref()) {
                let known = |t: &&String| ctx.modules.contains_key(*t);
                targets.extend(c.targets.iter().filter(known).map(String::as_str));
            }
            targets.remove(path);
            if !targets.is_empty() {
                linked.insert(path.to_string());
                linked.extend(targets.into_iter().map(str::to_string));
            }
        }
    }
    let mut out = Vec::new();
    for ((((display_path, source), program), stem), (mut lowerer, body, rounds)) in
        sources.iter().zip(&programs).zip(stems).zip(settled)
    {
        if rounds >= MAX_ROUNDS && lowerer.next_assume() != *lowerer.assumed() {
            errors.push(format!(
                "{display_path}:1:1: unsupported module: type facts did not settle in {MAX_ROUNDS} rounds"
            ));
            continue;
        }
        if !lowerer.refusals.is_empty() {
            let mut refusals = std::mem::take(&mut lowerer.refusals);
            // A function with a typed body is lowered twice (J87): one offence, one line.
            let mut seen = std::collections::HashSet::new();
            refusals.retain(|r| seen.insert((r.span.start, r.span.end, r.construct.clone())));
            refusals.sort_by_key(|r| (r.span.start, r.span.end));
            let lines = lines::Lines::of(source);
            errors.extend(refusals.iter().map(|r| {
                let (line, col) = lines.line_col(r.span.start);
                format!(
                    "{display_path}:{line}:{col}: unsupported {}: {}",
                    r.construct,
                    snippet(source, r.span)
                )
            }));
            continue;
        }
        // J105-SY3 (q14): a class member named like a Python keyword is spelled through
        // `getattr` / `setattr` and a renamed `def` (`lower::kwattr`); a spelling it cannot rewrite
        // keeps the member's refusal.
        let kw_body: String;
        // A module that only uses an imported class's member reaches it too.
        let body: &str = match lower::kwattr::rewrite(&body) {
            Ok(None) => &body,
            Ok(Some(code)) => {
                kw_body = code;
                &kw_body
            }
            Err(word) => {
                let span = lowerer
                    .kw_members
                    .iter()
                    .find(|(name, _)| *name == word)
                    .map(|(_, span)| *span);
                errors.push(match span {
                    Some(span) => {
                        let (line, col) = line_col(source, span.start);
                        format!(
                            "{display_path}:{line}:{col}: unsupported class member named {word}: {}",
                            snippet(source, span)
                        )
                    }
                    None => format!("{display_path}:1:1: unsupported class member named {word}: {word}"),
                });
                continue;
            }
        };
        let layout = layouts.get(*display_path);
        let depth = layout.map_or(0, |l| l.package().len());
        let wrap = esm_scope.contains(*display_path);
        let at = profile.now();
        let shares_runtime = linked.contains(*display_path);
        let own = shared
            .as_ref()
            .filter(|_| shares_runtime)
            .unwrap_or(options);
        let mut code = emit(source, display_path, own, depth, &lowerer, body, wrap);
        // J105-OC2: the ticks of a CommonJS entry run before its promise jobs, those of an ES module after them.
        if uses(body, "_js_node_defer")
            && display_path.ends_with(".ts")
            && cjs::typescript_runs_as_script(
                display_path,
                program,
                scope_of(display_path).as_ref(),
            )
        {
            code = code.replace("\n    _js_p_main()\n", "\n    _js_p_main(script=True)\n");
        }
        if let Some(at) = at {
            profile.emit += at.elapsed();
        }
        if let Some(over) = nesting::too_deep_for_python(source, &code) {
            errors.push(nested_line(display_path, source, over));
            continue;
        }
        let file = layout.map_or_else(|| format!("{stem}.py"), Layout::file);
        let digest = Sha256::digest(source.as_bytes());
        let hex: String = digest.iter().map(|b| format!("{b:02x}")).collect();
        let sidecar = fnsrc::sidecar(source, program, &lowerer.fn_sources, &code, &hex);
        let lines = lines::Lines::of(source);
        let warnings = lowerer
            .warnings()
            .iter()
            .map(|(span, text)| {
                let (line, col) = lines.line_col(span.start);
                format!("{display_path}:{line}:{col}: warning: {text}")
            })
            .collect();
        let (selected_rows, selected_spans) = lowerer
            .selected_rows()
            .into_iter()
            .map(|(span, id)| {
                let (line, col) = lines.line_col(span.start);
                ((line, col, id), (span.start as usize, span.end as usize))
            })
            .unzip();
        out.push(Compiled {
            shares_runtime,
            path: display_path.to_string(),
            sidecar_file: fnsrc::sidecar_file(&file),
            file,
            py_module: stem,
            code,
            sidecar,
            warnings,
            selected_rows,
            selected_spans,
        });
    }
    profile.report();
    if !errors.is_empty() {
        return Err(errors);
    }
    Ok(out)
}

fn emit(
    source: &str,
    display_path: &str,
    options: &Options,
    depth: usize,
    lowerer: &lower::Lowerer<'_>,
    body: &str,
    esm_scope: bool,
) -> String {
    let mut exports = lowerer.exports.clone();
    exports.sort();
    let digest = Sha256::digest(source.as_bytes());
    let hex: String = digest.iter().map(|b| format!("{b:02x}")).collect();

    // J90-P7: a name a hand-written shim rebinds is read at call time under mypyc too.
    let rebound: Vec<&str> = options
        .host
        .rebound
        .iter()
        .filter(|r| host::path_ends(display_path, r.module.as_str()))
        .map(|r| r.name.as_str())
        .collect();
    let mut late_defs = String::new();
    for name in &rebound {
        let def = format!("\ndef {name}(");
        if body.starts_with(&def[1..]) || body.contains(&def) {
            late_defs.push_str(name);
        }
    }
    let body_owned: String;
    let body: &str = if late_defs.is_empty() {
        body
    } else {
        let mut text = format!("\n{body}");
        for name in &rebound {
            let def = format!("\ndef {name}(");
            text = text.replacen(&def, &format!("\n@_js_late\ndef {name}("), 1);
        }
        body_owned = text[1..].to_string();
        &body_owned
    };
    // J90-P7: every module-level variable is `_JsAny`. mypy gives an unannotated one the type of
    // its first value, and mypyc then refuses (TypeError) any later value of another type, which
    // JS allows: a shim forwarding `GATE_FLOOR = 1.5` over `1`, or the module's own `let`.
    let annotated: String;
    let body: &str = {
        let mut seen: HashSet<&str> = HashSet::new();
        let mut lines: Vec<String> = Vec::new();
        let mut changed = false;
        for line in body.split('\n') {
            let name_end = line
                .find(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
                .unwrap_or(line.len());
            let name = &line[..name_end];
            let is_assign = name_end > 0
                && !name.starts_with(|c: char| c.is_ascii_digit())
                && line[name_end..].starts_with(" = ")
                && name != "__all__"
                // A typed body's second name (`_f__typed = f`) is a function, never rebound.
                && !name.ends_with("__typed");
            if is_assign && seen.insert(name) {
                // A `_JS_` name is crabpot's own (a hoisted regex), never rebound: `Final`.
                let kind = if name.starts_with("_JS_") {
                    "_Final"
                } else {
                    "_JsAny"
                };
                lines.push(format!("{name}: {kind}{}", &line[name_end..]));
                changed = true;
            } else {
                lines.push(line.to_string());
            }
        }
        if changed {
            annotated = lines.join("\n");
            &annotated
        } else {
            body
        }
    };
    let mut bound_imports: Vec<&str> = Vec::new();
    // J105-ASX (merge of NG, NGR L5): a package-mode module that calls `process.emitWarning`
    // queues Node's warning on the nextTick queue, so as a program its entry runs the loop. J105-OC2: so does one
    // that calls `process.nextTick`.
    let pm_used = lowerer.pm_used
        || (!options.host.host_file
            && (uses(body, "_js_node_emit_warning") || uses(body, "_js_node_defer")));
    // J103-UX3 (B1): a module that defines an `async def` (a kept function, method or arrow)
    // names itself to the runtime, which then tells a kept coroutine from a host's on a host's
    // event loop (`_js_is_kept`).
    let keeps = body.starts_with("async def ")
        || body.contains("\nasync def ")
        || body.contains("    async def ");

    let mut out = String::new();
    let generator = outside::comment_text(&options.host.generator);
    let shown_path = outside::comment_text(display_path);
    out.push_str(&format!(
        "# Generated by {generator} from {shown_path}. DO NOT EDIT: change the TypeScript and regenerate.\n"
    ));
    out.push_str(&format!("# source-sha256: {hex}\n"));
    // Generated lines are not wrapped; and every lambda is a callback a helper calls before the
    // enclosing statement ends (SUBSET.md), so a loop variable it reads is never stale.
    // J88-2: and a TypeScript name like `l` is kept as spelled (E741).
    // J90-P6: a guarded inline expansion is always parenthesized, also as a call's sole argument
    // (UP034).
    out.push_str("# ruff: noqa: E501, B023, E741, UP034\n");
    out.push_str(&format!(
        "\"\"\"Generated from `{shown_path}` by {generator}; the TypeScript source is the documentation.\"\"\"\n\n"
    ));
    match &options.runtime_module {
        None => out.push_str(runtime_single()),
        Some(module) => {
            let imported_rebound = lowerer
                .imports
                .values()
                .flatten()
                .any(|n| rebound.contains(&imported_name(n)));
            // J105-CPU: the body's identifiers are gathered once; a runtime name is looked up in
            // them (`uses` for each of the runtime's names scanned the body once per name).
            let idents = identifiers(body);
            let used: Vec<&str> = runtime_names_cached()
                .iter()
                .copied()
                .filter(|n| {
                    uses_ident(&idents, body, n)
                        || (*n == "_JsAny" && imported_rebound)
                        || (*n == "_js_kept_module" && keeps)
                        // J105-PT97: every module of a program that declares host exceptions holds the name:
                        // the runtime tells a frame of compiled code by it.
                        || (*n == "_JS_HOST_RAISES" && options.host.adapters.any_raises())
                        || (*n == "_js_p_main" && pm_used)
                        || (*n == "_js_program_loop" && !pm_used && program_loop(options, lowerer))
                        || (*n == "_js_program_end" && lowerer.program_end)
                        || (*n == "_js_esm_scope" && esm_scope)
                        || (*n == "_js_ob_cjs_ns" && !lowerer.cjs_after.is_empty())
                })
                .collect();
            if !used.is_empty() {
                let module = deepen(module, depth);
                // J105-HP1: the installed package must be the runtime this compiler embeds.
                if module == RUNTIME_PACKAGE {
                    out.push_str(&package_check());
                }
                out.push_str(&format!("from {module} import (  # noqa: F401\n"));
                for name in used {
                    out.push_str(&format!("    {name},\n"));
                }
                out.push_str(")\n");
            }
        }
    }
    // J86: imports from the other compiled modules and from the adapter module.
    // J105-MSX (MSR B1): the compiled modules in the order their imports stand in the source
    // (`Lowerer::import_order`), as Node evaluates them; a live binding's module object on a line
    // of its own where its first import stands. The rest (the adapter module's, which runs no
    // code of the call) come first, sorted, where the sorted order wrote them before.
    let own_line: HashSet<(&str, &str)> = lowerer
        .import_order
        .iter()
        .filter_map(|(m, e)| e.as_deref().map(|e| (m.as_str(), e)))
        .collect();
    let mut written: HashSet<&str> = HashSet::new();
    let mut lines: Vec<(&str, Vec<&str>)> = Vec::new();
    let ordered: HashSet<&str> = lowerer
        .import_order
        .iter()
        .map(|(m, _)| m.as_str())
        .collect();
    let slots = lowerer
        .imports
        .keys()
        .filter(|m| !ordered.contains(m.as_str()))
        .map(|m| (m.as_str(), None))
        .chain(
            lowerer
                .import_order
                .iter()
                .map(|(m, e)| (m.as_str(), e.as_deref())),
        );
    for (module, entry) in slots {
        let Some(names) = lowerer.imports.get(module) else {
            continue;
        };
        match entry {
            Some(entry) => lines.push((module, vec![entry])),
            None if written.insert(module) => {
                let names: Vec<&str> = names
                    .iter()
                    .map(String::as_str)
                    .filter(|n| !own_line.contains(&(module, *n)))
                    .collect();
                if !names.is_empty() {
                    lines.push((module, names));
                }
            }
            None => {}
        }
    }
    // J105-MO1 (C02): an ordered cycle's module writes its imports where its body marks them
    // (`lower::IMPORTS_MARK`), after what it binds before them.
    let marked = body.contains(lower::IMPORTS_MARK);
    let mut imp = String::new();
    for (module, mut names) in lines {
        // J105-PT101: a host row under the compiler's alias (`Lowerer::host_row`) stands where its name would.
        names.sort_by_key(|n| {
            let name = n.split_once(" as _jsh_").map_or(*n, |(name, _)| name);
            (
                name.to_uppercase() != name,
                name.to_lowercase(),
                n.to_string(),
            )
        });
        // J105-G1A (row 3): what follows the line importing a CommonJS module's names.
        let after: Vec<&String> = lowerer
            .cjs_after
            .iter()
            .filter(|(m, e, _)| m == module && names.contains(&e.as_str()))
            .flat_map(|(_, _, lines)| lines)
            .collect();
        let names: Vec<String> = names
            .into_iter()
            .map(|n| {
                // J103-U6 (B5): a renamed import's entry is `a as b`: `a` is what a row rebinds,
                // `b` the name the module reads.
                let (name, bound) = n.split_once(" as ").unwrap_or((n, n));
                if rebound.contains(&name) {
                    bound_imports.push(bound);
                    format!("{name} as _js_bound_{bound}")
                } else {
                    n.to_string()
                }
            })
            .collect();
        for line in lower::import_lines(module, &names) {
            imp.push_str(&line);
            imp.push('\n');
        }
        for line in after {
            imp.push_str(line);
            imp.push('\n');
        }
    }
    // J90-P7: an imported class or function a shim rebinds is an `Any` variable, which mypyc reads
    // from the module's globals at each use (it binds an imported name to its definition).
    for name in &bound_imports {
        imp.push_str(&format!("{name}: _JsAny = _js_bound_{name}\n"));
    }
    // J105-PT97: the exceptions a compiled `catch` takes from each host function or class imported here.
    for line in lowerer.host_raises() {
        imp.push_str(&line);
        imp.push('\n');
    }
    // J105-MOX (MOR M3): what the module runs, wrapped (`esm_scope`) so that an error escaping its
    // evaluation gets Node's decoration (`_js_esm_scope`).
    let header_end = out.len();
    if !marked {
        out.push_str(&imp);
    }
    match &options.runtime_module {
        None => out.push_str("\n\n"),
        Some(_) => out.push('\n'),
    }
    out.push_str("__all__ = [");
    out.push_str(
        &exports
            .iter()
            .map(|e| pyfmt::py_str(e))
            .collect::<Vec<_>>()
            .join(", "),
    );
    out.push_str("]\n\n\n");
    if keeps {
        out.push_str("_js_kept_module(__name__)\n\n\n");
    }
    if marked {
        let imp: String = imp
            .lines()
            .map(|l| format!("{l}  # noqa: E402\n"))
            .collect();
        out.push_str(&body.replacen(lower::IMPORTS_MARK, &imp, 1));
    } else {
        out.push_str(body);
    }
    // J90-2: the imports of an import cycle, after every name of this module is bound (so the
    // cycle imports in either order); the body reads them only when a function runs.
    if !lowerer.late_imports.is_empty() {
        out.push_str(
            "\n\n# Imported last: these modules import this one back (an import cycle).\n",
        );
        for (module, names) in &lowerer.late_imports {
            let mut names: Vec<&str> = names.iter().map(String::as_str).collect();
            names.sort_by_key(|n| (n.to_uppercase() != *n, n.to_lowercase(), n.to_string()));
            for line in lower::import_lines(module, &names) {
                out.push_str(&line);
                out.push_str("  # noqa: E402\n");
            }
        }
    }
    if esm_scope {
        let run = out.split_off(header_end);
        let run = run.trim_start_matches('\n');
        out.push_str("try:\n");
        for line in run.trim_end_matches('\n').split('\n') {
            if line.is_empty() {
                out.push('\n');
            } else {
                out.push_str("    ");
                out.push_str(line);
                out.push('\n');
            }
        }
        out.push_str("except BaseException as _js_escaped:\n");
        out.push_str("    _js_esm_scope(_js_escaped)\n");
        out.push_str("    raise\n");
    }
    out.push_str(&program_trailer(
        pm_used,
        lowerer.tla_used,
        program_loop(options, lowerer),
        lowerer.program_end,
    ));
    out
}

/// J105-ASX: a package-mode program that uses no promise itself but imports compiled modules, one
/// of which may (an awaiting module's evaluation, a timer): its entry runs the loop when one did.
fn program_loop(options: &Options, lowerer: &lower::Lowerer<'_>) -> bool {
    !options.host.host_file && lowerer.imports.keys().any(|m| m.starts_with('.'))
}

/// J105-AS1/AS2 (async-model.md 4.4): the trailer of a module run as a program (`python -m
/// pkg.main`): the calls its `if __name__ == "__main__":` block makes, in order, after the module
/// body and a cycle's late imports ran (so every function the loop calls can read its imports).
///
/// J105-NGX (Q-NGR-1 = A): a module that reads `process.argv` or names `process.exitCode` ends
/// with `_js_program_end()` (which applies `process.exitCode` as the exit status), *after*
/// `_js_p_main()`, so the status applies once the loop has ended, as in Node. `_js_p_main()` exits
/// with status 1 itself on an unhandled rejection or an uncaught exception in a callback (Node's
/// status there too), and 13 on an unsettled top-level `await`. Outside MO's ESM `try`.
fn program_trailer(
    promise_model: bool,
    tla: bool,
    imports_compiled: bool,
    program_end: bool,
) -> String {
    let mut calls: Vec<&str> = Vec::new();
    if tla {
        // J105-ASX: the module's own async evaluation (top-level `await`): Node exits 13 when it
        // never settles, and reports its rejection as an uncaught exception.
        calls.push("_js_p_main(_js_tla, _JS_TLA)");
    } else if promise_model {
        calls.push("_js_p_main()");
    } else if imports_compiled {
        calls.push("_js_program_loop()");
    }
    if program_end {
        calls.push("_js_program_end()");
    }
    if calls.is_empty() {
        return String::new();
    }
    let mut out = String::from("\n\nif __name__ == \"__main__\":\n");
    for call in calls {
        out.push_str(&format!("    {call}\n"));
    }
    out
}

/// J103-U6 (B5): the imported name of an import entry (`a` of a renamed import's `a as b`).
fn imported_name(entry: &str) -> &str {
    entry.split_once(" as ").map_or(entry, |(name, _)| name)
}

/// J105-G1CXd: the classes of the unit, by key, that some code of it may construct with fewer
/// arguments than the constructor's `def` needs (`ModuleCtx::short_ctors`): each module says with how
/// few it constructs a class it names (none, once the class is a value: `Flow::made`); a class with no
/// constructor hands what it is given to its base's.
fn short_constructors(
    ctx: &lower::ModuleCtx,
    sources: &[(&str, &str)],
    programs: &[oxc_ast::ast::Program<'_>],
    flows: &BTreeMap<&str, lower::reflect_flow::Flow>,
) -> HashSet<String> {
    let classes: Vec<_> = sources
        .iter()
        .zip(programs)
        .map(|((path, _), program)| lower::constructors(program, path))
        .collect();
    let needs = |(own, _): &(Option<usize>, Option<String>)| own.is_some_and(|n| n > 0);
    if !classes.iter().any(|m| m.values().any(needs)) {
        return HashSet::new();
    }
    let any = flows.values().filter_map(|f| f.made_any).min();
    let mut least: HashMap<String, usize> = HashMap::new();
    let mut lower_to = |key: &str, args: usize| {
        let known = least.entry(key.to_string()).or_insert(usize::MAX);
        let less = args < *known;
        *known = args.min(*known);
        less
    };
    // Each class with no constructor of its own, and its base's key.
    let mut hands_on: Vec<(String, String)> = Vec::new();
    let mut required: HashMap<String, usize> = HashMap::new();
    let mut work: Vec<(String, usize)> = Vec::new();
    for (((path, _), program), classes) in sources.iter().zip(programs).zip(&classes) {
        let keys = lower::class_keys(program, path, &ctx.modules, &ctx.packages, &ctx.adapters);
        for (name, args) in flows.get(path).into_iter().flat_map(|f| &f.made) {
            if let Some(key) = keys.get(name) {
                work.push((key.clone(), *args));
            }
        }
        for (name, (own, base)) in classes {
            let key = format!("{path}#{name}");
            if let Some(args) = any {
                work.push((key.clone(), args));
            }
            match (own, base.as_ref().and_then(|b| keys.get(b))) {
                (Some(n), _) => {
                    required.insert(key, *n);
                }
                (None, Some(base)) => hands_on.push((key, base.clone())),
                (None, None) => {}
            }
        }
    }
    while let Some((key, args)) = work.pop() {
        if lower_to(&key, args) {
            let bases = hands_on.iter().filter(|(class, _)| *class == key);
            work.extend(bases.map(|(_, base)| (base.clone(), args)));
        }
    }
    required
        .into_iter()
        .filter(|(key, n)| least.get(key).is_some_and(|args| args < n))
        .map(|(key, _)| key)
        .collect()
}

/// J105-G1CXe: the functions, by module path and name, that a TypeScript module declares and another module of
/// the unit hands where a caller may call them with fewer arguments (`ModuleCtx::value_fns`).
fn value_functions(
    ctx: &lower::ModuleCtx,
    sources: &[(&str, &str)],
    programs: &[oxc_ast::ast::Program<'_>],
    flows: &BTreeMap<&str, lower::reflect_flow::Flow>,
) -> HashSet<(String, String)> {
    let mut out = HashSet::new();
    for ((path, _), program) in sources.iter().zip(programs) {
        let flow = &flows[path];
        if flow.untyped.is_empty() && flow.passed.is_empty() {
            continue;
        }
        let names = lower::imported_values(program, path, &ctx.modules, &ctx.packages);
        let passed = flow.passed.iter().filter(|(_, callee, i)| {
            names.get(callee).is_some_and(|(at, function)| {
                let loose = flows
                    .get(at.as_str())
                    .and_then(|f| f.loose_params.get(function));
                loose.is_some_and(|l| l.get(*i).is_some_and(|l| *l))
            })
        });
        for name in flow.untyped.iter().chain(passed.map(|(name, _, _)| name)) {
            match names.get(name) {
                Some(function) => {
                    out.insert(function.clone());
                }
                // A namespace: every value of it.
                None => {
                    let of = |local: &str| local.split_once('.').is_some_and(|(ns, _)| ns == name);
                    let members = names.iter().filter(|(local, _)| of(local));
                    out.extend(members.map(|(_, function)| function.clone()));
                }
            }
        }
    }
    out
}

/// J105-G1CXe: the calls of a name whose value may be a class (`ModuleCtx::class_calls`), per module: in a
/// unit that hands no class on, those a class of the module reaches; else also those of a value the
/// walk does not know.
fn class_calls(
    ctx: &lower::ModuleCtx,
    sources: &[(&str, &str)],
    programs: &[oxc_ast::ast::Program<'_>],
    flows: &BTreeMap<&str, lower::reflect_flow::Flow>,
) -> HashMap<String, HashSet<u32>> {
    let handed = sources.iter().zip(programs).any(|((path, _), program)| {
        let flow = &flows[path];
        flow.hands_class
            || !flow.handed.is_empty() && {
                let (modules, packages) = (&ctx.modules, &ctx.packages);
                let keys = lower::class_keys(program, path, modules, packages, &ctx.adapters);
                flow.handed.iter().any(|name| keys.contains_key(name))
            }
    });
    let mut out = HashMap::new();
    for (path, flow) in flows {
        let calls = flow.class_calls.iter();
        let calls: HashSet<u32> = calls
            .filter(|(_, class)| *class || handed)
            .map(|(at, _)| *at)
            .collect();
        if !calls.is_empty() {
            out.insert(path.to_string(), calls);
        }
    }
    out
}

/// J105-CPU: where `compile_modules` spends its time, printed to stderr when
/// `CRABPOT_PROFILE_COMPILE` is set (never on by default; the output does not change).
#[derive(Default)]
struct CompileProfile {
    on: bool,
    start: Option<std::time::Instant>,
    prepass: (usize, std::time::Duration),
    lowerings: (usize, std::time::Duration),
    passes: usize,
    replans: usize,
    emit: std::time::Duration,
}

impl CompileProfile {
    fn new() -> Self {
        let on = std::env::var_os("CRABPOT_PROFILE_COMPILE").is_some();
        CompileProfile {
            on,
            start: on.then(std::time::Instant::now),
            ..Default::default()
        }
    }

    fn now(&self) -> Option<std::time::Instant> {
        self.on.then(std::time::Instant::now)
    }

    fn report(&self) {
        if let Some(start) = self.start {
            eprintln!(
                "crabpot: profile: total {:?}; reflect pre-pass {} lowering(s) {:?}; {} pass(es), {} replan(s), {} lowering(s) {:?}; emit {:?}",
                start.elapsed(),
                self.prepass.0,
                self.prepass.1,
                self.passes,
                self.replans,
                self.lowerings.0,
                self.lowerings.1,
                self.emit
            );
        }
    }
}

/// The Python module a TypeScript path compiles to: its file stem.
pub fn py_module_name(display_path: &str) -> String {
    let file = display_path.rsplit('/').next().unwrap_or(display_path);
    file.split('.').next().unwrap_or(file).to_string()
}

fn is_identifier(name: &str) -> bool {
    let mut chars = name.chars();
    chars
        .next()
        .is_some_and(|c| c.is_ascii_alphabetic() || c == '_')
        && chars.all(|c| c.is_ascii_alphanumeric() || c == '_')
        && !pyfmt::is_py_keyword(name)
}

/// Every module-level name the runtime (the core and its submodules) defines, sorted.
pub fn runtime_names() -> Vec<&'static str> {
    let mut names = Vec::new();
    // J105-HP3: the submodules' names too; a module imports them from the core as well.
    let texts = std::iter::once(RUNTIME).chain(RUNTIME_SUBMODULES.iter().map(|(_, text)| *text));
    for line in texts.flat_map(str::lines) {
        let name = if let Some(rest) = line
            .strip_prefix("def ")
            .or_else(|| line.strip_prefix("async def "))
        {
            rest.split('(').next()
        } else if let Some(rest) = line.strip_prefix("class ") {
            rest.split([':', '(']).next()
        } else if let Some(rest) = line.strip_prefix("import ") {
            rest.split(" as ").nth(1)
        } else if line.starts_with("_JS") {
            // J90-P7: `_JS_UNITS: dict = {}` binds `_JS_UNITS`.
            line.split(" = ").next().and_then(|n| n.split(':').next())
        } else if line.starts_with("_js_b_") {
            // J105-FX2: a builtin's alias (`_js_b_format = format`), which the emitted code reads too.
            line.split(" = ").next()
        } else if let Some(rest) = line.strip_prefix("from typing import ") {
            rest.split(" as ")
                .nth(1)
                .and_then(|n| n.split_whitespace().next())
        } else {
            None
        };
        if let Some(name) = name {
            names.push(name.trim());
        }
    }
    // J90-P7: the decorator only mypyc reads, bound in an `if TYPE_CHECKING:` block.
    if RUNTIME.contains("\n    _mypyc_attr = _js_no_mypyc_attr") {
        names.push("_mypyc_attr");
    }
    // isort's order, as ruff applies it: constants first, then the rest case-insensitively.
    names.sort_by_key(|n| (n.to_uppercase() != *n, n.to_lowercase(), n.to_string()));
    names.dedup();
    names
}

/// J105-CPU: [`runtime_names`], computed once per process (it reads the whole runtime's text).
fn runtime_names_cached() -> &'static [&'static str] {
    static NAMES: std::sync::OnceLock<Vec<&'static str>> = std::sync::OnceLock::new();
    NAMES.get_or_init(runtime_names)
}

/// J105-LMF7: `name` is one of [`runtime_names`].
pub(crate) fn is_runtime_name(name: &str) -> bool {
    static NAMES: std::sync::OnceLock<HashSet<&'static str>> = std::sync::OnceLock::new();
    NAMES
        .get_or_init(|| runtime_names_cached().iter().copied().collect())
        .contains(name)
}

/// J105-CPU: every whole identifier of `code`: its maximal runs of the characters [`uses`] counts
/// as an identifier's. For a `name` made only of those characters, `uses(code, name)` is
/// `identifiers(code).contains(name)`.
fn identifiers(code: &str) -> HashSet<&str> {
    code.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
        .filter(|w| !w.is_empty())
        .collect()
}

/// [`uses`] through the identifiers of `code` already gathered ([`identifiers`]); a `name` with
/// any other character (none of the runtime's) is looked for in `code` itself.
fn uses_ident(idents: &HashSet<&str>, code: &str, name: &str) -> bool {
    if !name.is_empty() && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
        idents.contains(name)
    } else {
        uses(code, name)
    }
}

/// `name` appears in `code` as a whole identifier.
fn uses(code: &str, name: &str) -> bool {
    let ident = |c: char| c.is_ascii_alphanumeric() || c == '_';
    code.match_indices(name).any(|(at, _)| {
        let before = code[..at].chars().next_back();
        let after = code[at + name.len()..].chars().next();
        !before.is_some_and(ident) && !after.is_some_and(ident)
    })
}

/// J103-CX (review F2): each function row of the host whose module is a TypeScript file that can be
/// read (its `module` path, relative to the working directory as the inputs are) says
/// `promise = true` exactly when that module's export of the row's name is `async` or declares a
/// `Promise` return (`lower::export_answers_promise`). A row that left it out would let compiled
/// code call the adapter unawaited: Node would hold a Promise where Python holds the value. A
/// module that cannot be read (a Node builtin, a path relative to elsewhere) is not checked.
fn check_promise_rows(host: &Host, errors: &mut Vec<String>) {
    let mut modules: Vec<&str> = Vec::new();
    for row in &host.adapters.rows {
        if let Some(m) = row.module.as_deref()
            && row.kind == adapters::AdapterKind::Function
            && m.ends_with(".ts")
            && !modules.contains(&m)
        {
            modules.push(m);
        }
    }
    for module in modules {
        let Ok(source) = std::fs::read_to_string(module) else {
            continue;
        };
        let allocator = Allocator::default();
        let parsed = Parser::new(&allocator, &source, SourceType::ts()).parse();
        if parsed.fatal_error {
            continue;
        }
        let aliases = types::TypeDecls::read(&parsed.program).promise_fns;
        let rows = host.adapters.rows.iter().filter(|r| {
            r.module.as_deref() == Some(module) && r.kind == adapters::AdapterKind::Function
        });
        for row in rows {
            let answer =
                lower::export_answers_promise(&parsed.program, &row.name, &|n| aliases.contains(n));
            let Some((promise, span)) = answer else {
                continue;
            };
            let construct = match (promise, row.promise) {
                (true, false) => {
                    "adapter row without promise = true, for a function answering a Promise"
                }
                (false, true) => {
                    "promise = true on an adapter row, for a function answering no Promise"
                }
                _ => continue,
            };
            let (line, col) = line_col(&source, span.start);
            let shown = snippet(&source, span);
            errors.push(format!(
                "{module}:{line}:{col}: unsupported {construct}: {shown}"
            ));
        }
    }
}

/// J103-UM1 (owner ruling 2026-12-12, mixed mode 1 and 2): each `[[async_kept]]` /
/// `[[async_boundary]]` row whose module is compiled in this call (its display path ends with the
/// row's `module`) names a top-level function of it that is `async` in TypeScript. J103-UM5 (owner
/// ruling 2026-12-13): a kept one may be exported, and then its row says what the Python public
/// name is (`public`): the kept body is private either way, so no Python public name becomes
/// async. Answers, per module, the kept and the boundary function names. A row whose module is
/// not in the call is not checked here (a host compiles its modules in several calls, as for
/// `[[rebound]]`): there the function reaches compiled code as an adapter row, which `host.rs`
/// holds to the same row.
type AsyncRows = HashMap<String, ModuleRows>;

/// J103-UM1: one module's kept and boundary functions; J103-UM5: its exported kept functions,
/// each with whether a sync wrapper keeps its Python public name (`public = "boundary"`).
#[derive(Default)]
struct ModuleRows {
    kept: HashSet<String>,
    boundary: HashSet<String>,
    public: HashMap<String, bool>,
}

/// J103-UM4: the method rows of `[[async_kept]]` / `[[async_boundary]]`, each as (class key
/// `<module>#<Class>`, method): kept (a compiled class's or an adapter class's), boundary, and
/// the kept ones declared `private`. J103-UM5: the kept public methods of exported classes, each
/// with whether a sync wrapper keeps its Python public name.
#[derive(Default)]
struct MethodRows {
    kept: HashSet<(String, String)>,
    boundary: HashSet<(String, String)>,
    private: HashSet<(String, String)>,
    public: HashMap<(String, String), bool>,
}

/// J103-UM5: the refusals of a `public` field that is missing or has nothing to decide.
const KEPT_EXPORT_NO_PUBLIC: &str = "async_kept row for an exported function with no public field (no Python public name becomes async: public = \"boundary\" keeps the name as a sync def over the private kept body, public = \"none\" emits no public name)";
const KEPT_METHOD_NO_PUBLIC: &str = "async_kept row for a public method of an exported class with no public field (no Python public name becomes async: public = \"boundary\" keeps the name as a sync def over the private kept body, public = \"none\" emits no public name)";
const KEPT_PRIVATE_PUBLIC: &str = "async_kept row with a public field for a function that is not exported (it has no Python public name)";
const KEPT_PRIVATE_METHOD_PUBLIC: &str = "async_kept row with a public field for a method that is private or whose class is not exported (it has no Python public name)";
const KEPT_LISTED_EXPORT: &str = "async_kept row for a function or a class exported through an export list (export it where it is declared)";

fn check_async_rows(
    sources: &[(&str, &str)],
    programs: &[oxc_ast::ast::Program<'_>],
    host: &Host,
    methods: &mut MethodRows,
    errors: &mut Vec<String>,
) -> AsyncRows {
    use host::Public;
    let mut out: AsyncRows = HashMap::new();
    // J103-UM4: an adapter class's kept method (checked by `host.rs`), keyed by the adapter
    // row's own module. J103-UM5: with `public`, a compiled class seen from another call.
    for row in &host.async_kept {
        if let Some(a) = host.adapter_method(&row.module, &row.name)
            && let Some((class, method)) = row.name.split_once('.')
        {
            let key = (
                format!("{}#{class}", a.module.as_deref().unwrap_or("")),
                method.to_string(),
            );
            if let Some(public) = row.public {
                methods
                    .public
                    .insert(key.clone(), public == Public::Boundary);
            }
            methods.kept.insert(key);
        }
    }
    let rows = host
        .async_kept
        .iter()
        .map(|r| (true, r))
        .chain(host.async_boundary.iter().map(|r| (false, r)));
    for (kept, row) in rows {
        let table = if kept { "async_kept" } else { "async_boundary" };
        // The row names an adapter too: a module of the call that does not declare the name is
        // not the row's (the adapter's module is the one compiled elsewhere).
        let adapter = host.adapters.ending(&row.module, &row.name).is_some()
            || host.adapter_method(&row.module, &row.name).is_some();
        for ((display_path, source), program) in sources.iter().zip(programs) {
            if !host::path_ends(display_path, row.module.as_str()) {
                continue;
            }
            // J103-UM4: a row naming `Class.method`: an instance method of a top-level class.
            if let Some((class, method)) = row.name.split_once('.') {
                let found = lower::top_methods(program);
                let Some(m) = found.get(&row.name) else {
                    if !adapter {
                        errors.push(format!(
                            "{display_path}:1:1: unsupported {table} row naming no method of a top-level class of the module: {}",
                            row.name
                        ));
                    }
                    continue;
                };
                let public_method = m.class_exported && !m.private;
                let construct = if !m.instance {
                    format!(
                        "{table} row for a static method, an accessor or a constructor (rows name instance methods)"
                    )
                } else if !m.is_async {
                    format!("{table} row for a method that is not async in TypeScript")
                } else if kept && lower::is_builtin_method(method) {
                    "async_kept row for a method whose name a builtin method shares (a call on a receiver the compiler cannot type may be either: rename it)".to_string()
                } else if kept && public_method && m.class_listed {
                    KEPT_LISTED_EXPORT.to_string()
                } else if kept && public_method && row.public.is_none() {
                    KEPT_METHOD_NO_PUBLIC.to_string()
                } else if kept && !public_method && row.public.is_some() {
                    KEPT_PRIVATE_METHOD_PUBLIC.to_string()
                } else {
                    let key = (format!("{display_path}#{class}"), method.to_string());
                    if kept {
                        if m.private {
                            methods.private.insert(key.clone());
                        }
                        if let Some(public) = row.public {
                            methods
                                .public
                                .insert(key.clone(), public == Public::Boundary);
                        }
                        methods.kept.insert(key);
                    } else {
                        methods.boundary.insert(key);
                    }
                    continue;
                };
                let (line, col) = line_col(source, m.span.start);
                errors.push(format!(
                    "{display_path}:{line}:{col}: unsupported {construct}: {}",
                    snippet(source, m.span)
                ));
                continue;
            }
            let functions = lower::top_functions(program);
            let Some(f) = functions.get(&row.name) else {
                if !adapter {
                    errors.push(format!(
                        "{display_path}:1:1: unsupported {table} row naming no top-level function of the module: {}",
                        row.name
                    ));
                }
                continue;
            };
            let construct = if !f.is_async {
                format!("{table} row for a function that is not async in TypeScript")
            } else if kept && f.listed {
                KEPT_LISTED_EXPORT.to_string()
            } else if kept && f.exported && row.public.is_none() {
                KEPT_EXPORT_NO_PUBLIC.to_string()
            } else if kept && !f.exported && row.public.is_some() {
                KEPT_PRIVATE_PUBLIC.to_string()
            } else {
                let entry = out.entry(display_path.to_string()).or_default();
                if kept {
                    entry.kept.insert(row.name.clone());
                    if let Some(public) = row.public {
                        entry
                            .public
                            .insert(row.name.clone(), public == Public::Boundary);
                    }
                } else {
                    entry.boundary.insert(row.name.clone());
                }
                continue;
            };
            let (line, col) = line_col(source, f.span.start);
            errors.push(format!(
                "{display_path}:{line}:{col}: unsupported {construct}: {}",
                snippet(source, f.span)
            ));
        }
    }
    out
}

/// 1-based line and column (in characters) of a byte offset.
pub fn line_col(source: &str, offset: u32) -> (usize, usize) {
    let offset = (offset as usize).min(source.len());
    let before = &source[..offset];
    let line = before.matches('\n').count() + 1;
    let start = before.rfind('\n').map_or(0, |i| i + 1);
    (line, source[start..offset].chars().count() + 1)
}

/// The offending source, first line only, at most 80 characters.
fn snippet(source: &str, span: Span) -> String {
    let text = &source[span.start as usize..span.end as usize];
    let first = text.lines().next().unwrap_or("").trim_end();
    let mut out: String = first.chars().take(80).collect();
    if first.chars().count() > 80 || text.contains('\n') {
        out.push_str(" ...");
    }
    out
}

/// J103-U5: every class of the call's compiled modules and of the modules its class adapter rows
/// name (read from disk, as `check_promise_rows` reads them), by key (`<module>#<Class>`); each
/// compiled module's class keys and its functions' declared return types; and the (class name,
/// method) pairs some class extending that name, directly or not, declares async.
fn class_registry(
    ctx: &mut lower::ModuleCtx,
    sources: &[(&str, &str)],
    programs: &[oxc_ast::ast::Program<'_>],
    adapters: &adapters::AdapterTable,
) {
    use std::collections::BTreeMap;
    let mut infos: BTreeMap<String, types::ClassInfo> = BTreeMap::new();
    let mut keyed: Vec<(String, BTreeMap<String, String>)> = Vec::new();
    for ((display_path, _), program) in sources.iter().zip(programs) {
        let decls = types::TypeDecls::read(program);
        let keys = lower::class_keys(program, display_path, &ctx.modules, &ctx.packages, adapters);
        for (name, mut info) in types::class_infos(program, &decls) {
            for (field, t) in std::mem::take(&mut info.ref_fields) {
                if keys.contains_key(&t) {
                    info.fields.insert(field);
                }
            }
            infos.insert(format!("{display_path}#{name}"), info);
        }
        keyed.push((display_path.to_string(), keys));
    }
    let mut modules: Vec<&str> = Vec::new();
    for row in &adapters.rows {
        if let Some(m) = row.module.as_deref()
            && matches!(
                row.kind,
                adapters::AdapterKind::Class(_) | adapters::AdapterKind::ImportedClass(_)
            )
            && m.ends_with(".ts")
            && !ctx.modules.contains_key(m)
            && !modules.contains(&m)
        {
            modules.push(m);
        }
    }
    for module in modules {
        let Ok(source) = std::fs::read_to_string(module) else {
            continue;
        };
        let allocator = Allocator::default();
        let parsed = Parser::new(&allocator, &source, SourceType::ts()).parse();
        if parsed.fatal_error {
            continue;
        }
        let decls = types::TypeDecls::read(&parsed.program);
        let found = types::class_infos(&parsed.program, &decls);
        let own: HashSet<String> = found.keys().cloned().collect();
        for (name, mut info) in found {
            for (field, t) in std::mem::take(&mut info.ref_fields) {
                if own.contains(&t) {
                    info.fields.insert(field);
                }
            }
            infos.insert(format!("{module}#{name}"), info);
        }
    }
    // A class whose base is not a plain name may extend any class: `*` stands for all.
    let mut overrides: HashSet<(String, String)> = HashSet::new();
    for info in infos.values() {
        for method in &info.async_methods {
            let mut stack: Vec<String> = info.base.iter().cloned().collect();
            let mut seen: HashSet<String> = HashSet::new();
            while let Some(base) = stack.pop() {
                let base = if base.is_empty() {
                    "*".to_string()
                } else {
                    base
                };
                if !seen.insert(base.clone()) {
                    continue;
                }
                overrides.insert((base.clone(), method.clone()));
                for (key, other) in &infos {
                    if key.rsplit('#').next() == Some(base.as_str())
                        && let Some(b) = &other.base
                    {
                        stack.push(b.clone());
                    }
                }
            }
        }
    }
    for (((display_path, keys), (_, _)), program) in keyed.into_iter().zip(sources).zip(programs) {
        let decls = types::TypeDecls::read(program);
        let decls_of = lower::fn_decls(program, &decls, &keys, &infos);
        if let Some(m) = ctx.modules.get_mut(&display_path) {
            m.class_keys = keys;
            m.fn_decls = decls_of;
        }
    }
    // J103-UX2 (e5): each function adapter row's return type, from its TypeScript module when the
    // module is not compiled in this call and its file can be read (as `check_promise_rows`
    // reads it). A read of that answer lowers to `_js_get`, which refuses at run time a method of
    // whatever the hand-written Python answered (J103-U5 row 3's net).
    let mut fn_modules: Vec<&str> = Vec::new();
    for row in &adapters.rows {
        if let Some(m) = row.module.as_deref()
            && row.kind == adapters::AdapterKind::Function
            && m.ends_with(".ts")
            && !ctx.modules.contains_key(m)
            && !fn_modules.contains(&m)
        {
            fn_modules.push(m);
        }
    }
    for module in fn_modules {
        let Ok(source) = std::fs::read_to_string(module) else {
            continue;
        };
        let allocator = Allocator::default();
        let parsed = Parser::new(&allocator, &source, SourceType::ts()).parse();
        if parsed.fatal_error {
            continue;
        }
        let decls = types::TypeDecls::read(&parsed.program);
        let keys = lower::class_keys(
            &parsed.program,
            module,
            &ctx.modules,
            &ctx.packages,
            adapters,
        );
        let found = lower::fn_decls(&parsed.program, &decls, &keys, &infos);
        for row in &adapters.rows {
            if row.module.as_deref() == Some(module)
                && row.kind == adapters::AdapterKind::Function
                && !row.promise
                && let Some(d) = found.get(&row.name)
            {
                ctx.adapter_fn_decls
                    .insert((module.to_string(), row.name.clone()), d.clone());
            }
        }
    }
    ctx.class_infos = infos;
    ctx.note_apart_statics();
    ctx.async_overrides = overrides;
}

#[cfg(test)]
mod cpu_tests {
    use super::*;

    /// J105-CPU: the lookup `emit` makes through a body's identifiers answers as `uses` does, for
    /// every runtime name, on bodies with names at the edges, inside longer names, beside
    /// non-ASCII characters and in strings.
    #[test]
    fn uses_ident_answers_as_uses() {
        let bodies = [
            "_js_get(x, 'a')\n_js_getx = 1\nx_js_get = 2",
            "é_js_str(1)ü _js_add_js_add(_JS_UNDEFINED)",
            "\"_js_list_join\" + _js_list_join_\n_JsAny: int",
            "",
            "_js_str",
        ];
        for body in bodies {
            let idents = identifiers(body);
            for name in runtime_names_cached() {
                assert_eq!(
                    uses_ident(&idents, body, name),
                    uses(body, name),
                    "{name} in {body:?}"
                );
            }
            for name in ["", "a.b", "_js_get(", "x"] {
                assert_eq!(uses_ident(&idents, body, name), uses(body, name));
            }
        }
    }
}
