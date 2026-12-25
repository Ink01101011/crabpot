//! ADLC B3 (#27), R2.4: a data property named like a builtin method, read as a value.
mod b3_support;

const SOURCE: &str = include_str!("fixtures/b3/t04_member_data.ts");
const NODE: &str = include_str!("fixtures/b3/t04_member_data.node.txt");

#[test]
fn answers_as_node() {
    let got = b3_support::run("t04", &[("src/t04.ts", SOURCE)], "t04");
    assert_eq!(got, NODE);
}

#[test]
fn array_methods_read_as_values_are_functions() {
    // J105-SZ2: an array's method is a value, one function for every array (Node 26.13.0's answers).
    let source = "export function f(xs: any): unknown { return xs.at; }\n\
export function g(xs: number[]): unknown { return xs.push; }\n\
export function probe(): string { return JSON.stringify([f([1]) === undefined, g([1]) === undefined, typeof g([2]), g([1]) === g([3])]); }\n";
    let got = b3_support::run("t04b", &[("src/t04b.ts", source)], "t04b");
    assert_eq!(got, "[false,false,\"function\",true]\n");
}

fn read_as_value_fails(name: &str, param: &str, arg: &str, method: &str) {
    let source = format!(
        "export function f(x: {param}): unknown {{ return x.{method}; }}\n\
export function probe(): string {{ return JSON.stringify(f({arg}) === undefined); }}\n"
    );
    let err = b3_support::try_run(name, &[(&format!("src/{name}.ts"), &source)], name).unwrap_err();
    assert!(
        err.contains(&format!(
            "reading the method '{method}' as a value is outside the subset"
        )),
        "{err}"
    );
}

#[test]
fn map_get_read_as_value_fails_at_run_time() {
    read_as_value_fails(
        "t04c",
        "Map<string, number>",
        "new Map<string, number>()",
        "get",
    );
}

#[test]
fn every_map_and_set_method_read_as_value_fails_at_run_time() {
    // A name missing in the runtime's table would answer `undefined` in silence.
    let map = [
        "set", "has", "delete", "clear", "forEach", "keys", "values", "entries",
    ];
    for (at, method) in map.iter().enumerate() {
        let name = format!("t04m{at}");
        read_as_value_fails(
            &name,
            "Map<string, number>",
            "new Map<string, number>()",
            method,
        );
    }
    let set = [
        "add", "has", "delete", "clear", "forEach", "keys", "values", "entries",
    ];
    for (at, method) in set.iter().enumerate() {
        let name = format!("t04s{at}");
        read_as_value_fails(&name, "Set<string>", "new Set<string>()", method);
    }
}

#[test]
fn string_slice_read_as_value_fails_at_run_time() {
    read_as_value_fails("t04d", "string", "\"abc\"", "slice");
}

#[test]
fn structural_get_answers_as_node() {
    // Node 26.13.0: `{ get(): number }` read as a value data properties read as values.
    let source = "interface D { get: number; slice: string }\n\
function f(d: D): unknown[] { return [d.get, d.slice]; }\n\
export function probe(): string { return JSON.stringify([f({ get: 1, slice: \"a\" }), f({ get: 2, slice: \"b\" })]); }\n";
    let got = b3_support::run("t04f", &[("src/t04f.ts", source)], "t04f");
    assert_eq!(got, "[[1,\"a\"],[2,\"b\"]]\n");
}
