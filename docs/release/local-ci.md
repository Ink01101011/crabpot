# Local-first CI/CD

Install Node.js 20+, npm, Git, Python 3 (python3 on Unix, python on Windows), Rust and rustfmt/clippy. Run npm install once to install Husky hooks. Commit runs npm run check:quick; push runs npm run check. Run npm run check manually before opening a PR. Hooks check the working tree, not an isolated staged snapshot; keep unrelated changes out of the tree. Hooks are bypassable and do not enforce remote branch protection.

npm run release:local runs full compiler quality gates and builds/archives the host target only. The root compiler is required; the release gate intentionally still refuses publication. Collect artifacts from trusted native machines for all supported targets before publication. GitHub Actions workflows are manual-only to avoid routine minutes usage; manual dispatch requires workflow availability on the default branch. No automatic publication. If branch protection requires former automatic checks, an administrator must adjust it explicitly.

The package lock must be generated and committed after npm install if not already present. No host configuration is changed by this PR.

Full checks also pack and verify six synthetic production tarballs offline, reject binary tampering, and exercise the installed npm CLI shim. Run `node scripts/verify-tarballs.cjs STAGING_DIR` to verify actual staged packages. Verification packs are temporary and are not publication artifacts. Generate the lockfile with `npm install --package-lock-only --ignore-scripts`, commit it, then use `npm ci` to install hooks. Registry access is required for initial dependency retrieval.
