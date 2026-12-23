# Row 1: argv[1] = a folder with pkg/ (host.mjs compiled, --runtime-module ._crabpot_runtime).
import sys
sys.path.insert(0, sys.argv[1])
from pkg.host import B, make  # noqa: E402
from pkg import _crabpot_runtime as R  # noqa: E402
class M(B):
    @property
    def message(self): return "own:" + self._m
    @message.setter
    def message(self, v): self._m = v
class N(B):
    @property
    def message(self): raise AttributeError("boom")
    @message.setter
    def message(self, v): pass
class P(B):
    @property
    def message(self): return self.nowhere
    @message.setter
    def message(self, v): pass
for c in (M, N, P):
    try: print(c.__name__, repr(c("m").message))
    except AttributeError as e: print(c.__name__, "AttributeError", e)
print("getattr default:", getattr(N("m"), "message", "-"))
print("unassigned:", make().later is R._JS_UNDEFINED, make().mro is R._JS_UNDEFINED)
