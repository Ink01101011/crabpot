# Infrastructure audit — 0.1.0

Status: standalone compiler imported and root crate established; remaining release infrastructure evidence is incomplete. Static review of release branch README, roadmap, licensing, delivery, local CI and archive scripts, plus known packaging implementation from PRs 9–14 and 16. No fresh execution evidence.

## Open findings / release blockers

- P0: compiler exists; no verified release binary provenance; staging accepts arbitrary nonempty bytes and release-plan only checks names/metadata. Bind exact source commit, target, binary format/version and artifact hashes; reject fixtures by provenance.
- P0: exact verified tarballs are discarded by verification; preserve and publish the same approved bytes. No trusted publishing workflow enabled; verify registry ownership and protected environment first.
- P0: upstream and dependency notices not included in archive/npm packaging; complete inventory and enforce notice inclusion before distribution.
- P1: npm lockfile absent; generate and commit, validate npm ci and hooks. Pin Rust toolchain and audit tools after upstream dependency requirements known.
- P1: execute quick/full checks, package manager harness and native matrix; record versions and logs. Local overrides do not prove registry optional dependency resolution. Test clean no-Rust consumers and Windows paths; Yarn PnP unsupported by harness.
- P1: local hooks can be bypassed and check working tree rather than staged snapshot; release gate must independently validate exact commit. Manual workflow availability depends on default branch. Do not enable automatic Actions without approval.
- P1: archive metadata is not normalized; reproducibility and Linux glibc baseline unverified. Archive assertions can be disabled by Python optimization; replace with explicit errors before release.
- P2: duplicated target matrices across scripts/workflows may drift; consolidate after compiler import.

## Evidence checklist

- [ ] npm lockfile and npm ci/hook execution
- [ ] local quick/full and negative tests on supported hosts
- [ ] native compiler tests and pinned toolchain
- [ ] real binary provenance and exact tarball hashes
- [ ] npm/pnpm/Yarn registry-backed clean installs without Rust
- [ ] dependency inventory and shipped notices
- [ ] registry ownership, protected environment and approved publishing plan
- [ ] reproducibility, glibc baseline and supported platform evidence

No publication or automatic workflow activation is authorized by this audit. See compiler-import.md for extraction gates.
