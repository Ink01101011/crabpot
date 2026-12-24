# crabpot runtime submodule `_async` (J105-AS1, C11; docs/compiler/async-model.md): the JS promise model of package

# mode. A JS promise is a `_JsPromise` (public name `JsPromise`), settled through this thread's own job queue in
# ECMA-262 order (27.2 Promise Objects, 27.7.5.3 Await); no asyncio is involved. An async function's body is a Python
# generator (`await x` is `yield x`) stepped by `_js_async`, which answers the function's promise. A Python caller
# drives the queue with `JsPromise.result()`, `await` (asyncio) or `run_loop()`; a compiled program's entry runs it to
# the end (`_js_p_main`). Host-row mode (a compile with a host file) never loads this file. AS2 adds the timer lists,
# `queueMicrotask` and the async generators here. Every name here is also a name of the core (`__all__`).

from .runtime import (  # noqa: F401
    _JS_ITER_TYPES,
    _JS_SYM_ASYNC_ITERATOR,
    _JS_SYM_ITERATOR,
    _js_get,
    _js_truthy,
    _JsMap,
    _JsSet,
    _JS_OBJECT_CLASS,
    _JS_UNDEFINED,
    _Final,
    _js_b_GeneratorExit,
    _js_b_hasattr,
    _js_b_next,
    _js_b_RecursionError,
    _js_b_StopIteration,
    _js_call_member,
    _js_catch,
    _js_iterable,
    _js_loosen,
    _js_str,
    _js_module_getattr,
    _js_symbol_text,
    _js_sys,
    _js_to_number,
    _js_typeof,
    _js_then_of,
    _js_with_this,
    _JsBigInt,
    _JsAggregateError,
    _JsError,
    _JsNullProto,
    _JsProxyBase,
    _JsSymbol,
    _JsThrownValue,
    _JsTypeError,
    _JsViewBase,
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
    "_js_p_is",
    "_JsAsyncResume",
    "_js_async",
    "_js_async_sync",
    "_js_p_step",
    "_js_p_checkpoint",
    "_js_p_drive",
    "run_loop",
    "_js_p_microtask_job",
    "_js_p_tick_queue",
    "_js_p_next_tick",
    "_JS_P_TIMEOUT_MAX",
    "_js_p_now",
    "_js_p_received",
    "_js_p_check_callback",
    "_js_p_warn",
    "_js_p_delay",
    "_JsAsyncTimerList",
    "_JsAsyncTimeout",
    "_js_p_insert",
    "_js_p_unenroll",
    "_js_p_new_timer",
    "_js_p_set_timeout",
    "_js_p_set_interval",
    "_js_p_clear_timeout",
    "_js_p_ref",
    "_js_p_refresh",
    "_js_p_close",
    "_js_p_call",
    "_js_p_process_timers",
    "_js_p_list_on_timeout",
    "_JsAsyncImmediate",
    "_js_p_set_immediate",
    "_js_p_ref_immediate",
    "_js_p_clear_immediate",
    "_js_p_process_immediates",
    "_js_p_queue_microtask",
    "_js_p_wait_ms",
    "_js_p_iteration",
    "_js_p_main",
    "_js_p_fatal",
    "_JsAsyncTla",
    "_JsAsyncTlaReady",
    "_JsAsyncTlaFailed",
    "_js_p_tla_record",
    "_js_p_tla_ready",
    "_js_p_tla_failed",
    "_js_p_tla_start",
    "_js_p_adopt_erased",
    "_js_p_compiled_main",
    "_js_p_tla_later_import",
    "_js_p_tla_unsettled",
    "_JsAsyncIterResult",
    "_JsAsyncForAwait",
    "_JS_P_SYNC_ITERABLE",
    "_JS_P_END",
    "_js_p_symbol_method",
    "_js_p_is_object",
    "_js_p_fa_open",
    "_JsAsyncSyncProtocol",
    "_js_p_fa_next",
    "_js_p_from_sync",
    "_JsAsyncUnwrap",
    "_JsAsyncSyncCloser",
    "_js_p_sync_close",
    "_js_p_fa_step",
    "_js_p_fa_close",
    "_js_p_fa_closed",
    "_js_p_fa_close_quiet",
    "_js_p_fa_exit",
    "_JsAsyncReturn",
    "_JsAsyncYield",
    "_JS_P_AG_START",
    "_JS_P_AG_YIELD",
    "_JS_P_AG_EXECUTING",
    "_JS_P_AG_RETURNING",
    "_JS_P_AG_DONE",
    "_JsAsyncGenerator",
    "_js_p_agen",
    "_JsAsyncGenResume",
    "_js_p_ag_await",
    "_js_p_ag_step",
    "_js_p_ag_complete",
    "_js_p_ag_finish",
    "_js_p_ag_drain",
    "_js_p_ag_await_return",
    "_JsAsyncGenReturned",
    "_js_p_ag_delegate",
    "_js_p_forget",
    "_js_p_exit_note",
]

import atexit as _js_p_atexit  # noqa: E402
import collections as _js_p_collections  # noqa: E402
import heapq as _js_p_heapq  # noqa: E402
import threading as _js_p_threading  # noqa: E402
import time as _js_p_time  # noqa: E402
import traceback as _js_p_traceback  # noqa: E402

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


class _JsAsyncAgent(_js_p_threading.local):
    """The agent of this thread (Node has one per isolate thread): the job queue (a deque of
    `(function, a, b)` called `function(a, b)`), the promises rejected with no handler yet, in the
    order they were rejected, and whether jobs are running."""

    def __init__(self):
        self.jobs = _js_p_collections.deque()
        # J105-ASX (ASR m2): an insertion-ordered dict (promise -> None), so a handle is O(1).
        self.rejections = {}
        self.draining = False
        # J105-ASX (merge of NG): the loop's iterations running (a timer's or an immediate's
        # callback runs inside one): a tick queued there runs at the next checkpoint.
        self.looping = 0
        # J105-AS2 (async-model.md 4): process.nextTick's queue, run before the jobs at each
        # checkpoint; the timer lists (one per duration, `lib/internal/timers.js`'s
        # `timerListMap`) and their heap keyed by (expiry, list id); the ref'd timers; the
        # immediate queue and its ref'd count; the timers a number or string id names
        # (`knownTimersById`); the monotonic clock's origin.
        self.ticks = _js_p_collections.deque()
        self.lists = {}
        self.heap = []
        self.list_ids = 0
        self.timer_ids = 0
        self.timer_refs = 0
        self.immediates = _js_p_collections.deque()
        self.immediate_refs = 0
        self.known = {}
        self.origin = _js_p_time.monotonic_ns()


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
        """`await p` in asyncio: JS jobs and due callbacks run at once; while the next JS timer is
        not due the awaiting task yields to asyncio's loop (`asyncio.sleep`), so other tasks run
        meanwhile (J105-AS2)."""
        _js_p_python_handles(self)
        agent = _JS_P_AGENT
        _js_p_checkpoint()
        while self.state == _JS_P_PENDING:
            wait = _js_p_wait_ms(agent)
            if wait is None:
                break
            if wait > 0:
                import asyncio

                yield from asyncio.sleep(wait / 1000).__await__()
            _js_p_iteration(agent)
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
    # J105-ASX (ASR m1): another thread's promise is driven by that thread's loop, never this one.
    if p.jobs is not _JS_P_AGENT.jobs:
        raise TypeError(_JS_P_THREAD)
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
        _JS_P_AGENT.rejections[p] = None
    for reaction in reactions:
        jobs.append((_js_p_reaction_job, reaction, reason))


