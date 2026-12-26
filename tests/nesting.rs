//! How deep a program nests: what CPython loads compiles and answers as in Node, what it would not load is refused with
//! a line, and nothing ends the compiler itself.
mod b3_support;

/// A program that nests `n` deep.
type Form = fn(usize) -> String;

fn wrap(before: &str, middle: &str, after: &str, n: usize) -> String {
    format!("{}{middle}{}", before.repeat(n), after.repeat(n))
}

fn value(expression: &str) -> String {
    format!(
        "function f(a: any): any {{ return a; }}\nlet a: any = 1;\nexport const x = {expression};\n"
    )
}

fn body(statement: &str) -> String {
    format!("export function g(a: any): any {{ {statement} return a; }}\n")
}

/// Every kind of nesting the grammar has.
const FORMS: &[(&str, Form)] = &[
    ("parentheses", |n| value(&wrap("(", "1", ")", n))),
    ("arrays", |n| value(&wrap("[", "", "]", n))),
    ("objects", |n| value(&wrap("{a:", "1", "}", n))),
    ("spreads", |n| value(&wrap("[...", "[]", "]", n))),
    ("sums", |n| value(&wrap("a+", "1", "", n))),
    ("signs", |n| value(&wrap("- ", "a", "", n))),
    ("negations", |n| value(&wrap("!", "a", "", n))),
    ("typeof", |n| value(&wrap("typeof ", "a", "", n))),
    ("powers", |n| value(&wrap("a**", "1", "", n))),
    ("comparisons", |n| value(&wrap("a===", "1", "", n))),
    ("logic", |n| value(&wrap("a&&", "1", "", n))),
    ("defaults", |n| value(&wrap("a??", "1", "", n))),
    ("conditions", |n| value(&wrap("a?1:", "2", "", n))),
    ("conditions in conditions", |n| {
        value(&wrap("a?", "2", ":1", n))
    }),
    ("assignments", |n| value(&wrap("a=", "1", "", n))),
    ("commas", |n| {
        value(&format!("({})", wrap("a,", "1", "", n)))
    }),
    ("calls", |n| value(&wrap("f(", "1", ")", n))),
    ("calls of calls", |n| value(&wrap("", "f", "(f)", n))),
    ("members", |n| value(&wrap("", "a", ".b", n))),
    ("optional members", |n| value(&wrap("", "a", "?.b", n))),
    ("indexes", |n| value(&wrap("a[", "0", "]", n))),
    ("method calls", |n| {
        value(&wrap("", "[1]", ".concat([1])", n))
    }),
    ("constructors", |n| value(&wrap("new Map(", "", ")", n))),
    ("templates", |n| value(&wrap("`${", "a", "}`", n))),
    ("arrows", |n| value(&wrap("()=>", "1", "", n))),
    ("arrows with a body", |n| {
        value(&wrap("()=>{return ", "1", "}", n))
    }),
    ("callbacks", |n| value(&wrap("[1].map(()=>", "1", ")", n))),
    ("function expressions", |n| {
        value(&wrap("(function(){return ", "1", "})()", n))
    }),
    ("class expressions", |n| {
        value(&wrap("class{m(){return ", "1", "}}", n))
    }),
    ("casts", |n| value(&wrap("", "a", " as any", n))),
    ("blocks", |n| body(&wrap("{", "a=2;", "}", n))),
    ("branches", |n| body(&wrap("if(a){", "a=2;", "}", n))),
    ("branches without a block", |n| {
        body(&wrap("if(a)", "a=2;", "", n))
    }),
    ("else if", |n| {
        body(&wrap("if(a==2){a=1;}else ", "{a=3;}", "", n))
    }),
    ("while", |n| body(&wrap("while(a<1){", "a++;", "}", n))),
    ("do", |n| body(&wrap("do{", "a++;", "}while(a<1);", n))),
    ("for", |n| body(&wrap("for(;a<1;){", "a++;", "}", n))),
    ("try", |n| body(&wrap("try{", "a++;", "}catch{}", n))),
    ("catch", |n| body(&wrap("try{a--;}catch{", "a++;", "}", n))),
    ("finally", |n| {
        body(&wrap("try{", "a++;", "}finally{a--;}", n))
    }),
    ("switch", |n| {
        body(&wrap("switch(a){case 1:", "a++;", "}", n))
    }),
    ("await", |n| {
        format!(
            "export async function g() {{ return {}; }}\n",
            wrap("await ", "1", "", n)
        )
    }),
    ("patterns", |n| {
        body(&format!("const {} = a;", wrap("{a:", "b", "}", n)))
    }),
    ("array patterns", |n| {
        body(&format!("const {} = a;", wrap("[", "b", "]", n)))
    }),
    ("types", |n| {
        format!("export type T = {};\n", wrap("Array<", "1", ">", n))
    }),
    ("array types", |n| {
        format!("export type T = {};\n", wrap("", "1", "[]", n))
    }),
    ("object types", |n| {
        format!("export type T = {};\n", wrap("{a:", "1", "}", n))
    }),
    ("function types", |n| {
        format!("export type T = {};\n", wrap("()=>", "1", "", n))
    }),
    ("conditional types", |n| {
        format!("export type T = {};\n", wrap("1 extends 2?3:", "1", "", n))
    }),
];

fn compile(source: &str) -> Result<String, Vec<String>> {
    crabpot::compile(source, "src/main.ts", &b3_support::options())
}

