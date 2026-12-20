import ast, sys, pathlib
root = pathlib.Path(sys.argv[1]); bad = []; n = 0; mods = set()
FORBID_CALLS = {"__import__", "eval", "exec", "open", "compile"}
FORBID_MODS = {"time", "datetime", "random", "os", "sys", "subprocess", "socket", "urllib", "http", "secrets", "uuid", "importlib", "builtins", "ctypes"}
for f in sorted(root.rglob("*.py")):
    t = ast.parse(f.read_text(encoding="utf-8")); n += 1
    for node in ast.walk(t):
        if isinstance(node, ast.Import):
            for a in node.names: bad.append(f"{f.name}:{node.lineno} import {a.name}"); mods.add(a.name)
        elif isinstance(node, ast.ImportFrom):
            if node.level == 0: bad.append(f"{f.name}:{node.lineno} from {node.module} import ..."); mods.add(node.module)
            else:
                mods.add("." * node.level + (node.module or ""))
        elif isinstance(node, ast.Call) and isinstance(node.func, ast.Name) and node.func.id in FORBID_CALLS:
            bad.append(f"{f.name}:{node.lineno} call {node.func.id}")
print("files", n); print("relative-import targets", sorted(mods))
print("violations", len(bad)); [print(b) for b in bad]
