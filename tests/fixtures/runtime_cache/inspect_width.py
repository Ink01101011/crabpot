import threading
import types

globals_ = rt._js_insp_width.__globals__
original = globals_["_js_module_getattr"]
table = original("_js_unidata_table")
barrier = threading.Barrier(4)

def get_table(name):
    if name != "_js_unidata_table":
        return original(name)

    def read(which):
        if which == 8:
            # All builders have passed the empty-cache check before any publish.
            barrier.wait(10)
        return table(which)

    return read

ctx = types.SimpleNamespace(colors=False)
answers, errors = [], []

def call():
    try:
        answers.append(rt._js_insp_width(ctx, "é"))
    except BaseException as error:
        errors.append(error)

globals_["_js_module_getattr"] = get_table
threads = [threading.Thread(target=call) for _ in range(4)]
try:
    for thread in threads:
        thread.start()
    for thread in threads:
        thread.join(10)
finally:
    globals_["_js_module_getattr"] = original
assert all(not thread.is_alive() for thread in threads), "width builders did not finish"
assert not errors, errors
assert answers == [1] * 4, answers
assert len(rt._JS_INSP_WIDTHS) == 2
# A corrupted cache used to fail permanently, including on subsequent single use.
assert rt._js_insp_width(ctx, "é") == 1
assert rt._js_insp_width(ctx, "界") == 2
print("inspect width: complete, without duplicates")
