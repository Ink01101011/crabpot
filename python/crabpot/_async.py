# crabpot runtime submodule `_async` (J105-AS1, C11; docs/compiler/async-model.md): the JS promise model of package
# mode. A JS promise is a `_JsPromise` (public name `JsPromise`), settled through this thread's own job queue in
# ECMA-262 order (27.2 Promise Objects, 27.7.5.3 Await); no asyncio is involved. An async function's body is a Python
# generator (`await x` is `yield x`) stepped by `_js_async`, which answers the function's promise. A Python caller
# drives the queue with `JsPromise.result()`, `await` (asyncio) or `run_loop()`; a compiled program's entry runs it to
# the end (`_js_p_main`). Host-row mode (a compile with a host file) never loads this file. AS2 adds the timer lists,
# `queueMicrotask` and the async generators here. Every name here is also a name of the core (`__all__`).

from .runtime import (  # noqa: F401
    _JS_OBJECT_CLASS,
    _JS_UNDEFINED,
    _Final,
    _js_b_GeneratorExit,
    _js_b_hasattr,
    _js_b_StopIteration,
    _js_b_tuple,
    _js_call_member,
    _js_catch,
    _js_iterable,
    _js_loosen,
    _js_str,
    _js_symbol_text,
    _js_sys,
    _js_then_of,
    _js_with_this,
    _JsBigInt,
    _JsError,
    _JsNullProto,
    _JsSymbol,
    _JsThrownValue,
    _JsTypeError,
    _mypyc_attr,
)

__all__ = [
    "_JS_P_PENDING",
    "_JS_P_FULFILLED",
    "_JS_P_REJECTED",
    "_JS_P_CYCLE",
    "_JS_P_REENTRY",
    "_JS_P_NEVER",
    "_JS_P_FOREIGN",
    "_JS_P_THREAD",
    "_JS_P_NON_ERROR",
    "_JsAsyncAgent",
    "_JS_P_AGENT",
    "JsRejected",
    "JsNeverSettles",
    "JsUnhandledRejection",
    "_js_p_error_line",
    "_js_p_nsts",
    "_JsPromise",
    "JsPromise",
    "_js_p_python_handles",
    "_js_p_outcome",
    "_js_p_jobs_of",
    "_js_p_fulfill",
    "_js_p_do_reject",
    "_js_p_tracker_handle",
    "_JsAsyncResolving",
    "_JsAsyncResolveFn",
    "_JsAsyncRejectFn",
    "_js_p_foreign",
    "_js_p_do_resolve",
    "_js_p_thenable_job",
    "_js_p_reason",
    "_JS_P_PASS_FULFILL",
    "_JS_P_PASS_REJECT",
    "_js_p_reaction_job",
    "_js_p_perform_then",
    "_js_p_raisable",
    "_js_p_callable",
    "_js_p_do_then",
    "_js_p_do_finally",
    "_JsAsyncThenFinally",
    "_JsAsyncValueThunk",
    "_js_p_method",
    "_js_p_then",
    "_js_p_catch",
    "_js_p_finally",
    "_js_p_new",
    "_js_p_throw",
    "_js_p_no_new",
    "_js_p_resolve",
    "_js_p_reject",
    "_js_p_with_resolvers",
    "_js_p_try",
    "_JsAsyncCombined",
    "_JsAsyncElement",
    "_js_p_combined_done",
    "_JsAsyncSettleOnce",
    "_js_p_combine",
    "_js_p_all",
    "_js_p_all_settled",
    "_js_p_race",
    "_js_p_any",
    "_JsAggregateError",
    "_js_p_is",
    "_JsAsyncResume",
    "_js_async",
    "_js_async_sync",
    "_js_p_step",
    "_js_p_checkpoint",
    "_js_p_drive",
    "run_loop",
    "_js_p_enqueue",
    "_js_p_microtask_job",
    "_js_p_main",
    "_js_p_exit_note",
]

import atexit as _js_p_atexit  # noqa: E402
import collections as _js_p_collections  # noqa: E402
import threading as _js_p_threading  # noqa: E402

_JS_P_PENDING: _Final = 0
_JS_P_FULFILLED: _Final = 1
_JS_P_REJECTED: _Final = 2

_JS_P_CYCLE: _Final = "Chaining cycle detected for promise #<Promise>"
_JS_P_REENTRY: _Final = "crabpot: JsPromise.result() called while JS jobs run (JS cannot wait inside a job)"
_JS_P_NEVER: _Final = (
    "crabpot: the promise can never settle: no job, ref'd timer or immediate is left to run "
    "(Node would exit with it pending)"
)
_JS_P_FOREIGN: _Final = (
    "crabpot: a Python coroutine (or asyncio future) reached compiled code where JS expects a value: "
    "hand it a JsPromise"
)
_JS_P_THREAD: _Final = "crabpot: a JsPromise used from a thread other than the one that made it is outside the subset"
_JS_P_NON_ERROR: _Final = "crabpot: throwing a value that is not an Error is outside the subset"


