# J105-HP1 row 5: the scenario of scenario.mjs on host-style subclasses of the runtime's Map and Set, which
# build their own storage and never call the base `__init__`, so the `_watch` slot is unset. `rt` is the runtime.
import json


class Table(rt._JsMap):
    __slots__ = ()

    def __init__(self, pairs):
        self._entries = dict(pairs)  # no `_watch`: the base `__init__` is skipped
        self._keys = None


class Bag(rt._JsSet):
    __slots__ = ()

    def __init__(self, items):
        self._items = dict(zip(items, items))  # no `_watch`


def show(label, value):
    print(label + " " + json.dumps(value, separators=(",", ":")))


m = Table([("a", 1), ("b", 2), ("c", 3)])
seen = []
for k, v in m:
    seen.append(f"{k}{v}")
    if k == "a":
        m.delete("b")
show("map delete during walk", seen)

m = Table([("a", 1), ("b", 2)])
seen = []
for k, _ in m:
    seen.append(k)
    if len(seen) == 1:
        rt._js_m_clear(m)
show("map clear during walk", seen)

s = Bag(["x", "y", "z"])
seen = []
for item in s:
    seen.append(item)
    if item == "x":
        s.delete("y")
show("set delete during walk", seen)

s = Bag(["x", "y"])
seen = []
for item in s:
    seen.append(item)
    if item == "x":
        rt._js_m_clear(s)
show("set clear during walk", seen)

s = Bag(["x", "y"])
show("set delete outside a walk", [s.delete("x"), s.delete("q"), list(s)])
