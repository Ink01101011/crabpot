# Artifact provenance and integrity

What ties a published binary to a commit, and where that ends.

## The build record

`node scripts/validate-native.cjs TARGET FILE NEW_RECORD.json`, run by the Delivery workflow straight after each build, writes
`record.json`: `schemaVersion` (1), `commit`, `target`, `version`, the binary's `sha256`, `rustc`, and `builder` (the URL of the
workflow run, or `local`). It writes none when the checkout is not clean, when the binary is of another target or version, or
when the binary does not run on the machine.

`scripts/package-release.cjs` refuses a binary without a record, a record of other bytes, and records of different commits.
Their commit goes into `manifest.json`, and `scripts/release-gate.cjs` compares it with the commit that is checked out
([the gate's conditions](distribution.md#2-package-and-check)).

The record is not signed. A person who can change the downloaded files can change the record too, so the run it names is
compared with the run on GitHub before publishing. The hashes in `manifest.json`, `verified-tarballs.json` and the `.sha256` files
show that bytes did not change; they do not show who made them. Builds are not claimed to be reproducible.

## Licence texts

`THIRD_PARTY_LICENSES.txt` holds the texts of what a binary links ([dependency licences](dependency-licences.md)). Every npm
package and every archive with a binary carries it and `LICENSE`. Packaging stops when it is missing, and the release gate
stops when it is of another `Cargo.lock` or another Rust than the binaries.
