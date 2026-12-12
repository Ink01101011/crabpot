# Compiler import checklist

Upstream: Ink01101011/bantamkit, release/1.0.0, tools/ts2py*. Destination: CrabPot release/0.1.0. Wait for explicit upstream readiness and import authorization; do not modify upstream.

- [ ] Record exact upstream commit and enumerate compiler paths, tests, fixtures, runtime, build scripts and licenses.
- [ ] Determine dependency closure and preserve applicable history and notices; document extraction method and provenance.
- [ ] Establish standalone Cargo workspace, locked dependencies, pinned toolchain and crabpot CLI contract; remove bantamkit-specific assumptions.
- [ ] Preserve semantic parity and run upstream fixtures before and after extraction; document unsupported syntax and failures.
- [ ] Audit runtime embedding, generated output licensing and third-party obligations.
- [ ] Validate native builds, packaging and clean installation using real compiler artifacts.
- [ ] Review all infrastructure-audit.md gates before publication.

The compiler is not imported by this change. CrabPot becomes the standalone source of truth after extraction; upstream consumer changes require separate authorization.
