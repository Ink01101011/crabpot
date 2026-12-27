# Build-time compiler integration (G3)

Crabpot is a generic build-time tool. The downstream ADLC architecture and policy live
in [ex-workflow's canonical index](https://github.com/Ink01101011/ex-workflow/issues/59);
host adapters belong to their host. This page connects existing compiler references
and evidence rather than defining a second orchestration engine.

## Start with a standalone project

Use the tested two-module example in
[crabpot as a pinned dependency](../release/pinned-dependency.md): it covers exact npm
and Cargo installation, `package-lock.json`, Python runtime hashes, offline builds,
entrypoint plus dependency inputs, expected output and a freshness check. Its released
version is 1.0.0. A `release/1.1.0` branch is a candidate: build it at an exact commit;
do not substitute an unpublished `crabpot@1.1.0` into installation commands.

The development reference is Rust 1.100.1, Node v26.13.0 and Python 3.11 or later.
The actual platform availability and limits are in the
[distribution matrix](../release/distribution.md) and
[versioning contract](../release/versioning.md): npm binaries cover macOS and
glibc Linux, arm64 and x64; Windows remains untested. Availability of a binary does
not prove every compiler case on that platform. This handoff's standalone calibration
was run on macOS arm64 and Python 3.12.13; other platforms were not replayed here.

The pinned guide's two TypeScript modules were also run in a clean temporary
project against the reference compiler at
`7dbf6dd3034af30ce65d2098f374a17de9679b20`, using the default emitted runtime:

```sh
crabpot src/main.ts src/money.ts --out-dir generated
python3.12 -B -m generated.main
node src/main.ts
```

Both executions printed `total: 6.5`. The
[standalone record](benchmarks/standalone.json) contains the command, actual compiler
binary hash, two source hashes and all 24 output-file hashes. This checks the source
build and generated example, not a new npm/PyPI installation or a downstream package.

Pass all value-import dependency inputs to one compiler call. Crabpot does not install
npm dependencies or discover an arbitrary project's dependency graph for you.
`--out-dir`, `--package-root` and repeatable `--package NAME=DIR` define output
layout and bare package mappings; the [CLI contract](../compiler/cli.md) is authoritative.
Keep a host's handwritten I/O adapters outside generated domain modules, declare them
through the [generic adapter contract](../compiler/adapters.md), and test that boundary.
Never repair generated domain logic by hand.

## Replaying the pinned ADLC dependency closure

The existing [B3 coverage record](b3-coverage.md) owns input pins, commands, hashes,
module layout, refusal boundaries and observed results. Its closure is 83 inputs from
ex-workflow's pure core/common, ex-flow and exsorted, staged with `git archive` and
checked against `tests/fixtures/b3_closure/inputs.sha256`. It contains no I/O adapters
and no async functions. It is not the entire downstream application.

Build Crabpot at the exact candidate SHA, then use local checkouts that contain the
three commits in B3's pin table:

```sh
cargo build --locked
python3.15 scripts/adlc-b3-closure.py \
  --ex-workflow /path/to/ex-workflow --ex-flow /path/to/ex-flow --exsorted /path/to/exsorted \
  --compiler target/debug/crabpot evidence
python3.15 scripts/adlc-b3-closure.py \
  --ex-workflow /path/to/ex-workflow --ex-flow /path/to/ex-flow --exsorted /path/to/exsorted \
  --compiler target/debug/crabpot parity
```

These commands require the pinned checkouts and the B3 record's Python/Node tools.
`evidence` checks input hashes, output coverage, imports, repeated compilation and
fail-closed diagnostics; `parity` compares the pinned 61-scenario driver to live Node.
Both must exit 0. Use `--keep <fresh directory>` to inspect the generated modules,
runtime and source sidecars. Keep the JSON reports with the candidate SHA and tool
versions. B3's historical counts and hashes apply to its recorded compiler SHA;
regenerate evidence for a new candidate rather than copy old hashes.

The historical closure was verified as described in B3; this handoff did not rerun
cross-repo inputs. For a standalone local check without those inputs, run the
[F2 calibration](benchmarks/README.md), which compiles existing generic fixtures,
checks Node/Python answers and verifies an unsupported-input diagnostic.

## Build and runtime boundaries

The following editable Mermaid source is the pipeline diagram:

```mermaid
flowchart LR
  subgraph Build["Build time"]
    TS["Canonical TypeScript + pinned dependency closure"] --> C["Pinned Crabpot compiler"]
    Config["Generic host adapter contract"] --> C
    C --> PY["Generated Python + source sidecars"]
    C --> RT["Emitted Python runtime or pinned runtime package"]
    PY --> Check["Node parity + provenance + package tests"]
    RT --> Check
  end
  subgraph Runtime["Python runtime"]
    Check --> Package["Python package: pure or mypyc compiled"]
    Host["Handwritten host I/O adapters"] --> Package
    Package --> Helpers["Matching Python runtime helpers"]
  end
```

Crabpot's Rust executable is not needed to run the Python package. Generated Python
does need its semantic helpers: embedded/emitted runtime files or an exactly matching
`crabpot-runtime` package. Native mypyc compilation is a separate downstream build;
a pure Python pass is not evidence of native parity.

Retain generated `# source-sha256:` headers and `*.crabpot-src.json` sidecars,
the exact compiler SHA/version and executable hash, input manifest/hash, `Cargo.lock`
or package lock, options, runtime package hash/version and emitted artifact hashes.
For package/test steps, follow the
[runtime packaging contract](../release/runtime-package.md), pinned dependency
freshness check, and the downstream package's tests. Do not duplicate host packaging
or claim its tests passed from a compiler-only result.

## Diagnostics and handoff limits

Exit 1 means unsupported syntax/constructs; exit 2 means invocation/configuration/I/O
failure. Preserve stderr with source line/column. A missing `--package` mapping,
an omitted dependency input, an incompatible Node version or a missing pinned checkout
is a setup failure to fix, not a reason to patch generated Python. Run-time
`outside the subset` messages require a minimized supported-input analysis.
The [subset and known limits](../compiler/subset.md) define the supported contract.

For regressions, provide the minimal TS inputs, compiler SHA/version and command,
Node/Python versions, diagnostic or expected/actual output, runtime mode and relevant
source/output hashes. Remove production data and credentials before reporting.

Crabpot B3 #27 and host B4
[#375](https://github.com/Ink01101011/bantamkit/issues/375) are closed upstream.
The [B4 evidence handoff](https://github.com/Ink01101011/bantamkit/issues/375#issuecomment-8102965004)
points to its compiler/runtime pin, provisioning and offline regeneration check; use
that host-owned contract for the host build. Their artifacts were not independently
replayed by this handoff. The integrated build
[F1 #68](https://github.com/Ink01101011/ex-workflow/issues/68) and evaluation
[F3 #69](https://github.com/Ink01101011/ex-workflow/issues/69) remain external
handoffs. F2 evaluator-only cases/acceptance and G3's verified full downstream
package build remain pending. These local docs do not close #28/#29 or authorize a
production release.
