# Dependency licences

Made from `cargo metadata --locked --offline` and the licence files of the crates on the build machine, 2026-12-24.
**This is an inventory, not legal advice.** Make it again when `Cargo.lock` changes. The set is that of one `cargo
metadata` run over all targets; a binary for one platform may link fewer.

## Licences outside MIT, Apache-2.0, BSD, ISC, Zlib and Unicode

- `dragonbox_ecma`: `Apache-2.0 WITH LLVM-exception OR BSL-1.0` (linked). Taken: Apache-2.0 WITH LLVM-exception.
- No other. `memchr` offers `Unlicense OR MIT`; MIT is taken. Where MIT is offered it is the recorded choice.

## What a binary release must carry

[THIRD_PARTY_LICENSES.txt](../../THIRD_PARTY_LICENSES.txt) at the repository root holds these texts; a binary release
has to ship it. It is generated, not written by hand:

    cargo fetch --locked
    node scripts/bundle-notices.cjs licenses

- The licence text and copyright lines of every crate that one of the four shipped targets links (macOS and Linux,
  arm64 and x64), from `cargo metadata --locked`. Equal texts appear once. None of the linked crates ships a `NOTICE`
  file.
- The Unicode-3.0 notice for `icu_collections`, `icu_locale_core`, `icu_locale_fallback`, `icu_locale_fallback_data`, `icu_provider`, `icu_segmenter`, `icu_segmenter_data`, `litemap`, `potential_utf`, `tinystr`, `writeable`, `yoke`, `zerofrom`, `zerotrie`, `zerovec`, and for `unicode-id-start`.
- The Rust standard library 1.100.1, linked into the binary (MIT OR Apache-2.0), and the crates it links on macOS and
  Linux. Its crate list is written in `LICENSES/third-party/sources.json` from the toolchain's `library/Cargo.lock`, not
  from `cargo metadata`.
- The runtime's notices ([THIRD_PARTY_NOTICES.md](../../THIRD_PARTY_NOTICES.md)), without its test corpus section: the
  binary holds the runtime's source.

`tests/distribution/release-gate.test.cjs` fails when `Cargo.lock`, the notices or a committed text no longer match
the file, or a locked crate is not in it.

## Texts that no package holds

These linked crates ship no licence file: `oxc_allocator`, `oxc_ast`, `oxc_data_structures`, `oxc_diagnostics`,
`oxc_ecmascript`, `oxc_estree`, `oxc_index`, `oxc_parser`, `oxc_regular_expression`, `oxc_span`, `oxc_str`,
`oxc_syntax`. Their texts are in `LICENSES/third-party/`, taken from `oxc-project/oxc` and `oxc-project/oxc-index-vec`
at the commit each published crate records; the standard library's are there too. `sources.json` there gives the URL,
commit and sha256 of each file. After a version change of `oxc` or of the toolchain, fetch them again.

Some MIT files carry no copyright line as published (`allocator-api2`, `itoa`, `rustc-hash`, `serde`, `serde_core`,
`unicode-id-start`, `winnow`, `zmij`); the file then gives the authors named in the crate's manifest.

## Linked into the binary (73 crates)

