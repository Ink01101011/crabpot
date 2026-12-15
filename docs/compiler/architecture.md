# Architecture

CrabPot is a **single Rust crate** with a library and CLI at repository root. A workspace is unnecessary until there are independently versioned crates.

| Component | Responsibility |
|---|---|
| `src/main.rs`, `src/cli.rs` | executable, arguments, input/output, exit status |
| `src/lib.rs` | parse, compile and coordinate modules |
| `src/lower.rs`, `src/types.rs` | AST lowering and conservative type facts |
| `src/pyfmt.rs` | emitted Python formatting |
| `src/host.rs`, `src/adapters.rs` | optional generic host contract |
| `python/crabpot/runtime.py` | standard-library Python helpers embedded by default |
| `tests/` | refusal, semantics, generic adapter and distribution tests |
| `packages/`, `scripts/` | distribution assembly and validation, not compiler dependencies |

The parser is OXC. Only the documented subset is lowered; unsupported syntax is a diagnostic, never a speculative translation. Node is the semantic oracle for the fixtures. No consuming application is needed to build the compiler or run its tests.

The source tree is the development package for 0.1.0. Cargo publication is intentionally disabled; npm/native artifact distribution remains gated.
