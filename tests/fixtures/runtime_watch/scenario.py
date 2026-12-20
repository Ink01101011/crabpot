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


# J105-HPX (F-HPR-2): `forEach` on the subclasses above (no base `__init__`) and on ones that keep it.
class FullTable(rt._JsMap):
    __slots__ = ()


class FullBag(rt._JsSet):
    __slots__ = ()


for how, table, bag in [("", Table, Bag), (" (base init)", FullTable, FullBag)]:
    m = table([("a", 1), ("b", 2), ("c", 3)]) if table is Table else table([["a", 1], ["b", 2], ["c", 3]])
    seen = []

    def each(v, k, _m):
        seen.append(f"{k}={v}")
        if k == "a":
            m.delete("b")
            m.set("z", 9)

    rt._js_m_forEach(m, each)
    show("map subclass forEach" + how, seen)
    s = bag(["x", "y", "z"])
    items = []

    def each_item(v, k, _s):
        items.append(f"{k}={v}")
        if v == "x":
            s.delete("y")

    rt._js_m_forEach(s, each_item)
    show("set subclass forEach" + how, items)
