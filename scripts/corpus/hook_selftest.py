"""Red proof of scripts/corpus/node_hooks.mjs (J105-CH1): the hook must add no runtime binding for a type name.

    python3 -I scripts/corpus/hook_selftest.py [--node NODE]

Runs tests/corpus/selftest/hooks/main.ts on Node under the hook. The modules import and re-export types without the
`type` keyword (which strip-only mode cannot link), through a barrel, an `export type *`, a `type` import mixed with a
value import and an import list with comments, and print `Object.keys` of the namespaces. The answer must equal what
plain Node prints for `twin/main.ts`, the same files written with `type` modifiers (the keys TypeScript leaves at run
time; J105-CHX: run live, and `main.node.txt` records the same answer so a drifted twin shows too). An extra key for a
type name, or a throw, is the fault this guards. No compiler needed.
"""

import argparse
import subprocess
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
FIXTURE = HERE.parents[1] / "tests" / "corpus" / "selftest" / "hooks"


def selftest(node):
    twin = subprocess.run([node, "--no-warnings", str(FIXTURE / "twin" / "main.ts")], capture_output=True, text=True)
    if twin.returncode != 0:
        return [f"hooks twin failed on plain Node: {(twin.stderr.strip().splitlines() or ['?'])[-1]}"]
    expected = twin.stdout
    if expected != (FIXTURE / "main.node.txt").read_text(encoding="utf-8"):
        return [f"hooks twin: plain Node prints {expected.strip()}, main.node.txt records another answer"]
    done = subprocess.run([node, "--no-warnings", "--import", (HERE / "node_hooks.mjs").as_uri(), str(FIXTURE / "main.ts")],
                          capture_output=True, text=True)
    if done.returncode != 0:
        lines = done.stderr.strip().splitlines()
        return [f"hooks fixture failed on Node: {next((l for l in lines if 'Error' in l), (lines or ['?'])[-1])}"]
    if done.stdout != expected:
        return [f"hooks fixture: Node printed {done.stdout.strip()} but plain Node on the `type`-modifier twin prints {expected.strip()}"]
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
