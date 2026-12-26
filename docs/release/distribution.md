# Publishing crabpot on npm

The compiler is published as five packages of one version, the version in `Cargo.toml`:

| Package | Holds |
| --- | --- |
| `@crabpot/cli-darwin-arm64`, `@crabpot/cli-darwin-x64` | the binary for macOS |
| `@crabpot/cli-linux-arm64`, `@crabpot/cli-linux-x64` | the binary for Linux with glibc |
| `crabpot` | the launcher: a small Node program that starts the binary of the machine it is on |

`crabpot` names the other four as optional dependencies at the exact version, so a package manager installs only the one
that fits. Every package with a binary carries `LICENSE` and `THIRD_PARTY_LICENSES.txt`. No package has an install script.
The scope is the `--scope` option of `scripts/package-release.cjs`; `@crabpot` is its default.

**Systems.** macOS 11 or later on arm64 and 10.12 or later on x64 (what the binaries declare; tried only on newer
ones). Linux with glibc: the builders have glibc 2.35, so a binary needs 2.35 at most; the build reads the version it does
need out of the binary, prints it and writes it into the package, and the launcher refuses an older system in words. Not on
npm: Linux with musl, and Windows. The launcher tells people there to build with `cargo install`.

Publishing is done by hand by the owner of the packages. No script or workflow in this repository publishes, and none
holds a token. crates.io is not used (`publish = false` in `Cargo.toml`); the Python runtime package is
[separate](runtime-package.md).

## 1. Build the binaries

The commit to release is on the default branch, and `README.md` and the release notes in it already say that the npm
package exists: the packages are bound to the commit. Start the build by hand and wait for it:

```sh
gh workflow run delivery.yml --ref main
gh run list --workflow delivery.yml --limit 1        # the run's number
gh run view RUN --json headSha,conclusion            # headSha is the commit to release; conclusion is "success"
gh run view RUN --log | grep 'needs glibc'           # the glibc the Linux binaries need
```

Each of the four jobs builds, compiles a file with the binary, compares what the Python prints with Node, and keeps the
binary with a `record.json` that names the commit.

## 2. Package and check

In a clean checkout of that commit:

```sh
git switch --detach COMMIT
gh run download RUN --dir dist/input
node scripts/package-release.cjs --input dist/input --output dist/staging
node scripts/verify-tarballs.cjs dist/staging dist/tarballs
node scripts/release-gate.cjs dist/staging dist/tarballs
```

The gate stops with `Release blocked:` and the reason, or prints the commit, the hash of each binary and the publish
commands of step 4. It passes only when:

- the checkout is clean, and its commit is the one every binary was built from;
- all four binaries are there, each with the hash of the manifest, for its own system and processor, and each says the
  version of `Cargo.toml`;
- no binary holds a path of the home folder it was built in (`scripts/build-release.cjs` replaces them);
- the licence file is there, and is of this `Cargo.lock` and of the Rust the binaries were built with;
- the tarballs hold exactly the listed files, byte for byte, and nothing else is in their folder.

It does not decide that the release is wanted, and it trusts the build records: that they come from the right run is what
`gh run view` in step 1 shows. Compare the `built by` lines with that run. A binary built on your own machine
(`npm run release:local`) says `built by local`.

Try the packages before anything is public. In an empty folder outside the checkout, with the package of your machine:

```sh
npm install CHECKOUT/dist/tarballs/crabpot-cli-darwin-arm64-1.0.0.tgz CHECKOUT/dist/tarballs/crabpot-1.0.0.tgz
npx crabpot --version
```

## 3. Before the first publish

```sh
npm whoami                       # the account that owns the package crabpot
npm owner ls crabpot             # lists that account
npm org ls crabpot               # lists it as owner or admin: it may publish to @crabpot
npm view crabpot versions        # the version to publish is not in the list
```

Stop if one of them says something else; `npm login` first if `npm whoami` fails. Push the tag `v1.0.0` before step 4: the
launcher's advice for Windows is a `cargo install` from that tag.

## 4. Publish, the launcher last

Use the commands the gate printed. For 1.0.0:

```sh
cd dist/tarballs
npm publish ./crabpot-cli-darwin-arm64-1.0.0.tgz --access public --tag latest
npm publish ./crabpot-cli-darwin-x64-1.0.0.tgz --access public --tag latest
npm publish ./crabpot-cli-linux-arm64-1.0.0.tgz --access public --tag latest
npm publish ./crabpot-cli-linux-x64-1.0.0.tgz --access public --tag latest
```

After each one, `npm view @crabpot/cli-darwin-arm64@1.0.0 dist.integrity` (and so on) prints the `integrity` the gate
printed for it. A new package can take some minutes to appear; wait, do not publish it again. When all four are there:

```sh
node ../../scripts/revalidate-tarballs.cjs .
npm publish ./crabpot-1.0.0.tgz --access public --tag latest
```

Until this last command nobody gets the new version. A prerelease (`1.1.0-rc.1`) is published with `--tag next` instead.

Then, in an empty folder on each system you have:

```sh
npm install crabpot@1.0.0
echo 'console.log("hello", 1 / 3);' > a.ts
npx crabpot a.ts -o a.py && python3 a.py
npm view crabpot dist-tags                   # latest is 1.0.0
```

`next` still points to the old prerelease `0.1.0-alpha.0`; `npm dist-tag add crabpot@1.0.0 next` moves it.

## 5. If it fails half way

- **A platform package failed.** Nothing is broken: the launcher is not out. Ask `npm view NAME@1.0.0 dist.integrity` for
  each package. Where it prints the integrity of the gate, that one is done. Where it says 404, publish the same tarball
  again. Do not pack again: the packages that are out and the ones to come are one set.
- **A package is out with the wrong contents** (another integrity, or the binary does not work). A version can never be
  replaced, not even after `npm unpublish`. Do not publish the launcher. Raise the version in `Cargo.toml`, build again and
  publish all five under the new version. Then mark the old ones: `npm deprecate NAME@1.0.0 "broken, use 1.0.1"`.
- **The launcher is out and something is wrong.** Give `latest` back with `npm dist-tag add crabpot@GOOD_VERSION latest`,
  deprecate the bad version, and release a new one as above. Before 1.0.0 there is no good version to go back to, so there
  the new release is the only way.

## What a user meets

| Case | What happens |
| --- | --- |
| `--omit=optional`, `--no-optional` | The install succeeds without the compiler. `crabpot` exits with 2 and says to install with optional dependencies. |
| A lock file made on another system | `npm ci` installs the package of the system it runs on (npm 11). |
| `node_modules` copied from another system | `crabpot` exits with 2 and prints the `npm install` command that adds the package. |
| Windows, Alpine, another processor, an old glibc | `crabpot` exits with 2, says why, and gives the `cargo install` command. |

These, and a pass through npm and pnpm, are tested against a registry on loopback in `tests/distribution/`.
