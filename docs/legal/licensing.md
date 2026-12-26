# Licensing policy

CrabPot software is MIT licensed. The project owner confirmed kktestdev as CrabPot's copyright holder on 2026-12-12. Preserve existing upstream and third-party notices; this confirmation does not establish ownership of imported code. The upstream import is documented in [migration and provenance](../release/compiler-import.md). Preserve its MIT notice (Copyright (c) 2026 Ink01101011), all file-level notices and applicable contributor and dependency notices. Do not imply ownership transfer or remove notices. Review the actual imported tree before release.

## Distribution gates

Inventory direct and transitive Rust, Node and Python dependencies, including bundled and statically linked components. Record versions, SPDX expressions, source, required notices and obligations. Review unknown, copyleft, custom and dual-license terms individually; no blanket approval. Run cargo deny check licenses locally once Cargo manifests and lockfile exist; review the policy and pin the tool version before enforcing. Audit other ecosystems separately. A passing scanner is not proof of compliance.

Ship the full MIT license and all applicable upstream/third-party license texts and notices in native archives, npm launcher/platform tarballs and Python distributions. Verify the exact final artifacts, including embedded runtime. Block publication until inventory, notices and artifact verification are complete. See generated-code.md and branding.md. The Rust crates are listed in [dependency licences](../release/dependency-licences.md). That is an inventory, not an audit or a claim of compliance; `cargo deny` is not set up.
