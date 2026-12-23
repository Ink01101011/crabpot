//! J105-CPU: the reflective pre-pass (`compile_modules`, J105-RF2's first guess of the promotion
//! plan) changes how long a compile takes, never what it emits. A module whose text names a
//! reflective write is lowered by the pre-pass; when the guess is the empty plan, the first pass
//! takes that lowering instead of lowering the module again. These units compile to the same code
//! whether or not a comment puts a module through the pre-pass.

const LIB: &str = r#"export interface Point { x: number; y: number }
export function scale(p: Point, k: number): Point {
  return { x: p.x * k, y: p.y * k };
}
export function sum(xs: number[]): number {
  let t = 0;
  for (const x of xs) t += x;
  return t;
}
export class Bag {
  items: string[] = [];
  add(s: string): number { this.items.push(s); return this.items.length; }
}
"#;

const MAIN: &str = r#"import { scale, sum, Bag } from './lib';
export function run(): string {
  const p = scale({ x: 1, y: 2 }, 3);
  const b = new Bag();
  b.add('a');
  const o = { total: sum([p.x, p.y]), n: b.add('b'), tags: ['x', 'y'] };
  return JSON.stringify(o);
}
"#;

/// The emitted code of each module, without its `# source-sha256:` line (the source differs).
fn code(lib: &str, main: &str) -> Vec<(String, String)> {
    let options = crabpot::Options {
        runtime_module: Some("._crabpot_runtime".to_string()),
        ..crabpot::Options::default()
    };
    crabpot::compile_modules(&[("src/lib.ts", lib), ("src/main.ts", main)], &options)
        .unwrap_or_else(|lines| panic!("refused:\n{}", lines.join("\n")))
        .into_iter()
        .map(|m| {
            let code: Vec<&str> = m
                .code
                .lines()
                .filter(|l| !l.starts_with("# source-sha256:"))
                .collect();
            (m.path, code.join("\n"))
        })
        .collect()
}

#[test]
fn a_module_the_pre_pass_lowered_emits_what_a_fresh_lowering_does() {
    let plain = code(LIB, MAIN);
    let mark = "// Object.defineProperty, Object.seal, Proxy: named in a comment only.\n";
    for (lib, main) in [
        (format!("{mark}{LIB}"), MAIN.to_string()),
        (LIB.to_string(), format!("{mark}{MAIN}")),
        (format!("{mark}{LIB}"), format!("{mark}{MAIN}")),
    ] {
        assert_eq!(code(&lib, &main), plain);
    }
}
