import importlib.machinery
import pathlib
import tempfile
import threading
import types

# Hold one builder at source loading while three other callers finish. There is no
# scheduling/switch-interval assumption: the old implementation returns its shared {}.
with tempfile.TemporaryDirectory() as folder:
    name = "crabpot_cache_metadata_probe"
    path = pathlib.Path(folder)
    (path / (name + ".py")).write_text(
        "def f(a, b): return a\nclass C:\n def m(self): return 1\n",
        encoding="utf-8",
    )
    module = types.ModuleType(name)
    module.__file__ = str(path / (name + ".so"))
    sys.modules[name] = module
    kind = type("f_obj", (), {"__module__": name, "__internal_mypyc_setup": True})
    fn = kind()
    entered, release = threading.Event(), threading.Event()
    original = importlib.machinery.SourceFileLoader.get_code
    calls, lock = [], threading.Lock()

    def get_code(loader, fullname):
        if fullname == name:
            with lock:
                first = not calls
                calls.append(fullname)
            if first:
                entered.set()
                if not release.wait(10):
                    raise AssertionError("test did not release source loader")
        return original(loader, fullname)

    answers, errors = [], []

    def call():
        try:
            table = rt._js_md_table(name)
            # Snapshot before the first thread is released, so a later mutation
            # cannot conceal an incomplete table returned by the old implementation.
            keys = sorted(table)
            code = rt._js_md_code(fn, kind)
            answers.append((keys, code.co_argcount))
        except BaseException as error:
            errors.append(error)

    importlib.machinery.SourceFileLoader.get_code = get_code
    first = threading.Thread(target=call)
    others = [threading.Thread(target=call) for _ in range(3)]
    try:
        first.start()
        assert entered.wait(10), "first caller did not reach source loader"
        for thread in others:
            thread.start()
        for thread in others:
            thread.join(10)
        finished = all(not thread.is_alive() for thread in others)
    finally:
        release.set()
        first.join(10)
        for thread in others:
            if thread.ident is not None:
                thread.join(10)
        importlib.machinery.SourceFileLoader.get_code = original
    assert finished, "other callers did not finish"
    assert not errors, errors
    assert len(answers) == 4, answers
    assert all(answer == (["f", "f_obj", "m_C_obj"], 2) for answer in answers), answers
    assert sorted(rt._js_md_tables[name]) == ["f", "f_obj", "m_C_obj"]
    print("metadata concurrent first use: complete")

    # A completed negative lookup remains cached and retains the public refusal.
    missing = name + "_missing"
    module = types.ModuleType(missing)
    module.__file__ = str(path / (missing + ".so"))
    sys.modules[missing] = module
    kind = type("f_obj", (), {"__module__": missing, "__internal_mypyc_setup": True})
    fn = kind()
    assert rt._js_md_table(missing) == {}
    assert rt._js_md_table(missing) is rt._js_md_tables[missing]
    try:
        rt._js_md_code(fn, kind)
    except TypeError as error:
        assert str(error) == (
            f"crabpot: a function of {missing}, compiled with mypyc without its .py beside it, is outside the subset"
        ), str(error)
    else:
        raise AssertionError("missing source was accepted")
    print("missing source: refused and cached")
