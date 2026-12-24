//! J105-EV3: what stopped zod-v4-core at run time, each in general: `tests/fixtures/ev3/<name>.ts` has a
//! `probe()`; the `.node.txt` beside it is Node v26.13.0's answer.
mod b3_support;

use std::path::Path;

fn text(name: &str) -> String {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/ev3");
    std::fs::read_to_string(dir.join(name)).unwrap()
}

/// In every layout: the runtime a module in one file, the shipped split one, and inside the program's own file.
fn agrees(name: &str) {
    let source = text(&format!("{name}.ts"));
    let path = format!("src/{name}.ts");
    for (layout, run) in [
        (
            "single",
            b3_support::try_run_single as fn(&str, &[(&str, &str)], &str) -> Result<String, String>,
        ),
        ("split", b3_support::try_run_split),
        ("inlined", b3_support::try_run_inlined),
    ] {
        let got = run(&format!("ev3-{name}"), &[(&path, &source)], name)
            .unwrap_or_else(|e| panic!("{name} ({layout}): {e}"));
        assert_eq!(
            got.trim_end(),
            text(&format!("{name}.node.txt")).trim_end(),
            "{name} ({layout})"
        );
    }
}

#[test]
fn an_underscore_key_on_an_instance() {
    agrees("underscore_key");
}

/// A `JSON.parse` answer whose name reaches a reflective write is an allocation site (rule P.2).
#[test]
fn a_parsed_object_given_a_descriptor() {
    agrees("json_parse_reflective");
}

/// A symbol property of a function, defined or written: read, `in`, `hasOwn`, listed, deleted.
#[test]
fn a_symbol_property_of_a_function() {
    agrees("function_symbol");
}

/// `Error.captureStackTrace` of an error that already has properties of its own.
#[test]
fn a_stack_captured_on_an_error_with_a_descriptor() {
    agrees("capture_side_record");
}

/// `p.value = []` filled out of order by a function that is given the index.
#[test]
fn a_list_in_a_property_written_past_its_end() {
    agrees("list_index_given");
}

/// An accessor defined on the prototype of a compiled class: instances read it, an own property shadows it, and
/// conversions ask it.
#[test]
fn an_accessor_defined_on_a_class_prototype() {
    agrees("prototype_accessor");
}

/// What the Python class cannot carry stops loudly: a field of the name in the class or one made later.
#[test]
fn a_field_under_a_prototype_accessor_is_loud() {
    let run = |body: &str| {
        let main = format!(
            "class A {{ x = 1; }}\nexport function probe(): string {{ const p = A.prototype; {body} }}\n"
        );
        b3_support::try_run("ev3-loud", &[("src/main.ts", &main)], "main")
    };
    for body in [
        "Object.defineProperty(p, 'x', { get() { return 9; } }); return String(new A().x);",
        "Object.defineProperty(p, 'y', { get() { return 9; } }); Object.defineProperty(p, 'q', { get() { return 8; } }); class D extends A { y = 4; } return String(new D().y);",
    ] {
        let error = run(body).unwrap_err();
        assert!(error.contains("is outside the subset"), "{error}");
    }
}

/// The text of an Error's own `stack` is not modelled: a read stops, with a side record too (`cause` makes one, so does
/// a descriptor), where it once answered `undefined`; a `stack` the program wrote is read.
#[test]
fn the_stack_of_an_error_with_a_side_record_is_loud() {
    let run = |body: &str| {
        let main = format!("export function probe(): string {{ {body} }}\n");
        b3_support::try_run("ev3-stack", &[("src/main.ts", &main)], "main")
    };
    for body in [
        "const e: any = new Error('x', { cause: 1 }); return String(e.stack ?? 'none');",
        "const e: any = new Error('x'); Object.defineProperty(e, 'zz', { value: 1 }); return typeof e.stack;",
        "class A extends Error { constructor(m: string) { super(m, { cause: 1 }); Error.captureStackTrace(this, A); } } const e: any = new A('x'); return typeof e.stack;",
        "const e: any = new Error('x', { cause: 1 }); const { stack } = e; return typeof stack;",
    ] {
        let error = run(body).unwrap_err();
        assert!(
            error.contains("reading an Error's 'stack' is outside the subset"),
            "{error}"
        );
    }
    let own = "const e: any = new Error('x', { cause: 1 }); e.stack = 'mine'; return e.stack + ' ' + e.cause;";
    assert_eq!(run(own).unwrap(), "mine 1\n");
}