class _JsAsyncAgent(_js_p_threading.local):
    """The agent of this thread (Node has one per isolate thread): the job queue (a deque of
    `(function, a, b)` called `function(a, b)`), the promises rejected with no handler yet, in the
    order they were rejected, and whether jobs are running."""

    def __init__(self):
        self.jobs = _js_p_collections.deque()
        self.rejections = []
        self.draining = False


_JS_P_AGENT: _Final = _JsAsyncAgent()


class JsRejected(Exception):
    """What a Python caller's drive raises for a promise rejected with a value that is not an Error
    (owner ruling Q-AS0-2); `.reason` is that value. An Error is raised as the very object."""

    def __init__(self, reason):
        Exception.__init__(self, _js_p_nsts(reason))
        self.reason = reason


class JsNeverSettles(Exception):
    """`.result()` / `await` of a promise nothing left could settle (no job, ref'd timer or
    immediate): Node would exit with it pending."""


class JsUnhandledRejection(Exception):
    """A drive reached a microtask checkpoint with a promise rejected and still unhandled: Node
    (`--unhandled-rejections=throw`) ends the process there with status 1. The message is the line
    Node prints for it; `.reason` is the reason, `.code` `ERR_UNHANDLED_REJECTION` for a reason that
    is not an Error (else `None`)."""

    def __init__(self, reason):
        if isinstance(reason, BaseException):
            line = _js_p_error_line(reason)
            code = None
        else:
            line = (
                "UnhandledPromiseRejection: This error originated either by throwing inside of an "
                "async function without a catch block, or by rejecting a promise which was not handled "
                f'with .catch(). The promise rejected with the reason "{_js_p_nsts(reason)}".'
            )
            code = "ERR_UNHANDLED_REJECTION"
        Exception.__init__(self, line)
        self.reason = reason
        self.code = code


def _js_p_error_line(error):
    """The `<name>: <message>` line Node prints under an uncaught Error's source excerpt."""
    if isinstance(error, _JsError):
        return _js_str(error.toString())
    return f"{type(error).__name__}: {error}"


def _js_p_nsts(value):
    """V8's NoSideEffectsToString of a value, as `Promise resolver <v>` and the unhandled-rejection
    line print it: a string as it is, an array `[object Array]`, a plain object `#<Object>`."""
    if value is _JS_UNDEFINED:
        return "undefined"
    if value is None:
        return "null"
    if type(value) is str:
        return value
    if isinstance(value, (bool, int, float, _JsBigInt)):
        return _js_str(value)
    if type(value) is _JsSymbol:
        return _js_symbol_text(value)
    if isinstance(value, list):
        return "[object Array]"
    if type(value) is dict or type(value) is _JsNullProto:
        return "#<Object>"
    if type(value) is _JsPromise:
        return "#<Promise>"
    if isinstance(value, _JsError):
        return _js_str(value.toString())
    raise TypeError(f"crabpot: the text V8 prints for a {type(value).__name__} here is outside the subset")


@_mypyc_attr(native_class=False)
class _JsPromise:
    """A JS promise: [[PromiseState]] (`state`), [[PromiseResult]] (`value`), the fulfil and reject
    reaction lists (`None` once settled) and [[PromiseIsHandled]]; `jobs` is the queue of the agent
    that made it. No own JS property: every read answers `%Promise.prototype%`'s members."""

    __slots__ = ("state", "value", "fulfills", "rejects", "handled", "jobs")
    _js_tag = "Promise"

    def __init__(self):
        self.state = _JS_P_PENDING
        self.value = _JS_UNDEFINED
        self.fulfills = []
        self.rejects = []
        self.handled = False
        self.jobs = _JS_P_AGENT.jobs

    def __repr__(self):
        state = ("pending", "fulfilled", "rejected")[self.state]
        return f"<JsPromise {state}>"

    # ---- the Python face (owner rulings Q-P6-1 (B), Q-AS0-2, Q-AS0-3)
    def result(self):
        """Run this thread's JS jobs until the promise settles; answer its value, or raise its
        reason (an Error as itself, anything else as `JsRejected`)."""
        _js_p_python_handles(self)
        _js_p_drive(self)
        return _js_p_outcome(self)

    def __await__(self):
        _js_p_python_handles(self)
        _js_p_drive(self)
        if False:  # pragma: no cover - makes this a generator: an asyncio-compatible awaitable
            yield None
        return _js_p_outcome(self)

    @classmethod
    def resolve(cls, value=_JS_UNDEFINED):
        """`Promise.resolve(value)`, made by a Python caller."""
        return _js_p_resolve(value)

    @classmethod
    def reject(cls, reason=_JS_UNDEFINED):
        """`Promise.reject(reason)`, made by a Python caller."""
        return _js_p_reject(reason)

    @classmethod
    def with_resolvers(cls):
        """`Promise.withResolvers()` for a Python caller: `(promise, resolve, reject)`. Settling it
        queues its jobs; they run at the next drive."""
        p = _JsPromise()
        record = _JsAsyncResolving(p)
        return p, _JsAsyncResolveFn(record), _JsAsyncRejectFn(record)