def _js_p_tracker_handle(p):
    """The tracker's "handle": a rejected promise gets its first handler."""
    if p.state == _JS_P_REJECTED:
        _JS_P_AGENT.rejections.pop(p, None)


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
        # all: the values; any: the reasons
        else:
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


def _js_p_is(value):
    """`value instanceof Promise`: exactly a `_JsPromise` (no subclass exists in the subset)."""
    if type(value) is _JsPromise:
        return True
    if isinstance(value, _JsProxyBase):
        return value._px_instance(_js_p_is, "Promise")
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
            # The body ended: its two reactions (each holding the record) are dropped, so the
            # record is freed at once, not left as a cycle for the collector (J105-AS2 perf).
            r.on_fulfill = r.on_reject = None
            _js_p_do_resolve(r.promise, stop.value)
            return
        except BaseException as error:
            r.on_fulfill = r.on_reject = None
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
def _js_p_checkpoint(jobs_first=False):
    """A microtask checkpoint: run every queued job, then report the first promise still rejected
    with no handler (Node ends the process there: the drive raises `JsUnhandledRejection`)."""
    agent = _JS_P_AGENT
    if agent.draining:
        raise TypeError(_JS_P_REENTRY)
    jobs = agent.jobs
    ticks = agent.ticks
    agent.draining = True
    try:
        # J105-AS2: Node's processTicksAndRejections: the nextTick queue, then the microtasks,
        # again while a microtask queued a tick.
        while True:
            while ticks and not jobs_first:
                fn, a, b = ticks.popleft()
                fn(a, b)
            jobs_first = False
            while jobs:
                fn, a, b = jobs.popleft()
                fn(a, b)
            if not ticks:
                break
    finally:
        agent.draining = False
    rejections = agent.rejections
    while rejections:
        p = _js_b_next(iter(rejections))
        del rejections[p]
        if not p.handled:
            error = JsUnhandledRejection(p.value)
            if isinstance(p.value, BaseException):
                error.__cause__ = p.value
            raise error


def _js_p_drive(p):
    """Run this thread's JS work until `p` settles or nothing is left to run: the jobs, then the
    loop's iterations (timers, then immediates, a checkpoint after each callback), sleeping until
    the next timer is due when nothing else is there."""
    _js_p_checkpoint()
    while p.state == _JS_P_PENDING and _js_p_iteration(_JS_P_AGENT):
        pass


def run_loop():
    """Run this thread's JS jobs, timers and immediates until nothing ref'd is left: the point
    where Node would exit."""
    _js_p_checkpoint()
    agent = _JS_P_AGENT
    while _js_p_iteration(agent):
        pass


def _js_p_microtask_job(callback, _unused):
    callback()


def _js_p_tick_queue():
    """J105-ASX (merge of NG, NGR L5): the nextTick queue (`_js_p_next_tick`) where a later tick
    will run: inside the loop (a checkpoint, or a timer's or immediate's callback), or in a
    compiled program whose entry ends by running the loop (its trailer's `_js_p_main` or
    `_js_program_loop`). Else None: a synchronous call from Python has no later tick, so what
    Node prints there (`process.emitWarning`, the FORCE_COLOR warning) stays NG's refusal."""
    agent = _JS_P_AGENT
    if agent.draining or agent.looping:
        return _js_p_next_tick
    if _js_p_compiled_main():
        main = _js_sys.modules["__main__"].__dict__
        if main.get("_js_p_main") is _js_p_main or "_js_program_loop" in main:
            return _js_p_next_tick
    return None


def _js_p_next_tick(callback, a, b):
    """J105-AS2: queue `callback(a, b)` on the nextTick queue (`process.nextTick`'s; J105-NGX's
    `process.emitWarning` prints through it): it runs at the next checkpoint, before the jobs."""
    _JS_P_AGENT.ticks.append((callback, a, b))


# ---- timers (async-model.md 4; Node v26.13.0's lib/internal/timers.js and lib/timers.js)
_JS_P_TIMEOUT_MAX: _Final = 2**31 - 1


def _js_p_now(agent):
    """libuv's loop time: monotonic milliseconds since the agent began."""
    return (_js_p_time.monotonic_ns() - agent.origin) // 1_000_000


def _js_p_received(value):
    """The `Received ...` tail of Node's ERR_INVALID_ARG_TYPE message."""
    if value is _JS_UNDEFINED:
        return "Received undefined"
    if value is None:
        return "Received null"
    if type(value) is bool or type(value) is int or type(value) is float:
        return f"Received type number ({_js_str(value)})" if type(value) is not bool else (
            f"Received type boolean ({_js_str(value)})"
        )
    if type(value) is str:
        shown = value if len(value) <= 28 else value[:25] + "..."
        return f"Received type string ('{shown}')"
    if type(value) is dict:
        return "Received an instance of Object"
    if type(value) is list:
        return "Received an instance of Array"
    raise TypeError(
        f"crabpot: the text Node prints for a {type(value).__name__} timer callback is outside the subset"
    )


def _js_p_check_callback(callback):
    """`validateFunction(callback, 'callback')`: Node's TypeError, code ERR_INVALID_ARG_TYPE."""
    if _js_typeof(callback) != "function":
        error = _JsTypeError(
            f'The "callback" argument must be of type function. {_js_p_received(callback)}'
        )
        error.code = "ERR_INVALID_ARG_TYPE"
        raise error


def _js_p_warn(text, kind):
    """A timer delay Node warns about: `process.emitWarning(text, kind)` (J105-NGX's row, in
    `_node`); until that row is in the runtime, the delay is refused loudly."""
    try:
        emit = _js_module_getattr("_js_node_emit_warning")
    except AttributeError:
        raise TypeError(
            f"crabpot: a timer delay Node warns about ({kind}) is outside the subset until "
            "process.emitWarning's row is in the runtime"
        ) from None
    emit(text, kind)


def _js_p_delay(after):
    """The Timeout constructor's delay: `undefined` is 1; otherwise ToNumber, and a value that is
    not in [1, 2^31-1] is 1 (with Node's warning for one above, below 0, or NaN)."""
    if after is _JS_UNDEFINED:
        return 1
    if type(after) is not int and type(after) is not float:
        after = _js_to_number(after)
    if not (1 <= after <= _JS_P_TIMEOUT_MAX):
        if after > _JS_P_TIMEOUT_MAX:
            _js_p_warn(
                f"{_js_str(after)} does not fit into a 32-bit signed integer.\n"
                "Timeout duration was set to 1.",
                "TimeoutOverflowWarning",
            )
        elif after < 0:
            _js_p_warn(
                f"{_js_str(after)} is a negative number.\nTimeout duration was set to 1.",
                "TimeoutNegativeWarning",
            )
        elif after != after:
            _js_p_warn(
                f"{_js_str(after)} is not a number.\nTimeout duration was set to 1.",
                "TimeoutNaNWarning",
            )
        after = 1
    return after


@_mypyc_attr(native_class=False)
class _JsAsyncTimerList:
    """One duration's timers in creation order (a dict used as an ordered set), with the list's
    expiry and id (the heap's key)."""

    __slots__ = ("msecs", "expiry", "id", "timers")

    def __init__(self, agent, expiry, msecs):
        self.msecs = msecs
        self.expiry = expiry
        self.id = agent.list_ids
        agent.list_ids += 1
        self.timers = {}