/// The premise of `_js_ob_hidden`: the runtime's own attributes of an instance are named `_js_...` or like Python's
/// own (`__x__`), so any other `_` key is the program's.
#[test]
fn the_runtime_names_its_attributes_js() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("python/crabpot");
    let mut seen = 0;
    for file in std::fs::read_dir(dir).unwrap() {
        let path = file.unwrap().path();
        if path.extension().is_none_or(|e| e != "py") {
            continue;
        }
        let text = std::fs::read_to_string(&path).unwrap();
        for line in text.lines() {
            let line = line.trim();
            let named = [
                ".__setattr__(self, \"_",
                ".__setattr__(obj, \"_",
                ".__dict__[\"_",
            ];
            for name in named.iter().filter_map(|n| line.split_once(n)) {
                seen += 1;
                assert!(name.1.starts_with("js_"), "{}: {line}", path.display());
            }
        }
    }
    assert!(seen > 0);
}

/// A `function*` declaration read as a value answers a generator object that a loop left early ends.
#[test]
fn a_generator_declaration_held_as_a_value() {
    agrees("generator_declaration");
}

/// The same, read as a value by another module; one only called where it is iterated stays a Python generator.
#[test]
fn a_generator_declaration_of_another_module() {
    let lib = "export function* f(n: number) { yield n; yield n + 1; }\n";
    let main = "import { f } from './lib.ts';\nexport function probe(): string {\n  const w: any = f;\n  const it = w(3);\n  const r: any[] = [];\n  for (const x of it) {\n    r.push(x);\n    break;\n  }\n  r.push([...it].length);\n  return JSON.stringify(r);\n}\n";
    let files = [("src/lib.ts", lib), ("src/main.ts", main)];
    assert_eq!(
        b3_support::try_run("ev3-gen-import", &files, "main")
            .unwrap()
            .trim_end(),
        "[3,0]"
    );
    let direct = "function* f(n: number) { yield n; }\nexport function probe(): number {\n  return [...f(1)].length;\n}\n";
    let out = crabpot::compile(direct, "direct.ts", &crabpot::Options::default()).unwrap();
    assert!(!out.contains("def _js_ab_f("), "{out}");
}

/// `Object.getOwnPropertySymbols` of a value that holds none answers a new array, never the runtime's own value.
#[test]
fn no_symbols_is_an_array() {
    agrees("no_symbols");
}

/// Every reader of a function's own properties sees a symbol key: spread, a rest pattern, `Object.assign`, a bound and
/// an async function's.
#[test]
fn the_readers_of_a_symbol_property_of_a_function() {
    agrees("function_symbol_readers");
}

/// The premise of `_js_ob_fn_holder`: no reader but two looks for its well-known symbol on a function, so storing any
/// other stops loudly, by `=` and by a definition; `Symbol.hasInstance` by `=` too (read-only in JS).
#[test]
fn a_well_known_symbol_of_a_function_is_loud() {
    let mut loud = Vec::new();
    for name in [
        "asyncIterator",
        "hasInstance",
        "isConcatSpreadable",
        "iterator",
        "match",
        "matchAll",
        "replace",
        "search",
        "species",
        "split",
        "toPrimitive",
        "unscopables",
    ] {
        loud.push(format!("f[Symbol.{name}] = 1;"));
        if name != "hasInstance" {
            loud.push(format!(
                "Object.defineProperty(f, Symbol.{name}, {{ value: 1 }});"
            ));
        }
    }
    for write in loud {
        let main = format!(
            "export function probe(): string {{\n  const f: any = () => 1;\n  {write}\n  return 'stored';\n}}\n"
        );
        let error = b3_support::try_run_split("ev3-well-known", &[("src/main.ts", &main)], "main")
            .expect_err(&write);
        assert!(error.contains("crabpot: "), "{write} {error}");
    }
}

/// The object of a call of a module's generator is an instance of it; what cannot be told is loud.
#[test]
fn an_instance_of_a_generator_function() {
    agrees("generator_instanceof");
}
