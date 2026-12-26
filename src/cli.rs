//! `crabpot <input.ts> -o <output.py> [--runtime-module MODULE] [--config crabpot.toml]`
//! `crabpot <a.ts> <b.ts> ... --out-dir <dir> --runtime-module MODULE [--adapter-module MODULE]`
//! `[--package-root <dir>]` (ADLC B3, #27): the inputs' directories below `<dir>` become Python
//! packages under `--out-dir` (`index.ts` its directory's `__init__.py`); see `Options::package_root`.
//! `[--package NAME=DIR]...` (ADLC B3, #27, owner ruling 2026-12-18): with `--package-root`, the
//! inputs below `DIR` are package `NAME` (printed `NAME/<path below DIR>`, compiled to the Python
//! package `NAME`), and a bare `import ... from 'NAME'` / `'NAME/sub'` names them. `--package
//! NAME/sub=DIR2` (`DIR2` below `NAME`'s `DIR`) is an entry of the package's export map, as its
//! `package.json` `exports` declares it; once a map is given only its subpaths import.
//! `crabpot --emit-runtime <runtime.py> [--runtime-module M]` (and its submodules beside it, J105-HP3;
//! an absolute `M` is how they import the core, J105-HPX) / `crabpot --emit-adapters <adapters.py> [--runtime-module M]`
//!
//! With `--out-dir` and no `--runtime-module`, modules that import each other share one runtime, written into `<dir>`
//! as `_crabpot_runtime.py` and its submodules (J105-GF1); any other module holds its own.
//!
//! `--config` names the host file (`host.rs`): the adapter rows, the adapter module, the names the
//! headers print. Without it the host is empty and `--emit-adapters` has nothing to write.
//!
//! Exit 0 and a Python module (one per input with `--out-dir`, named after the input's stem) on
//! success. On an unsupported construct (or a syntax error), one
//! `<path>:<line>:<col>: unsupported <construct>: <snippet>` line per offence on stderr, exit 1,
//! and nothing written. Exit 2 on a usage or I/O error.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use crate::output;
use crate::outside::{is_module, shown as plain};

/// J105-GF1: the shared runtime's core in `--out-dir` (`shared_runtime`), the name `--runtime-module` examples use.
const SHARED_RUNTIME: &str = "_crabpot_runtime";

pub const USAGE: &str = "usage: crabpot --version\n       crabpot <input.ts> -o <output.py> [--runtime-module MODULE] [--config FILE]\n       crabpot <input.ts>... --out-dir <dir> [--runtime-module MODULE] [--adapter-module MODULE] [--package-root DIR] [--package NAME[/SUB]=DIR]... [--config FILE]\n       crabpot --emit-runtime <runtime.py> [--runtime-module MODULE] [--config FILE]\n       crabpot --emit-adapters <adapters.py> [--runtime-module MODULE] --config FILE";

