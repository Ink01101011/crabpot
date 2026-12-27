import threading

# Pause the first builder after it has fetched one name. A generator passed to
# list.extend publishes that first entry early; two builders can also append twice.
entered, release = threading.Event(), threading.Event()
lock = threading.Lock()
keys = ("_JsObClassSide", "_JS_ARGUMENTS_OBJECTS", "_js_ob_own", "_js_ob_chain_find")
values = [object() for _ in keys]

class Names(dict):
    held = False

    def __getitem__(self, key):
        with lock:
            hold = key == keys[1] and not self.held
            if hold:
                self.held = True
        if hold:
            entered.set()
            if not release.wait(10):
                raise AssertionError("test did not release name lookup")
        return super().__getitem__(key)

class Loader:
    __globals__ = Names(zip(keys, values))

    def __call__(self, name):
        assert name == "_object"

globals_ = rt._js_write_ob_names.__globals__
original = globals_["_js_submodule"]
globals_["_js_submodule"] = Loader()
answers, errors = [], []

def call():
    try:
        answers.append(list(rt._js_write_ob_names()))
    except BaseException as error:
        errors.append(error)

first, second = threading.Thread(target=call), threading.Thread(target=call)
try:
    first.start()
    assert entered.wait(10), "first builder did not reach name lookup"
    second.start()
    second.join(10)
    finished = not second.is_alive()
finally:
    release.set()
    first.join(10)
    if second.ident is not None:
        second.join(10)
    globals_["_js_submodule"] = original
assert finished, "second builder did not finish"
assert not errors, errors
assert answers == [values, values], answers
assert rt._js_write_ob_names() == values
print("object write names: complete, without duplicates")