JsPromise = _JsPromise


def _js_p_python_handles(p):
    if type(p) is not _JsPromise:
        raise TypeError("crabpot: not a JsPromise")
    if not p.handled:
        _js_p_tracker_handle(p)
        p.handled = True


def _js_p_outcome(p):
    if p.state == _JS_P_FULFILLED:
        return p.value
    if p.state == _JS_P_REJECTED:
        reason = p.value
        if isinstance(reason, BaseException):
            raise reason
        raise JsRejected(reason)
    raise JsNeverSettles(_JS_P_NEVER)


def _js_p_jobs_of(p):
    """The queue `p`'s jobs go to: its own agent's, which must be this thread's."""
    jobs = p.jobs
    if jobs is not _JS_P_AGENT.jobs:
        raise TypeError(_JS_P_THREAD)
    return jobs


# ---- 27.2.1.4 FulfillPromise, 27.2.1.7 RejectPromise, 27.2.1.9 HostPromiseRejectionTracker
def _js_p_fulfill(p, value):
    reactions = p.fulfills
    p.value = value
    p.state = _JS_P_FULFILLED
    p.fulfills = p.rejects = None
    if reactions:
        jobs = _js_p_jobs_of(p)
        for reaction in reactions:
            jobs.append((_js_p_reaction_job, reaction, value))


def _js_p_do_reject(p, reason):
    reactions = p.rejects
    p.value = reason
    p.state = _JS_P_REJECTED
    p.fulfills = p.rejects = None
    jobs = _js_p_jobs_of(p)
    if not p.handled:
        _JS_P_AGENT.rejections.append(p)
    for reaction in reactions:
        jobs.append((_js_p_reaction_job, reaction, reason))


def _js_p_tracker_handle(p):
    """The tracker's "handle": a rejected promise gets its first handler."""
    if p.state == _JS_P_REJECTED:
        rejections = _JS_P_AGENT.rejections
        if p in rejections:
            rejections.remove(p)


# ---- 27.2.1.3 CreateResolvingFunctions and 27.2.1.3.2 Promise Resolve Functions
@_mypyc_attr(native_class=False)
class _JsAsyncResolving:
    """The [[AlreadyResolved]] record a resolve and a reject function share."""

    __slots__ = ("promise", "done")

    def __init__(self, promise):
        self.promise = promise
        self.done = False


@_mypyc_attr(native_class=False)
class _JsAsyncResolveFn:
    """A promise's resolve function: a JS function of `length` 1 and `name` `""`."""

    __slots__ = ("record",)

    def __init__(self, record):
        self.record = record

    def __call__(self, resolution=_JS_UNDEFINED, *_args, _js_this=_JS_UNDEFINED):
        record = self.record
        if not record.done:
            record.done = True
            _js_p_do_resolve(record.promise, resolution)
        return _JS_UNDEFINED

    def _js_face(self, key):
        return "" if key == "name" else 1


@_mypyc_attr(native_class=False)
class _JsAsyncRejectFn:
    """A promise's reject function: a JS function of `length` 1 and `name` `""`."""

    __slots__ = ("record",)

    def __init__(self, record):
        self.record = record

    def __call__(self, reason=_JS_UNDEFINED, *_args, _js_this=_JS_UNDEFINED):
        record = self.record
        if not record.done:
            record.done = True
            _js_p_do_reject(record.promise, reason)
        return _JS_UNDEFINED

    def _js_face(self, key):
        return "" if key == "name" else 1


def _js_p_foreign(value):
    """A Python coroutine or asyncio future where JS expects a value: JS would see a plain object,
    the Python author meant a promise; either reading is a guess, so it stops loudly."""
    kind = type(value)
    if kind is not _JsPromise and _js_b_hasattr(kind, "__await__"):
        raise TypeError(_JS_P_FOREIGN)


