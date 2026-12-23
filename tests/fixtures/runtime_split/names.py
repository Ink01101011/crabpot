"""J105-RTS (tests/runtime_split.rs): the free-name check of the split runtime in DIR (`runtime.py`, the core, and
each submodule its `_JS_SUBMODULES` names). A moved function that reads a name its new file lacks is a NameError
only when it runs (RF2's F-split-only finding: six of them), and `runtime_single()` hides it. Prints one line per
finding; `BAD` lines are errors, the others are pinned by the test:
- each submodule reads only builtins, its own names and what its `from .runtime import (...)` names; it never reads
  `globals()` (that is its own namespace, not the core's: `_js_helper(name)` reads the core's);
- that import names core names, or (`eager`) another submodule's, which loads that submodule with it;
- the code a submodule runs at import reads no name of a submodule after it in the index (inlined, the bodies run
  in index order: a NameError), and the core's reads no submodule name at all;
- a core function that reads a submodule's name loads it first (`_js_submodule("<name>")` in its text) or relies on
  a value only that submodule makes (`unguarded`: each such line is pinned, so a new one is a decision, not an
  accident);
- (`nameerror`) a submodule that raises a `NameError` subclass (`_JsReferenceError`): Python 3.14+ adds "Did you
  mean: ...?" to an uncaught one's last line when the raising frame's module has fewer than 750 names (the core has
  more), so a new raise site in a submodule is a decision, not an accident."""
import ast
import builtins
import os
import symtable
import sys

d = sys.argv[1]
B = set(dir(builtins)) | {"__file__", "__name__", "__package__", "__spec__", "__doc__", "__builtins__", "__loader__"}
# The names the compiler of 3.14+ adds to a module with annotations (PEP 649: symtable reports them as read).
B |= {"__annotate__", "__conditional_annotations__", "__annotations__"}
def module_names(src, name):
    t = symtable.symtable(src, name, "exec")
    return t, {s.get_name() for s in t.get_symbols() if s.is_assigned() or s.is_imported()}
def reads_of(t, out):
    for s in t.get_symbols():
        if t.get_type() == "module":
            continue
        if s.is_referenced() and (s.is_global() or (t.get_type() == "class" and not s.is_local() and not s.is_free())):
            out.add(s.get_name())
    for c in t.get_children():
        reads_of(c, out)
    return out
core_src = open(os.path.join(d, "runtime.py")).read()
core_tree = ast.parse(core_src)
index = next(n.value for n in core_tree.body if isinstance(n, ast.AnnAssign) and getattr(n.target, "id", "") == "_JS_SUBMODULES")
subs = [k.value for k in index.keys]
ct, core_defs = module_names(core_src, "runtime")
bad = []
owner = {}
imports = {}
eager = []
nameerror = []
for sub in subs:
    src = open(os.path.join(d, sub + ".py")).read()
    tree = ast.parse(src)
    t, defs = module_names(src, sub)
    imports[sub] = next(n for n in tree.body if isinstance(n, ast.ImportFrom) and n.level == 1 and n.module == "runtime")
    allnames = next(n.value for n in tree.body if isinstance(n, ast.Assign) and getattr(n.targets[0], "id", "") == "__all__")
    for e in allnames.elts:
        owner[e.value] = sub
    reads = reads_of(t, set())
    if "globals()" in src.replace("_js_b_globals()", "globals()"):
        bad.append(f"{sub}: reads globals(), its own namespace")
    mod_reads = {s.get_name() for s in t.get_symbols() if s.is_referenced() and not s.is_assigned() and not s.is_imported()}
    for r in sorted((reads | mod_reads) - defs - B):
        bad.append(f"{sub}: reads {r}, which it neither defines nor imports from the core")
    for top in tree.body:
        for n in ast.walk(top):
            if isinstance(n, ast.Call) and getattr(n.func, "id", "") == "_JsReferenceError":
                nameerror.append(f"{sub} {getattr(top, 'name', 'module-level')}")
for sub, imp in imports.items():
    for a in imp.names:
        if a.name in core_defs:
            continue
        if a.name in owner and owner[a.name] != sub:
            eager.append(f"{sub} {a.name} {owner[a.name]}")
        else:
            bad.append(f"{sub}: imports {a.name} from the core, which no runtime file defines")
order = {s: i for i, s in enumerate(subs)}
def executed_reads(tree):
    """Names read by the code a module runs when it is imported: not function or lambda bodies (their
    decorators and defaults run), class bodies but not their methods' bodies."""
    out = set()
    def visit(n, bound):
        if isinstance(n, (ast.FunctionDef, ast.AsyncFunctionDef)):
            for x in n.decorator_list + n.args.defaults + [d for d in n.args.kw_defaults if d]:
                visit(x, bound)
            return
        if isinstance(n, ast.Lambda):
            for x in n.args.defaults:
                visit(x, bound)
            return
        if isinstance(n, (ast.ListComp, ast.SetComp, ast.DictComp, ast.GeneratorExp)):
            bound = bound | {x.id for g in n.generators for x in ast.walk(g.target) if isinstance(x, ast.Name)}
        if isinstance(n, ast.Name) and isinstance(n.ctx, ast.Load) and n.id not in bound:
            out.add(n.id)
        for c in ast.iter_child_nodes(n):
            visit(c, bound)
    for n in tree.body:
        if not isinstance(n, ast.ImportFrom):
            visit(n, frozenset())
    return out
for sub in subs:
    for r in sorted(executed_reads(ast.parse(open(os.path.join(d, sub + ".py")).read()))):
        if r in owner and owner[r] != sub and order[owner[r]] > order[sub]:
            bad.append(f"{sub}: its module-level code reads {r} of {owner[r]}, which comes after it (inlined, a NameError)")
mod_reads = {s.get_name() for s in ct.get_symbols() if s.is_referenced() and not s.is_assigned() and not s.is_imported()}
for r in sorted((mod_reads | executed_reads(core_tree)) - core_defs - B):
    bad.append(f"core: module-level code reads {r}" + (f" ({owner[r]})" if r in owner else ""))
unguarded = []
children = {c.get_name(): c for c in ct.get_children()}
for n in core_tree.body:
    if not isinstance(n, (ast.FunctionDef, ast.AsyncFunctionDef, ast.ClassDef)):
        continue
    reads = reads_of(children[n.name], set()) if n.name in children else set()
    text = ast.get_source_segment(core_src, n)
    for r in sorted(reads - core_defs - B):
        if r not in owner:
            bad.append(f"core: {n.name} reads {r}, which no runtime file defines")
            continue
        sub = owner[r]
        if f'_js_submodule("{sub}")' not in text:
            unguarded.append(f"{n.name} {r} {sub}")
for line in sorted(f"BAD {b}" for b in bad) + sorted(f"eager {e}" for e in eager) + sorted(f"unguarded {u}" for u in unguarded) + [f"nameerror {n}" for n in nameerror]:
    print(line)