| Crate | Version | Licence | Licence files in the crate |
|---|---|---|---|
| allocator-api2 | 0.2.21 | MIT OR Apache-2.0 | LICENSE-APACHE, LICENSE-MIT |
| bitflags | 2.13.2 | MIT OR Apache-2.0 | LICENSE-APACHE, LICENSE-MIT |
| block-buffer | 0.10.4 | MIT OR Apache-2.0 | LICENSE-APACHE, LICENSE-MIT |
| bytecount | 0.6.9 | Apache-2.0/MIT | LICENSE.Apache2, LICENSE.MIT |
| castaway | 0.2.4 | MIT | LICENSE |
| cfg-if | 1.0.5 | MIT OR Apache-2.0 | LICENSE-APACHE, LICENSE-MIT |
| compact_str | 0.10.0 | MIT | LICENSE |
| cow-utils | 0.1.3 | MIT | LICENSE |
| cpufeatures | 0.2.17 | MIT OR Apache-2.0 | LICENSE-APACHE, LICENSE-MIT |
| crypto-common | 0.1.7 | MIT OR Apache-2.0 | LICENSE-APACHE, LICENSE-MIT |
| digest | 0.10.7 | MIT OR Apache-2.0 | LICENSE-APACHE, LICENSE-MIT |
| dragonbox_ecma | 0.1.12 | Apache-2.0 WITH LLVM-exception OR BSL-1.0 | LICENSE-Apache2-LLVM, LICENSE-Boost |
| generic-array | 0.14.7 | MIT | LICENSE |
| hashbrown | 0.17.1 | MIT OR Apache-2.0 | LICENSE-APACHE, LICENSE-MIT |
| icu_collections | 2.4.0 | Unicode-3.0 | LICENSE |
| icu_locale_core | 2.4.0 | Unicode-3.0 | LICENSE |
| icu_locale_fallback | 2.4.0 | Unicode-3.0 | LICENSE |
| icu_locale_fallback_data | 2.4.0 | Unicode-3.0 | LICENSE |
| icu_provider | 2.4.0 | Unicode-3.0 | LICENSE |
| icu_segmenter | 2.4.0 | Unicode-3.0 | LICENSE |
| icu_segmenter_data | 2.4.0 | Unicode-3.0 | LICENSE |
| itoa | 1.0.19 | MIT OR Apache-2.0 | LICENSE-APACHE, LICENSE-MIT |
| libc | 0.2.191 | MIT OR Apache-2.0 | LICENSE-APACHE, LICENSE-MIT |
| litemap | 0.8.3 | Unicode-3.0 | LICENSE |
| memchr | 2.8.3 | Unlicense OR MIT | COPYING, LICENSE-MIT, UNLICENSE |
| nonmax | 0.5.5 | MIT OR Apache-2.0 | LICENSE-APACHE, LICENSE-MIT |
| num-bigint | 0.5.1 | MIT OR Apache-2.0 | LICENSE-APACHE, LICENSE-MIT |
| num-integer | 0.1.47 | MIT OR Apache-2.0 | LICENSE-APACHE, LICENSE-MIT |
| num-traits | 0.2.19 | MIT OR Apache-2.0 | LICENSE-APACHE, LICENSE-MIT |
| oxc_allocator | 0.156.0 | MIT | **none** |
| oxc_ast | 0.156.0 | MIT | **none** |
| oxc_data_structures | 0.156.0 | MIT | **none** |
| oxc_diagnostics | 0.156.0 | MIT | **none** |
| oxc_ecmascript | 0.156.0 | MIT | **none** |
| oxc_estree | 0.156.0 | MIT | **none** |
| oxc_index | 5.0.0 | MIT | **none** |
| oxc_parser | 0.156.0 | MIT | **none** |
| oxc_regular_expression | 0.156.0 | MIT | **none** |
| oxc_span | 0.156.0 | MIT | **none** |
| oxc_str | 0.156.0 | MIT | **none** |
| oxc_syntax | 0.156.0 | MIT | **none** |
| percent-encoding | 2.3.2 | MIT OR Apache-2.0 | LICENSE-APACHE, LICENSE-MIT |
| phf | 0.14.0 | MIT | LICENSE |
| phf_shared | 0.14.0 | MIT | LICENSE |
| potential_utf | 0.1.6 | Unicode-3.0 | LICENSE |
| rustc-hash | 2.1.3 | Apache-2.0 OR MIT | LICENSE-APACHE, LICENSE-MIT |
| serde | 1.0.229 | MIT OR Apache-2.0 | LICENSE-APACHE, LICENSE-MIT |
| serde_core | 1.0.229 | MIT OR Apache-2.0 | LICENSE-APACHE, LICENSE-MIT |
| serde_spanned | 1.1.3 | MIT OR Apache-2.0 | LICENSE-APACHE, LICENSE-MIT |
| sha2 | 0.10.9 | MIT OR Apache-2.0 | LICENSE-APACHE, LICENSE-MIT |
| siphasher | 1.0.4 | MIT OR Apache-2.0 | COPYING, LICENSE-APACHE, LICENSE-MIT |
| smallvec | 1.16.5 | MIT OR Apache-2.0 | LICENSE-APACHE, LICENSE-MIT |
| smawk | 0.3.3 | MIT | LICENSE |
| stable_deref_trait | 1.2.1 | MIT OR Apache-2.0 | LICENSE-APACHE, LICENSE-MIT |
| static_assertions | 1.1.0 | MIT OR Apache-2.0 | LICENSE-APACHE, LICENSE-MIT |
| textwrap | 0.16.4 | MIT | LICENSE |
| tinystr | 0.8.5 | Unicode-3.0 | LICENSE |
| toml | 1.2.1+spec-1.1.0 | MIT OR Apache-2.0 | LICENSE-APACHE, LICENSE-MIT |
| toml_datetime | 1.1.3+spec-1.1.0 | MIT OR Apache-2.0 | LICENSE-APACHE, LICENSE-MIT |
| toml_parser | 1.1.5+spec-1.1.0 | MIT OR Apache-2.0 | LICENSE-APACHE, LICENSE-MIT |
| typenum | 1.20.1 | MIT OR Apache-2.0 | LICENSE, LICENSE-APACHE, LICENSE-MIT |
| unicode-id-start | 1.5.0 | (MIT OR Apache-2.0) AND Unicode-3.0 | LICENSE-APACHE, LICENSE-MIT, LICENSE-UNICODE |
| unicode-segmentation | 1.13.3 | MIT OR Apache-2.0 | LICENSE-APACHE, LICENSE-MIT |
| unicode-width | 0.2.3 | MIT OR Apache-2.0 | LICENSE-APACHE, LICENSE-MIT |
| utf8_iter | 1.1.0 | Apache-2.0 OR MIT | LICENSE-APACHE, LICENSE-MIT |
| utf_types | 1.0.0 | Apache-2.0 OR MIT | LICENSE-APACHE, LICENSE-MIT |
| winnow | 1.0.5 | MIT | LICENSE-MIT |
| writeable | 0.6.4 | Unicode-3.0 | LICENSE |
| yoke | 0.8.4 | Unicode-3.0 | LICENSE |
| zerofrom | 0.1.8 | Unicode-3.0 | LICENSE |
| zerotrie | 0.2.5 | Unicode-3.0 | LICENSE |
| zerovec | 0.11.9 | Unicode-3.0 | LICENSE |
| zmij | 1.0.23 | MIT | LICENSE-MIT |

