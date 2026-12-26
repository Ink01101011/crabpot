//! What the project being compiled supplies (#337): everything the compiler would otherwise have
//! to know about one particular host. The compiler holds no host's names: no module path, no
//! adapter row, no output location. A host hands them over in one TOML file (`--config`):
//!
//! ```toml
//! generator = "crabpot"                 # the name the generated headers print
//! shipped_note = "# Shipped form ..." # the line `shipped` writes after a support module's header
//! adapter_source = "adapters.py"      # the hand-written adapter module, relative to this file
//!
//! [[rebound]]                          # a module-level name hand-written Python rebinds
//! module = "src/app.ts"
//! name = "Store"
//! why = "app.py rebinds `_g.Store`."
//!
//! [[adapter]]                          # one name the adapter module provides
//! module = "node:fs"                   # omitted for a global
//! name = "existsSync"
//! py_name = "exists_sync"
//! kind = "function"                    # function | class | error-class | constant | imported-class
//! # methods = ["decode"]               # class and imported-class only
//! # plain = [                          # imported-class only: members read and called as Python
//! #   { name = "tag", none = "never", is = "str" },
//! #   { name = "get", args = ["any"], py = "{o}.get({0})", none = "undefined", is = "str" },
//! #   { name = "iter", args = ["str"], required = 0, none = "never", is = "walk", of = "Node" },
//! # ]                                    # (`FilePlain`; docs/compiler/subset.md, *Plain host members*)
//! # contract = "compare-codepoints"    # optional, see `adapters::Contract` ("str", "bool" too)
//! # promise = true                     # function only: TS's answer is a Promise (`Adapter::promise`;
//! #                                    held to the module's export when it can be read, J103-CX)
//! # raises = ["KeyError", "zipfile.BadZipFile"]   # function, class, imported-class: the Python
//! #                                    exceptions it lets out that a compiled `catch` takes
//! #                                    (`declared_exception`, J105-PT97)
//! why = "Node builtin: ... measured on ..."
//!
//! [[python_args]]                      # J103-U4: an Error class constructed as CPython constructs
//! module = "src/errors.ts"             # an exception (`args`, `str()`, `repr()`, pickling), with
//! name = "AppError"                    # JS's `message` / `name` for compiled code
//! doc = "Base for all app errors."     # optional: the class's Python docstring
//! why = "Python is the reference: ..."
//!
//! [[async_kept]]                       # J103-UM1: a top-level `async function`, a method
//! module = "src/app.ts"                # (`Class.method`), or a `promise = true` adapter function
//! name = "sample"                      # whose Python is `async def`: kept async (`async def`,
//! # public = "boundary"                # `await` kept). J103-UM5: an EXPORTED function, or a public
//! #                                    # method of an exported class, says what its Python public
//! #                                    # name is: "boundary" (a sync `def` crossing into the private
//! #                                    # kept body `_js_kept_<name>`) or "none" (no public name)
//! why = "its TS runs work at once: ..."
//!
//! [[async_boundary]]                   # J103-UM1: a top-level `async function`, erased, whose
//! module = "src/app.ts"                # `await` of a kept function is `_js_run_sync(...)`
//! name = "render"
//! why = "the sync API's entry into the kept path"
//!
//! [[async_callback]]                   # J103-UM3: a registration adapter (a `function` row, not
//! module = "src/io.ts"                 # `promise = true`) whose parameter `param` (0-based) takes
//! name = "onRequest"                   # a host callback: an async arrow or a kept function the
//! param = 2                            # host awaits on its own loop (`async def` in Python)
//! why = "the host awaits the handler on its own loop while it serves other requests"
//!
//! [[meaning]]                          # J105-DX4: a row of the dictionary's host layer
//! id = "math.max"                      # (docs/compiler/dictionary.md sections 2 and 4): the same
//! js = "Math.max"                      # schema as a core row, `proof` relative to this file, and
//! # ...                                # `override = true` to replace or narrow a core row; it
//! override = true                      # loads only with the stamp `crabpot dict verify --config`
//!                                      # writes (`<proof>.verified`, section 6)
//! ```
//!
//! An `[[adapter]]` row may carry `proof = "file.jsonl"` and `node = "26.13.0"` (a function of a
//! global or of a `node:` module): `dict verify --config` runs it, and the row then loads only with
//! its stamp. A global adapter that a core row also means needs `override = true` and a proof.
//!
//! Without a file the host is empty: no adapter, so every import of a module that is not compiled
//! in the same call is refused.

use std::collections::HashSet;
use std::path::Path;

use serde::Deserialize;

use crate::adapters::{Adapter, AdapterKind, AdapterTable, Contract, Plain, PlainIs, PlainNone};
use crate::outside;

/// The generator name the headers print when the host names none.
pub const DEFAULT_GENERATOR: &str = "crabpot";

/// The line `shipped` writes when the host names none.
pub const DEFAULT_SHIPPED_NOTE: &str =
    "# Shipped form: its comments and docstrings are in the crabpot sources.";

