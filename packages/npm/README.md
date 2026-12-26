# crabpot

A TypeScript and JavaScript to Python compiler. It is built to keep Node's behaviour, or to refuse.

```sh
npm install --save-dev crabpot
npx crabpot add.ts -o add.py
```

`add.py` needs Python 3.11 or later and nothing else: it carries its runtime.

This package starts a compiler built for your machine, which npm installs as an optional dependency. No install script
runs, and Rust is not needed.

| System | Processor |
| --- | --- |
| macOS | arm64, x64 |
| Linux with glibc | arm64, x64 |

On other systems, Windows and Alpine Linux among them, there is no ready-made compiler. Build it with Rust:
`cargo install --locked --git https://github.com/Ink01101011/crabpot crabpot`.

If `crabpot` says that a package is not installed, install again without `--omit=optional`.

What compiles and what is refused: [the supported subset](https://github.com/Ink01101011/crabpot/blob/main/docs/compiler/subset.md).
The options: [the command line](https://github.com/Ink01101011/crabpot/blob/main/docs/compiler/cli.md).