/// The command line, given its arguments (without the program name).
pub fn run(args: Vec<String>) -> ExitCode {
    if args.len() == 1 && matches!(args[0].as_str(), "--version" | "-V") {
        println!("crabpot {}", env!("CARGO_PKG_VERSION"));
        return ExitCode::SUCCESS;
    }
    // J105-DX3a: `crabpot dict verify` (docs/compiler/dictionary.md section 5.4).
    if args.first().map(String::as_str) == Some("dict") {
        return match args.get(1).map(String::as_str) {
            Some("verify") => crate::dictverify::run(&args[2..]),
            _ => {
                eprintln!(
                    "crabpot: dict: expected `verify`\n{}",
                    crate::dictverify::USAGE
                );
                ExitCode::from(2)
            }
        };
    }
    let mut inputs: Vec<String> = Vec::new();
    let mut output: Option<String> = None;
    let mut out_dir: Option<String> = None;
    let mut runtime_out: Option<String> = None;
    let mut adapters_out: Option<String> = None;
    let mut config: Option<String> = None;
    let mut package_root: Option<String> = None;
    let mut package_args: Vec<String> = Vec::new();
    let mut options = crate::Options::default();
    let mut i = 0;
    while i < args.len() {
        let value = |i: usize| args.get(i + 1).cloned();
        match args[i].as_str() {
            "-o" | "--output" => {
                output = value(i);
                i += 1;
            }
            "--out-dir" => {
                out_dir = value(i);
                i += 1;
            }
            "--runtime-module" => {
                options.runtime_module = value(i);
                i += 1;
            }
            "--adapter-module" => {
                options.adapter_module = value(i);
                i += 1;
            }
            "--config" => {
                config = value(i);
                i += 1;
            }
            "--package-root" => {
                package_root = value(i);
                i += 1;
            }
            "--package" => {
                match value(i) {
                    Some(v) => package_args.push(v),
                    None => {
                        eprintln!("{USAGE}");
                        return ExitCode::from(2);
                    }
                }
                i += 1;
            }
            "--emit-runtime" => {
                runtime_out = value(i);
                i += 1;
            }
            "--emit-adapters" => {
                adapters_out = value(i);
                i += 1;
            }
            "-h" | "--help" => {
                println!("{USAGE}");
                return ExitCode::SUCCESS;
            }
            arg if !arg.starts_with('-') => inputs.push(arg.to_string()),
            arg => {
                eprintln!("crabpot: unexpected argument {}\n{USAGE}", plain(arg));
                return ExitCode::from(2);
            }
        }
        i += 1;
    }

    for (flag, module) in [
        ("--runtime-module", &options.runtime_module),
        ("--adapter-module", &options.adapter_module),
    ] {
        if let Some(module) = module.as_deref().filter(|m| !is_module(m)) {
            return stop(&format!(
                "{flag} {module} is not the name of a Python module"
            ));
        }
    }
    // J105-DX2: the embedded core dictionary (`dictionary/`) loads before anything is compiled.
    if let Err(err) = crate::dictionary::check_core() {
        eprintln!("{err}");
        return ExitCode::from(2);
    }
    if let Some(path) = &config {
        match crate::Host::load(Path::new(path)) {
            Ok(host) => options.host = std::sync::Arc::new(host),
            // A TOML error has several lines.
            Err(err) => {
                let err = err.strip_prefix("crabpot: ").unwrap_or(&err);
                let lines: Vec<String> = err.lines().map(plain).collect();
                eprintln!("crabpot: {}", lines.join("\n"));
                return ExitCode::from(2);
            }
        }
    }
    // J105-HP3: the core at `path`, and each runtime submodule beside it (`crate::runtime_files`);
    // an absolute `--runtime-module` is the name the submodules import the core by (J105-HPX).
    if let Some(path) = &runtime_out {
        let target = Path::new(path);
        let stem = target.file_stem().and_then(|s| s.to_str()).unwrap_or("");
        let dir = target.parent().unwrap_or(Path::new(""));
        let relative = !options
            .runtime_module
            .as_deref()
            .is_some_and(|m| !m.starts_with('.'));
        // The submodules import the core by its file's name.
        if relative && !is_module(&format!(".{stem}")) {
            return stop(&format!(
                "--emit-runtime {path}: {stem} is not the name of a Python module"
            ));
        }
        let files = crate::runtime_files(stem, options.runtime_module.as_deref(), &options.host);
        let files: Vec<(PathBuf, String)> = files
            .into_iter()
            .enumerate()
            .map(|(at, (name, text))| match at {
                0 => (target.to_path_buf(), text),
                _ => (dir.join(name), text),
            })
            .collect();
        if let Err(err) = output::write(None, &files, &[]) {
            return stop(&err);
        }
    }
    if let Some(path) = &adapters_out {
        let runtime = options
            .runtime_module
            .as_deref()
            .unwrap_or("._crabpot_runtime");
        let Some(text) = options.host.adapters_module(runtime) else {
            eprintln!("crabpot: --emit-adapters needs --config naming an adapter_source");
            return ExitCode::from(2);
        };
        let file = (PathBuf::from(path), options.host.shipped(&text));
        if let Err(err) = output::write(None, &[file], &[]) {
            return stop(&err);
        }
    }
    let usable = match (&output, &out_dir) {
        _ if !package_args.is_empty() && package_root.is_none() => false,
        (Some(_), None) => inputs.len() == 1 && package_root.is_none(),
        (None, Some(_)) => !inputs.is_empty(),
        _ => false,
    };
    if !usable {
        if (runtime_out.is_some() || adapters_out.is_some())
            && inputs.is_empty()
            && output.is_none()
            && out_dir.is_none()
        {
            return ExitCode::SUCCESS;
        }
        eprintln!("{USAGE}");
        return ExitCode::from(2);
    }

    // The root is spelled as the inputs' paths are printed (`display_path`), so it matches them
    // whatever directory the compiler runs from.
    options.package_root = package_root.map(|root| display_path(Path::new(&root)));
    let roots = match packages(&package_args) {
        Ok((list, roots)) => {
            options.packages = list;
            roots
        }
        Err(err) => return stop(&err),
    };
    let mut sources = Vec::new();
    for input in &inputs {
        let shown = package_path(Path::new(input), &roots)
            .unwrap_or_else(|| display_path(Path::new(input)));
        // J105-MS2 (C01): the nearest package.json above the input, which decides whether a
        // `.js` file is CommonJS (Node's package scope: the search ends at the first one found,
        // and does not go above a `node_modules` directory). J105-MSX2: also of a `.ts` file, which
        // is refused under `"type": "commonjs"` (`cjs::module_kind`).
        if shown.ends_with(".js") || shown.ends_with(".ts") {
            // Its directory spelled as the input's path is (`levels` up from the input's own),
            // or as `display_path` spells a directory above it.
            let scope = nearest_package_json(Path::new(input)).map(|(dir, levels, text)| {
                let parts: Vec<&str> = shown.split('/').collect();
                let dir = if levels < parts.len() {
                    parts[..parts.len() - 1 - levels].join("/")
                } else {
                    display_path(&dir)
                };
                crate::cjs::Scope { dir, text }
            });
            options.module_scopes.push((shown.clone(), scope));
        }
        match std::fs::read_to_string(input) {
            Ok(source) => sources.push((shown, source)),
            Err(err) => return stop(&format!("cannot read {input}: {err}")),
        }
    }
    // J105-MSX (MSR B2): `require` walks Node's order against the files on disk.
    let bases = disk_bases(&inputs, &sources);
    options.exists = Some(std::sync::Arc::new(move |shown: &str| {
        on_disk(&bases, shown).is_some_and(|path| path.is_file())
    }));
    let pairs: Vec<(&str, &str)> = sources
        .iter()
        .map(|(path, source)| (path.as_str(), source.as_str()))
        .collect();
    if out_dir.is_some() {
        options.shared_runtime = Some(format!(".{SHARED_RUNTIME}"));
    }
    match crate::compile_modules(&pairs, &options) {
        Ok(modules) => {
            // J105-GE1: a dictionary row's `warn`, one line per translated site (exit unchanged).
            for line in modules.iter().flat_map(|m| &m.warnings) {
                eprintln!("{line}");
            }
            let done = match (&output, &out_dir) {
                (Some(file), _) => write_modules(None, Path::new(file), modules, &options.host),
                (None, Some(dir)) => {
                    let dir = Path::new(dir);
                    write_modules(Some(dir), dir, modules, &options.host)
                }
                (None, None) => unreachable!("checked above"),
            };
            match done {
                Ok(()) => ExitCode::SUCCESS,
                Err(err) => stop(&err),
            }
        }
        Err(lines) => {
            for line in lines {
                eprintln!("{line}");
            }
            ExitCode::from(1)
        }
    }
}

