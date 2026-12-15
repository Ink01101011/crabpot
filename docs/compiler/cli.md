# CLI contract

```sh
crabpot --version
crabpot --help
crabpot examples/add.ts -o add.py
crabpot a.ts b.ts --out-dir existing-directory
crabpot --emit-runtime support.py
crabpot --emit-adapters adapters.py --config crabpot.toml
```

Single input uses `-o` / `--output`. Multiple inputs use `--out-dir` (create the directory first). One Python module is written per input stem. By default runtime helpers are embedded; `--runtime-module MODULE` imports an explicitly supplied module. `--adapter-module MODULE` customizes the generic adapter import. Optional `--config FILE` declares a generic host contract.

| Exit | Meaning |
|---|---|
| 0 | success |
| 1 | unsupported construct or syntax error |
| 2 | invalid invocation, configuration or I/O error |

Compiler diagnostics use `<path>:<line>:<col>: unsupported <construct>: <snippet>` on stderr (syntax errors report the parser message). Source line and column are one-based. Generated modules include a generator header and input SHA-256. Compiling the same input and options in the same checkout is deterministic. Unsupported constructs do not silently generate best-effort output.

A compile failure emits no compiled modules; explicit runtime/adapter emission is a separate requested output and may happen before compilation. Output paths must be writable. See [supported subset](subset.md).