def _js_p_do_resolve(p, resolution):
    """Resolve `p` with `resolution` (its [[AlreadyResolved]] already checked): itself is the
    TypeError of a cycle; a thenable is adopted in a NewPromiseResolveThenableJob; anything else
    fulfils it."""
    kind = type(resolution)
    if kind is _JsPromise:
        if resolution is p:
            _js_p_do_reject(p, _JsTypeError(_JS_P_CYCLE))
            return
        # `then` is %Promise.prototype.then% (a promise has no own property).
        _js_p_jobs_of(p).append((_js_p_thenable_job, p, resolution))
        return
    if kind is dict or kind is _JsNullProto or isinstance(resolution, _JS_OBJECT_CLASS):
        then = _js_then_of(resolution)
        if then is not None:
            _js_p_jobs_of(p).append((_js_p_thenable_job, p, (resolution, then)))
            return
    elif not (
        kind is str or kind is int or kind is float or kind is bool or kind is list
        or resolution is None or resolution is _JS_UNDEFINED
    ):
        _js_p_foreign(resolution)
    _js_p_fulfill(p, resolution)


def _js_p_thenable_job(p, thenable):
    """27.2.2.2 NewPromiseResolveThenableJob: call the thenable's `then` (read once, when the
    resolve function ran) with two fresh resolving functions of `p`, `this` the thenable; a JS
    throw rejects `p` unless one of them already ran."""
    record = _JsAsyncResolving(p)
    if type(thenable) is _JsPromise:
        _js_p_perform_then(thenable, _JsAsyncResolveFn(record), _JsAsyncRejectFn(record), None)
        return
    obj, then = thenable
    try:
        _js_loosen(_js_with_this(then, obj), 2)(_JsAsyncResolveFn(record), _JsAsyncRejectFn(record))
    except BaseException as error:
        reason = _js_p_reason(error)
        if not record.done:
            record.done = True
            _js_p_do_reject(p, reason)


def _js_p_reason(error):
    """The JS value a Python exception carries out of compiled code: a JS throw's value (an Error,
    or `_JsThrownValue`'s value); a refusal or any other Python error is re-raised, never a JS
    rejection."""
    if type(error) is _JsThrownValue:
        return error.value
    return _js_catch(error)


# ---- 27.2.2.1 PromiseReactionJob, 27.2.5.4.1 PerformPromiseThen
# A reaction is `(derived, handler)`: `derived` the promise its answer resolves (`None`: no
# capability), `handler` a callable of one argument, `_JS_P_PASS_FULFILL` / `_JS_P_PASS_REJECT` (no
# handler: the value or reason goes on to `derived`) or a `_JsAsyncResume` (an await).
_JS_P_PASS_FULFILL: _Final = object()
_JS_P_PASS_REJECT: _Final = object()


def _js_p_reaction_job(reaction, argument):
    derived, handler = reaction
    if handler is _JS_P_PASS_FULFILL:
        if derived is not None:
            _js_p_do_resolve(derived, argument)
        return
    if handler is _JS_P_PASS_REJECT:
        if derived is not None:
            _js_p_do_reject(derived, argument)
        return
    if type(handler) is _JsAsyncResume:
        _js_p_step(handler, reaction is handler.on_reject, argument, True)
        return
    try:
        answer = handler(argument)
    except BaseException as error:
        reason = _js_p_reason(error)
        if derived is not None:
            _js_p_do_reject(derived, reason)
        return
    if derived is not None:
        _js_p_do_resolve(derived, answer)


def _js_p_perform_then(p, on_fulfilled, on_rejected, derived):
    """PerformPromiseThen with handlers already checked (callable, or `None`: none)."""
    fulfill = (derived, _JS_P_PASS_FULFILL if on_fulfilled is None else on_fulfilled)
    reject = (derived, _JS_P_PASS_REJECT if on_rejected is None else on_rejected)
    state = p.state
    if state == _JS_P_PENDING:
        p.fulfills.append(fulfill)
        p.rejects.append(reject)
    elif state == _JS_P_FULFILLED:
        _js_p_jobs_of(p).append((_js_p_reaction_job, fulfill, p.value))
    else:
        if not p.handled:
            _js_p_tracker_handle(p)
        _js_p_jobs_of(p).append((_js_p_reaction_job, reject, p.value))
    p.handled = True


def _js_p_raisable(reason):
    """`reason` as a Python exception to raise: an Error is itself, any other value travels in a
    `_JsThrownValue` (a `catch` refuses it loudly: the subset throws Errors only)."""
    if isinstance(reason, BaseException):
        return reason
    return _JsThrownValue(reason)


def _js_p_callable(handler):
    """IsCallable for a `then` handler: a function, else `None` (dropped)."""
    if handler is _JS_UNDEFINED or handler is None or not callable(handler):
        return None
    if isinstance(handler, type):
        raise TypeError("crabpot: a class handed to a promise as a handler is outside the subset")
    return _js_loosen(handler, 1)