/// J90-P7: a module-level name of a generated module that hand-written Python rebinds
/// (`_g.Store = _Core`) or a test patches. Interpreted, every global is read at call time;
/// mypyc binds a module's own functions and the functions and classes it imports to their
/// definitions, so a rebinding would not reach compiled code. Each row is read at call time there
/// too: a function the module defines is decorated (`@_js_late`, the identity: mypyc calls a
/// decorated function through the module's globals), an imported one becomes an `Any` variable.
/// Constants need no row: mypyc reads a module-level variable that is not `Final` from the globals.
#[derive(Clone, Debug, PartialEq)]
pub struct Rebound {
    /// The end of the module's display path (`memory/app.ts`).
    pub module: String,
    pub name: String,
    pub why: String,
}

/// J103-U4: a compiled class that `extends Error` itself and that Python callers construct as
/// CPython constructs an exception: its `__init__` takes any arguments and keeps them as `args`
/// (`str()`, `repr()` and pickling are `Exception`'s), while compiled code reads JS's face
/// (`message`, the first argument as `String()`; `name`). Its compiled subclasses inherit it.
#[derive(Clone, Debug, PartialEq)]
pub struct PythonArgs {
    /// The end of the module's display path (`src/errors.ts`).
    pub module: String,
    pub name: String,
    /// The class's Python docstring.
    pub doc: Option<String>,
    pub why: String,
}

/// J103-UM1 (owner ruling 2026-12-12, mixed mode 1): an `[[async_kept]]` or `[[async_boundary]]`
/// row. A kept function is `async def` in Python and its `await` of a kept function stays `await`;
/// a boundary function stays erased (a `def`) and reaches a kept function only through
/// `_js_run_sync` (SUBSET.md, *Async functions*). The compiler checks each row against the
/// TypeScript (`lib.rs`, `check_async_rows`; `lower.rs`, the colouring checks).
#[derive(Clone, Debug, PartialEq)]
pub struct AsyncRow {
    /// The end of the module's display path (`src/app.ts`); an adapter row whose `module` ends so
    /// is the same function seen from a compile call that does not hold the module (J103-UM5).
    pub module: String,
    pub name: String,
    /// J103-UM5 (owner ruling 2026-12-13): an `[[async_kept]]` row's `public` field.
    pub public: Option<Public>,
    pub why: String,
}

/// J103-UM5 (owner ruling 2026-12-13): what the Python PUBLIC name of a kept export is. The kept
/// body itself is private (`_js_kept_<name>`): no Python public name is async.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Public {
    /// `public = "boundary"`: the public name is a sync `def` that crosses into the private kept
    /// body through `_js_run_sync`, generated beside it.
    Boundary,
    /// `public = "none"`: no public name is emitted.
    None,
}