@_mypyc_attr(native_class=False)
class _JsAsyncTimeout(_JsViewBase):
    """A `Timeout` (async-model.md 4.2): `typeof` object, `hasRef`/`ref`/`unref`/`refresh`/`close`
    answering the object, its id as its primitive value (`+t`; `clearTimeout(id)` then finds it)."""

    __slots__ = ("callback", "args", "msecs", "repeat", "start", "refed", "destroyed", "id", "known", "lst")
    _js_kind = "Timeout"
    _js_tag = "Object"
    _js_ctor_name = "Timeout"

    def _js_read(self, key):
        if key in ("hasRef", "ref", "unref", "refresh", "close"):
            return self._js_method(key)
        raise TypeError(f"crabpot: reading {key!r} of a Timeout is outside the subset")

    def _js_method(self, key):
        if key == "hasRef":
            return lambda *_a: self.refed
        if key == "ref":
            return lambda *_a: _js_p_ref(self, True)
        if key == "unref":
            return lambda *_a: _js_p_ref(self, False)
        if key == "refresh":
            return lambda *_a: _js_p_refresh(self)
        if key == "close":
            return lambda *_a: _js_p_close(self)
        raise TypeError(f"crabpot: .{key}() of a Timeout is outside the subset")

    def _js_primitive(self, _hint):
        if not self.known:
            self.known = True
            _JS_P_AGENT.known[_js_str(self.id)] = self
        return self.id

    def _js_text(self):
        return _js_str(self._js_primitive("string"))

    def _js_keys(self):
        raise TypeError("crabpot: the keys of a Timeout are outside the subset")

    def _js_json_text(self):
        raise TypeError("crabpot: JSON of a Timeout is outside the subset")


def _js_p_insert(agent, timer, msecs, start):
    """`insert(item, msecs, start)`: append the timer to its duration's list (made, and put on the
    heap, when there is none)."""
    msecs = int(msecs)
    timer.start = start
    if timer.lst is not None:
        del timer.lst.timers[timer]
    lst = agent.lists.get(msecs)
    if lst is None:
        lst = _JsAsyncTimerList(agent, start + msecs, msecs)
        agent.lists[msecs] = lst
        _js_p_heapq.heappush(agent.heap, (lst.expiry, lst.id, lst))
    lst.timers[timer] = None
    timer.lst = lst


def _js_p_unenroll(agent, timer):
    """`unenroll(item)`: the timer leaves its list (an emptied list leaves the heap) for good."""
    if timer.destroyed:
        return
    timer.destroyed = True
    if timer.known:
        agent.known.pop(_js_str(timer.id), None)
    lst = timer.lst
    if lst is not None:
        del lst.timers[timer]
        timer.lst = None
        if not lst.timers and agent.lists.get(lst.msecs) is lst:
            del agent.lists[lst.msecs]
            lst.expiry = None
    if timer.refed:
        agent.timer_refs -= 1
    timer.msecs = -1


def _js_p_new_timer(callback, after, args, repeat):
    _js_p_check_callback(callback)
    agent = _JS_P_AGENT
    timer = _JsAsyncTimeout()
    timer.callback = callback
    timer.args = args
    timer.msecs = _js_p_delay(after)
    timer.repeat = timer.msecs if repeat else None
    timer.refed = True
    timer.destroyed = False
    agent.timer_ids += 1
    timer.id = agent.timer_ids
    timer.known = False
    timer.lst = None
    agent.timer_refs += 1
    _js_p_insert(agent, timer, timer.msecs, _js_p_now(agent))
    return timer


def _js_p_set_timeout(callback=_JS_UNDEFINED, after=_JS_UNDEFINED, *args):
    """`setTimeout(callback, after, ...args)`."""
    return _js_p_new_timer(callback, after, args, False)


def _js_p_set_interval(callback=_JS_UNDEFINED, after=_JS_UNDEFINED, *args):
    """`setInterval(callback, after, ...args)`: re-armed after each run from the time it ran."""
    return _js_p_new_timer(callback, after, args, True)


def _js_p_clear_timeout(timer=_JS_UNDEFINED, *_args):
    """`clearTimeout(t)` / `clearInterval(t)`: a Timeout stops; a number or string id stops the
    timer whose primitive value was read; anything else does nothing."""
    agent = _JS_P_AGENT
    if type(timer) is _JsAsyncTimeout:
        if timer.callback is not None:
            timer.callback = None
            _js_p_unenroll(agent, timer)
        return _JS_UNDEFINED
    if type(timer) is int or type(timer) is float or type(timer) is str:
        found = agent.known.get(_js_str(timer) if type(timer) is not str else timer)
        if found is not None:
            found.callback = None
            _js_p_unenroll(agent, found)
    return _JS_UNDEFINED


def _js_p_ref(timer, refed):
    agent = _JS_P_AGENT
    if timer.refed != refed:
        timer.refed = refed
        if not timer.destroyed:
            agent.timer_refs += 1 if refed else -1
    return timer


def _js_p_refresh(timer):
    """`timeout.refresh()`: the delay starts again from now (a timer that ran is armed again)."""
    agent = _JS_P_AGENT
    if timer.msecs is not None and timer.msecs >= 0 and timer.callback is not None:
        _js_p_insert(agent, timer, timer.msecs, _js_p_now(agent))
        if timer.destroyed:
            timer.destroyed = False
            if timer.refed:
                agent.timer_refs += 1
    return timer


def _js_p_close(timer):
    _js_p_clear_timeout(timer)
    return timer


def _js_p_call(callback, this, args):
    _js_with_this(callback, this)(*args)


def _js_p_process_timers(agent, now):
    """`processTimers(now)`: run every due list, each with `listOnTimeout`, a checkpoint between
    two callbacks; a list whose first timer is not yet due is put back with a new id."""
    heap = agent.heap
    ran_list = False
    while heap:
        expiry, list_id, lst = heap[0]
        if lst.expiry != expiry or lst.id != list_id:
            _js_p_heapq.heappop(heap)
            continue
        if expiry > now:
            return
        if ran_list:
            _js_p_checkpoint()
        ran_list = True
        _js_p_list_on_timeout(agent, lst, now)


def _js_p_list_on_timeout(agent, lst, now):
    msecs = lst.msecs
    ran = False
    timers = lst.timers
    while timers:
        timer = _js_b_next(iter(timers))
        if now - timer.start < msecs:
            lst.expiry = max(timer.start + msecs, now + 1)
            lst.id = agent.list_ids
            agent.list_ids += 1
            _js_p_heapq.heapreplace(agent.heap, (lst.expiry, lst.id, lst))
            return
        if ran:
            _js_p_checkpoint()
        ran = True
        del timers[timer]
        timer.lst = None
        callback = timer.callback
        if callback is None:
            if not timer.destroyed:
                timer.destroyed = True
                if timer.refed:
                    agent.timer_refs -= 1
            continue
        start = _js_p_now(agent) if timer.repeat is not None else 0
        try:
            _js_p_call(callback, timer, timer.args)
        finally:
            if timer.repeat is not None and timer.msecs != -1:
                timer.msecs = timer.repeat
                _js_p_insert(agent, timer, timer.msecs, start)
            elif timer.lst is None and not timer.destroyed:
                timer.destroyed = True
                if timer.refed:
                    agent.timer_refs -= 1
                if timer.known:
                    agent.known.pop(_js_str(timer.id), None)
    if agent.lists.get(msecs) is lst:
        del agent.lists[msecs]
        lst.expiry = None
        _js_p_heapq.heappop(agent.heap)


