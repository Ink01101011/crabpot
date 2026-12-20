//! Generated typed bodies must not collide when a public function delegates to a
//! private function with the same stem. Source-name folding remains fail-closed.
use std::process::Command;

fn check_parity(name: &str, source: &str, expected: &[u8]) {
    let options = crabpot::Options::default();
    let generated = crabpot::compile(source, "probe.ts", &options)
        .unwrap_or_else(|e| panic!("{}", e.join("\n")));
    assert_eq!(
        generated,
        crabpot::compile(source, "probe.ts", &options).unwrap()
    );
    let dir =
        std::env::temp_dir().join(format!("crabpot-typed-name-{name}-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("probe.ts"), source).unwrap();
    std::fs::write(dir.join("probe.py"), generated).unwrap();
    let node = Command::new("node")
        .current_dir(&dir)
        .args([
            "--input-type=module",
            "-e",
            "import {probe} from './probe.ts'; console.log(probe('a'));",
        ])
        .output()
        .unwrap();
    let py = Command::new(std::env::var("CRABPOT_PYTHON").unwrap_or_else(|_| "python3".into()))
        .current_dir(&dir)
        .args(["-c", "from probe import probe; print(probe('a'))"])
        .output()
        .unwrap();
    std::fs::remove_dir_all(dir).unwrap();
    assert!(
        node.status.success(),
        "{}",
        String::from_utf8_lossy(&node.stderr)
    );
    assert!(
        py.status.success(),
        "{}",
        String::from_utf8_lossy(&py.stderr)
    );
    assert_eq!(node.stdout, py.stdout);
    assert_eq!(node.stdout, expected);
}

#[test]
fn private_and_public_typed_bodies_match_node() {
    let source = r#"
export function rank(x: number): number { return _rank(x); }
function _rank(x: number): number { return x + 1; }
export function probe(value: unknown): string {
    return JSON.stringify([rank(5), _rank(value as number)]);
}
"#;
    check_parity("twins", source, b"[6,\"a1\"]\n");
}

#[test]
fn module_binding_keeps_its_name_when_it_matches_a_typed_body_name() {
    let source = r#"
export function rank(x: number): number { return x + 1; }
const _rank__typed = 100;
function _rank(x: number): number { return x + 2; }
export function probe(value: unknown): string {
    return JSON.stringify([rank(5), _rank(value as number), _rank__typed]);
}
"#;
    check_parity("source-binding", source, b"[6,\"a2\",100]\n");
}

#[test]
fn source_names_that_fold_together_are_still_refused() {
    let source = "export function fooBar(x: number): number {return x;}\nexport function foo_bar(x: number): number {return x;}";
    let errors = crabpot::compile(source, "probe.ts", &crabpot::Options::default())
        .expect_err("source collision must stay refused");
    assert!(errors.iter().any(|e| e.contains("name collision")));
}