/// A thousand deep is an answer: Python, or a refusal that names a line.
#[test]
fn a_deep_program_is_compiled_or_refused() {
    for (form, program) in FORMS {
        if let Err(lines) = compile(&program(1_000)) {
            for line in lines {
                let place = line
                    .strip_prefix("src/main.ts:")
                    .and_then(|l| l.split(':').next());
                let at = place.and_then(|l| l.parse::<usize>().ok());
                assert!(at.is_some_and(|l| l > 0), "{form}: {line}");
                assert!(line.contains(": unsupported "), "{form}: {line}");
            }
        }
    }
}

/// What no reader of the compiler could hold is refused before it is read.
#[test]
fn a_source_too_deep_to_read_is_refused() {
    let deepest = value(&wrap("(", "1", ")", 10_001));
    let refused = compile(&deepest).unwrap_err();
    let [line] = &refused[..] else {
        panic!("one line: {refused:?}");
    };
    // The innermost bracket, on the third line.
    let at = "src/main.ts:3:10018: unsupported nesting deeper than 10000 brackets: (1)";
    assert!(line.starts_with(at), "{line}");
    for (form, program) in FORMS {
        let Err(lines) = compile(&program(200_001)) else {
            // Items of a list, one behind the other, nest nothing.
            assert_eq!(*form, "commas");
            continue;
        };
        assert_eq!(lines.len(), 1, "{form}");
        assert!(
            lines[0].contains(": unsupported nesting deeper than "),
            "{form}: {}",
            lines[0]
        );
    }
}

/// A long program is no deep one, however its statements end.
#[test]
fn a_long_program_is_not_deep() {
    for line in [
        "a = a + 1\n",
        "f(a)\n",
        "if (a) { a = 2 }\n",
        "a = `${a}` // (((\n",
        "a = /[(/]\\(/.test('((')\n",
        "a = a / 2; a = a / 3\n",
    ] {
        let source = body(&format!("\n{}", line.repeat(60_000 / line.len())));
        let source = format!("function f(a: any): any {{ return a }}\n{source}");
        assert!(compile(&source).is_ok(), "{line}");
    }
}

/// The last depth that compiles, below `hi`.
fn deepest(program: Form, hi: usize) -> usize {
    let (mut works, mut fails) = (0, hi);
    while fails - works > 1 {
        let middle = usize::midpoint(works, fails);
        if compile(&program(middle)).is_ok() {
            works = middle;
        } else {
            fails = middle;
        }
    }
    works
}

/// The deepest program of each kind that compiles is one that Python loads.
#[test]
fn what_compiles_loads() {
    let mut depths = Vec::new();
    for (form, program) in FORMS {
        let n = deepest(*program, 260);
        let source = format!(
            "{}export function probe() {{ return 'loaded'; }}\n",
            program(n)
        );
        // A value may fail as in Node (`a.b.b` of a number); the file must load.
        let ran = b3_support::try_run_split("nesting", &[("src/deep.ts", &source)], "deep");
        let unread = [
            "SyntaxError",
            "IndentationError",
            "RecursionError",
            "MemoryError",
        ];
        if let Err(stderr) = ran {
            let last = stderr.lines().last().unwrap_or_default();
            assert!(
                !unread.iter().any(|e| last.starts_with(e)),
                "{form} at {n}: {last}"
            );
        }
        depths.push((*form, n));
    }
    let depth = |form: &str| depths.iter().find(|(f, _)| *f == form).unwrap().1;
    // No less than what Python reads.
    assert!(
        depth("arrays") >= 198 && depth("calls") >= 198,
        "{depths:?}"
    );
    assert!(
        depth("branches") >= 97 && depth("arrows with a body") >= 97,
        "{depths:?}"
    );
    assert!(depth("while") >= 20 && depth("try") >= 19, "{depths:?}");
    assert_eq!(depth("sums"), 200, "{depths:?}");
    assert_eq!(depth("blocks"), 259, "{depths:?}");
}

/// A TypeScript file the host names is parsed as well, whatever the program that imports it looks like.
#[test]
fn a_deep_module_of_the_host_is_read_or_refused() {
    let dir = std::env::temp_dir().join(format!("crabpot-nesting-host-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let io = dir.join("io.ts");
    let row = "py_name = \"f\"\nkind = \"function\"\nwhy = \"test\"\n";
    std::fs::write(dir.join("adapters.py"), "def f():\n    return 1\n").unwrap();
    let host = format!(
        "adapter_source = \"adapters.py\"\n[[adapter]]\nmodule = {io:?}\nname = \"f\"\n{row}"
    );
    let options = crabpot::Options {
        host: std::sync::Arc::new(crabpot::host::Host::parse(&host, &dir).unwrap()),
        ..crabpot::Options::default()
    };
    let compile = |n| {
        let deep = wrap("(", "1", ")", n);
        std::fs::write(
            &io,
            format!("export function f(): any {{ return {deep}; }}\n"),
        )
        .unwrap();
        crabpot::compile_modules(&[("src/main.ts", "export const x = 1;\n")], &options)
    };
    let read = compile(5_000).map(|_| ());
    let refused = compile(10_001).map(|_| ());
    std::fs::remove_dir_all(&dir).unwrap();
    assert_eq!(read, Ok(()));
    let lines = refused.unwrap_err();
    assert!(
        lines.len() == 1
            && lines[0].contains("io.ts:1:")
            && lines[0].contains("unsupported nesting deeper than 10000 brackets"),
        "{lines:?}"
    );
}