@_mypyc_attr(native_class=False)
class _JsAsyncImmediate(_JsViewBase):
    """An `Immediate`: run in the check phase of the loop iteration after the one that made it."""

    __slots__ = ("callback", "args", "refed", "destroyed", "id")
    _js_kind = "Immediate"
    _js_tag = "Object"
    _js_ctor_name = "Immediate"

    def _js_read(self, key):
        if key in ("hasRef", "ref", "unref"):
            return self._js_method(key)
        raise TypeError(f"crabpot: reading {key!r} of an Immediate is outside the subset")

    def _js_method(self, key):
        if key == "hasRef":
            return lambda *_a: self.refed
        if key == "ref":
            return lambda *_a: _js_p_ref_immediate(self, True)
        if key == "unref":
            return lambda *_a: _js_p_ref_immediate(self, False)
        raise TypeError(f"crabpot: .{key}() of an Immediate is outside the subset")

    def _js_primitive(self, _hint):
        return self.id

    def _js_text(self):
        return "[object Object]"

    def _js_keys(self):
        raise TypeError("crabpot: the keys of an Immediate are outside the subset")

    def _js_json_text(self):
        raise TypeError("crabpot: JSON of an Immediate is outside the subset")


def _js_p_set_immediate(callback=_JS_UNDEFINED, *args):
    """`setImmediate(callback, ...args)`."""
    _js_p_check_callback(callback)
    agent = _JS_P_AGENT
    immediate = _JsAsyncImmediate()
    immediate.callback = callback
    immediate.args = args
    immediate.refed = True
    immediate.destroyed = False
    agent.timer_ids += 1
    immediate.id = agent.timer_ids
    agent.immediate_refs += 1
    agent.immediates.append(immediate)
    return immediate


def _js_p_ref_immediate(immediate, refed):
    agent = _JS_P_AGENT
    if immediate.refed != refed:
        immediate.refed = refed
        if not immediate.destroyed:
            agent.immediate_refs += 1 if refed else -1
    return immediate


def _js_p_clear_immediate(immediate=_JS_UNDEFINED, *_args):
    """`clearImmediate(i)`: an Immediate not yet run never runs; `undefined`/`null` do nothing."""
    if immediate is _JS_UNDEFINED or immediate is None:
        return _JS_UNDEFINED
    if type(immediate) is not _JsAsyncImmediate:
        raise TypeError("crabpot: clearImmediate of anything but an Immediate is outside the subset")
    if not immediate.destroyed:
        immediate.destroyed = True
        immediate.callback = None
        if immediate.refed:
            _JS_P_AGENT.immediate_refs -= 1
    return _JS_UNDEFINED


def _js_p_process_immediates(agent):
    """`processImmediate()`: the queue as it stands (one added meanwhile waits for the next
    iteration), a checkpoint after each callback."""
    queue = agent.immediates
    agent.immediates = _js_p_collections.deque()
    ran = False
    while queue:
        immediate = queue.popleft()
        if immediate.destroyed:
            continue
        if ran:
            _js_p_checkpoint()
        ran = True
        immediate.destroyed = True
        if immediate.refed:
            agent.immediate_refs -= 1
        callback = immediate.callback
        immediate.callback = None
        try:
            _js_p_call(callback, immediate, immediate.args)
        except BaseException:
            # the rest wait for the next iteration, as Node keeps them queued
            queue.extend(agent.immediates)
            agent.immediates = queue
            raise
    if ran:
        _js_p_checkpoint()


def _js_p_queue_microtask(callback=_JS_UNDEFINED, *_args):
    """`queueMicrotask(callback)`: `callback()` as a job (a throw is an uncaught exception)."""
    _js_p_check_callback(callback)
    _JS_P_AGENT.jobs.append((_js_p_microtask_job, callback, None))
    return _JS_UNDEFINED


def _js_p_wait_ms(agent):
    """How long the loop waits before its next iteration, in ms: None when nothing ref'd is left
    (the loop has ended), 0 when an immediate is waiting, else until the first timer list is due."""
    if not agent.immediate_refs and not agent.timer_refs:
        return None
    if agent.immediates:
        return 0
    heap = agent.heap
    while heap and (heap[0][2].expiry != heap[0][0] or heap[0][2].id != heap[0][1]):
        _js_p_heapq.heappop(heap)
    if heap:
        wait = heap[0][0] - _js_p_now(agent)
        return wait if wait > 0 else 0
    return 0


def _js_p_iteration(agent):
    """One loop iteration: the timers phase, then the check phase (the immediates). Before it,
    when nothing ref'd is left, the loop has ended (False). With no immediate waiting, it first
    sleeps until the next timer list is due (the poll phase's wait)."""
    wait = _js_p_wait_ms(agent)
    if wait is None:
        return False
    if wait > 0:
        _js_p_time.sleep(wait / 1000)
    agent.looping += 1
    try:
        now = _js_p_now(agent)
        _js_p_process_timers(agent, now)
        _js_p_checkpoint()
        if agent.immediates:
            _js_p_process_immediates(agent)
    finally:
        agent.looping -= 1
    return True


def _js_p_main(tla=None, record=None, script=False):
    """A compiled program's entry, after its module body ran: run the loop to its end as Node does.
    An unhandled rejection prints Node's line on stderr and exits with status 1. J105-AS2: so does
    a JS exception thrown out of a callback (a timer's, an immediate's, a microtask's): Python's
    traceback, then Node's `<name>: <message>` line. J105-ASX: `tla`, the module's own async
    evaluation (top-level `await`): its rejection ends the program as an uncaught exception, and
    a loop that ends with it still pending prints Node's warning and exits with status 13. J105-OC2: an ES module's
    body is itself a job, so the jobs it queued run before its ticks; not a CommonJS module's (`script`)."""
    agent = _JS_P_AGENT
    if tla is not None:
        _js_p_perform_then(tla, None, _js_p_tla_failed, None)
    if agent.lists:
        # Node's ES-module entry reaches its loop at least a millisecond after the module body
        # ends, so a `setTimeout(f, 0)` it made is due at the first timers phase, before the
        # first immediates (async-model.md 4.1: t01 40 of 40 runs, t07).
        _js_p_time.sleep(0.001)
    try:
        if agent.ticks and not script and "_js_module_exports" not in _js_sys.modules["__main__"].__dict__:
            _js_p_checkpoint(True)
        run_loop()
    except (JsUnhandledRejection, _JsError, _JsThrownValue, _JsAsyncTlaFailed) as error:
        _js_p_fatal(error)
    if tla is not None and tla.state == _JS_P_PENDING:
        _js_p_tla_unsettled(record)


def _js_p_fatal(error):
    """End a compiled program on a JS error the loop met, as Node does: an unhandled rejection's
    line, or an uncaught exception's traceback and `<name>: <message>` line; status 1."""
    _js_p_forget(_JS_P_AGENT)
    _js_sys.stdout.flush()
    if type(error) is JsUnhandledRejection:
        _js_sys.stderr.write(f"{error}\n")
        _js_sys.stderr.flush()
        raise SystemExit(1) from None
    if type(error) is _JsAsyncTlaFailed:
        # J105-ASX: the module's evaluation rejected: its reason, uncaught.
        error = _js_p_raisable(error.reason)
        _js_p_traceback.print_exception(error)
    else:
        _js_p_traceback.print_exc()
    line = (
        _js_p_error_line(error)
        if isinstance(error, _JsError)
        else f"Uncaught {_js_p_nsts(error.value)}"
    )
    _js_sys.stderr.write(f"\n{line}\n")
    _js_sys.stderr.flush()
    raise SystemExit(1) from None


