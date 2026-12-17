# Distribution readiness (0.1.0)

npm is the primary CLI channel; GitHub Releases distributes native archives. crates.io is optional source distribution. Python runtime packaging is tracked separately in #4. Names and ownership are unverified; do not publish until confirmed.

References: https://github.com/biomejs/biome ; https://github.com/evanw/esbuild ; https://doc.rust-lang.org/cargo/reference/publishing.html ; https://docs.npmjs.com/trusted-publishers/

Initial target candidates: aarch64-apple-darwin, x86_64-apple-darwin, x86_64-unknown-linux-gnu, aarch64-unknown-linux-gnu, x86_64-pc-windows-msvc. Later: Windows ARM64 and Linux musl. Validate each on its native platform, establish glibc baseline and minimum OS versions before claiming support. Pin Rust toolchain after extraction and use Cargo.lock with --locked.

Use exact matching versions for launcher and platform packages. Build once per target, verify archive SHA256, version and provenance, then publish platform packages before launcher. Use npm trusted publishing with protected GitHub environment and explicit approval. No production publishing from fixture CI. First publish and package ownership require operator setup. Use prerelease dist-tag next, stable latest only after approval.

Release gates: #1–#3 complete; actual compiler parity and CLI contract verified; npm/pnpm/yarn clean install without Rust; platform smoke tests; artifact checksums and provenance; registry ownership; release notes and operator approval. Never ship fixture as compiler. No upstream modifications.