## Build time only: build scripts and procedural macros (19 crates)

`Cargo.toml` has no dependency used by tests alone.

| Crate | Version | Licence | Licence files in the crate |
|---|---|---|---|
| autocfg | 1.5.1 | Apache-2.0 OR MIT | LICENSE-APACHE, LICENSE-MIT |
| displaydoc | 0.2.7 | MIT OR Apache-2.0 | LICENSE-APACHE, LICENSE-MIT |
| fastrand | 2.5.0 | Apache-2.0 OR MIT | LICENSE-APACHE, LICENSE-MIT |
| oxc_ast_macros | 0.156.0 | MIT | **none** |
| phf_generator | 0.14.0 | MIT | LICENSE |
| phf_macros | 0.14.0 | MIT | LICENSE |
| proc-macro2 | 1.0.107 | MIT OR Apache-2.0 | LICENSE-APACHE, LICENSE-MIT |
| quote | 1.0.47 | MIT OR Apache-2.0 | LICENSE-APACHE, LICENSE-MIT |
| rustversion | 1.0.23 | MIT OR Apache-2.0 | LICENSE-APACHE, LICENSE-MIT |
| seq-macro | 0.3.6 | MIT OR Apache-2.0 | LICENSE-APACHE, LICENSE-MIT |
| serde_derive | 1.0.229 | MIT OR Apache-2.0 | LICENSE-APACHE, LICENSE-MIT |
| syn | 2.0.119 | MIT OR Apache-2.0 | LICENSE-APACHE, LICENSE-MIT |
| syn | 3.0.10 | MIT OR Apache-2.0 | LICENSE-APACHE, LICENSE-MIT |
| synstructure | 0.14.0 | MIT | LICENSE |
| unicode-ident | 1.0.27 | (MIT OR Apache-2.0) AND Unicode-3.0 | LICENSE-APACHE, LICENSE-MIT, LICENSE-UNICODE |
| version_check | 0.9.5 | MIT/Apache-2.0 | LICENSE-APACHE, LICENSE-MIT |
| yoke-derive | 0.8.4 | Unicode-3.0 | LICENSE |
| zerofrom-derive | 0.1.8 | Unicode-3.0 | LICENSE |
| zerovec-derive | 0.11.7 | Unicode-3.0 | LICENSE |