# ---- 27.2.5 the prototype: then, catch, finally
def _js_p_do_then(p, on_fulfilled=_JS_UNDEFINED, on_rejected=_JS_UNDEFINED):
    derived = _JsPromise()
    _js_p_perform_then(p, _js_p_callable(on_fulfilled), _js_p_callable(on_rejected), derived)
    return derived


def _js_p_do_finally(p, on_finally=_JS_UNDEFINED):
    if on_finally is _JS_UNDEFINED or on_finally is None or not callable(on_finally):
        return _js_p_do_then(p, on_finally, on_finally)
    if isinstance(on_finally, type):
        raise TypeError("crabpot: a class handed to a promise as a handler is outside the subset")
    return _js_p_do_then(p, _JsAsyncThenFinally(on_finally, False), _JsAsyncThenFinally(on_finally, True))


@_mypyc_attr(native_class=False)
class _JsAsyncThenFinally:
    """27.2.5.3.1-2 thenFinally / catchFinally: call `on_finally()` with no argument, resolve its
    answer, then re-deliver the value (or re-throw the reason)."""

    __slots__ = ("on_finally", "throws")

    def __init__(self, on_finally, throws):
        self.on_finally = on_finally
        self.throws = throws

    def __call__(self, value=_JS_UNDEFINED):
        answer = _js_loosen(self.on_finally, 0)()
        promise = _js_p_resolve(answer)
        return _js_p_do_then(promise, _JsAsyncValueThunk(value, self.throws))


@_mypyc_attr(native_class=False)
class _JsAsyncValueThunk:
    __slots__ = ("value", "throws")

    def __init__(self, value, throws):
        self.value = value
        self.throws = throws

    def __call__(self, *_args):
        if self.throws:
            raise _js_p_raisable(self.value)
        return self.value


def _js_p_method(receiver, key, text):
    """`receiver.then` / `.catch` / `.finally` as the callee of a call in package mode: a promise's
    own method; on any other receiver the member it holds (a user thenable's `then`), as any member
    call reads it."""
    if text is None and type(receiver) is not _JsPromise:
        raise TypeError(f"crabpot: .{key}() of a receiver V8 words differently is outside the subset")
    if type(receiver) is _JsPromise:
        if key == "then":
            return lambda *args: _js_p_do_then(receiver, *args[:2])
        if key == "catch":
            return lambda *args: _js_p_do_then(receiver, _JS_UNDEFINED, args[0] if args else _JS_UNDEFINED)
        return lambda *args: _js_p_do_finally(receiver, args[0] if args else _JS_UNDEFINED)
    return _js_call_member(receiver, key, text)


def _js_p_then(receiver, text, *args):
    """`receiver.then(...args)`: see `_js_p_method`."""
    if type(receiver) is _JsPromise:
        return _js_p_do_then(receiver, *args[:2])
    return _js_p_method(receiver, "then", text)(*args)


def _js_p_catch(receiver, text, *args):
    """`receiver.catch(...args)`: `Invoke(receiver, "then", undefined, onRejected)`."""
    if type(receiver) is _JsPromise:
        return _js_p_do_then(receiver, _JS_UNDEFINED, args[0] if args else _JS_UNDEFINED)
    return _js_p_method(receiver, "catch", text)(*args)


def _js_p_finally(receiver, text, *args):
    """`receiver.finally(...args)`."""
    if type(receiver) is _JsPromise:
        return _js_p_do_finally(receiver, args[0] if args else _JS_UNDEFINED)
    return _js_p_method(receiver, "finally", text)(*args)


# ---- 27.2.3 the constructor, 27.2.4 the statics
def _js_p_new(executor=_JS_UNDEFINED, *_args):
    """`new Promise(executor)`: the executor runs at once with (resolve, reject), `this`
    undefined; its JS throw rejects the promise unless it was already resolved."""
    if executor is _JS_UNDEFINED or executor is None or not callable(executor) or isinstance(executor, type):
        if isinstance(executor, type):
            raise TypeError("crabpot: a class handed to new Promise is outside the subset")
        raise _JsTypeError(f"Promise resolver {_js_p_nsts(executor)} is not a function")
    p = _JsPromise()
    record = _JsAsyncResolving(p)
    try:
        _js_loosen(executor, 2)(_JsAsyncResolveFn(record), _JsAsyncRejectFn(record))
    except BaseException as error:
        reason = _js_p_reason(error)
        if not record.done:
            record.done = True
            _js_p_do_reject(p, reason)
    return p


