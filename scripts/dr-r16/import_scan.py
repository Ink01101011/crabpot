import ast, sys, pathlib
root = pathlib.Path(sys.argv[1]); bad = []; n = 0; mods = set()
# J105-HPX (F-HPR-5): `--allow MOD` (repeatable) is a module the scanned code may import absolutely: the runtime
# package in package mode (`crabpot_runtime`), so the scan means the same in both modes.
ALLOW = {sys.argv[i + 1] for i in range(2, len(sys.argv) - 1) if sys.argv[i] == "--allow"}
FORBID_CALLS = {"__import__", "eval", "exec", "open", "compile"}
FORBID_MODS = {"time", "datetime", "random", "os", "sys", "subprocess", "socket", "urllib", "http", "secrets", "uuid", "importlib", "builtins", "ctypes"}
for f in sorted(root.rglob("*.py")):
    t = ast.parse(f.read_text(encoding="utf-8")); n += 1
    for node in ast.walk(t):
        if isinstance(node, ast.Import):
            for a in node.names:
                mods.add(a.name)
                if a.name not in ALLOW: bad.append(f"{f.name}:{node.lineno} import {a.name}")
        elif isinstance(node, ast.ImportFrom):
            if node.level == 0:
                mods.add(node.module)
                if node.module not in ALLOW: bad.append(f"{f.name}:{node.lineno} from {node.module} import ...")
            else:
                mods.add("." * node.level + (node.module or ""))
        elif isinstance(node, ast.Call) and isinstance(node.func, ast.Name) and node.func.id in FORBID_CALLS:
            bad.append(f"{f.name}:{node.lineno} call {node.func.id}")
print("files", n); print("relative-import targets", sorted(mods))
print("violations", len(bad)); [print(b) for b in bad]
