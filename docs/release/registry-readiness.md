# Registry and publication gates

Registry name and ownership are not confirmed. Check npm view crabpot, npm org ls <scope> (authenticated), and cargo search crabpot --limit 10. A missing public package is not proof of ownership or availability. Choose approved package names before release.

The staging script accepts explicit names, a version, and a directory containing one real binary per target triple. It creates a new output directory with platform packages, launcher and SHA256 manifest. It never publishes. Tests use synthetic bytes only to verify packaging metadata; they do not prove executable compatibility.

Before production use: validate target binary format and actual version; run each binary on its native OS; establish Linux glibc baseline; pack and verify tarballs; test installation via npm, pnpm and yarn without Rust; sign or attest final artifacts. Configure npm trusted publishing for each package and protected environment, including initial ownership setup. Publish platform packages first, verify registry availability, then launcher. Use next for prereleases. No automatic publishing. Cargo and Python runtime release remain separate decisions.