/// A usage or I/O error: the message on one line, exit 2.
fn stop(message: &str) -> ExitCode {
    eprintln!("crabpot: {}", plain(message));
    ExitCode::from(2)
}

/// Writes what a compile made: into the folder `out_dir`, or its one module to the file `target`. All or nothing
/// (`output::write`); a package's folder gets no `__init__.py` where it has no `index.ts` (ADLC B3, #27): Python
/// imports it as a namespace package.
fn write_modules(
    out_dir: Option<&Path>,
    target: &Path,
    modules: Vec<crate::Compiled>,
    host: &crate::Host,
) -> Result<(), String> {
    use std::io::ErrorKind::{NotADirectory, NotFound};
    let mut files = Vec::new();
    let mut stale = Vec::new();
    if let Some(dir) = out_dir
        && modules.iter().any(|m| m.shares_runtime)
    {
        files = shared_runtime(dir, &modules, host)?;
    }
    for module in modules {
        // ADLC DR (#48, DR20.3): the function source sidecar beside the module. A module
        // without entries writes none, and removes a stale one left at that path.
        let (path, sidecar) = match out_dir {
            Some(dir) => (dir.join(&module.file), dir.join(&module.sidecar_file)),
            None => {
                let sidecar = crate::fnsrc::sidecar_file(&target.to_string_lossy());
                (target.to_path_buf(), PathBuf::from(sidecar))
            }
        };
        // Beside a pipe or a device there is no place for one.
        if !output::is_stream(&path) {
            // Only a file that carries the crabpot marker (DR20.3) is ours to replace or to remove.
            let there = match std::fs::read(&sidecar) {
                Ok(bytes) => Some(is_crabpot_sidecar(&bytes)),
                Err(err) if matches!(err.kind(), NotFound | NotADirectory) => None,
                Err(_) => Some(false),
            };
            match (module.sidecar, there) {
                (Some(_), Some(false)) => {
                    return Err(format!(
                        "{} is not a file crabpot wrote, but the function texts of {} need its name: move it",
                        sidecar.display(),
                        module.path
                    ));
                }
                (Some(json), _) => files.push((sidecar, json)),
                (None, Some(true)) => stale.push(sidecar),
                (None, _) => {}
            }
        }
        files.push((path, module.code));
    }
    output::write(out_dir.or(target.parent()), &files, &stale)
}