# ---- top-level await (J105-ASX; ECMA-262 16.2.1.5.3 InnerModuleEvaluation, async modules)
@_mypyc_attr(native_class=False)
class _JsAsyncTla:
    """A module's top-level await sites, `(line, column, source line)` each, and the one its
    evaluation last reached: Node's warning for an evaluation that never settles names it."""

    __slots__ = ("path", "sites", "k")

    def __init__(self, path, sites):
        self.path = path
        self.sites = sites
        self.k = 0

    def at(self, k, value):
        self.k = k
        return value


class _JsAsyncTlaReady(Exception):
    """An imported module's evaluation settled: its importer's turn (never a JS value)."""


class _JsAsyncTlaFailed(Exception):
    """The program's own evaluation rejected (never a JS value)."""

    def __init__(self, reason):
        Exception.__init__(self, "crabpot: the module's evaluation rejected")
        self.reason = reason


def _js_p_tla_record(path, sites):
    return _JsAsyncTla(path, sites)


def _js_p_tla_ready(_value):
    raise _JsAsyncTlaReady()


def _js_p_tla_failed(reason):
    raise _JsAsyncTlaFailed(reason)


def _js_p_tla_start(body, record, name):
    """A module that awaits at top level, from its first such statement: the generator `body`
    runs as an async function's body does (to its first `await` at once), its promise the
    module's evaluation. Run as a program (`__main__`), `_js_p_main` takes it. Imported, the
    import waits for it, as a Node importer does: this thread's JS jobs and timers run until the
    reaction that would start the importer runs (the jobs queued after it stay queued); its
    rejection is raised from the import. A compiled program waiting on one that never settles
    prints Node's warning and exits with status 13; a Python importer gets `JsNeverSettles`."""
    p = _js_async(body())
    if name == "__main__":
        return p
    agent = _JS_P_AGENT
    if agent.draining:
        raise TypeError(_JS_P_REENTRY)
    later = _js_p_tla_later_import(name.rpartition(".")[2])
    if later is not None:
        # The refusal ends the program: none of the work queued so far runs after it.
        _js_p_forget(agent)
        raise TypeError(
            f"crabpot: {record.path} awaits at top level and {later} imports another module after "
            "it: Node runs that module before this one resumes, which is outside the subset"
        )
    _js_p_perform_then(p, _js_p_tla_ready, _js_p_tla_ready, None)
    program = _js_p_compiled_main()
    try:
        _js_p_checkpoint()
        while _js_p_iteration(agent):
            pass
    except _JsAsyncTlaReady:
        if p.state == _JS_P_REJECTED:
            raise _js_p_raisable(p.value) from None
        return p
    except (JsUnhandledRejection, _JsError, _JsThrownValue) as error:
        if program:
            _js_p_fatal(error)
        raise
    if program:
        _js_p_tla_unsettled(record)
    raise JsNeverSettles(_JS_P_NEVER)


def _js_p_adopt_erased(p):
    """J105-ASX: `await p` in erased code (a host file's), `p` a package-mode promise: this
    thread's JS work runs until `p` settles (`JsPromise.result()`'s drive); its value, or its
    reason thrown as JS throws it. Erased code runs no job of its own in between, so the turns
    Node would take are not observable there."""
    _js_p_python_handles(p)
    _js_p_drive(p)
    if p.state == _JS_P_FULFILLED:
        return p.value
    if p.state == _JS_P_REJECTED:
        raise _js_p_raisable(p.value)
    raise JsNeverSettles(_JS_P_NEVER)


def _js_p_compiled_main():
    """The program running is a compiled module (`python -m pkg.main`): Node's exits apply."""
    doc = getattr(_js_sys.modules.get("__main__"), "__doc__", None)
    return type(doc) is str and doc.startswith("Generated from `") and "by crabpot" in doc


def _js_p_tla_later_import(own):
    """The name of a compiled module now importing (this import is one of its) that imports
    another module after it (not the runtime, not `own`, the awaiting module), or `None`: ESM
    evaluates that later module while this one awaits, which a Python import that waits cannot."""
    import dis

    skip = (_js_get.__module__.rpartition(".")[2], own)
    frame = _js_sys._getframe(2)
    while frame is not None:
        doc = frame.f_globals.get("__doc__")
        if (
            frame.f_code.co_name == "<module>"
            and type(doc) is str
            and doc.startswith("Generated from `")
            and "by crabpot" in doc
        ):
            pending = False
            for ins in dis.get_instructions(frame.f_code):
                if ins.offset <= frame.f_lasti:
                    continue
                if ins.opname == "IMPORT_NAME":
                    target = ins.argval.rpartition(".")[2]
                    pending = not target
                    if target and target not in skip:
                        return frame.f_globals.get("__name__")
                elif ins.opname == "IMPORT_FROM" and pending:
                    # `from . import m`: the module is the name imported.
                    if ins.argval not in skip:
                        return frame.f_globals.get("__name__")
                else:
                    pending = pending and ins.opname in ("STORE_NAME", "STORE_GLOBAL")
        frame = frame.f_back
    return None


def _js_p_tla_unsettled(record):
    """Node's exit for a module evaluation the loop left pending: its warning, status 13."""
    _js_p_forget(_JS_P_AGENT)
    line, col, text = record.sites[record.k] if record is not None and record.sites else (0, 0, "")
    path = record.path if record is not None else ""
    _js_sys.stdout.flush()
    _js_sys.stderr.write(
        f"Warning: Detected unsettled top-level await at {path}:{line}\n{text}\n{' ' * col}^\n\n\n\n"
    )
    _js_sys.stderr.flush()
    raise SystemExit(13)



# ---- for await, async generators (async-model.md 6; ECMA-262 7.4.3 GetIterator async, 27.1.6
# %AsyncFromSyncIteratorPrototype%, 27.6 AsyncGenerator objects, 7.4.11 AsyncIteratorClose)
@_mypyc_attr(native_class=False)
class _JsAsyncIterResult:
    """An iterator result an async-from-sync iterator answers (`{value, done}`), seen only by the
    `for await` that awaits it: no JS code reads it."""

    __slots__ = ("value", "done")

    def __init__(self, value, done):
        self.value = value
        self.done = done


@_mypyc_attr(native_class=False)
class _JsAsyncForAwait:
    """One `for await` loop's iterator record: an async iterator (`it`, its `next` read once), or
    a sync iteration (`sync`, a Python iterator) behind CreateAsyncFromSyncIterator; `value` the
    current step's value."""

    __slots__ = ("it", "next", "sync", "value")

    def __init__(self, it, nxt, sync):
        self.it = it
        self.next = nxt
        self.sync = sync
        self.value = _JS_UNDEFINED


_JS_P_SYNC_ITERABLE: _Final = (list, str, _JsMap, _JsSet, _JS_ITER_TYPES)
_JS_P_END: _Final = object()


def _js_p_symbol_method(value, which):
    """GetMethod(value, @@asyncIterator / @@iterator) for a value that is no builtin iterable:
    J105-RF1's symbol keys (`_js_get`'s symbol read; filled in J105-RFX). A plain dict holds no
    symbol key; `undefined` and `null` answer `None` (no method), as GetMethod does."""
    if type(value) is dict:
        return None
    key = _JS_SYM_ASYNC_ITERATOR if which == "asyncIterator" else _JS_SYM_ITERATOR
    method = _js_get(value, key)
    return None if method is None or method is _JS_UNDEFINED else method


