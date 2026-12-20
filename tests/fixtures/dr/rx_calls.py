# J105-RXX (m3 of J105-RXR): the fast path's whole-loop shortcuts (J105-RX1) pinned by how many times
# one call runs the per-match layers. Without them a `g` match over N identifiers steps N + 1 times
# (`_js_regexp_match`); with them it steps 0 times. `rt` is the runtime (tests/dr_methods.rs binds it);
# every module that holds a counted function gets the counting copy, so a split runtime is counted too.
# Prints one `PASS`/`FAIL` line per check.
import sys

COUNTED = ("_js_regexp_match", "_js_regexp_span", "_js_regexp_test", "_js_regexp_all")
counts = {}


def wrap(name):
    real = getattr(rt, name)

    def counted(*args):
        counts[name] = counts.get(name, 0) + 1
        return real(*args)

    for module in list(sys.modules.values()):
        if getattr(module, name, None) is real:
            setattr(module, name, counted)


for name in COUNTED:
    wrap(name)


def check(label, fn, expect):
    counts.clear()
    fn()
    got = {name: counts.get(name, 0) for name in expect}
    print("PASS" if got == expect else "FAIL", label, got)


line = " ".join("name%d" % i for i in range(50))
ident = rt._js_regexp_new("[A-Za-z_$][A-Za-z0-9_$]*", "g")
check("match g, 50 identifiers", lambda: rt._js_m_match(line, ident),
      {"_js_regexp_match": 0, "_js_regexp_span": 0, "_js_regexp_all": 0})
caps = rt._js_regexp_new("(\\w)(\\d)", "g")
check("match g with captures, 20 hits", lambda: rt._js_m_match("a1 " * 20, caps), {"_js_regexp_match": 0})
head = rt._js_regexp_new("^(?:def|class)[ \\t]", "")
check("test without g", lambda: rt._js_m_test(head, "def x"), {"_js_regexp_match": 0, "_js_regexp_test": 0})
date = rt._js_regexp_new("^(\\d{4})-(\\d{2})$", "")
check("exec without g", lambda: rt._js_m_exec(date, "2026-12"), {"_js_regexp_match": 0})
crlf = rt._js_regexp_new("\\r\\n", "g")
check("replace g, 40 hits", lambda: rt._js_m_replace("a\r\nb\r\n" * 20, crlf, "\n"), {"_js_regexp_match": 0})
ctl = rt._js_regexp_new("[\\u0000-\\u001f]+", "")
check("replace without g, no match", lambda: rt._js_m_replace("plain", ctl, " "), {"_js_regexp_match": 0})
