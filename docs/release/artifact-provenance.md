# Artifact provenance and integrity

This preparation does not attest any build. Native header validation checks format and architecture only; synthetic headers can pass. Tarball revalidation compares bytes to a local manifest, which is not a signature or trusted attestation.

## Build record contract

For each real compiler build, record schemaVersion (1), repository, full sourceCommit (40 hex), clean checkout status, target from config/platforms.json, compiler version, rustc and cargo versions, Cargo.lock SHA256, binary SHA256, build command and builder identity. Generate records from the actual build environment, not manually asserted metadata. Bind records to an independently approved commit and authenticated builder before trusting them. Reject fixture builds. Require native execution and compiler conformance tests.

## Release handoff

Run node scripts/revalidate-tarballs.cjs VERIFIED_DIR immediately before future publication. Compare the manifest digest against an independently approved digest and verify package identity and release version. Never regenerate approved tarballs. No publication is enabled.

## License gate

After import, replace the placeholder THIRD_PARTY_NOTICES.md with audited notices and full applicable license texts. Include these in all native/npm/Python artifacts and verify exact archive contents. Until inventory and packaging enforcement exist, publication remains blocked. Do not distribute the placeholder as evidence of compliance.

## Pending

Build record generation, authenticated provenance, integration of native header checks into real build/staging paths, notice bundling, independent manifest approval and native execution remain required. No compiler has been imported.
