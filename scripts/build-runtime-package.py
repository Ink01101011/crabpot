#!/usr/bin/env python3
"""J105-HP1: build the `crabpot-runtime` wheel and sdist offline, standard library only.

    python3 scripts/build-runtime-package.py [--outdir DIR]      # SOURCE_DATE_EPOCH fixes the timestamps

Prints `<file> <size> <sha256>` for each artifact. It runs the in-tree backend `python/crabpot_build.py`,
the same code `python -m build --no-isolation python/` reaches through `python/pyproject.toml`.
"""

import hashlib
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(os.path.dirname(HERE), "python"))
import crabpot_build  # noqa: E402


def main(argv):
    outdir = "dist"
    if argv[:1] == ["--outdir"] and len(argv) == 2:
        outdir = argv[1]
    elif argv:
        print(__doc__, file=sys.stderr)
        return 2
    os.makedirs(outdir, exist_ok=True)
    for name in (crabpot_build.build_wheel(outdir), crabpot_build.build_sdist(outdir)):
        data = open(os.path.join(outdir, name), "rb").read()
        print(name, len(data), hashlib.sha256(data).hexdigest())
    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:]))
