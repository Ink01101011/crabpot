//! J105-PT97: a compiled `catch` takes the Python exceptions a host row declares (`raises = [...]`), and no other:
//! what it takes, what stays loud, what the caught value is, and that a program without `raises` is unchanged.
use std::process::Command;
use std::sync::Arc;

const ADAPTERS: &str = r#"from ._crabpot_runtime import _js_str, _JsObject

LAST = [None]


def _made(kind):
    import builtins
    import zipfile

    if kind == "refusal":
        _js_str(KeyError(kind))
    named = {"os": lambda: FileNotFoundError(2, "gone"), "zip": lambda: zipfile.BadZipFile("z")}
    LAST[0] = named[kind]() if kind in named else getattr(builtins, kind)("k")
    return LAST[0]


def h_boom(kind, *_):
    raise _made(kind)


def h_plain(kind, *_):
    raise _made(kind)


def h_same(error, *_):
    return error is LAST[0]


def h_run(f, *_):
    return f(1)


async def h_later(kind, *_):
    raise _made(kind)


class h_Zip(_JsObject):
    _js_name = "Zip"
    _js_own = frozenset({"read"})
    _js_own_methods = _js_own

    @staticmethod
    def open(kind, *_):
        raise _made(kind)

    def __init__(self, *_):
        pass

    def read(self, kind, *_):
        raise _made(kind)


h_Missing = KeyError
"#;

const RAISES: &str = r#"raises = ["KeyError", "RuntimeError", "OSError", "zipfile.BadZipFile"]"#;

/// The host file; `raises` goes on every row that may have one, but `plain`'s.
fn rows(raises: &str) -> String {
    let mut text = "adapter_source = \"adapters.py\"\n".to_string();
    for (name, more) in [
        ("boom", format!("kind = \"function\"\n{raises}")),
        ("plain", "kind = \"function\"".to_string()),
        ("same", "kind = \"function\"".to_string()),
        ("run", format!("kind = \"function\"\n{raises}")),
        (
            "later",
            format!("kind = \"function\"\npromise = true\n{raises}"),
        ),
        (
            "Zip",
            format!("kind = \"imported-class\"\nmethods = [\"open\", \"read\"]\n{raises}"),
        ),
        ("Missing", "kind = \"error-class\"".to_string()),
    ] {
        text += &format!(
            "[[adapter]]\nmodule = \"src/io.ts\"\nname = \"{name}\"\npy_name = \"h_{name}\"\n{more}\nwhy = \"a test row\"\n"
        );
    }
    text + "[[async_kept]]\nmodule = \"src/io.ts\"\nname = \"later\"\nwhy = \"a test row\"\n\
            [[async_kept]]\nmodule = \"src/main.ts\"\nname = \"kept\"\npublic = \"boundary\"\nwhy = \"a test row\"\n"
}

