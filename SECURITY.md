# Security policy

## Reporting a vulnerability

Please report it privately, not in a public issue or pull request:
[report a vulnerability](https://github.com/Ink01101011/crabpot/security/advisories/new)
(the repository's **Security** tab, **Report a vulnerability**).

Useful in a report: the version, the operating system and the Node or Python version, what an attacker controls, the
smallest steps or files that show it, and what happens. Leave out real keys, tokens and private data.

The report stays private between you and the maintainers until a fix is released. Fixes are described in the
release notes and, where it matters to users, in a GitHub security advisory that credits you unless you ask otherwise.

## Supported versions

Fixes go into a new release of the `crabpot` npm package and the `crabpot-runtime` package on PyPI.
Only the latest release is supported, so please check that it still shows the problem.

## What counts

- Compiling a file runs code from it, or writes outside the output folder.
- A compiled program answers differently from Node in a way that opens a hole, such as a check that no longer holds.
- A published package differs from what its tag builds.

Compiling does not make a program safe: a compiled module can do whatever its source does, so run only code you trust.
A wrong answer with no security effect is an ordinary [issue](https://github.com/Ink01101011/crabpot/issues).
