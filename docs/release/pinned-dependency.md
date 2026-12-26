# Using crabpot as a pinned dependency

A project that commits the Python crabpot writes should pin three things to one version: the compiler, the runtime (only
with `--runtime-module crabpot_runtime`) and the committed output. This page does it for version 1.0.0 with a two-module
example. The commands were run as written on macOS arm64 with Node 26.13.0, Python 3.12.13 and Rust 1.100.1. The
compiler comes [from npm](#compiler-from-npm) or, where npm has no binary, [from the tag](#compiler-from-the-tag-with-cargo).

## The example project

Start in an empty folder:

```sh
git init -q .
mkdir -p src generated
cat > src/money.ts <<'END'
export function total(prices: number[]): number {
  return prices.reduce((sum, price) => sum + price, 0);
}
END
cat > src/main.ts <<'END'
import { total } from './money.ts';

export function report(): string {
  return `total: ${total([1.5, 2, 3])}`;
}

console.log(report());
END
printf 'node_modules/\nvendor/\ntools/\n.venv/\n__pycache__/\n' > .gitignore
```

## Compiler from npm

```sh
npm init -y
npm pkg set type=module
npm install --save-exact --save-dev crabpot@1.0.0
npx crabpot --version
```

Commit `package.json` and `package-lock.json`, and install with `npm ci` from then on. `type=module` matters: under the
`"type": "commonjs"` that `npm init` writes, Node runs a `.ts` file as CommonJS and crabpot refuses the `import`.

## Compile

Run from the project's root. The paths written into the output are relative to the Git checkout.

```sh
npx crabpot src/main.ts src/money.ts --out-dir generated --runtime-module crabpot_runtime
```

Commit `generated/`, including the `*.crabpot-src.json` files. The runtime reads them.

## Runtime from PyPI, by hash

Both files of the release are listed, so pip accepts the wheel and the source archive and nothing else:

```sh
cat > requirements.txt <<'END'
crabpot-runtime==1.0.0 \
    --hash=sha256:606eb32a309b4eedb7fe3637f591bc5de81cd09df7e4a1c650a640f463392b36 \
    --hash=sha256:97ad92a7b27b401f8130e38e9d6e8125154d45e12cc977e454ce9749b1d61580
END
python3 -m venv .venv
.venv/bin/python -m pip install --require-hashes -r requirements.txt
.venv/bin/python -B -m generated.main
node src/main.ts
```

The last two commands both print `total: 6.5`. Without `--runtime-module` the output carries its own runtime and this
section is not needed. A module stops at import when the installed runtime is not the one it was compiled with.

## Check that the generated code is fresh

Compile the same files with the same options into a temporary folder, and compare:

```sh
fresh=$(mktemp -d)
npx crabpot src/main.ts src/money.ts --out-dir "$fresh" --runtime-module crabpot_runtime &&
diff -r -x __pycache__ generated "$fresh"
```

The status is 0 when `generated/` is what this compiler writes from these sources. It is not 0 when a source, the
compiler or a committed file changed, when a file is missing or left over, or when the compile fails. Run it in CI after
`npm ci`. The same version writes the same bytes for the same sources, options and paths (checked on macOS arm64, between the
npm binary and a build from the tag).

## Build without network access

Prepare each cache on a connected machine, keep it with the build, and use it offline.

### npm

Fill a cache once:

```sh
npm ci --cache "$PWD/vendor/npm-cache"
```

Then, without network:

```sh
npm ci --offline --cache "$PWD/vendor/npm-cache"
```

The cache holds the binary of the system that filled it. For another system, fill it there, or add a second run with
`--os`, `--cpu` and `--libc` (for example `--os=linux --cpu=x64 --libc=glibc`), followed by a plain `npm ci` to restore
your own `node_modules`. An offline install on a system whose binary is not cached can succeed without the compiler, so
run `npx crabpot --version` after it.

### Python

```sh
.venv/bin/python -m pip download --require-hashes -r requirements.txt -d vendor/wheels
```

Then, without network:

```sh
.venv/bin/python -m pip install --no-index --find-links vendor/wheels --require-hashes -r requirements.txt
```

`pip download` keeps the wheel only, and the wheel is all the offline install needs.

## Compiler from the tag, with cargo

For a system with no npm binary, or to build from source. The tag `v1.0.0` is commit
`5114e271a6dc8958d75f621439c7a8f6bd12798a`. Always pass `--locked`: the build then uses the versions in `Cargo.lock`.
cargo may warn that `serde` 1.0.229 in that file is yanked on crates.io; it still builds with it.

With a network:

```sh
cargo install --locked --git https://github.com/Ink01101011/crabpot --tag v1.0.0 --root tools crabpot
tools/bin/crabpot --version
```

### Without network: vendored crates

Prepare `vendor/crabpot`, which then holds the source and every crate:

```sh
git clone --depth 1 --branch v1.0.0 https://github.com/Ink01101011/crabpot vendor/crabpot
cd vendor/crabpot
mkdir -p .cargo
cargo vendor --locked crates > .cargo/config.toml
cd ../..
```

Then, without network and with an empty registry cache:

```sh
cd vendor/crabpot
cargo install --locked --offline --path . --root ../../tools --force
cd ../..
tools/bin/crabpot --version
```

### Without network: a filled cargo home

Fill one:

```sh
CARGO_HOME="$PWD/vendor/cargo-home" cargo install --locked --git https://github.com/Ink01101011/crabpot --tag v1.0.0 --root tools --force crabpot
```

Then, without network:

```sh
CARGO_HOME="$PWD/vendor/cargo-home" cargo install --offline --locked --git https://github.com/Ink01101011/crabpot --tag v1.0.0 --root tools --force crabpot
```

With a compiler built this way, use `tools/bin/crabpot` where this page says `npx crabpot`. The Rust toolchain itself has
to be installed already.

## Upgrading

Change the version in `package.json` and the version and hashes in `requirements.txt` (or the tag) together, compile
everything again, and commit the new output in the same change. See [versioning](versioning.md).