def _js_p_throw(value):
    """`throw value` in an async body: an Error is raised as itself; any other value travels as a
    `_JsThrownValue`, which rejects the body's promise with the value exactly (a `catch` that would
    take it is the `throw` refusal, `_js_catch`)."""
    if isinstance(value, BaseException):
        return value
    return _JsThrownValue(value)


def _js_p_no_new(*_args):
    """`Promise(...)` called without `new`."""
    raise _JsTypeError("Promise constructor cannot be invoked without 'new'")


def _js_p_resolve(value=_JS_UNDEFINED, *_args):
    """`Promise.resolve(value)` (27.2.4.7 PromiseResolve): a promise is itself."""
    if type(value) is _JsPromise:
        return value
    p = _JsPromise()
    _js_p_do_resolve(p, value)
    return p


def _js_p_reject(reason=_JS_UNDEFINED, *_args):
    """`Promise.reject(reason)`: never unwraps its reason."""
    p = _JsPromise()
    _js_p_do_reject(p, reason)
    return p


def _js_p_with_resolvers(*_args):
    """`Promise.withResolvers()`: `{promise, resolve, reject}`, in that key order."""
    p = _JsPromise()
    record = _JsAsyncResolving(p)
    return {"promise": p, "resolve": _JsAsyncResolveFn(record), "reject": _JsAsyncRejectFn(record)}


def _js_p_try(fn=_JS_UNDEFINED, *args):
    """`Promise.try(fn, ...args)`: `fn` called at once; a JS throw rejects, an answer resolves."""
    p = _JsPromise()
    if fn is _JS_UNDEFINED or fn is None or not callable(fn) or isinstance(fn, type):
        raise TypeError("crabpot: Promise.try of a value that is not a function is outside the subset")
    try:
        answer = _js_loosen(fn, len(args))(*args)
    except BaseException as error:
        _js_p_do_reject(p, _js_p_reason(error))
        return p
    _js_p_do_resolve(p, answer)
    return p


@_mypyc_attr(native_class=False)
class _JsAsyncCombined:
    """One combinator call's shared state: the answer's resolve and reject functions (one
    [[AlreadyResolved]] record), the values (or settled records, or rejection reasons) in iteration
    order, and how many are still outstanding."""

    __slots__ = ("resolve", "reject", "values", "remaining", "kind")

    def __init__(self, promise, kind):
        record = _JsAsyncResolving(promise)
        self.resolve = _JsAsyncSettleOnce(record, False)
        self.reject = _JsAsyncSettleOnce(record, True)
        self.values = []
        self.remaining = 1
        self.kind = kind


@_mypyc_attr(native_class=False)
class _JsAsyncElement:
    """A combinator's per-element resolve (or reject) element function, with its
    [[AlreadyCalled]] flag: no closure per element."""

    __slots__ = ("state", "index", "rejects", "called")

    def __init__(self, state, index, rejects):
        self.state = state
        self.index = index
        self.rejects = rejects
        self.called = False

    def __call__(self, x=_JS_UNDEFINED, *_args):
        if self.called:
            return _JS_UNDEFINED
        self.called = True
        state = self.state
        if state.kind == "allSettled":
            state.values[self.index] = (
                {"status": "rejected", "reason": x} if self.rejects else {"status": "fulfilled", "value": x}
            )
        else:  # all: the values; any: the reasons
            state.values[self.index] = x
        state.remaining -= 1
        if state.remaining == 0:
            _js_p_combined_done(state)
        return _JS_UNDEFINED


def _js_p_combined_done(state):
    if state.kind == "any":
        state.reject(_JsAggregateError(list(state.values), "All promises were rejected"))
    else:
        state.resolve(list(state.values))


@_mypyc_attr(native_class=False)
class _JsAsyncSettleOnce:
    """The answer promise's resolve (or reject) function, shared by every element that settles it
    directly (`race`'s both, `all`'s reject, `any`'s resolve): the first call wins."""

    __slots__ = ("record", "rejects")

    def __init__(self, record, rejects):
        self.record = record
        self.rejects = rejects

    def __call__(self, x=_JS_UNDEFINED, *_args):
        record = self.record
        if not record.done:
            record.done = True
            if self.rejects:
                _js_p_do_reject(record.promise, x)
            else:
                _js_p_do_resolve(record.promise, x)
        return _JS_UNDEFINED