/// J105-GF1 (owner ruling 2026-12-24): the files in `dir` of the runtime the modules that import each other share, as
/// `--emit-runtime <dir>/_crabpot_runtime.py` writes them. An error when an output of the run, or a file
/// crabpot did not write, holds one of its names.
fn shared_runtime(
    dir: &Path,
    modules: &[crate::Compiled],
    host: &crate::Host,
) -> Result<Vec<(PathBuf, String)>, String> {
    let why = "the runtime that the modules of this run share";
    if dir.exists() && !dir.is_dir() {
        return Err(format!("--out-dir {} is not a folder", dir.display()));
    }
    let files = crate::runtime_files(SHARED_RUNTIME, None, host);
    for (name, _) in &files {
        let stem = name.trim_end_matches(".py");
        // A file `x.py`, or anything below a folder `x`, which Python finds first. Some file systems fold case.
        if let Some(module) = modules.iter().find(|m| {
            let top = m.file.split('/').next().unwrap_or_default();
            top.trim_end_matches(".py").eq_ignore_ascii_case(stem)
        }) {
            return Err(format!(
                "{} compiles to {}, but {why} has the file {name}: rename the source, or name a runtime with --runtime-module",
                module.path, module.file
            ));
        }
        let path = dir.join(name);
        let foreign = match std::fs::read(&path) {
            Ok(text) => (!text.starts_with(b"# crabpot runtime ")).then(|| path.clone()),
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => None,
            Err(err) => return Err(format!("cannot read {}: {err}", path.display())),
        };
        let folder = Some(dir.join(stem)).filter(|d| d.join("__init__.py").exists());
        if let Some(found) = foreign.or(folder) {
            return Err(format!(
                "{} is not a file crabpot wrote, but {why} needs its name: move it, or name a runtime with --runtime-module",
                found.display()
            ));
        }
    }
    Ok(files
        .into_iter()
        .map(|(name, text)| (dir.join(name), text))
        .collect())
}

/// ADLC B3 (#27): the `--package` arguments: the packages (`NAME=DIR`), each with the export map
/// entries `NAME/sub=DIR2` give it, and each package's directory, canonical.
/// Each mapped package's name and canonical directory.
type Roots = Vec<(String, PathBuf)>;

fn packages(args: &[String]) -> Result<(Vec<crate::Package>, Roots), String> {
    let mut list: Vec<crate::Package> = Vec::new();
    let mut roots: Roots = Vec::new();
    let split = |arg: &str| -> Result<(String, PathBuf), String> {
        let (key, dir) = arg
            .split_once('=')
            .ok_or_else(|| format!("--package {arg}: expected NAME=DIR or NAME/SUB=DIR"))?;
        let dir = Path::new(dir)
            .canonicalize()
            .map_err(|err| format!("--package {arg}: cannot read {dir}: {err}"))?;
        Ok((key.to_string(), dir))
    };
    for arg in args {
        let (key, dir) = split(arg)?;
        if key.contains('/') {
            continue;
        }
        let valid =
            !key.is_empty() && !key.starts_with('.') && !key.starts_with('@') && !key.contains(':');
        if !valid || roots.iter().any(|(name, _)| *name == key) {
            return Err(format!(
                "--package {arg}: {key} is not a distinct package name"
            ));
        }
        roots.push((key.clone(), dir));
        list.push(crate::Package {
            name: key,
            exports: Vec::new(),
            json: None,
        });
    }
    for arg in args {
        let (key, dir) = split(arg)?;
        let Some((name, sub)) = key.split_once('/') else {
            continue;
        };
        let Some(at) = roots.iter().position(|(n, _)| n == name) else {
            return Err(format!(
                "--package {arg}: no --package {name}=DIR maps the package {name}"
            ));
        };
        let below = dir.strip_prefix(&roots[at].1).map_err(|_| {
            format!(
                "--package {arg}: {} is not below the package {name}'s directory",
                dir.display()
            )
        })?;
        let below = below
            .components()
            .map(|c| c.as_os_str().to_string_lossy().into_owned())
            .collect::<Vec<_>>()
            .join("/");
        let sub = sub.trim_end_matches('/');
        if sub.is_empty() || list[at].exports.iter().any(|(k, _)| k == sub) {
            return Err(format!(
                "--package {arg}: {key} is not a distinct export subpath"
            ));
        }
        list[at].exports.push((sub.to_string(), below));
    }
    Ok((list, roots))
}

