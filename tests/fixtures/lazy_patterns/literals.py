import re, threading

compiled = []
original = re.compile

def spy(*args):
    compiled.append(args[0])
    return original(*args)

lit, fresh = rt._js_regexp_program_literal, rt._js_regexp_fresh
re.compile = spy
try:
    waiting = lit("a(\\d+)", "")
    held = fresh(waiting)
    assert not compiled, compiled
    assert rt._js_m_test(held, "xa12") is True
    assert len(compiled) == 1, compiled
    assert rt._js_m_test(held, "xb") is False and lit("a(\\d+)", "") is waiting
    assert len(compiled) == 1, compiled
finally:
    re.compile = original
print("a literal: compiled once, at its first use")

# What the runtime may refuse is still built when the module loads, and refused where the literal is evaluated.
refused = [("[a-z]", "v"), ("\\p{Nope}", "u"), ("(?i:[a-z])b", ""), ("(" * 300 + "a" + ")" * 300, "")]
for source, flags in refused:
    program = lit(source, flags)
    assert type(program) is rt._JsRegExpRefusal, source
    try:
        fresh(program)
    except TypeError as error:
        assert str(error).startswith("crabpot:"), error
    else:
        raise AssertionError(source)
def built(program):
    """Whether the slot is filled: read past `__getattr__`."""
    try:
        type(program).fast.__get__(program)
    except AttributeError:
        return False
    return True

assert built(waiting) and not built(lit("never used", ""))
for source, flags in [("(?<y>a)\\k<y>", ""), ("\u00e9+", ""), ("a", "u")]:
    assert built(lit(source, flags)), source
print("what may be refused: built at load")

# A disagreement with oxc, were there one, is loud at the first use.
try:
    rt._js_m_test(fresh(lit("a(", "")), "a")
except TypeError as error:
    print(error)

for source, flags, text, want in [("b", "g", "abcb", 1), ("b", "y", "bb", 0), ("(?:x|b)+?(?=c)(?!d)(?<=b)(?<!z)", "", "abc", 1)]:
    program = lit(source, flags)
    start, errors, answers = threading.Barrier(4), [], []
    def call():
        try:
            start.wait()
            answers.append(rt._js_m_exec(fresh(program), text).index)
        except BaseException as error:
            errors.append(error)
    threads = [threading.Thread(target=call) for _ in range(4)]
    for one in threads: one.start()
    for one in threads: one.join()
    assert not errors and answers == [want] * 4, (source, errors, answers)
print("four first users at once: one answer")

p = rt._JS_DECIMAL
assert type(p) is rt._JsLazyPattern and p.match("12.5").group() == "12.5" and p.match is p.match
for thing in (p, waiting):
    try:
        thing.nothing
    except AttributeError as error:
        assert str(error) == "nothing"
    else:
        raise AssertionError(thing)
print("the runtime's own patterns: compiled at first use")
