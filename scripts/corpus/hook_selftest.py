"""Red proof of scripts/corpus/node_hooks.mjs (J105-CH1): the hook must add no runtime binding for a type name.

    python3 -I scripts/corpus/hook_selftest.py [--node NODE]

Runs tests/corpus/selftest/hooks/main.ts on Node under the hook. The module imports and re-exports types without the
`type` keyword (which strip-only mode cannot link) and prints `Object.keys` of two namespaces; the answer must equal
`main.node.txt`, which is what Node prints for the same files written with `type` modifiers (the keys TypeScript
leaves at run time). An extra key for a type name is the fault this guards. No compiler needed.
"""

import argparse
import subprocess
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
FIXTURE = HERE.parents[1] / "tests" / "corpus" / "selftest" / "hooks"


def selftest(node):
    expected = (FIXTURE / "main.node.txt").read_text(encoding="utf-8")
    done = subprocess.run([node, "--no-warnings", "--import", (HERE / "node_hooks.mjs").as_uri(), str(FIXTURE / "main.ts")],
                          capture_output=True, text=True)
    if done.returncode != 0:
        return [f"hooks fixture failed on Node: {(done.stderr.strip().splitlines() or ['?'])[-1]}"]
    if done.stdout != expected:
        return [f"hooks fixture: Node printed {done.stdout.strip()} but the keys without type names are {expected.strip()}"]
    return []


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    parser.add_argument("--node", default="node")
    args = parser.parse_args(argv)
    problems = selftest(args.node)
    for problem in problems:
        print(f"SELFTEST FAIL {problem}")
    print("hooks selftest", "FAIL" if problems else "OK")
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
