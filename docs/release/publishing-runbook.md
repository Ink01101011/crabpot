# Publishing runbook (not enabled)

npm is the intended primary registry. Names crabpot and @crabpot are candidates only. Confirm ownership, scope permissions and existing versions with npm view and authenticated registry administration. A 404 is not ownership proof. crates.io and Python runtime distribution remain separate.

Run node scripts/release-plan.cjs STAGING VERSION NAME @SCOPE NEW_VERIFIED_DIR to verify staged packages and print the intended order. The new directory retains exact verified tarballs and verified-tarballs.json with SHA256 and SHA512 integrity. Recheck hashes immediately before any future publication. This is a local preflight, not a registry availability check or authorization to publish. It does not establish binary provenance.

Before enabling publication:
- Import the actual compiler; pin toolchain; commit lockfiles; pass native and no-Rust consumer tests.
- Approve exact package names, version, source commit, native artifact hashes and final tarball hashes. Preserve the exact verified tarballs; do not repack during publishing.
- Bootstrap each npm package under the approved owner using a separately authorized initial publication. Configure trusted publisher for the exact repository, workflow filename and protected environment. Confirm current npm CLI/OIDC requirements before activation.
- Use a manual workflow with contents: read and id-token: write only in the protected publishing job. Require reviewer approval, restrict release refs, and serialize publishing. Never accept arbitrary artifact URLs or publish from PR code. Verify provenance and artifact identity.
- Check every name/version against the registry before writing. Abort on existing versions or ambiguous registry/network errors. Publish platform packages first, verify each exact version and integrity, then publish launcher. Use next for prereleases; latest for stable only after approval.
- On partial failure stop; record published versions and integrity. Do not overwrite or automatically unpublish. Resume only with explicit approval and verified matching existing artifacts, or use a new version.

No publishing workflow is enabled yet: registry ownership, real artifacts, protected environment and exact-tarball handoff are missing. Do not add tokens to the repository. Manual GitHub Actions builds remain optional; local checks remain the default.

## Fail-closed release gate

The release-plan command and local/native delivery paths intentionally fail until authenticated provenance, audited notices and approval integration are implemented. Staging and fixture verification remain available for development only. `release-gate.cjs` provides staged native header/hash checks and approved-manifest digest revalidation; an independently trusted digest is required. `bundle-notices.cjs SOURCE NEW_OUTPUT INVENTORY_JSON` prepares a flat bundle of inventoried .txt files with SHA256 checks; it does not yet insert notices into distributions. No bypass flag or publishing action is provided.