fn options(rows: &str, runtime: Option<&str>) -> Result<crabpot::Options, String> {
    static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let next = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let folder =
        std::env::temp_dir().join(format!("crabpot-pt97-rows-{}-{next}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join("adapters.py"), ADAPTERS).unwrap();
    let host = crabpot::host::Host::parse(rows, &folder);
    std::fs::remove_dir_all(&folder).unwrap();
    Ok(crabpot::Options {
        runtime_module: runtime.map(str::to_string),
        host: Arc::new(host?),
        ..crabpot::Options::default()
    })
}

const SOURCE: &str = "import { boom, plain, same, run, later, Zip, Missing } from './io.js';
export function taken(k: string): string { try { boom(k); return 'no'; } catch (e) { return `${same(e)} ${e instanceof Error} ${e instanceof Missing} ${e instanceof TypeError}`; } }
export function bare(k: string): string { try { boom(k); return 'no'; } catch { return 'bare'; } }
export function last(k: string): string { let s = ''; try { try { boom(k); } finally { s += 'finally'; } } catch { s += ' then caught'; } return s; }
export function only(k: string): string { try { boom(k); return 'no'; } finally { same(k); } }
export function code(k: string): string { try { boom(k); return 'no'; } catch (e) { return String((e as any).code); } }
export function message(k: string): string { try { boom(k); return 'no'; } catch (e) { return (e as Error).message; } }
export function name(k: string): string { try { boom(k); return 'no'; } catch (e) { return (e as Error).name; } }
export function text(k: string): string { try { boom(k); return 'no'; } catch (e) { return String(e); } }
export function again(k: string): string { try { boom(k); return 'no'; } catch (e) { throw e; } }
export function twice(k: string): string { try { try { boom(k); } catch (e) { throw e; } return 'no'; } catch (f) { return `${same(f)} ${f instanceof Error}`; } }
export function cause(k: string): string { try { boom(k); return 'no'; } catch (e) { return String(same(new Error('x', { cause: e }).cause)); } }
export function over(k: string): string { try { boom(k); return 'no'; } catch (e) { throw new Error('over'); } }
export function inner(k: string): string { try { boom(k); return 'no'; } catch (e) { const f = (): string => { throw new Error('inner'); }; return f(); } }
export function after(k: string): string { try { boom(k); } catch (e) { same(e); } throw new Error('after'); }
export function loop(k: string): string { let s = ''; for (let i = 0; i < 3; i++) { try { boom(k); } catch (e) { s += `${i}${same(e)}`; } } return s; }
export function deep(k: string, n: number): string { try { return n > 0 ? deep(k, n - 1) : boom(k); } catch (e) { if (n < 2) throw e; return `${n}${same(e)}`; } }
export function method(k: string): string { try { new Zip().read(k); return 'no'; } catch (e) { return String(same(e)); } }
export function opened(k: string): string { try { Zip.open(k); return 'no'; } catch (e) { return String(same(e)); } }
export function shadow(k: string): string { const e = 'outer'; try { boom(k); } catch (e) { return `${same(e)}`; } return e; }
export function undeclared(k: string): string { try { plain(k); return 'no'; } catch (e) { return 'taken'; } }
export function callback(k: string): string { try { run((_x: number) => { plain(k); }); return 'no'; } catch (e) { return 'taken'; } }
export function through(k: string): string { try { run((_x: number) => { boom(k); }); return 'no'; } catch (e) { return String(same(e)); } }
export function own(k: string): string { try { boom(k); return 'no'; } catch (e) { try { throw new Error('own'); } catch (f) { return `${(f as Error).message} ${same(e)}`; } } }
export async function kept(k: string): Promise<string> { try { await later(k); return 'no'; } catch (e) { return `${same(e)} ${e instanceof Error}`; } }
";

const DRIVER: &str = r#"
import sys
import pkg.main as m
from pkg._crabpot_adapters import LAST
for line in sys.argv[1:]:
    name, kind, *n = line.split()
    LAST[0] = None
    try:
        said = getattr(m, name)(kind, *map(int, n))
    except BaseException as e:
        said = "! " + ("itself" if e is LAST[0] else f"{type(e).__name__} {e}")
        if e is LAST[0]:
            said += " " + str(any(f.f_code.co_name == "h_boom" for f, _ in __import__("traceback").walk_tb(e.__traceback__)))
        elif e.__context__ is not None:
            said += f" over {e.__context__ is LAST[0]} {e.__suppress_context__} {e.__cause__}"
    print(said)
"#;

/// Each call's answer, `! ...` what it raised, in the split and the inlined layout.
fn answers(raises: &str, calls: &[(&str, &str)]) {
    for inlined in [false, true] {
        let options = options(&rows(raises), (!inlined).then_some("._crabpot_runtime")).unwrap();
        let modules = crabpot::compile_modules(&[("src/main.ts", SOURCE)], &options)
            .unwrap_or_else(|lines| panic!("refused:\n{}", lines.join("\n")));
        let dir = std::env::temp_dir().join(format!(
            "crabpot-pt97-{}-{inlined}-{}",
            std::process::id(),
            calls[0].0.replace(' ', "-")
        ));
        let package = dir.join("pkg");
        std::fs::create_dir_all(&package).unwrap();
        let write = |name: &str, text: &str| std::fs::write(package.join(name), text).unwrap();
        write("__init__.py", "");
        write("main.py", &modules[0].code);
        if inlined {
            write(
                "_crabpot_adapters.py",
                &ADAPTERS.replace("._crabpot_runtime", ".main"),
            );
        } else {
            write("_crabpot_adapters.py", ADAPTERS);
            let files = crabpot::runtime_files(
                "_crabpot_runtime",
                Some("._crabpot_runtime"),
                &options.host,
            );
            for (file, text) in files {
                std::fs::write(package.join(file), text).unwrap();
            }
        }
        let python = std::env::var("CRABPOT_PYTHON").unwrap_or_else(|_| "python3".into());
        let out = Command::new(python)
            .current_dir(&dir)
            .args(["-c", DRIVER])
            .args(calls.iter().map(|(call, _)| *call))
            .output()
            .unwrap();
        std::fs::remove_dir_all(&dir).unwrap();
        let err = String::from_utf8_lossy(&out.stderr);
        assert!(out.status.success(), "{err}");
        let got = String::from_utf8(out.stdout).unwrap();
        let got: Vec<(&str, &str)> = calls.iter().map(|c| c.0).zip(got.lines()).collect();
        assert_eq!(got, calls, "inlined: {inlined}");
    }
}

#[test]
fn a_declared_exception_is_caught_as_an_error() {
    answers(
        RAISES,
        &[
            ("taken KeyError", "true true true false"),
            ("taken RuntimeError", "true true false false"),
            // A subclass of a declared class.
            ("taken NotImplementedError", "true true false false"),
            ("taken zip", "true true false false"),
            ("taken os", "true true false false"),
            ("bare KeyError", "bare"),
            ("last KeyError", "finally then caught"),
            ("only KeyError", "! itself True"),
            ("loop KeyError", "0true1true2true"),
            ("deep KeyError 4", "2true"),
            ("method zip", "true"),
            ("opened KeyError", "true"),
            ("shadow KeyError", "true"),
            ("through KeyError", "true"),
            ("own KeyError", "own true"),
            ("kept KeyError", "true true"),
        ],
    );
}

/// The caught value is the host's own object; its words are not JavaScript's, so reading them stays refused.
#[test]
fn the_caught_value_is_the_hosts_exception() {
    let read = |what: &str| format!("! TypeError crabpot: {what}");
    let (message, name, text) = (
        read("reading 'message' of a Python exception is outside the subset"),
        read("reading 'name' of a Python exception is outside the subset"),
        read("String() of KeyError is outside the subset"),
    );
    answers(
        RAISES,
        &[
            ("again KeyError", "! itself True"),
            ("twice KeyError", "true true"),
            ("cause KeyError", "true"),
            ("code KeyError", "undefined"),
            ("code os", "ENOENT"),
            ("message KeyError", &message),
            ("name KeyError", &name),
            ("text KeyError", &text),
        ],
    );
}

/// What a handler throws keeps the host's exception for a Python caller, as `raise ... from None` in its handler does.
#[test]
fn a_throw_in_the_handler_is_over_the_hosts_exception() {
    answers(
        RAISES,
        &[
            ("over KeyError", "! _JsError over over True True None"),
            ("inner KeyError", "! _JsError inner"),
            ("after KeyError", "! _JsError after"),
        ],
    );
}

#[test]
fn everything_else_stays_loud() {
    answers(
        RAISES,
        &[
            ("taken ValueError", "! itself True"),
            ("bare TypeError", "! itself True"),
            (
                "bare refusal",
                "! TypeError crabpot: String() of KeyError is outside the subset",
            ),
            // A RuntimeError in Python, never one a row can mean.
            ("bare RecursionError", "! itself True"),
            ("bare MemoryError", "! itself True"),
            ("bare KeyboardInterrupt", "! itself True"),
            ("bare SystemExit", "! itself True"),
            ("bare GeneratorExit", "! itself True"),
            ("undeclared KeyError", "! itself False"),
            // Out of the compiled callback of a declared function, which is not that function's own.
            ("callback KeyError", "! itself False"),
            ("undeclared os", "taken"),
        ],
    );
}

#[test]
fn without_a_declaration_nothing_changes() {
    let options = options(&rows(""), Some("._crabpot_runtime")).unwrap();
    let modules = crabpot::compile_modules(&[("src/main.ts", SOURCE)], &options).unwrap();
    for name in ["_JS_HOST_RAISES", "_js_over", "_js_host_raised"] {
        assert!(!modules[0].code.contains(name), "{name}");
    }
    answers(
        "",
        &[
            ("bare KeyError", "! itself True"),
            ("bare os", "bare"),
            ("taken os", "true true false false"),
            ("over os", "! _JsError over"),
        ],
    );
}

#[test]
fn a_row_cannot_declare_what_a_catch_must_not_take() {
    for name in [
        "Exception",
        "BaseException",
        "TypeError",
        "AttributeError",
        "NameError",
        "AssertionError",
        "ImportError",
        "RecursionError",
        "MemoryError",
        "StopIteration",
        "KeyboardInterrupt",
        "SystemExit",
        "GeneratorExit",
        "asyncio.CancelledError",
        "builtins.Exception",
        "KeyErorr",
    ] {
        let err = options(&rows(&format!("raises = [\"{name}\"]")), None).err();
        let err = err.unwrap_or_else(|| panic!("{name} is accepted"));
        assert!(err.contains("a compiled catch never takes it"), "{err}");
    }
    for name in ["", "a b", "zipfile.", "1x"] {
        let err = options(&rows(&format!("raises = [\"{name}\"]")), None).err();
        assert!(err.unwrap().contains("is no exception class's name"));
    }
    let constant = "adapter_source = \"adapters.py\"\n[[adapter]]\nmodule = \"src/io.ts\"\nname = \"LAST\"\npy_name = \"LAST\"\nkind = \"constant\"\nraises = [\"KeyError\"]\nwhy = \"a test row\"\n";
    let err = options(constant, None).err().unwrap();
    assert!(err.contains("raises needs a function or a class"), "{err}");
}