def _js_p_is_object(value):
    kind = type(value)
    return not (
        kind is str or kind is int or kind is float or kind is bool or value is None
        or value is _JS_UNDEFINED or kind is _JsBigInt or kind is _JsSymbol
    )


def _js_p_fa_open(value, text, call):
    """GetIterator(value, async) of `for await (... of value)` (and `yield*`): an async generator,
    an object whose @@asyncIterator answers an iterator, else a sync iterable behind
    CreateAsyncFromSyncIterator. `text` is the operand as V8 prints it in its TypeError (None: a
    form the subset does not model), `call` whether it is a call."""
    if type(value) is _JsAsyncGenerator:
        return _JsAsyncForAwait(value, value._js_next, None)
    if value is None or value is _JS_UNDEFINED:
        raise _JsTypeError(
            f"Cannot read properties of {_js_str(value)} (reading 'Symbol(Symbol.asyncIterator)')"
        )
    method = _js_p_symbol_method(value, "asyncIterator")
    if method is not None:
        it = _js_with_this(method, value)()
        if not _js_p_is_object(it):
            raise _JsTypeError("Result of the Symbol.asyncIterator method is not an object")
        if type(it) is _JsAsyncGenerator:
            return _JsAsyncForAwait(it, it._js_next, None)
        return _JsAsyncForAwait(it, _js_with_this(_js_get(it, "next"), it), None)
    if isinstance(value, _JS_P_SYNC_ITERABLE):
        return _JsAsyncForAwait(None, None, iter(value))
    method = _js_p_symbol_method(value, "iterator")
    if method is not None:
        it = _js_with_this(method, value)()
        if not _js_p_is_object(it):
            raise _JsTypeError("Result of the Symbol.iterator method is not an object")
        return _JsAsyncForAwait(None, None, _JsAsyncSyncProtocol(it, _js_get(it, "next")))
    if text is None or not (
        isinstance(value, (bool, int, float, _JsBigInt, dict)) or callable(value)
    ):
        raise TypeError("crabpot: for await over this value is outside the subset")
    if call:
        raise _JsTypeError(f"{text} is not a function or its return value is not async iterable")
    raise _JsTypeError(f"{text} is not async iterable")


@_mypyc_attr(native_class=False)
class _JsAsyncSyncProtocol:
    """A JS sync iterator (an object @@iterator answered) as the Python iterator
    CreateAsyncFromSyncIterator steps: `next()` read once, its results checked; `close()` its
    `return()`, when it has one."""

    __slots__ = ("it", "next")

    def __init__(self, it, nxt):
        self.it = it
        self.next = nxt

    def __iter__(self):
        return self

    def __next__(self):
        result = _js_with_this(self.next, self.it)()
        if not _js_p_is_object(result):
            raise _JsTypeError(f"Iterator result {_js_p_nsts(result)} is not an object")
        if _js_truthy(_js_get(result, "done")):
            raise _js_b_StopIteration
        return _js_get(result, "value")

    def returns(self):
        method = _js_get(self.it, "return")
        return method is not None and method is not _JS_UNDEFINED

    def close(self):
        method = _js_get(self.it, "return")
        if method is None or method is _JS_UNDEFINED:
            return
        result = _js_with_this(method, self.it)()
        _js_p_fa_closed(result)


def _js_p_fa_next(rec):
    """The value a `for await` step awaits: `next()` of the async iterator, or the promise of
    %AsyncFromSyncIteratorPrototype%.next."""
    if rec.sync is None:
        return rec.next()
    p = _JsPromise()
    try:
        value = _js_b_next(rec.sync, _JS_P_END)
    except BaseException as error:
        _js_p_do_reject(p, _js_p_reason(error))
        return p
    if value is _JS_P_END:
        _js_p_from_sync(rec, _JS_UNDEFINED, True, p, False)
    else:
        _js_p_from_sync(rec, value, False, p, True)
    return p


def _js_p_from_sync(rec, value, done, p, close_on_rejection):
    """27.1.6.4 AsyncFromSyncIteratorContinuation: `value` resolved, its result `{value, done}`;
    a rejected value closes the sync iterator first (g05) unless it is done."""
    try:
        wrapper = _js_p_resolve(value)
    except BaseException as error:
        reason = _js_p_reason(error)
        if not done and close_on_rejection:
            _js_p_sync_close(rec, True)
        _js_p_do_reject(p, reason)
        return
    on_rejected = _JsAsyncSyncCloser(rec) if close_on_rejection and not done else None
    _js_p_perform_then(wrapper, _JsAsyncUnwrap(done), on_rejected, p)


@_mypyc_attr(native_class=False)
class _JsAsyncUnwrap:
    __slots__ = ("done",)

    def __init__(self, done):
        self.done = done

    def __call__(self, value=_JS_UNDEFINED):
        return _JsAsyncIterResult(value, self.done)


@_mypyc_attr(native_class=False)
class _JsAsyncSyncCloser:
    """The rejection handler that closes the sync iterator (IteratorClose with the rejection)."""

    __slots__ = ("rec",)

    def __init__(self, rec):
        self.rec = rec

    def __call__(self, reason=_JS_UNDEFINED):
        _js_p_sync_close(self.rec, True)
        raise _js_p_raisable(reason)


def _js_p_sync_close(rec, quiet):
    """The sync iterator's `return()`: a generator's `close()` (its `finally` runs), nothing for an
    array, a string, a Map or a Set. `quiet`: a throw completion, whose own error wins."""
    close = getattr(rec.sync, "close", None)
    if close is None:
        return
    if quiet:
        try:
            close()
        except BaseException as error:
            _js_p_reason(error)
        return
    close()


def _js_p_fa_step(rec, result):
    """After the step's await: True when done; else the value is `rec.value`. A result that is no
    object is V8's TypeError."""
    if type(result) is _JsAsyncIterResult:
        if result.done:
            return True
        rec.value = result.value
        return False
    if not _js_p_is_object(result):
        raise _JsTypeError(f"Iterator result {_js_p_nsts(result)} is not an object")
    if _js_truthy(_js_get(result, "done")):
        return True
    rec.value = _js_get(result, "value")
    return False


def _js_p_fa_close(rec):
    """AsyncIteratorClose on a `break`, a `return` or a generator's return: the value to await
    (`return()`'s answer), or None when the iterator has no `return`."""
    if rec.sync is not None:
        p = _JsPromise()
        sync = rec.sync
        if getattr(sync, "close", None) is None or (
            type(sync) is _JsAsyncSyncProtocol and not sync.returns()
        ):
            _js_p_fulfill(p, _JsAsyncIterResult(_JS_UNDEFINED, True))
            return p
        try:
            _js_p_sync_close(rec, False)
        except BaseException as error:
            _js_p_do_reject(p, _js_p_reason(error))
            return p
        _js_p_from_sync(rec, _JS_UNDEFINED, True, p, False)
        return p
    it = rec.it
    if type(it) is _JsAsyncGenerator:
        return it._js_return(_JS_UNDEFINED)
    method = _js_get(it, "return")
    if method is None or method is _JS_UNDEFINED:
        return None
    if _js_typeof(method) != "function":
        raise TypeError("crabpot: an iterator's return that is not a function is outside the subset")
    return _js_with_this(method, it)()