/// J105-MSX (MSR B2): for each input, the part of its printed path above the file system's
/// spelling of it (`""`, or a mapped package's `NAME`) and the directory that part stands for,
/// so that a path spelled as the inputs' are can be looked up on disk (`on_disk`).
fn disk_bases(inputs: &[String], sources: &[(String, String)]) -> Vec<(String, PathBuf)> {
    let mut bases: Vec<(String, PathBuf)> = Vec::new();
    for (input, (shown, _)) in inputs.iter().zip(sources) {
        let Ok(mut real) = Path::new(input).canonicalize() else {
            continue;
        };
        let mut parts: Vec<&str> = shown.split('/').collect();
        while let (Some(last), Some(name)) = (parts.last(), real.file_name()) {
            if name.to_string_lossy() != *last {
                break;
            }
            parts.pop();
            real.pop();
        }
        let base = (parts.join("/"), real);
        if !bases.contains(&base) {
            bases.push(base);
        }
    }
    bases
}

/// J105-MSX: the file a path spelled as the inputs' are names on disk (`disk_bases`), if any.
fn on_disk(bases: &[(String, PathBuf)], shown: &str) -> Option<PathBuf> {
    bases
        .iter()
        .filter_map(|(prefix, dir)| {
            let below = if prefix.is_empty() {
                shown
            } else {
                shown.strip_prefix(prefix.as_str())?.strip_prefix('/')?
            };
            Some((prefix.len(), dir.join(below)))
        })
        .max_by_key(|(len, _)| *len)
        .map(|(_, path)| path)
}

/// J105-MS2: the directory of the nearest `package.json` above `input` (Node's package scope
/// lookup), how many levels above the input's own directory it is, and its text; `None` when
/// there is none up to the root or a `node_modules` directory.
fn nearest_package_json(input: &Path) -> Option<(PathBuf, usize, String)> {
    let absolute = input.canonicalize().ok()?;
    for (levels, dir) in absolute.ancestors().skip(1).enumerate() {
        let candidate = dir.join("package.json");
        if candidate.is_file() {
            // Unreadable: the text "" is not JSON, so the module is refused as Node refuses it.
            let text = std::fs::read_to_string(&candidate).unwrap_or_default();
            return Some((dir.to_path_buf(), levels, text));
        }
        if dir.file_name().is_some_and(|n| n == "node_modules") {
            return None;
        }
    }
    None
}

/// ADLC B3 (#27): an input below a mapped package's directory, printed `NAME/<path below it>`.
fn package_path(input: &Path, roots: &[(String, PathBuf)]) -> Option<String> {
    let absolute = input.canonicalize().ok()?;
    roots
        .iter()
        .filter_map(|(name, dir)| {
            let below = absolute.strip_prefix(dir).ok()?;
            let below = below
                .components()
                .map(|c| c.as_os_str().to_string_lossy().into_owned())
                .collect::<Vec<_>>()
                .join("/");
            Some((dir.components().count(), format!("{name}/{below}")))
        })
        .max_by_key(|(depth, _)| *depth)
        .map(|(_, shown)| shown)
}

/// The input path relative to the enclosing git checkout, `/`-separated, so the header is the
/// same whatever directory the compiler ran from. Outside a checkout: the path as given.
fn display_path(input: &Path) -> String {
    let fallback = input.to_string_lossy().replace('\\', "/");
    let Ok(absolute) = input.canonicalize() else {
        return fallback;
    };
    let mut root: Option<PathBuf> = None;
    for dir in absolute.ancestors().skip(1) {
        if dir.join(".git").exists() {
            root = Some(dir.to_path_buf());
            break;
        }
    }
    match root.and_then(|root| absolute.strip_prefix(&root).ok().map(Path::to_path_buf)) {
        Some(relative) => relative
            .components()
            .map(|c| c.as_os_str().to_string_lossy().into_owned())
            .collect::<Vec<_>>()
            .join("/"),
        None => fallback,
    }
}

/// Whether `text` is a sidecar crabpot wrote: its first key is the `crabpot_function_sources`
/// marker (DR20.3), as `fnsrc` writes it. Anything else at that path is not ours to replace or to remove.
fn is_crabpot_sidecar(text: &[u8]) -> bool {
    text.starts_with(b"{\"crabpot_function_sources\": 1,")
}
