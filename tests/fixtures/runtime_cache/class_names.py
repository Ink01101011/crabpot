import threading

entered, release = threading.Event(), threading.Event()
lock = threading.Lock()
keys = ("_JsObDesc", "_js_ob_define", "_js_ob_key", "_js_ob_build", "_JS_OB_PROTO_KEY", "_js_ob_is_object")
values = [object(), object(), object(), lambda: "built", object(), object()]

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

globals_ = rt._js_cls_obj_build.__globals__
original = globals_["_js_submodule"]
globals_["_js_submodule"] = Loader()
answers, errors = [], []

def call():
    try:
        answers.append(rt._js_cls_obj_build())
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
assert answers == ["built", "built"], answers
assert rt._JS_CLS_OB == values
print("object literal names: complete, without duplicates")
