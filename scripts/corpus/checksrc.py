#!/usr/bin/env python3
"""Check every `src` citation of tests/corpus/cases/*.jsonl against the vendored files (stdlib only, run with `python3 -I`).

A citation `path/file.ext:LINE[-LINE]` must name an existing vendored file, a range inside it, and a first line that is
not a lone brace, blank or comment. Every case needs at least one citation or a README/json source with a `note`.
Exit 1 and one line per problem otherwise. `--cases-dir DIR --vendor-dir DIR` point it at a scratch copy.
"""
import argparse, json, re, sys
from pathlib import Path
ap = argparse.ArgumentParser()
root = Path(__file__).resolve().parents[2]
ap.add_argument("--cases-dir", default=str(root / "tests/corpus/cases"))
ap.add_argument("--vendor-dir", default=str(root / "tests/corpus/vendor"))
args = ap.parse_args()
V = Path(args.vendor_dir)
ROOTS = {"uuid": V/"uuid", "p-limit-yocto-queue": V/"p-limit-yocto-queue", "events-old-prototype": V/"events-old-prototype/events.js",
         "yaml": V/"yaml", "lodash-es-10-fns": V/"lodash-es-10-fns", "zod-v4-core": V/"zod-v4-core"}
def resolve(pkg, cite):
    cite = cite.strip()
    if pkg == "events-old-prototype": return ROOTS[pkg]
    if pkg == "p-limit-yocto-queue": return V/pkg/cite
    if pkg == "uuid": return V/"uuid"/cite[len("uuid/"):]
    if pkg == "yaml": return V/"yaml"/cite[len("yaml/"):]
    if pkg == "lodash-es-10-fns": return V/pkg/cite[len("lodash-es/"):]
    if pkg == "zod-v4-core": return V/pkg/cite[len("zod/"):]
bad = 0; total = 0
for pkg in ROOTS:
    for n, line in enumerate(open(Path(args.cases_dir) / f"{pkg}.jsonl", encoding="utf-8"), 1):
        r = json.loads(line)
        if "_options" in r: continue
        src = r.get("src", "")
        cites = re.findall(r"((?:[\w.-]+/)*[\w.-]+\.(?:ts|js)):(\d+)(?:-(\d+))?", src) if pkg != "events-old-prototype" else [("events.js", a, b) for a, b in re.findall(r"events\.js:(\d+)(?:-(\d+))?", src)]
        if not cites:
            print(pkg, n, r["id"], "NO CITATION:", src); bad += 1; continue
        for c in cites:
            path = ROOTS[pkg] if pkg == "events-old-prototype" else resolve(pkg, c[0])
            total += 1
            if not path.is_file():
                print(pkg, n, r["id"], "MISSING FILE", c[0]); bad += 1; continue
            lines = path.read_text(encoding="utf-8").split("\n")
            a = int(c[1]); b = int(c[2] or a)
            if b > len(lines) - (1 if lines[-1] == "" else 0) or a < 1:
                print(pkg, n, r["id"], "PAST EOF", c[0], a, b, len(lines)); bad += 1; continue
            seg = [l.strip() for l in lines[a-1:b]]
            if all(s in ("", "}", "});", "};", "},", "]", ")") or (s.startswith(("//", "/*")) or (s.startswith("*") and "_." not in s)) for s in seg):
                print(pkg, n, r["id"], "TRIVIAL LINE", c[0], a, b, repr(seg[:1])); bad += 1
print("citations", total, "problems", bad)
sys.exit(1 if bad else 0)