def _js_p_fa_closed(result):
    """The awaited answer of `return()` on a normal exit must be an object."""
    if not _js_p_is_object(result):
        raise _JsTypeError(f"Iterator result {_js_p_nsts(result)} is not an object")


def _js_p_fa_close_quiet(rec):
    """AsyncIteratorClose with a throw completion: `return()` is called, its answer awaited, and
    anything it throws or rejects with is dropped (the loop's own error wins)."""
    try:
        return _js_p_fa_close(rec)
    except BaseException as error:
        _js_p_reason(error)
        return None


def _js_p_fa_exit(rec, error):
    """How a `for await` left by an exception closes its iterator: 0 not at all (the body was
    dropped: GeneratorExit), 1 quietly (a JS throw), 2 as a normal exit (an async generator's
    `return()` unwinding the body)."""
    kind = type(error)
    if kind is _js_b_GeneratorExit:
        return 0
    if kind is _JsAsyncReturn:
        return 2
    return 1


class _JsAsyncReturn(BaseException):
    """A return completion sent into an async generator's body at a `yield` (`it.return(v)`): its
    `finally` blocks run, no `catch` sees it."""

    def __init__(self, value):
        BaseException.__init__(self)
        self.value = value


@_mypyc_attr(native_class=False)
class _JsAsyncYield:
    """What an async generator's body suspends with at a JS `yield` (a bare Python `yield x` is an
    `await`)."""

    __slots__ = ("value",)

    def __init__(self, value):
        self.value = value


_JS_P_AG_START: _Final = 0
_JS_P_AG_YIELD: _Final = 1
_JS_P_AG_EXECUTING: _Final = 2
_JS_P_AG_RETURNING: _Final = 3
_JS_P_AG_DONE: _Final = 4


@_mypyc_attr(native_class=False)
class _JsAsyncGenerator(_JsViewBase):
    """An async generator object (27.6): its body (a Python generator), its state, the queue of
    `next` / `throw` / `return` requests `(kind, value, promise)` (kind 0, 1, 2), and its two await
    reactions."""

    __slots__ = ("gen", "state", "queue", "mode", "on_fulfill", "on_reject")
    _js_kind = "AsyncGenerator"
    _js_tag = "AsyncGenerator"

    def __init__(self, gen):
        self.gen = gen
        self.state = _JS_P_AG_START
        self.queue = _js_p_collections.deque()
        self.mode = 0
        self.on_fulfill = (None, _JsAsyncGenResume(self, False))
        self.on_reject = (None, _JsAsyncGenResume(self, True))

    def _js_read(self, key):
        if key in ("next", "return", "throw"):
            return self._js_method(key)
        raise TypeError(f"crabpot: reading {key!r} of an async generator is outside the subset")

    def _js_method(self, key):
        if key == "next":
            return self._js_next
        if key == "return":
            return self._js_return
        if key == "throw":
            return self._js_throw
        if key is _JS_SYM_ASYNC_ITERATOR:
            # J105-RFX: `gen[Symbol.asyncIterator]()`, %AsyncIteratorPrototype%'s `return this`.
            return self._js_self
        raise TypeError(f"crabpot: .{key}() of an async generator is outside the subset")

    def _js_self(self, *_args):
        return self

    def _js_next(self, value=_JS_UNDEFINED, *_args):
        p = _JsPromise()
        state = self.state
        if state == _JS_P_AG_DONE:
            _js_p_fulfill(p, {"value": _JS_UNDEFINED, "done": True})
            return p
        self.queue.append((0, value, p))
        if state == _JS_P_AG_START:
            _js_p_ag_step(self, 0, None, False)
        elif state == _JS_P_AG_YIELD:
            _js_p_ag_step(self, 0, value, False)
        return p

    def _js_return(self, value=_JS_UNDEFINED, *_args):
        p = _JsPromise()
        self.queue.append((2, value, p))
        state = self.state
        if state == _JS_P_AG_START or state == _JS_P_AG_DONE:
            if state == _JS_P_AG_START:
                self.gen.close()
            self.state = _JS_P_AG_RETURNING
            _js_p_ag_await_return(self)
        elif state == _JS_P_AG_YIELD:
            self.state = _JS_P_AG_EXECUTING
            _js_p_ag_await(self, value, 2, False)
        return p

    def _js_throw(self, reason=_JS_UNDEFINED, *_args):
        p = _JsPromise()
        state = self.state
        if state == _JS_P_AG_START:
            self.gen.close()
            self.state = state = _JS_P_AG_DONE
        if state == _JS_P_AG_DONE:
            _js_p_do_reject(p, reason)
            return p
        self.queue.append((1, reason, p))
        if state == _JS_P_AG_YIELD:
            _js_p_ag_step(self, 1, reason, False)
        return p

    def _js_text(self):
        return "[object AsyncGenerator]"

    def _js_keys(self):
        raise TypeError("crabpot: the keys of an async generator are outside the subset")

    def _js_json_text(self):
        return "{}"


def _js_p_agen(gen):
    """An `async function*` called: its async generator object; the body has not started."""
    return _JsAsyncGenerator(gen)


@_mypyc_attr(native_class=False)
class _JsAsyncGenResume:
    """An async generator's await reaction: resume its body with the value (or the reason)."""

    __slots__ = ("g", "throw")

    def __init__(self, g, throw):
        self.g = g
        self.throw = throw

    def __call__(self, argument=_JS_UNDEFINED):
        g = self.g
        _js_p_ag_step(g, 1 if self.throw else g.mode, argument, True)


def _js_p_ag_await(g, awaited, mode, resumed):
    """Await `awaited` in the body, then resume it in `mode` (0 its value sent, 2 a return of it).
    Answers None when the step must stop here (a reaction or a job will resume it), else the
    `(mode, argument)` to continue with in place (async-model.md 3.2's fast path)."""
    g.mode = mode
    jobs = _JS_P_AGENT.jobs
    kind = type(awaited)
    if kind is _JsPromise:
        state = awaited.state
        if state == _JS_P_PENDING:
            awaited.fulfills.append(g.on_fulfill)
            awaited.rejects.append(g.on_reject)
            awaited.handled = True
            return None
        if state == _JS_P_FULFILLED:
            if resumed and not jobs and awaited.jobs is jobs:
                awaited.handled = True
                return (mode, awaited.value)
            _js_p_jobs_of(awaited).append((_js_p_reaction_job, g.on_fulfill, awaited.value))
        else:
            if not awaited.handled:
                _js_p_tracker_handle(awaited)
            if resumed and not jobs and awaited.jobs is jobs:
                awaited.handled = True
                return (1, awaited.value)
            _js_p_jobs_of(awaited).append((_js_p_reaction_job, g.on_reject, awaited.value))
        awaited.handled = True
        return None
    if kind is dict:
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
        promise = _js_p_resolve(awaited)
        promise.fulfills.append(g.on_fulfill)
        promise.rejects.append(g.on_reject)
        promise.handled = True
        return None
    if resumed and not jobs:
        return (mode, awaited)
    jobs.append((_js_p_reaction_job, g.on_fulfill, awaited))
    return None


