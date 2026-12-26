//! A program twice as long costs the compiler about twice the work. The work is counted in bytes asked of the
//! allocator, not in time, so the answer is the same on a busy machine.

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

struct Counting;

thread_local! {
    static ASKED: Cell<u64> = const { Cell::new(0) };
}

fn count(size: usize) {
    // A thread that ends has no counter any more.
    let _ = ASKED.try_with(|asked| asked.set(asked.get() + size as u64));
}

// SAFETY: every call goes to the system allocator as it came; the counter allocates nothing.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        count(layout.size());
        unsafe { System.alloc(layout) }
    }

    unsafe fn dealloc(&self, at: *mut u8, layout: Layout) {
        unsafe { System.dealloc(at, layout) }
    }

    unsafe fn realloc(&self, at: *mut u8, layout: Layout, size: usize) -> *mut u8 {
        count(size.saturating_sub(layout.size()));
        unsafe { System.realloc(at, layout, size) }
    }
}

#[global_allocator]
static ALLOCATOR: Counting = Counting;

/// The bytes a compile of `source` asks for.
fn work(source: &str) -> u64 {
    let options = crabpot::Options {
        runtime_module: Some("._crabpot_runtime".to_string()),
        ..crabpot::Options::default()
    };
    let before = ASKED.with(Cell::get);
    let compiled = crabpot::compile_modules(&[("src/main.ts", source)], &options);
    if let Err(lines) = compiled {
        panic!("refused:\n{}", lines.join("\n"));
    }
    ASKED.with(Cell::get) - before
}

/// `head`, then `line` for each number below `n` (`#` is the number, `@` the next one), then `tail`.
fn program(head: &str, line: &str, tail: &str, n: usize) -> String {
    let lines = (0..n).map(|i| {
        let next = (i + 1) % n;
        line.replace('#', &i.to_string())
            .replace('@', &next.to_string())
    });
    format!("{head}{}{tail}", lines.collect::<String>())
}

fn grows_evenly(forms: &[(&str, &str, &str, &str)]) {
    let n = 400;
    let mut bad = Vec::new();
    for (form, head, line, tail) in forms {
        let [short, long] = [n, 2 * n].map(|n| work(&program(head, line, tail, n)));
        let ratio = long as f64 / short as f64;
        if ratio > 2.3 {
            bad.push(format!(
                "{form}: {ratio:.2} times the work ({short}, {long})"
            ));
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

#[test]
fn many_items_of_a_module() {
    grows_evenly(&[
        (
            "functions",
            "",
            "export function f#(a: number) { const b = a + #; return b; }\n",
            "",
        ),
        (
            "calls",
            "",
            "export function f#(a: number): number { return a > 0 ? f@(a - 1) : 0; }\n",
            "",
        ),
        (
            "comments",
            "",
            "/** doc # */\nexport function f#() {} // t\n",
            "",
        ),
        (
            "one line",
            "",
            "export function f#(a: number) { return a + #; } ",
            "",
        ),
        (
            "arrows",
            "",
            "export const f# = (a: number) => a + #;\n",
            "",
        ),
        ("variables", "", "let v# = #;\n", "export const x = v0;"),
        ("exports", "", "export { v# };\nlet v# = #;\n", ""),
        (
            "classes",
            "",
            "class C# { x = #; m() { return this.x; } }\n",
            "export const x = new C0().m();",
        ),
        (
            "subclasses",
            "class B { m() { return 1; } }\n",
            "class C# extends B { x = #; m() { return super.m() + this.x; } }\n",
            "export const x = new C0().m();",
        ),
        ("array", "export const x = [", "#, ", "];"),
    ]);
}

#[test]
fn many_statements_of_a_function() {
    let f = "export function g(xs: number[]) { let a = 0;\n";
    let end = "return a; }";
    grows_evenly(&[
        ("closures", f, "const h# = () => { a += #; }; h#();\n", end),
        (
            "closures' own variables",
            f,
            "let v# = 0; const h# = () => { v#++; }; h#();\n",
            end,
        ),
        (
            "inner functions",
            f,
            "function h#(): unknown { a += #; return h@; }\n",
            end,
        ),
        ("callbacks", f, "xs.forEach((x) => { a += x * #; });\n", end),
        ("loops", f, "for (const x of xs) { a += x * #; }\n", end),
        (
            "branches",
            f,
            "if (a > #) { a += 1; } else { a -= 1; }\n",
            end,
        ),
        ("blocks", f, "{ const q = a + #; a = q * 2; }\n", end),
    ]);
}

#[test]
fn many_members_of_a_class_or_object() {
    let class = "export class C { x = 0;\n";
    grows_evenly(&[
        ("methods", class, "m#() { return this.m@(); }\n", "}"),
        (
            "statics",
            class,
            "static s# = #; static m#() { return C.s#; }\n",
            "}",
        ),
        (
            "accessors",
            class,
            "get p#() { return this.x; } set p#(v) { this.x = v; }\n",
            "}",
        ),
        (
            "object's functions",
            "export const x = {",
            "k#() { return #; },\n",
            "};",
        ),
    ]);
}