/// J103-UM3: an `[[async_callback]]` row: parameter `param` of the registration adapter `name` of
/// `module` takes a host callback (SUBSET.md, *Host callbacks*): an async arrow, an async arrow a
/// `const` holds, or a kept function, which the host awaits on its own loop. In Python it is an
/// `async def` whose `await`s are real ones on the caller's loop (no `_js_run_sync`, no worker
/// thread); it is no module export, so no Python public name becomes async.
#[derive(Clone, Debug, PartialEq)]
pub struct CallbackRow {
    /// The adapter row's `module`.
    pub module: String,
    pub name: String,
    pub param: usize,
    pub why: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Host {
    pub generator: String,
    pub shipped_note: String,
    /// The adapter module's text; `__RUNTIME__` stands for the runtime module.
    pub adapter_source: Option<String>,
    pub adapters: AdapterTable,
    pub rebound: Vec<Rebound>,
    pub python_args: Vec<PythonArgs>,
    /// J103-UM1: the functions kept async (`[[async_kept]]`).
    pub async_kept: Vec<AsyncRow>,
    /// J103-UM1: the erased functions that cross into a kept one (`[[async_boundary]]`).
    pub async_boundary: Vec<AsyncRow>,
    /// J103-UM3: the registration adapters' callback parameters (`[[async_callback]]`).
    pub async_callback: Vec<CallbackRow>,
    /// J105-DX4: the host layer of the meaning dictionary (`[[meaning]]` rows,
    /// docs/compiler/dictionary.md section 4), `None` when the file has none.
    pub dictionary: Option<crate::dictionary::HostLayer>,
    /// J105-DX4: the `[[adapter]]` rows that carry a `proof`.
    pub adapter_proofs: Vec<AdapterProof>,
    /// J105-AS1 (async-model.md 1.2): the compile has a host file (`--config`): host-row mode,
    /// whose async emission is J103's. Without one (package mode) the promise model applies.
    pub host_file: bool,
}

impl Default for Host {
    fn default() -> Self {
        Host {
            generator: DEFAULT_GENERATOR.to_string(),
            shipped_note: DEFAULT_SHIPPED_NOTE.to_string(),
            adapter_source: None,
            adapters: AdapterTable::default(),
            rebound: Vec::new(),
            python_args: Vec::new(),
            async_kept: Vec::new(),
            async_boundary: Vec::new(),
            async_callback: Vec::new(),
            dictionary: None,
            adapter_proofs: Vec::new(),
            host_file: false,
        }
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct FileHost {
    generator: Option<String>,
    shipped_note: Option<String>,
    adapter_source: Option<String>,
    #[serde(default)]
    rebound: Vec<FileRebound>,
    #[serde(default)]
    adapter: Vec<FileAdapter>,
    #[serde(default)]
    python_args: Vec<FilePythonArgs>,
    #[serde(default)]
    async_kept: Vec<FileAsyncRow>,
    #[serde(default)]
    async_boundary: Vec<FileAsyncRow>,
    #[serde(default)]
    async_callback: Vec<FileCallbackRow>,
    /// J105-DX4: host `[[meaning]]` rows, read by `dictionary::host_layer` (spec 2.1).
    #[serde(default)]
    meaning: Vec<toml::Value>,
    /// J105-DX4 (K2a patch `host.rs` hunk 2): `[[facade]]` rows (spec 4.4).
    #[serde(default)]
    facade: Vec<FileFacade>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct FileFacade {
    module: String,
    of: String,
    why: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct FileCallbackRow {
    module: String,
    name: String,
    param: usize,
    why: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct FileAsyncRow {
    module: String,
    name: String,
    public: Option<String>,
    why: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct FilePythonArgs {
    module: String,
    name: String,
    doc: Option<String>,
    why: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct FileRebound {
    module: String,
    name: String,
    why: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct FileAdapter {
    module: Option<String>,
    name: String,
    py_name: String,
    kind: String,
    methods: Option<Vec<String>>,
    plain: Option<Vec<FilePlain>>,
    contract: Option<String>,
    promise: Option<bool>,
    raises: Option<Vec<String>>,
    why: String,
    /// J105-DX4 (spec 4.1): the adapter's proof cases, relative to the host file, and the Node
    /// version they ran on; `override` for a global adapter a core row also means.
    proof: Option<String>,
    node: Option<String>,
    #[serde(rename = "override")]
    override_: Option<bool>,
}

/// J105-PT94: one entry of an `imported-class` row's `plain`.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct FilePlain {
    name: String,
    /// A method: per argument, `"str"` (an exact `str`, tested where the compiler does not know it) or `"any"`.
    args: Option<Vec<String>>,
    /// The fewest arguments (default: all).
    required: Option<usize>,
    /// Python, `{o}` the object and `{0}` ... the arguments; default `{o}.name` / `{o}.name({0}, ...)`.
    py: Option<String>,
    /// What `None` reads as: `"never"`, `"null"`, `"undefined"` or `"''"`. No default: the row must say.
    none: Option<String>,
    /// `"str"`, `"bool"`, `"list"`, `"walk"` or the name of an `imported-class` row of the same module.
    is: Option<String>,
    /// What a `list` or a `walk` holds: such a name.
    of: Option<String>,
}

/// J105-PT94: a template's text is Python with `{o}`, `{0}`, `{1}` ... once each, in this order (JS's order).
fn plain_template(py: &str, args: usize) -> Result<(), String> {
    if py.contains(|c: char| c.is_control() || matches!(c, '#' | '\\' | '"' | '\'')) {
        return Err("py is one Python expression without quotes, comments and backslashes".into());
    }
    let mut holes = Vec::new();
    let mut rest = py;
    while let Some((_, hole)) = rest.split_once('{') {
        let (name, after) = hole.split_once('}').ok_or("py has an unmatched brace")?;
        holes.push(name.to_string());
        rest = after;
    }
    let want = std::iter::once("o".to_string()).chain((0..args).map(|n| n.to_string()));
    if holes.iter().cloned().eq(want) {
        Ok(())
    } else {
        Err(
            "py must name {o}, then {0}, {1} ... for each of args, once each and in this order"
                .into(),
        )
    }
}

/// J105-PT94: read a row's `plain` entries. `class` finds the `imported-class` row of a name.
fn plain_rows(
    entries: Vec<FilePlain>,
    methods: &[String],
    class: &dyn Fn(&str) -> Option<u32>,
) -> Result<Vec<Plain>, String> {
    let mut out: Vec<Plain> = Vec::new();
    for p in entries {
        let fail = |why: String| Err(format!("plain {}: {why}", p.name));
        if !outside::is_name(&p.name) {
            return fail("not a Python name".into());
        }
        if out.iter().any(|o| o.name == p.name) {
            return fail("declared twice".into());
        }
        if p.args.is_some() != methods.contains(&p.name) {
            return fail("args is for a name methods lists, and each of those needs it".into());
        }
        let args = match &p.args {
            None => None,
            Some(kinds) => {
                let mut out = Vec::new();
                for k in kinds {
                    match k.as_str() {
                        "str" => out.push(true),
                        "any" => out.push(false),
                        other => return fail(format!("unknown argument {other}")),
                    }
                }
                Some(out)
            }
        };
        let count = args.as_ref().map_or(0, Vec::len);
        let required = p.required.unwrap_or(count);
        if required > count {
            return fail("required is more than args".into());
        }
        if required < count && p.py.is_some() {
            return fail("a py template takes every argument (no required)".into());
        }
        let py = match p.py {
            Some(py) => {
                if let Err(why) = plain_template(&py, count) {
                    return fail(why);
                }
                py
            }
            // The call's own arguments are written after it (`Lowerer::plain_code`).
            None => format!("{{o}}.{}", p.name),
        };
        let named = |name: &str| {
            class(name).ok_or_else(|| {
                format!(
                    "plain {}: {name} is no imported-class row of its module",
                    p.name
                )
            })
        };
        let of = p.of.as_deref().map(named).transpose()?;
        let is = match p.is.as_deref() {
            Some("list") => PlainIs::List(of),
            Some("walk") if p.args.is_some() => PlainIs::Walk(of),
            Some("walk") => return fail("a walk is a method's".into()),
            _ if of.is_some() => return fail("of is for a list or a walk".into()),
            None => PlainIs::Any,
            Some("str") => PlainIs::Str,
            Some("bool") => PlainIs::Bool,
            Some(name) => PlainIs::Class(named(name)?),
        };
        let none = match p.none.as_deref() {
            Some("never") => PlainNone::Never,
            Some("null") => PlainNone::Null,
            Some("undefined") => PlainNone::Undefined,
            Some("''") if is == PlainIs::Str => PlainNone::EmptyString,
            Some("''") => return fail("none = \"''\" needs is = \"str\"".into()),
            _ => {
                return fail(
                    "none must say what Python's None reads as: never, null, undefined or ''"
                        .into(),
                );
            }
        };
        if matches!(is, PlainIs::List(_) | PlainIs::Walk(_)) && none != PlainNone::Never {
            return fail("a list or a walk is never None".into());
        }
        out.push(Plain {
            name: p.name,
            args,
            required,
            py,
            none,
            is,
        });
    }
    Ok(out)
}

/// J105-PT97: the builtin exceptions a `raises` may name. The others are a loud failure's own classes: a refusal of
/// the runtime is a `TypeError` (`crabpot: ...`), and it, `AttributeError`, `NameError`, `AssertionError` and
/// `ImportError` are how broken Python fails; `Exception` covers them all; a recursion or memory limit is met at another
/// depth than Node's RangeError; `StopIteration` steers generators; the rest are no `Exception`.
const DECLARABLE: [&str; 33] = [
    "ArithmeticError",
    "BlockingIOError",
    "BrokenPipeError",
    "BufferError",
    "ChildProcessError",
    "ConnectionAbortedError",
    "ConnectionError",
    "ConnectionRefusedError",
    "ConnectionResetError",
    "EOFError",
    "FileExistsError",
    "FileNotFoundError",
    "FloatingPointError",
    "IOError",
    "IndexError",
    "InterruptedError",
    "IsADirectoryError",
    "KeyError",
    "LookupError",
    "NotADirectoryError",
    "NotImplementedError",
    "OSError",
    "OverflowError",
    "PermissionError",
    "ProcessLookupError",
    "RuntimeError",
    "TimeoutError",
    "UnicodeDecodeError",
    "UnicodeEncodeError",
    "UnicodeError",
    "UnicodeTranslateError",
    "ValueError",
    "ZeroDivisionError",
];

/// J105-PT97: an exception of a `raises` list as the runtime compares it: `module.Class`, a builtin's module
/// `builtins`. A library's class is named by the module that defines it (`zipfile.BadZipFile`), as Python's
/// `__module__` and `__qualname__` say; one that names no class matches nothing, so its exception stays loud.
fn declared_exception(name: &str) -> Result<String, String> {
    let bare = name.strip_prefix("builtins.").unwrap_or(name);
    let word = |w: &str| {
        !w.is_empty()
            && !w.starts_with(|c: char| c.is_ascii_digit())
            && w.chars().all(|c| c == '_' || c.is_alphanumeric())
    };
    if !bare.split('.').all(word) {
        return Err(format!("raises: {name:?} is no exception class's name"));
    }
    if bare.contains('.') {
        if bare.ends_with(".CancelledError") {
            return Err(format!("raises: {name}: a compiled catch never takes it"));
        }
        return Ok(bare.to_string());
    }
    if !DECLARABLE.contains(&bare) {
        return Err(format!(
            "raises: {name}: a compiled catch never takes it (it would hide a refusal or a fault), or it is no builtin exception: name a library's class with its module"
        ));
    }
    // `IOError` is Python's other name of the class.
    let class = if bare == "IOError" { "OSError" } else { bare };
    Ok(format!("builtins.{class}"))
}

/// J105-DX4 (spec 4.1 point 1): an `[[adapter]]` row that carries a `proof`. `dict verify --config`
/// runs it and writes its stamp; a compile loads the row only with a matching stamp (spec 6).
#[derive(Clone, Debug, PartialEq)]
pub struct AdapterProof {
    /// `adapter <name> of <module>` / `adapter <name> (a global)`: the row's name in messages and
    /// in its stamp.
    pub label: String,
    pub module: Option<String>,
    pub name: String,
    /// Relative to the host file's directory.
    pub proof: String,
    /// The row's canonical TOML (`dictionary::canonical_toml`), what its stamp hashes.
    pub canonical: String,
}

impl Host {
    /// Read a host file. Relative paths in it are relative to the file's directory.
    pub fn load(path: &Path) -> Result<Host, String> {
        let shown = outside::shown(&path.display().to_string());
        let text =
            std::fs::read_to_string(path).map_err(|e| format!("cannot read {shown}: {e}"))?;
        let base = path.parent().unwrap_or(Path::new("."));
        Host::parse_named(&text, base, &shown, true).map_err(|e| {
            // J105-DX4: a dictionary load error names the file itself (spec 4.3).
            if e.starts_with("crabpot: ") {
                e
            } else {
                format!("{shown}: {e}")
            }
        })
    }

    /// Parse a host file's text; `base` is the directory its relative paths start from.
    pub fn parse(text: &str, base: &Path) -> Result<Host, String> {
        Host::parse_named(text, base, "--config", true)
    }

    /// J105-DX4: parse a host file's text, `file` naming it in dictionary messages. `stamps`: a
    /// verified host row loads only with a matching `<proof>.verified` (spec 6); false only for
    /// `crabpot dict verify --config`, which writes the stamps.
    pub fn parse_named(text: &str, base: &Path, file: &str, stamps: bool) -> Result<Host, String> {
        let file_text = file;
        let file: FileHost = toml::from_str(text).map_err(|e| e.to_string().trim().to_string())?;
        // J105-AS1: a compile with a host file is host-row mode (async-model.md 2.1).
        let mut host = Host {
            host_file: true,
            ..Host::default()
        };
        if !file.meaning.is_empty() {
            host.dictionary = Some(crate::dictionary::host_layer(
                file_text,
                &file.meaning,
                base,
                stamps,
            )?);
        }
        if let Some(generator) = file.generator {
            host.generator = generator;
        }
        if let Some(note) = file.shipped_note {
            if !outside::is_comment_line(&note) {
                return Err("shipped_note must be one comment line (starting with #)".to_string());
            }
            host.shipped_note = note;
        }
        if let Some(source) = &file.adapter_source {
            let at = base.join(source);
            host.adapter_source = Some(
                std::fs::read_to_string(&at)
                    .map_err(|e| format!("cannot read adapter_source {}: {e}", at.display()))?,
            );
        }
        for r in file.rebound {
            if r.why.trim().is_empty() {
                return Err(format!("rebound {} of {}: no why", r.name, r.module));
            }
            host.rebound.push(Rebound {
                module: r.module,
                name: r.name,
                why: r.why,
            });
        }
        let mut classes: HashSet<(String, String)> = HashSet::new();
        for r in file.python_args {
            let label = format!("python_args {} of {}", r.name, r.module);
            if r.why.trim().is_empty() {
                return Err(format!("{label}: no why"));
            }
            if !classes.insert((r.module.clone(), r.name.clone())) {
                return Err(format!("{label}: declared twice"));
            }
            host.python_args.push(PythonArgs {
                module: r.module,
                name: r.name,
                doc: r.doc,
                why: r.why,
            });
        }
        // J105-DX4: each adapter row as written, for the canonical TOML a proof's stamp hashes.
        let raw_adapters: Vec<toml::Value> = toml::from_str::<toml::Table>(text)
            .ok()
            .and_then(|t| t.get("adapter").and_then(|a| a.as_array()).cloned())
            .unwrap_or_default();
        // J105-PT94: (module, name) of every `imported-class` row, by its place in the table.
        let imported: Vec<Option<(Option<String>, String)>> = file
            .adapter
            .iter()
            .map(|a| (a.kind == "imported-class").then(|| (a.module.clone(), a.name.clone())))
            .collect();
        let mut seen: HashSet<(Option<String>, String)> = HashSet::new();
        for (index, a) in file.adapter.into_iter().enumerate() {
            let label = match &a.module {
                Some(m) => format!("adapter {} of {m}", a.name),
                None => format!("adapter {} (a global)", a.name),
            };
            if a.why.trim().is_empty() {
                return Err(format!(
                    "{label}: no why; every row says why it is faithful"
                ));
            }
            if !outside::is_name(&a.py_name) {
                return Err(format!(
                    "{label}: py_name {:?} is not a Python name",
                    a.py_name
                ));
            }
            if !seen.insert((a.module.clone(), a.name.clone())) {
                return Err(format!("{label}: declared twice"));
            }
            let methods = a.methods;
            let kind = match (a.kind.as_str(), methods) {
                ("function", None) => AdapterKind::Function,
                ("error-class", None) => AdapterKind::ErrorClass,
                ("constant", None) => AdapterKind::Constant,
                ("class", Some(m)) => AdapterKind::Class(m),
                ("imported-class", Some(m)) => AdapterKind::ImportedClass(m),
                ("class" | "imported-class", None) => {
                    return Err(format!("{label}: kind {} needs methods", a.kind));
                }
                ("function" | "error-class" | "constant", Some(_)) => {
                    return Err(format!("{label}: kind {} takes no methods", a.kind));
                }
                (other, _) => return Err(format!("{label}: unknown kind {other}")),
            };
            let plain = match (a.plain, &kind) {
                (None, _) => Vec::new(),
                (Some(entries), AdapterKind::ImportedClass(methods)) => {
                    let class = |name: &str| {
                        let of = Some((a.module.clone(), name.to_string()));
                        let at = imported.iter().position(|row| *row == of)?;
                        u32::try_from(at).ok()
                    };
                    plain_rows(entries, methods, &class).map_err(|e| format!("{label}: {e}"))?
                }
                (Some(_), _) => {
                    return Err(format!("{label}: plain is for kind imported-class"));
                }
            };
            let contract = match a.contract.as_deref() {
                None => None,
                Some("compare-codepoints") if kind == AdapterKind::Function => {
                    Some(Contract::CompareCodepoints)
                }
                Some("str") if kind == AdapterKind::Function => Some(Contract::Str),
                Some("bool") if kind == AdapterKind::Function => Some(Contract::Bool),
                Some(other) => return Err(format!("{label}: unknown contract {other}")),
            };
            // J103-C1: only a function answers a Promise its caller awaits.
            let promise = a.promise.unwrap_or(false);
            if promise && kind != AdapterKind::Function {
                return Err(format!("{label}: promise = true needs kind function"));
            }
            // J105-PT97: what a compiled `catch` takes of the exceptions it lets out.
            let mut raises = Vec::new();
            for name in a.raises.iter().flatten() {
                if matches!(kind, AdapterKind::ErrorClass | AdapterKind::Constant) {
                    return Err(format!("{label}: raises needs a function or a class"));
                }
                raises.push(declared_exception(name).map_err(|e| format!("{label}: {e}"))?);
            }
            // J105-DX4 (spec 4.1): `proof` and `node` go together; a proof calls the function.
            // J105-DXX (DXR B2): with the sha256 of the adapter module's bytes, so a stamp names
            // the Python its proof ran, and an edit of that module makes the stamp stale.
            let canonical = format!(
                "{} adapter_source_sha256={}",
                raw_adapters
                    .get(index)
                    .map(crate::dictionary::canonical_toml)
                    .unwrap_or_default(),
                crate::dictionary::sha256_hex(
                    host.adapter_source.as_deref().unwrap_or("").as_bytes()
                )
            );
            let overrides = a.override_.unwrap_or(false);
            match (&a.proof, a.node.as_deref()) {
                (None, None) => {}
                (Some(_), Some(crate::dictionary::NODE)) => {}
                (Some(_), _) => {
                    return Err(format!(
                        "{label}: a proof needs node = \"{}\" (the Node it ran on)",
                        crate::dictionary::NODE
                    ));
                }
                (None, Some(_)) => {
                    return Err(format!(
                        "{label}: node names the Node a proof ran on; there is no proof"
                    ));
                }
            }
            if a.proof.is_some() {
                if kind != AdapterKind::Function || promise {
                    return Err(format!(
                        "{label}: a proof calls the function: kind function, no promise"
                    ));
                }
                if a.module.as_deref().is_some_and(|m| !m.starts_with("node:")) {
                    return Err(format!(
                        "{label}: a proof runs Node on the module itself: only a global or a node: adapter can carry one"
                    ));
                }
            }
            // Spec 4.1 point 2: a global adapter that a core row also means is a host row of the
            // dictionary: `override = true` and a passing proof.
            // J105-DT1: a global *class* adapter is not such a row. The lowering selects it at
            // `new X(...)` before any `position = "new"` core row of `X` (`new_expr`), and never at
            // a call, so no core helper runs where it is meant; and a class carries no proof (a
            // proof calls a function). The host's class keeps the meaning it had before the core
            // layer gained a row of that name (`global.Date.new` and a host `Date` class).
            if a.module.is_none() && !matches!(kind, AdapterKind::Class(_)) {
                let core = crate::dictionary::core();
                if let Some(row) = core.meanings.iter().find(|m| m.js_text == a.name) {
                    // J105-BYX (owner ruling Q-BY-1 (a), on the DT1 precedent): a dotted global
                    // *function* adapter (`Obj.method`) without `override` keeps loading. The
                    // lowering selects such an adapter before any core row of that name
                    // (`static_call` consults adapters first), so the core helper never runs where
                    // the host's adapter is meant, and the host keeps the meaning it had before the
                    // core layer gained the row (a host's own `Buffer.from`, `Buffer.alloc`,
                    // `Buffer.allocUnsafe`). Job S adds `override` and a proof, or drops the adapter.
                    // `override = true` still needs its proof; a bare name and a constant still stop.
                    let legacy_dotted =
                        kind == AdapterKind::Function && !promise && a.name.contains('.');
                    if (!overrides && !legacy_dotted) || (overrides && a.proof.is_none()) {
                        return Err(format!(
                            "crabpot: dictionary: {file_text}: adapter {} (a global) means the core row {} without override = true and a proof",
                            a.name, row.id
                        ));
                    }
                    // J105-DXX (DXR M1): a call of a bare global name never reaches a global
                    // adapter (only `Obj.method` adapters win over a core row), so the core helper
                    // would run where the host's proven adapter is meant: refused until it does.
                    if !a.name.contains('.') {
                        return Err(format!(
                            "crabpot: dictionary: {file_text}: adapter {} (a global) overrides the core row {}, but this crabpot calls a bare global's core helper, not its adapter: not selected by this crabpot yet",
                            a.name, row.id
                        ));
                    }
                } else if overrides {
                    return Err(format!(
                        "{label}: override = true is for a global adapter that a core row also means"
                    ));
                }
            } else if overrides {
                return Err(format!(
                    "{label}: override = true is for a global adapter that a core row also means"
                ));
            }
            if let Some(proof) = &a.proof {
                if stamps && !crate::dictionary::stamp_matches(base, proof, &label, &canonical) {
                    return Err(format!(
                        "crabpot: dictionary: {file_text}: {label} has no passing proof for this crabpot (run crabpot dict verify --config {file_text})"
                    ));
                }
                host.adapter_proofs.push(AdapterProof {
                    label: label.clone(),
                    module: a.module.clone(),
                    name: a.name.clone(),
                    proof: proof.clone(),
                    canonical,
                });
            }
            host.adapters.rows.push(Adapter {
                module: a.module,
                name: a.name,
                py_name: a.py_name,
                kind,
                contract,
                promise,
                plain,
                raises,
                why: a.why,
            });
        }
        // J105-DX4 (K2a patch `host.rs` hunk 3, spec 4.4): a facade names one module, says why,
        // and stands for a module with adapter rows in this file.
        for f in file.facade {
            let label = format!("facade {} of {}", f.module, f.of);
            if f.why.trim().is_empty() {
                return Err(format!(
                    "{label}: no why; every row says why it is faithful"
                ));
            }
            if host.adapters.facades.iter().any(|(m, _)| *m == f.module) {
                return Err(format!("{label}: declared twice"));
            }
            if !host
                .adapters
                .rows
                .iter()
                .any(|a| a.module.as_deref() == Some(f.of.as_str()))
            {
                return Err(format!("{label}: no adapter row of {}", f.of));
            }
            host.adapters.facades.push((f.module, f.of));
        }
        if !host.adapters.rows.is_empty() && host.adapter_source.is_none() {
            return Err("adapter rows need an adapter_source".to_string());
        }
        if let Some(source) = &host.adapter_source {
            host.adapters.arities = crate::adapters::arities(source);
        }
        host.async_rows(file.async_kept, file.async_boundary)?;
        host.callback_rows(file.async_callback)?;
        Ok(host)
    }

    /// J103-UM1: read the `[[async_kept]]` and `[[async_boundary]]` rows. Each says why; a function
    /// is named once; a row naming an adapter needs a `promise = true` function row whose Python
    /// (the adapter module) is an `async def`, and only a kept row may name one.
    fn async_rows(
        &mut self,
        kept: Vec<FileAsyncRow>,
        boundary: Vec<FileAsyncRow>,
    ) -> Result<(), String> {
        let mut seen: HashSet<(String, String)> = HashSet::new();
        for (table, rows) in [("async_kept", kept), ("async_boundary", boundary)] {
            for r in rows {
                let label = format!("{table} {} of {}", r.name, r.module);
                if r.why.trim().is_empty() {
                    return Err(format!("{label}: no why"));
                }
                if !seen.insert((r.module.clone(), r.name.clone())) {
                    return Err(format!(
                        "{label}: declared twice (a function is kept or a boundary, not both)"
                    ));
                }
                // J103-UM5: `public` is an `[[async_kept]]` row's, one of two words.
                let public = match (table, r.public.as_deref()) {
                    (_, None) => None,
                    ("async_kept", Some("boundary")) => Some(Public::Boundary),
                    ("async_kept", Some("none")) => Some(Public::None),
                    ("async_kept", Some(other)) => {
                        return Err(format!(
                            "{label}: public must be \"boundary\" or \"none\", not \"{other}\""
                        ));
                    }
                    _ => {
                        return Err(format!(
                            "{label}: public is a field of async_kept rows (a boundary is the public sync name itself)"
                        ));
                    }
                };
                // J103-UM4: `Class.method` of an adapter class row: kept only, a method the row
                // lists, an `async def` inside the class in the adapter module. J103-UM5: with
                // `public`, the class is a compiled one seen from another compile call: its kept
                // body is the generated `_js_kept_<method>`, which the adapter module's text need
                // not spell.
                if let Some((class, method)) = r.name.split_once('.')
                    && let Some(a) = self.adapters.ending(&r.module, class)
                    && let AdapterKind::Class(methods) | AdapterKind::ImportedClass(methods) =
                        &a.kind
                {
                    if table == "async_boundary" {
                        return Err(format!("{label}: an adapter cannot be a boundary"));
                    }
                    if !methods.iter().any(|m| m == method) {
                        return Err(format!(
                            "{label}: its adapter class row lists no method {method}"
                        ));
                    }
                    let source = self.adapter_source.as_deref().unwrap_or("");
                    if public.is_none() && !class_defines_async(source, &a.py_name, method) {
                        return Err(format!(
                            "{label}: the adapter module's class {} defines no async def {method}(...)",
                            a.py_name
                        ));
                    }
                }
                if let Some(a) = self.adapters.ending(&r.module, &r.name) {
                    if table == "async_boundary" {
                        return Err(format!("{label}: an adapter cannot be a boundary"));
                    }
                    if a.kind != AdapterKind::Function || !a.promise {
                        return Err(format!(
                            "{label}: its adapter row needs kind function and promise = true"
                        ));
                    }
                    let source = self.adapter_source.as_deref().unwrap_or("");
                    if !defines_async(source, &a.py_name) {
                        return Err(format!(
                            "{label}: the adapter module defines no top-level async def {}(...)",
                            a.py_name
                        ));
                    }
                }
                let row = AsyncRow {
                    module: r.module,
                    name: r.name,
                    public,
                    why: r.why,
                };
                if table == "async_kept" {
                    self.async_kept.push(row);
                } else {
                    self.async_boundary.push(row);
                }
            }
        }
        // J103-UM5: a function adapter whose Python is an `async def` answers a coroutine: only a
        // kept row makes compiled code await it. Without one (the exporter's row out of sight of
        // this host file, say) an erased call would drop the coroutine: refused, not guessed.
        let source = self.adapter_source.as_deref().unwrap_or("");
        for a in &self.adapters.rows {
            let Some(module) = a.module.as_deref() else {
                continue;
            };
            if a.kind == AdapterKind::Function
                && defines_async(source, &a.py_name)
                && !self.kept_adapter(Some(module), &a.name)
            {
                return Err(format!(
                    "adapter {} of {module}: the adapter module defines async def {}(...) and no async_kept row names it (an erased call would drop its coroutine: give it the row, or for a kept export compiled in another call the exporter's row)",
                    a.name, a.py_name
                ));
            }
        }
        Ok(())
    }

    /// J103-UM3: read the `[[async_callback]]` rows. Each says why and names a parameter of a
    /// `function` adapter row that answers no promise (the host awaits the callback; nothing
    /// awaits the registration), once.
    fn callback_rows(&mut self, rows: Vec<FileCallbackRow>) -> Result<(), String> {
        let mut seen: HashSet<(String, String, usize)> = HashSet::new();
        for r in rows {
            let label = format!(
                "async_callback {} of {} (param {})",
                r.name, r.module, r.param
            );
            if r.why.trim().is_empty() {
                return Err(format!("{label}: no why"));
            }
            if !seen.insert((r.module.clone(), r.name.clone(), r.param)) {
                return Err(format!("{label}: declared twice"));
            }
            match self.adapters.import(&r.module, &r.name) {
                Some(a) if a.kind == AdapterKind::Function && !a.promise => {}
                Some(a) if a.kind == AdapterKind::Function => {
                    return Err(format!(
                        "{label}: a registration adapter answers no promise (its row says promise = true)"
                    ));
                }
                _ => {
                    return Err(format!(
                        "{label}: names no adapter row of kind function (a registration adapter is a function the host provides)"
                    ));
                }
            }
            self.async_callback.push(CallbackRow {
                module: r.module,
                name: r.name,
                param: r.param,
                why: r.why,
            });
        }
        Ok(())
    }

    /// J103-UM4: the adapter class row a row naming `name` (`Class.method`) of `module` names,
    /// when that row lists the method (J103-UM5: its module ends with `module`).
    pub fn adapter_method(&self, module: &str, name: &str) -> Option<Adapter> {
        let (class, method) = name.split_once('.')?;
        self.adapters.ending(module, class).filter(|a| {
            matches!(&a.kind, AdapterKind::Class(m) | AdapterKind::ImportedClass(m)
                    if m.iter().any(|x| x == method))
        })
    }

    /// J103-UM1: whether an `[[async_kept]]` row names the adapter `name` of `module` (J103-UM5:
    /// `module` ends with the row's, as a compiled module's display path does).
    pub fn kept_adapter(&self, module: Option<&str>, name: &str) -> bool {
        module.is_some_and(|m| {
            self.async_kept
                .iter()
                .any(|r| path_ends(m, r.module.as_str()) && r.name == name)
        })
    }

    /// The adapter module's text, importing the runtime from `runtime_module`.
    pub fn adapters_module(&self, runtime_module: &str) -> Option<String> {
        self.adapter_source
            .as_ref()
            .map(|text| text.replace("__RUNTIME__", runtime_module))
    }

    /// `crate::shipped` with this host's note.
    pub fn shipped(&self, text: &str) -> String {
        crate::shipped(text, &self.shipped_note)
    }
}

/// J103-UM1: the adapter module `source` defines a top-level `async def <py_name>(`.
fn defines_async(source: &str, py_name: &str) -> bool {
    let def = format!("async def {py_name}(");
    source.lines().any(|l| l.starts_with(&def))
}

/// J103-UM4: the adapter module `source` defines `async def <method>(` in the body of the
/// top-level class `class_py` (its lines indented by four spaces).
fn class_defines_async(source: &str, class_py: &str, method: &str) -> bool {
    let head = format!("class {class_py}");
    let def = format!("    async def {method}(");
    let mut inside = false;
    for line in source.lines() {
        if line.starts_with(&head) && line[head.len()..].starts_with(['(', ':']) {
            inside = true;
            continue;
        }
        if inside && !line.is_empty() && !line.starts_with(' ') && !line.starts_with('#') {
            inside = false;
        }
        if inside && line.starts_with(&def) {
            return true;
        }
    }
    false
}

/// J103-UX3 (review 2, minor): `path` (a compiled module's display path, an adapter row's module)
/// is the module a host row names: the same path, or one that ends with it at a path component
/// (`src/io.ts` is `io.ts`; `src/radio.ts` is not: a bare suffix matched it).
pub fn path_ends(path: &str, module: &str) -> bool {
    match path.strip_suffix(module) {
        Some("") => true,
        Some(before) => before.ends_with('/') || module.starts_with('/'),
        None => false,
    }
}