def _js_p_ag_step(g, mode, argument, resumed):
    """Resume the body (`mode` 0 send `argument`, 1 throw it, 2 return it) and run it to its next
    await, `yield` or end (27.6.3 AsyncGeneratorStart, AsyncGeneratorYield,
    AsyncGeneratorUnwrapYieldResumption)."""
    gen = g.gen
    while True:
        g.state = _JS_P_AG_EXECUTING
        try:
            if mode == 0:
                out = gen.send(argument)
            elif mode == 1:
                out = gen.throw(_js_p_raisable(argument))
            else:
                out = gen.throw(_JsAsyncReturn(argument))
        except _js_b_StopIteration as stop:
            _js_p_ag_finish(g, 0, stop.value)
            return
        except _JsAsyncReturn as ret:
            _js_p_ag_finish(g, 0, ret.value)
            return
        except BaseException as error:
            _js_p_ag_finish(g, 1, _js_p_reason(error))
            return
        if type(out) is _JsAsyncYield:
            _js_p_ag_complete(g, 0, out.value, False)
            queue = g.queue
            if not queue:
                g.state = _JS_P_AG_YIELD
                return
            kind, value, _p = queue[0]
            if kind != 2:
                mode = kind
                argument = value
                continue
            follow = _js_p_ag_await(g, value, 2, resumed)
        else:
            follow = _js_p_ag_await(g, out, 0, resumed)
        if follow is None:
            return
        mode, argument = follow


def _js_p_ag_complete(g, kind, value, done):
    """AsyncGeneratorCompleteStep: the first request's promise settles."""
    _k, _v, p = g.queue.popleft()
    if kind == 1:
        _js_p_do_reject(p, value)
    else:
        _js_p_fulfill(p, {"value": value, "done": done})


def _js_p_ag_finish(g, kind, value):
    """The body ended (a return of `value`, or a JS throw of it): the first request settles, then
    the rest drain."""
    g.state = _JS_P_AG_DONE
    # Its body never resumes again: the reactions that hold it go (no cycle left to collect).
    g.on_fulfill = g.on_reject = None
    _js_p_ag_complete(g, kind, value, True)
    _js_p_ag_drain(g)


def _js_p_ag_drain(g):
    """AsyncGeneratorDrainQueue: every request left settles done; a `return` awaits its value."""
    queue = g.queue
    while queue:
        kind, value, _p = queue[0]
        if kind == 2:
            g.state = _JS_P_AG_RETURNING
            _js_p_ag_await_return(g)
            return
        if kind == 1:
            _js_p_ag_complete(g, 1, value, True)
        else:
            _js_p_ag_complete(g, 0, _JS_UNDEFINED, True)


def _js_p_ag_await_return(g):
    """AsyncGeneratorAwaitReturn: the first request is a `return(v)` on a generator that is not
    running: `v` is awaited, then the request settles `{value: v, done: true}`."""
    _k, value, _p = g.queue[0]
    try:
        promise = _js_p_resolve(value)
    except BaseException as error:
        g.state = _JS_P_AG_DONE
        _js_p_ag_complete(g, 1, _js_p_reason(error), True)
        _js_p_ag_drain(g)
        return
    _js_p_perform_then(promise, _JsAsyncGenReturned(g, False), _JsAsyncGenReturned(g, True), None)


@_mypyc_attr(native_class=False)
class _JsAsyncGenReturned:
    __slots__ = ("g", "throw")

    def __init__(self, g, throw):
        self.g = g
        self.throw = throw

    def __call__(self, value=_JS_UNDEFINED):
        g = self.g
        g.state = _JS_P_AG_DONE
        _js_p_ag_complete(g, 1 if self.throw else 0, value, True)
        _js_p_ag_drain(g)


def _js_p_ag_delegate(value, text, call):
    """`yield* value` in an async generator (14.4.14, async): the inner iterator's results are
    yielded as they are (no await of the value); what the outer receives (a value, a throw, a
    return) goes on to the inner's `next`, `throw` or `return`. Its answer is the inner's return
    value. Run by the body as `(yield from _js_p_ag_delegate(...))`."""
    rec = _js_p_fa_open(value, text, call)
    it = rec.it
    is_gen = type(it) is _JsAsyncGenerator
    kind = 0
    received = _JS_UNDEFINED
    while True:
        if kind == 0:
            result = yield (rec.next(received) if rec.sync is None else _js_p_fa_next(rec))
        else:
            method = None
            if rec.sync is None:
                if is_gen:
                    method = it._js_throw if kind == 1 else it._js_return
                else:
                    method = _js_get(it, "throw" if kind == 1 else "return")
                    if method is not None and method is not _JS_UNDEFINED:
                        method = _js_with_this(method, it)
            if method is None or method is _JS_UNDEFINED:
                if kind == 2:
                    if rec.sync is not None:
                        yield _js_p_fa_close(rec)
                    raise _JsAsyncReturn(received)
                closing = _js_p_fa_close(rec)
                if closing is not None:
                    _js_p_fa_closed((yield closing))
                raise _JsTypeError("The iterator does not provide a 'throw' method")
            result = yield method(received)
        if _js_p_fa_step(rec, result):
            done_value = result.value if type(result) is _JsAsyncIterResult else _js_get(result, "value")
            if kind == 2:
                raise _JsAsyncReturn((yield done_value))
            return done_value
        kind = 0
        try:
            received = yield _JsAsyncYield(rec.value)
        except _JsAsyncReturn as ret:
            kind = 2
            received = ret.value
        except _js_b_GeneratorExit:
            raise
        except BaseException as error:
            kind = 1
            received = _js_p_reason(error)

def _js_p_forget(agent):
    """The process ends: nothing queued is left to name at exit."""
    agent.jobs.clear()
    agent.ticks.clear()
    agent.immediates.clear()
    agent.lists.clear()
    agent.heap.clear()
    agent.timer_refs = 0
    agent.immediate_refs = 0


def _js_p_exit_note():
    """Owner ruling Q-AS0-1: JS work left queued when an importing interpreter exits is not run;
    one stderr line names it."""
    agent = _JS_P_AGENT
    # J105-ASX (ASR m3): a compiled program entry whose module body threw: Node (an ES module)
    # still runs the microtasks queued before the throw, then reports it; no timer runs, and the
    # importer's advice does not apply.
    main = _js_sys.modules.get("__main__")
    if (
        getattr(_js_sys, "last_value", None) is not None
        and main is not None
        and (getattr(main, "_js_p_main", None) is _js_p_main or _js_p_compiled_main())
    ):
        try:
            _js_p_checkpoint()
        except BaseException:  # noqa: BLE001 - the body's own throw is the one reported
            pass
        _js_sys.stdout.flush()
        error = _js_sys.last_value
        if isinstance(error, _js_b_RecursionError):
            # J105-ASX (ASR M3): named, not left as Python's bare traceback (subset.md).
            _js_sys.stderr.write(
                "crabpot: Python's recursion limit was reached (an async call is four Python "
                f"frames; limit {_js_sys.getrecursionlimit()}); Node would go far deeper\n"
            )
            _js_sys.stderr.flush()
        elif isinstance(error, _JsError):
            # Node's `<name>: <message>` line after Python's traceback, as `_js_p_main` writes it.
            _js_sys.stderr.write(f"\n{_js_p_error_line(error)}\n")
            _js_sys.stderr.flush()
        return
    jobs = len(agent.jobs) + len(agent.ticks)
    timers = agent.timer_refs + agent.immediate_refs
    if jobs or timers:
        _js_sys.stderr.write(
            f"crabpot: {jobs} JS jobs and {timers} timers were left unrun at exit "
            "(call run_loop() to run them as Node would)\n"
        )


_js_p_atexit.register(_js_p_exit_note)
