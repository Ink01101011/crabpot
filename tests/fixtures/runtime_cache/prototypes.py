import threading

class Parent(rt._JS_OBJECT_CLASS):
    _js_own_methods = frozenset(("method",))

    def method(self):
        return 1

class Child(Parent):
    _js_own_methods = frozenset()

    @property
    def value(self):
        return 2

entered, release = threading.Event(), threading.Event()
lock = threading.Lock()
globals_ = rt._js_ob_class_proto.__globals__
original = globals_["_js_class_names"]
held = False

def class_names(klass, attribute):
    global held
    with lock:
        hold = klass is Child and not held
        if hold:
            held = True
    if hold:
        entered.set()
        if not release.wait(10):
            raise AssertionError("test did not release prototype builder")
    return original(klass, attribute)

answers, errors = [], []

def call():
    try:
        proto = rt._js_ob_class_proto(Child)
        parent = proto._js_proto
        answers.append((proto, list(proto._js_side.order), rt._js_ob_class_of(proto), parent,
                        [] if parent is None else list(parent._js_side.order)))
    except BaseException as error:
        errors.append(error)

globals_["_js_class_names"] = class_names
first, second = threading.Thread(target=call), threading.Thread(target=call)
try:
    first.start()
    assert entered.wait(10), "first builder did not reach class names"
    second.start()
    second.join(10)
    finished = not second.is_alive()
finally:
    release.set()
    first.join(10)
    if second.ident is not None:
        second.join(10)
    globals_["_js_class_names"] = original
assert finished, "second builder did not finish"
assert not errors, errors
assert len(answers) == 2, answers
assert answers[0][0] is answers[1][0], "concurrent calls returned distinct prototypes"
for proto, keys, klass, parent, parent_keys in answers:
    assert keys == ["constructor", "value"], keys
    assert klass is Child, klass
    assert parent is rt._js_ob_class_proto(Parent)
    assert parent_keys == ["constructor", "method"], parent_keys
for klass in (Parent, Child):
    assert sum(value is klass for value in rt._JS_OB_CLASS_OF.values()) == 1
print("class prototypes: complete, same identity")