def _js_p_combine(items, kind):
    """`Promise.all` / `allSettled` / `race` / `any` over the iterable `items` (27.2.4.1-5): each
    element through `Promise.resolve` and `then`, in iteration order. A value that does not
    iterate, or an iterator that throws, rejects the answer (its `return` is not called)."""
    p = _JsPromise()
    state = _JsAsyncCombined(p, kind)
    jobs = p.jobs
    try:
        iterable = _js_iterable(items)
        index = 0
        for item in iterable:
            if type(item) is _JsPromise:
                nxt = item
            else:
                kind_of = type(item)
                if (
                    kind_of is str or kind_of is int or kind_of is float or kind_of is bool
                    or item is None or item is _JS_UNDEFINED
                ):
                    # A value that is no thenable: `Promise.resolve(item)` would be a fulfilled
                    # promise nobody else sees, its `then` one reaction job with the value.
                    nxt = None
                else:
                    nxt = _js_p_resolve(item)
            if kind == "race":
                on_ful, on_rej = state.resolve, state.reject
            else:
                state.values.append(_JS_UNDEFINED)
                state.remaining += 1
                if kind == "all":
                    on_ful, on_rej = _JsAsyncElement(state, index, False), state.reject
                elif kind == "allSettled":
                    on_ful, on_rej = _JsAsyncElement(state, index, False), _JsAsyncElement(state, index, True)
                else:
                    on_ful, on_rej = state.resolve, _JsAsyncElement(state, index, True)
                index += 1
            # Invoke(nextPromise, "then", ...): a promise's own `then`. Its derived promise is seen
            # by nobody and its handlers (the element functions) never throw: none is made.
            if nxt is None:
                jobs.append((_js_p_reaction_job, (None, on_ful), item))
            else:
                _js_p_perform_then(nxt, on_ful, on_rej, None)
    except BaseException as error:
        state.reject(_js_p_reason(error))
        return p
    if kind != "race":
        state.remaining -= 1
        if state.remaining == 0:
            _js_p_combined_done(state)
    return p


def _js_p_all(items=_JS_UNDEFINED, *_args):
    return _js_p_combine(items, "all")


def _js_p_all_settled(items=_JS_UNDEFINED, *_args):
    return _js_p_combine(items, "allSettled")


def _js_p_race(items=_JS_UNDEFINED, *_args):
    return _js_p_combine(items, "race")


def _js_p_any(items=_JS_UNDEFINED, *_args):
    return _js_p_combine(items, "any")


@_mypyc_attr(native_class=False)
class _JsAggregateError(_JsError):
    """`AggregateError`: `errors` (an array, own), `message`; `String(e)` is `AggregateError: <message>`."""

    _js_name = "AggregateError"
    _js_own = frozenset({"message", "name", "toString", "errors"})
    name = "AggregateError"

    def __init__(self, errors=_JS_UNDEFINED, message=_JS_UNDEFINED, *_):
        _JsError.__init__(self, message)
        self.errors = list(_js_iterable(errors))


def _js_p_is(value):
    """`value instanceof Promise`: exactly a `_JsPromise` (no subclass exists in the subset)."""
    if type(value) is _JsPromise:
        return True
    _js_p_foreign(value)
    return False


# ---- 27.7.5.3 Await, and the async function driver
@_mypyc_attr(native_class=False)
class _JsAsyncResume:
    """A suspended async body: its generator and its promise. One record per call, its two
    reactions made once (no closure per step)."""

    __slots__ = ("gen", "promise", "on_fulfill", "on_reject")

    def __init__(self, gen, promise):
        self.gen = gen
        self.promise = promise
        self.on_fulfill = (None, self)
        self.on_reject = (None, self)


def _js_async(gen):
    """An async function called: its promise; the body (the generator `gen`) runs at once up to
    its first `await`."""
    p = _JsPromise()
    _js_p_step(_JsAsyncResume(gen, p), False, None)
    return p


def _js_async_sync(body, *args, **kwargs):
    """An async function whose body never awaits: its answer (or JS throw) settles the promise at
    the call."""
    p = _JsPromise()
    try:
        answer = body(*args, **kwargs)
    except BaseException as error:
        _js_p_do_reject(p, _js_p_reason(error))
        return p
    _js_p_do_resolve(p, answer)
    return p


