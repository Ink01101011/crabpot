//! J105-GY3: "used before a binding it reads" and its neighbours compare bindings, not spellings. The fixture's
//! expected text is what Node v26.13.0 prints for the same file.
mod b3_support;

#[test]
fn a_name_that_is_not_the_later_binding_is_no_early_read() {
    let got = b3_support::run(
        "gy3-hoisted",
        &[(
            "src/hoisted_reads.ts",
            include_str!("fixtures/gy3/hoisted_reads.ts"),
        )],
        "hoisted_reads",
    );
    assert_eq!(got, include_str!("fixtures/gy3/hoisted_reads.node.txt"));
}

/// Each body reads the `k` that is declared after the call (Node: ReferenceError), some beside a `k` of their own.
#[test]
fn a_really_early_read_is_still_refused() {
    for body in [
        "return k;",
        "return typeof k;",
        "k = 2; return 1;",
        "return { k };",
        "return { [k]: 1 };",
        "const o = { k: 1 }; return o.k + k;",
        "{ const k = 1; if (k > 5) return 0; } return k;",
        "for (const k of [1]) a.push(k); return k;",
        "try { throw 1; } catch (k) { a.push(k); } return k;",
        "const g = (k: any) => k; return g(1) + k;",
        "const o = { [k](k: any) { return k; } }; return o;",
        "class A { m(k: any) { return k; } } return new A().m(1) + k;",
        "switch (3 as any) { case 2, k: return 1; } return 2;",
    ] {
        let src = format!(
            "export function probe(): string {{ const a: any[] = []; a.push(f()); function f(): any {{ {body} }} let k: any = 1; a.push(k); return JSON.stringify(a); }}\n"
        );
        b3_support::refused(
            &[("src/a.ts", &src)],
            "function declaration used before a binding it reads is initialized (k)",
        );
    }
}

#[test]
fn a_clause_that_names_the_declaration_of_another_is_still_refused() {
    for other in ["case 2: return kind;", "case 2, kind: return 5;"] {
        let src = format!(
            "export function probe(t: any): any {{ switch (t) {{ case 1: const kind = 3; return kind; {other} default: return 0; }} }}\n"
        );
        b3_support::refused(
            &[("src/a.ts", &src)],
            "declaration shared by the clauses of a switch",
        );
    }
}
