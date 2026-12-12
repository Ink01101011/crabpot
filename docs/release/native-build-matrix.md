# Native build matrix

Delivery builds five explicit target triples on native runners, with Cargo.lock and --locked. Linux uses Ubuntu 22.04 runners as an initial build baseline, not a verified minimum glibc requirement. The Rust stable channel is provisional until the compiler is imported and its toolchain pinned. Runner availability and native compatibility must be demonstrated in CI.

Native matrix fixture runs the isolated Rust fixture on the same targets and verifies archive contents, executable permissions (tar), and SHA256 sidecars. Fixture archives are not uploaded or published.

Production delivery requires root Cargo.toml and Cargo.lock and a working crabpot --version command (provisional CLI gate). Each target produces crabpot-TARGET.tar.gz or .zip plus a .sha256 sidecar. No registry or GitHub Release publishing occurs. Archive checksums are integrity checks, not signatures or provenance. Reproducible bytes, minimum OS support, npm tarball verification and cross-package-manager installs remain separate gates. The delivery workflow must be present on the default branch before manual dispatch is available.