def _js_p_step(r, throw, argument, resumed=False):
    """Resume the body with the awaited value (or throw the reason into it), run it to its next
    `await` or its end. Its end resolves its promise; a JS throw rejects it; a refusal or a Python
    error leaves the step (and the drive) loudly.

    `resumed`: this step is the body's own resume job (`_js_p_reaction_job`), run by the drain with
    nothing after it. When the queue is empty at its next `await` of a value that settles at once
    (a non-thenable, or a settled JsPromise), the resume job that `await` queues would be the very
    next job to run, with no checkpoint between: the body continues in place (the same order, no
    queue round trip). A first step (the call) always suspends: its caller runs first (a41)."""
    gen = r.gen
    jobs = _JS_P_AGENT.jobs
    while True:
        try:
            if throw:
                awaited = gen.throw(_js_p_raisable(argument))
            else:
                awaited = gen.send(argument)
        except _js_b_StopIteration as stop:
            _js_p_do_resolve(r.promise, stop.value)
            return
        except BaseException as error:
            _js_p_do_reject(r.promise, _js_p_reason(error))
            return
        # Await (27.7.5.3) with the fast path of async-model.md 3.2: no promise is made for a value
        # that is no thenable, nor for a JsPromise.
        kind = type(awaited)
        if kind is _JsPromise:
            state = awaited.state
            if state == _JS_P_PENDING:
                awaited.fulfills.append(r.on_fulfill)
                awaited.rejects.append(r.on_reject)
                awaited.handled = True
                return
            if state == _JS_P_FULFILLED:
                if resumed and not jobs and awaited.jobs is jobs:
                    awaited.handled = True
                    throw = False
                    argument = awaited.value
                    continue
                _js_p_jobs_of(awaited).append((_js_p_reaction_job, r.on_fulfill, awaited.value))
            else:
                if not awaited.handled:
                    _js_p_tracker_handle(awaited)
                if resumed and not jobs and awaited.jobs is jobs:
                    awaited.handled = True
                    throw = True
                    argument = awaited.value
                    continue
                _js_p_jobs_of(awaited).append((_js_p_reaction_job, r.on_reject, awaited.value))
            awaited.handled = True
            return
        if kind is dict:
            # a plain object: a thenable only when it has a `then` (checked in full below)
            thenable = "then" in awaited and _js_then_of(awaited) is not None
        elif (
            kind is str or kind is int or kind is float or kind is bool or kind is list
            or awaited is None or awaited is _JS_UNDEFINED
        ):
            thenable = False
        elif kind is _JsNullProto or isinstance(awaited, _JS_OBJECT_CLASS):
            thenable = _js_then_of(awaited) is not None
        else:
            _js_p_foreign(awaited)
            thenable = False
        if thenable:
            # a new promise, its NewPromiseResolveThenableJob queued first
            promise = _js_p_resolve(awaited)
            promise.fulfills.append(r.on_fulfill)
            promise.rejects.append(r.on_reject)
            promise.handled = True
            return
        if resumed and not jobs:
            throw = False
            argument = awaited
            continue
        jobs.append((_js_p_reaction_job, r.on_fulfill, awaited))
        return


# ---- the checkpoint and the drives (async-model.md 2.7, 2.8)
def _js_p_checkpoint():
    """A microtask checkpoint: run every queued job, then report the first promise still rejected
    with no handler (Node ends the process there: the drive raises `JsUnhandledRejection`)."""
    agent = _JS_P_AGENT
    if agent.draining:
        raise TypeError(_JS_P_REENTRY)
    jobs = agent.jobs
    agent.draining = True
    try:
        while jobs:
            fn, a, b = jobs.popleft()
            fn(a, b)
    finally:
        agent.draining = False
    rejections = agent.rejections
    while rejections:
        p = rejections.pop(0)
        if not p.handled:
            error = JsUnhandledRejection(p.value)
            if isinstance(p.value, BaseException):
                error.__cause__ = p.value
            raise error


def _js_p_drive(p):
    """Run this thread's JS work until `p` settles or nothing is left to run."""
    _js_p_checkpoint()
    # AS2: the timers and immediates run here, a checkpoint after each callback.


def run_loop():
    """Run this thread's JS jobs (and, with AS2, timers and immediates) until nothing is left: the
    point where Node would exit."""
    _js_p_checkpoint()


def _js_p_enqueue(callback):
    """A test-only microtask (AS2's `queueMicrotask` replaces it)."""
    _JS_P_AGENT.jobs.append((_js_p_microtask_job, callback, None))


def _js_p_microtask_job(callback, _unused):
    callback()


def _js_p_main():
    """A compiled program's entry, after its module body ran: run the loop to its end as Node does.
    An unhandled rejection prints Node's line on stderr and exits with status 1."""
    try:
        run_loop()
    except JsUnhandledRejection as error:
        _JS_P_AGENT.jobs.clear()
        _js_sys.stdout.flush()
        _js_sys.stderr.write(f"{error}\n")
        _js_sys.stderr.flush()
        raise SystemExit(1) from None


def _js_p_exit_note():
    """Owner ruling Q-AS0-1: JS work left queued when an importing interpreter exits is not run;
    one stderr line names it."""
    jobs = len(_JS_P_AGENT.jobs)
    if jobs:
        _js_sys.stderr.write(
            f"crabpot: {jobs} JS jobs and 0 timers were left unrun at exit "
            "(call run_loop() to run them as Node would)\n"
        )


_js_p_atexit.register(_js_p_exit_note)
