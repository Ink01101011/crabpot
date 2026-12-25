# crabpot runtime submodule `_hostloop` (J105-RTS): the erased async model and the host's event loops: the crossing from sync code into a kept

# function (`_js_run_sync`), the eager task factory of 3.11, the loop a host drives (`_JsHostLoop`), and `await`,
# `.then`, `Promise.all` and `for await` of a module compiled without package mode.
# Moved out of the core unchanged (owner ruling 2026-12-22 "core limit": core <= 455,000 B source); a program loads
# this file only when one of these helpers runs. Every name here is also a name of the core (`__all__`).
from .runtime import (  # noqa: F401
    _Final,
    _JS_OBJECT_CLASS,
    _JS_UNDEFINED,
    _JsAdoptFn,
    _JsMap,
    _JsSet,
    _JsTypeError,
    _JsUndefined,
    _js_b_GeneratorExit,
    _js_b_RuntimeError,
    _js_b_StopAsyncIteration,
    _js_b_StopIteration,
    _js_b_hasattr,
    _js_b_next,
    _js_catch,
    _js_helper,
    _js_class_names,
    _js_iterable,
    _js_loosen,
    _js_outside,
    _js_str,
    _js_then_of,
    _js_throw,
    _JsThrownValue,
    _js_with_this,
    _mypyc_attr,
)

__all__ = [
    "_js_invoke_kept",
    "_js_kept_value",
    "_js_run_sync",
    "_JS_RUN_SYNC_STALL",
    "_JS_RUN_SYNC_DEADLOCK",
    "_js_run_sync_stalled",
    "_JS_ERASED_AWAIT",
    "_JS_CROSS_AWAITABLE",
    "_js_cross",
    "_js_erased",
    "_js_run_sync_cancel",
    "_js_run_main",
    "_js_rejected_late",
    "_js_quiet",
    "_JS_LEFT_RUNNING",
    "_js_left_running",
    "_JsMacrotask",
    "_JS_FOREIGN_LOOP",
    "_js_jobs_first",
    "_js_jobs_run_in_executor",
    "_js_jobs_call_at",
    "_js_jobs_call_soon_threadsafe",
    "_js_jobs_add_signal",
    "_js_jobs_add_callback",
    "_JS_DONE",
    "_js_eager_factory",
    "_js_eager_311",
    "_JS_HOST_LOOPS",
    "_JS_KEPT_MODULES",
    "_js_kept_module",
    "_js_is_kept",
    "_JsHostLoop",
    "_js_host",
    "_JsDriven",
    "_js_drive",
    "_JsWake",
    "_js_react",
    "_js_soon",
    "_js_future",
    "_js_task",
    "_js_start",
    "_js_promise",
    "_JS_NO_THEN",
    "_js_adopt",
    "_js_kept_return",
    "_js_await",
    "_js_host_wait",
    "_JS_UNOBSERVED",
    "_JS_UNOBSERVED_PENDING",
    "_js_seen",
    "_js_unobserved",
    "_JsLate",
    "_js_retrieve",
    "_js_settle_like",
    "_js_resolve",
    "_js_started",
    "_js_settle_reason",
    "_js_then",
    "_js_finally",
    "_js_combine",
    "_js_promise_all",
    "_js_promise_all_settled",
    "_js_promise_race",
    "_js_anext",
    "_js_aclose",
    "_JsForAwait",
]


def _js_invoke_kept(receiver, name, *args):
    """J103-UM5: `receiver.name(...args)` for a kept method some compiled class answers under its
    private name (`_js_kept_<name>`: a public method of an exported class, whose Python public
    name is a sync wrapper or absent). The class nearest the receiver's own that defines either
    name answers: with its private kept body, else with its method under the public name (a class
    whose kept method keeps its name, or a hand-written override). The answer is always a
    coroutine: what a sync override answers is wrapped, as JS awaits a value that is no promise."""
    if isinstance(receiver, _JS_OBJECT_CLASS) and name in _js_class_names(
        type(receiver), "_js_own_methods"
    ):
        kept = "_js_kept_" + name
        method = name
        for cls in type(receiver).__mro__:
            names = cls.__dict__
            if kept in names:
                method = kept
                break
            if name in names:
                break
        answer = getattr(receiver, method)(*args)
        import asyncio

        if asyncio.iscoroutine(answer):
            return answer
        return _js_kept_value(answer)
    raise _js_outside(name, receiver)


async def _js_kept_value(value):
    """J103-UM5: the coroutine of a kept method's answer that was no coroutine."""
    return value


# J103-UM1 (owner ruling 2026-12-12, mixed mode 3): the one crossing from erased (sync) code into a
# kept function (`async def`), written only where a host `[[async_boundary]]` row names the caller.
# `asyncio`, `threading` and `contextvars` are imported at the crossing: a module that never crosses
# pays nothing at import.
def _js_run_sync(coro):
    """J103-UM1: run the coroutine of a kept function to its end and answer its value; its
    exception leaves as itself. With no event loop running in this thread: `asyncio.Runner`, the
    eager task factory installed (JS runs an async function up to its first `await` at the call).
    With one running (a kept function reached this boundary through erased code): a private loop
    on a worker thread, this thread blocked until it settles (`asyncio.run` inside a running loop
    raises `RuntimeError`). The coroutine sees the caller's context variables (a copy), in both.
    Interrupted while blocked (`KeyboardInterrupt`), it cancels the coroutine's tasks and waits
    for the worker before the interruption leaves, so no thread outlives the call."""
    import asyncio

    running = True
    host = None
    try:
        host = asyncio.get_running_loop()
    except _js_b_RuntimeError:
        running = False
    # Outside the `except`: an exception of the coroutine gets no `__context__` from the probe.
    if not running:
        with asyncio.Runner() as runner:
            _js_jobs_first(runner.get_loop())
            runner.get_loop().set_task_factory(_js_eager_factory())
            return runner.run(_js_run_main(coro))
    import contextvars
    import threading

    loops = []
    box = []
    # The caller waits on `done`, not on `join()`: CPython 3.12's `join()` interrupted by a
    # signal marks a thread that still runs as stopped (`_wait_for_tstate_lock`).
    done = threading.Event()

    def work():
        try:
            with asyncio.Runner() as runner:
                loop = runner.get_loop()
                _js_jobs_first(loop)
                loop.set_task_factory(_js_eager_factory())
                loops.append(loop)
                box.append((True, runner.run(_js_run_main(coro))))
        except BaseException as error:  # noqa: BLE001 -- handed to the caller as itself
            box.append((False, error))
        finally:
            done.set()

    worker = threading.Thread(
        target=contextvars.copy_context().run, args=(work,), name="crabpot-run-sync"
    )
    # Snapshot before starting the worker: its first hand-off can already be queued
    # before Thread.start() returns. Sampling afterwards loses that hand-off.
    base = len(getattr(host, "_ready", ()))
    worker.start()
    try:
        # J103-UX3 (review 2, minor): the kept body may wait on work only this thread's loop can
        # do (`asyncio.run_coroutine_threadsafe(..., host)`), which cannot run until this call
        # answers. Seen from here (`_js_run_sync_stalled`) and refused after
        # `_JS_RUN_SYNC_STALL` seconds of it, instead of waiting for ever.
        import time

        since = None
        while not done.wait(0.25):
            if loops and _js_run_sync_stalled(host, base, loops[0]):
                now = time.monotonic()
                if since is None:
                    since = now
                elif now - since >= _JS_RUN_SYNC_STALL[0]:
                    raise TypeError(_JS_RUN_SYNC_DEADLOCK)
            else:
                since = None
    except BaseException:
        if loops:
            try:
                # Not a macrotask (`_js_jobs_first`): the interruption cancels at once.
                asyncio.BaseEventLoop.call_soon_threadsafe(loops[0], _js_run_sync_cancel, loops[0])
            except _js_b_RuntimeError:
                pass
        while not done.is_set():
            try:
                done.wait()
            except BaseException:  # noqa: BLE001 -- the first one leaves below
                continue
        worker.join()
        raise
    worker.join()
    ok, value = box[0]
    if ok:
        return value
    raise value


# J103-UX3: seconds a boundary called on a running loop's thread may stay stalled on that loop
# before it is refused (a list: a host may set `[0]`).
_JS_RUN_SYNC_STALL: list = [10.0]


_JS_RUN_SYNC_DEADLOCK: _Final = (
    "crabpot: a sync wrapper called on the thread of a running event loop, whose kept body waits"
    " on work handed to that loop, is outside the subset (the loop cannot run until the wrapper"
    " answers: call the wrapper from another thread, as asyncio.to_thread does)"
)


def _js_run_sync_stalled(host, base, loop):
    """J103-UX3: the boundary's private `loop` has nothing it could do by itself (nothing ready,
    no timer, no descriptor watched, none of its executor jobs in flight) while the blocked
    `host` loop holds a hand-off from another thread that arrived after the block began (its
    ready queue grew past `base`; only another thread can add to it now). Read-only on both
    loops; a host loop that is not asyncio's own shows nothing (False)."""
    try:
        ready = getattr(host, "_ready", None)
        if ready is None or len(ready) <= base:
            return False
        if loop._ready or loop._js_threads[0]:
            return False
        for handle in list(loop._scheduled):
            if not handle._cancelled:
                return False
        return len(loop._selector.get_map()) <= 1
    except Exception:  # noqa: BLE001 -- a loop read from another thread mid-change: not stalled
        return False


_JS_ERASED_AWAIT: _Final = (
    "crabpot: awaiting what an async def answers in a function no host row keeps is outside the"
    " subset (an erased function cannot wait: name it in an [[async_kept]] row, or its caller"
    " in an [[async_boundary]] row)"
)


_JS_CROSS_AWAITABLE: _Final = (
    "crabpot: a boundary awaiting an awaitable that is not a coroutine (a future, a task) is"
    " outside the subset (it belongs to an event loop the boundary does not run)"
)


def _js_cross(value):
    """J103-UX3 (review 2, M2): `await f(...)` in a boundary, where `f` is a value (a
    Promise-callable parameter, a field, a local): the call itself when it answered a plain value
    (the erased protocol), and one more crossing when it answered a coroutine: the caller handed
    an `async def`, as it does for the kept chain this boundary serves."""
    if getattr(value, "__await__", None) is None:
        return value
    if getattr(value, "close", None) is None:
        raise TypeError(_JS_CROSS_AWAITABLE)
    return _js_run_sync(value)


def _js_erased(value):
    """J103-UX3 (review 2, M2): `await f(...)` of a value `f` in an erased function that is no
    boundary: the call itself; a coroutine or any other awaitable it answered is refused (and a
    coroutine closed, so nothing is left never awaited): it used to flow on as the value."""
    if getattr(value, "__await__", None) is None:
        return value
    close = getattr(value, "close", None)
    if close is not None:
        close()
    raise TypeError(_JS_ERASED_AWAIT)


def _js_run_sync_cancel(loop):
    """J103-UM1: cancel every task of `_js_run_sync`'s worker loop (called on that loop)."""
    import asyncio

    for task in asyncio.all_tasks(loop):
        task.cancel()


async def _js_run_main(coro):
    """J103-UM2: `_js_run_sync`'s main task: the kept call. J103-UX (F3, UM2 residual 2): a task
    the call left running when it settles (a member of a `Promise.all` that rejected, the loser of
    a `Promise.race`) is outside the subset: Node runs it on after its caller resumes, which a
    synchronous caller cannot let happen; it is cancelled and the crossing refuses
    (`_js_left_running`). Cancelled (an interruption), it leaves at once."""
    import asyncio

    try:
        value = await coro
    except asyncio.CancelledError:
        raise
    except BaseException as error:
        await _js_left_running(error)
        if not (isinstance(error, TypeError) and str(error).startswith("crabpot: ")):
            _js_rejected_late()
        raise
    await _js_left_running(None)
    _js_rejected_late()
    return value


def _js_rejected_late():
    """J103-UX3 (M4): a promise a throw left pending and unobserved (`_js_unobserved`) rejected
    before the kept call settled: refused here, as Node reports the rejection and exits."""
    import asyncio

    late = getattr(asyncio.get_running_loop(), "_js_rejected", None)
    if late:
        raise TypeError(_JS_UNOBSERVED) from late[0]


def _js_quiet(loop, task):
    """J103-UX3 (M4): `task` left running can be dropped with no difference a JS program sees:
    a HOST's coroutine (a timer, a read: no generated code runs when it settles), observed only
    as a member of combinators that have all settled (so its rejection is handled, as on Node),
    with no `.then` on it. The timeout idiom's timer: `Promise.race([work(), wait(ms)])`."""
    outs = loop._js_members.get(task)
    if not outs or task in loop._js_reacted:
        return False
    for out in outs:
        if not out.done():
            return False
    return not _js_is_kept(task.get_coro())


_JS_LEFT_RUNNING: _Final = (
    "crabpot: a kept call that leaves work running when its boundary answers is outside the subset"
    " (Node runs that work on after the caller resumes; a synchronous caller cannot)"
)


async def _js_left_running(error):
    """J103-UX (F3): cancel every task but the current one left on this loop and wait for each to
    end; when there was one, refuse (`_JS_LEFT_RUNNING`), unless the call already raised a
    refusal of its own (`error`), which then leaves as itself. J103-UX3 (M4): not when every one
    left is a host's coroutine nothing waits on any more (`_js_quiet`): those are cancelled and
    the call answers, as Node answers while the timer runs out unobserved."""
    import asyncio

    me = asyncio.current_task()
    rest = [task for task in asyncio.all_tasks() if task is not me]
    if not rest:
        return
    loop = asyncio.get_running_loop()
    quiet = True
    for task in rest:
        if not _js_quiet(loop, task):
            quiet = False
            break
    for task in rest:
        task.cancel()
    await asyncio.wait(rest)
    for task in rest:
        if not task.cancelled():
            task.exception()
    if quiet or (isinstance(error, TypeError) and str(error).startswith("crabpot: ")):
        return
    raise TypeError(_JS_LEFT_RUNNING)


@_mypyc_attr(native_class=False)
class _JsMacrotask:
    """J103-UX (F3, UM2 residual 1): a timer's or an I/O event's callback on a loop that runs JS
    jobs first (`_js_jobs_first`): it runs only when no JS job (any other ready callback: a task's
    step, a future's done callback) is ready, else it waits behind them, as Node runs every
    microtask before a timer or an I/O callback, and the jobs a timer makes before the next.
    `pending` (an I/O event's): the loop's set of reader/writer handles already waiting, so a
    descriptor that stays ready while its callback waits is not queued again at every poll.
    `context` (J103-UX3): the context the caller gave the timer or the hand-off; a callback that
    waits is queued again in that same context, not in a copy of it."""

    def __init__(self, loop, callback, args, handle, pending=None, context=None):
        self.loop = loop
        self.callback = callback
        self.args = args
        self.handle = handle
        self.pending = pending
        self.context = context

    def __call__(self):
        if self.handle is not None and self.handle.cancelled():
            if self.pending is not None:
                self.pending.discard(self.handle)
            return
        for ready in self.loop._ready:
            if not ready.cancelled() and not isinstance(ready._callback, _JsMacrotask):
                self.loop.call_soon(self, context=self.context)
                return
        if self.pending is not None:
            self.pending.discard(self.handle)
        self.callback(*self.args)


_JS_FOREIGN_LOOP: _Final = (
    "crabpot: a kept body on an event loop that is not asyncio's own (a BaseEventLoop) is outside"
    " the subset (the turns its tasks take are not known to be asyncio's, so JS job order is not"
    " known to hold on it)"
)


def _js_jobs_first(loop):
    """J103-UX (F3, UM2 residual 1): make `loop` run JS jobs first, once: every timer it schedules
    (`call_at`, which `call_later` and `asyncio.sleep` reach), every I/O event it reads
    (`_add_callback`), every signal it takes (`_add_callback_signalsafe`) and every callback
    another thread hands it (`call_soon_threadsafe`: an executor's answer) runs through
    `_JsMacrotask`, as Node runs every microtask before a timer or an I/O callback. J103-UX3
    (B1): ONLY a loop `_js_run_sync` made gets it, when it is made: nothing else runs on that
    loop, so nothing else can be starved by it. A host's loop is never touched (`_js_host`)."""
    if getattr(loop, "_js_jobs_first", False):
        return
    import types

    loop.call_at = types.MethodType(_js_jobs_call_at, loop)
    loop._add_callback = types.MethodType(_js_jobs_add_callback, loop)
    loop._add_callback_signalsafe = types.MethodType(_js_jobs_add_signal, loop)
    loop.call_soon_threadsafe = types.MethodType(_js_jobs_call_soon_threadsafe, loop)
    loop.run_in_executor = types.MethodType(_js_jobs_run_in_executor, loop)
    # J103-UX3: executor jobs of this loop in flight (`_js_run_sync_stalled`).
    loop._js_threads = [0]
    loop._js_io_pending = set()
    # J103-UX3 (M4): what `_js_run_main` reads when the kept call settles: each combinator
    # member with its combinators, the promises a `.then` reacts to, and the rejections of
    # promises a throw left pending and unobserved.
    loop._js_members = {}
    loop._js_reacted = set()
    loop._js_rejected = []
    loop._js_jobs_first = True


def _js_jobs_run_in_executor(loop, executor, func, *args):
    """J103-UX3: `run_in_executor` on a boundary's loop, counted while the job runs: a loop that
    waits on one of its own executor jobs is not stalled (`_js_run_sync_stalled`)."""
    import asyncio

    source = asyncio.BaseEventLoop.run_in_executor(loop, executor, func, *args)
    future = loop.create_future()
    count = loop._js_threads
    count[0] += 1

    def deliver(done):
        count[0] -= 1
        if done.cancelled():
            future.cancel()
            return
        error = done.exception()
        if future.done():
            return
        if error is not None:
            future.set_exception(error)
        else:
            future.set_result(done.result())

    def completed(done):
        # An executor can finish before asyncio attaches its callback. Always
        # deliver through the macrotask queue, even when source is already done.
        loop.call_soon_threadsafe(deliver, done)

    def cancelled(done):
        if done.cancelled():
            source.cancel()

    source.add_done_callback(completed)
    future.add_done_callback(cancelled)
    return future


def _js_jobs_call_at(loop, when, callback, *args, context=None):
    import asyncio

    fire = _JsMacrotask(loop, callback, args, None, None, context)
    handle = asyncio.BaseEventLoop.call_at(loop, when, fire, context=context)
    fire.handle = handle
    return handle


def _js_jobs_call_soon_threadsafe(loop, callback, *args, context=None):
    """A callback another thread hands the loop (an executor's answer, as Node's threadpool
    completes an fs call): a macrotask too."""
    import asyncio

    fire = _JsMacrotask(loop, callback, args, None, None, context)
    handle = asyncio.BaseEventLoop.call_soon_threadsafe(loop, fire, context=context)
    fire.handle = handle
    return handle


def _js_jobs_add_signal(loop, handle):
    """J103-UX3 (B1): a signal's handler is a macrotask of its own each time the signal arrives
    (no pending set: two deliveries are two calls), and the loop is woken as asyncio wakes it."""
    import asyncio

    if handle.cancelled():
        return
    fire = _JsMacrotask(loop, handle._run, (), handle)
    loop._ready.append(asyncio.Handle(fire, (), loop))
    loop._write_to_self()


def _js_jobs_add_callback(loop, handle):
    import asyncio

    if handle.cancelled():
        return
    pending = loop._js_io_pending
    if handle in pending:
        return
    pending.add(handle)
    fire = _JsMacrotask(loop, handle._run, (), handle, pending)
    loop._ready.append(asyncio.Handle(fire, (), loop))


# J103-UM2: the concurrent forms of a kept function (SUBSET.md, *Kept async functions and
# boundaries*). A JS promise is an `asyncio.Future`; a kept call held, combined or chained is an
# EAGER task (JS runs an async function up to its first `await` at the call). Each JS microtask job
# is one loop callback (`call_soon`, or a future's done callback), so a JS await resumes one loop
# turn after what it awaits settles, as a job does after its microtask: the generated Python takes
# the turns Node takes, form by form.
_JS_DONE: _Final = object()


def _js_eager_factory():
    """The task factory that starts a coroutine at its call, as JS starts an async function:
    asyncio's own from Python 3.12, `_js_eager_311` on 3.11 (J103-UX3, M1)."""
    import asyncio

    return getattr(asyncio, "eager_task_factory", _js_eager_311)


def _js_eager_311(loop, coro, name=None, context=None):
    """J103-UX3 (M1): `asyncio.eager_task_factory` for Python 3.11, which has none: a task whose
    first step runs here, in the task's own context and as the current task, so it is registered
    on what it first waits for with no loop turn in between (a plain 3.11 task takes one turn to
    start). It is asyncio's own Python task (`asyncio.tasks._PyTask`), made without the
    `call_soon` its `__init__` does; 3.11's `asyncio.tasks` is read by private name, which is
    safe because that module no longer changes. With no loop running (the main coroutine of
    `asyncio.Runner.run`) it is a plain task, as asyncio's eager factory makes one."""
    import asyncio
    import contextvars

    if not loop.is_running():
        return asyncio.Task(coro, loop=loop, name=name, context=context)
    tasks = asyncio.tasks
    task = tasks._PyTask.__new__(tasks._PyTask)
    asyncio.futures._PyFuture.__init__(task, loop=loop)
    if task._source_traceback:
        del task._source_traceback[-1]
    if not asyncio.iscoroutine(coro):
        task._log_destroy_pending = False
        raise TypeError(f"a coroutine was expected, got {coro!r}")
    task._name = f"Task-{tasks._task_name_counter()}" if name is None else str(name)
    task._num_cancels_requested = 0
    task._must_cancel = False
    task._fut_waiter = None
    task._coro = coro
    task._context = contextvars.copy_context() if context is None else context
    tasks._register_task(task)
    current = tasks.current_task(loop)
    if current is not None:
        tasks._leave_task(loop, current)
    try:
        task._context.run(task._Task__step)
    finally:
        if current is not None:
            tasks._enter_task(loop, current)
    return task


# J103-UX3 (B1): kept work on a HOST's loop (a host callback the host awaits on its own loop,
# J103-UM3; a kept body some host code awaits). That loop is never changed: no attribute is set on
# it, none of its methods is replaced, none of its callbacks is wrapped, so the host's timers, I/O
# callbacks, signals, thread hand-offs and tasks run as the host's loop runs them. What Node
# guarantees is kept on the kept side alone: a kept step that waited on the host resumes only once
# no kept JS job is ready, as Node runs every microtask before the macrotask that delivers a timer
# or an I/O completion; several host completions are observed in the order the host's loop
# delivered them. "Waited on the host": on an awaitable this runtime did not make (a host future,
# a host's task), or on the task of a host `async def` that itself waited on a future (one that
# only yields turns, `await asyncio.sleep(0)`, is as a JS async function that only awaits settled
# values: its completion is a JS job). The state lives here, keyed weakly by the loop.
_JS_HOST_LOOPS: list = []


_JS_KEPT_MODULES: set = {__name__}


def _js_kept_module(name):
    """J103-UX3 (B1): a generated module that defines an `async def` names itself, so the
    coroutine of a kept function is told from a host's (`_js_is_kept`)."""
    _JS_KEPT_MODULES.add(name)
    return _JS_UNDEFINED


def _js_is_kept(coro):
    """The coroutine of a generated kept function (its completion is a JS job), not a host's.
    Interpreted: the module of its frame; compiled by mypyc: the module of its class."""
    frame = getattr(coro, "cr_frame", None)
    if frame is not None:
        return frame.f_globals.get("__name__") in _JS_KEPT_MODULES
    return type(coro).__module__ in _JS_KEPT_MODULES


@_mypyc_attr(native_class=False)
class _JsHostLoop:
    """J103-UX3 (B1): the kept work in flight on one host loop. `jobs`: kept JS jobs queued for
    their turn (a step that yields one turn, a reaction on a settled promise, an adoption job).
    `waits`: what each waiting kept step or reaction waits on (a kept promise that is done has a
    job queued). `kept`: the promises this runtime made. `driven`: the tasks of host `async def`s
    it started, each with its `_JsDriven`. `queue`: host completions waiting to be observed, in
    the order they arrived. `epoch`: the host awaitable whose completion was observed last
    (several kept steps waiting on one awaitable are one completion), held weakly: the state must
    not keep its own loop alive through a future of that loop."""

    def __init__(self):
        import weakref

        self.jobs = 0
        self.count = 0
        self.waits = {}
        self.kept = weakref.WeakSet()
        self.driven = weakref.WeakKeyDictionary()
        self.queue = []
        self.epoch = None
        self.weak = weakref.ref

    def of_host(self, future):
        """`future` settles as the host's loop settles it (a macrotask on Node), not as a JS
        job."""
        if future in self.kept:
            return False
        driven = self.driven.get(future)
        if driven is not None:
            return driven.waited
        return True

    def quiet(self):
        if self.jobs:
            return False
        for promise in self.waits.values():
            if promise.done() and not self.of_host(promise):
                return False
        return True

    def wait(self, future):
        self.count += 1
        self.waits[self.count] = future
        return self.count

    def arrived(self, future):
        """A host completion reaches a kept step: None when it may be observed now, else its
        place in the queue."""
        if self.same(future) or (not self.queue and self.quiet()):
            self.observe(future)
            return None
        token = [future]
        self.queue.append(token)
        return token

    def may_go(self, token):
        if self.queue[0] is not token:
            return False
        if self.same(token[0]) or self.quiet():
            del self.queue[0]
            self.observe(token[0])
            return True
        return False

    def same(self, future):
        return self.epoch is not None and self.epoch() is future

    def observe(self, future):
        self.epoch = self.weak(future)

    def leave(self, token):
        for at, queued in enumerate(self.queue):
            if queued is token:
                del self.queue[at]
                break


def _js_host(loop):
    """None on a loop `_js_run_sync` made (it runs JS jobs first by itself, `_js_jobs_first`);
    on any other loop, a host's, the state of the kept work on it. A loop that is not asyncio's
    own is refused."""
    if getattr(loop, "_js_jobs_first", False):
        return None
    if not _JS_HOST_LOOPS:
        import weakref

        _JS_HOST_LOOPS.append(weakref.WeakKeyDictionary())
    import asyncio

    if not isinstance(loop, asyncio.BaseEventLoop):
        raise TypeError(_JS_FOREIGN_LOOP)
    state = _JS_HOST_LOOPS[0].get(loop)
    if state is None:
        state = _JsHostLoop()
        _JS_HOST_LOOPS[0][loop] = state
    return state


@_mypyc_attr(native_class=False)
class _JsDriven:
    """J103-UX3 (B1): the coroutine of a host `async def` started on a host loop, awaited through
    this object so that what it yields is seen: a bare yield (one loop turn) is a kept JS job
    while it waits for its turn; a future means it waited on the host (`waited`), and its
    completion is then a host completion. Everything else passes through untouched."""

    def __init__(self, host, coro):
        self.host = host
        self.coro = coro
        self.waited = False
        self.turn = False

    def __await__(self):
        return self

    def __iter__(self):
        return self

    def __next__(self):
        return self.send(None)

    def resumed(self):
        if self.turn:
            self.turn = False
            self.host.jobs -= 1

    def yielded(self, value):
        if value is None:
            self.turn = True
            self.host.jobs += 1
        else:
            self.waited = True
        return value

    def send(self, value):
        self.resumed()
        return self.yielded(self.coro.send(value))

    def throw(self, *args):
        self.resumed()
        return self.yielded(self.coro.throw(*args))

    def close(self):
        self.resumed()
        self.coro.close()


async def _js_drive(driven):
    return await driven


@_mypyc_attr(native_class=False)
class _JsWake:
    """J103-UX3 (B1): a reaction on a pending promise, on a host loop: a kept promise's runs as
    the job it is; a host awaitable's runs when the completion may be observed
    (`_JsHostLoop.arrived`), else it is asked again each turn until it may."""

    def __init__(self, host, key, callback):
        self.host = host
        self.key = key
        self.callback = callback
        self.done = None
        self.token = None

    def __call__(self, done=None):
        host = self.host
        if self.done is None:
            self.done = done
            del host.waits[self.key]
            if not host.of_host(done):
                self.callback(done)
                return
            self.token = host.arrived(done)
            if self.token is None:
                self.callback(done)
                return
        elif host.may_go(self.token):
            self.callback(self.done)
            return
        self.done.get_loop().call_soon(self)


def _js_react(future, callback):
    """One JS reaction job: `callback(future)` in a turn after `future` settles. On a host loop
    it is counted while it waits for its turn, and a host awaitable's is a host completion."""
    host = _js_host(future.get_loop())
    if host is None:
        future.add_done_callback(callback)
    elif future.done():
        host.jobs += 1

        def job(done):
            host.jobs -= 1
            callback(done)

        future.add_done_callback(job)
    else:
        future.add_done_callback(_JsWake(host, host.wait(future), callback))


def _js_soon(loop, callback):
    """One JS job of its own: `callback()` next turn (counted on a host loop)."""
    host = _js_host(loop)
    if host is None:
        loop.call_soon(callback)
        return

    def job():
        host.jobs -= 1
        callback()

    host.jobs += 1
    loop.call_soon(job)


def _js_future(loop):
    """A promise this runtime makes and settles (a kept promise)."""
    out = loop.create_future()
    host = _js_host(loop)
    if host is not None:
        host.kept.add(out)
    return out


def _js_task(coro, kept):
    """An eager task on the running loop, whatever task factory that loop has. `kept`: the
    coroutine is a generated kept function's (None: find out). On a host loop a host's coroutine
    is driven through `_JsDriven`."""
    import asyncio

    loop = asyncio.get_running_loop()
    host = _js_host(loop)
    if host is None:
        return _js_eager_factory()(loop, coro)
    if kept is None:
        kept = _js_is_kept(coro)
    if kept:
        task = _js_eager_factory()(loop, coro)
        host.kept.add(task)
        return task
    driven = _JsDriven(host, coro)
    task = _js_eager_factory()(loop, _js_drive(driven))
    host.driven[task] = driven
    return task


def _js_start(coro):
    """A kept call not awaited at once: an eager task on the running loop."""
    return _js_task(coro, None)


def _js_promise(value):
    """`Promise.resolve(value)` for a member of a combinator: a promise as itself, anything else a
    promise already fulfilled with it."""
    import asyncio

    value = _js_started(value)
    if asyncio.isfuture(value):
        return value
    future = asyncio.get_running_loop().create_future()
    future.set_result(value)
    return future


# J105-FMX (M2): types `await` never adopts (lower.rs `adopt`'s inline test).
_JS_NO_THEN: _Final = frozenset({str, int, float, bool, list, type(None), _JsUndefined})


def _js_adopt(value):
    """J105-FM3 (CMR M2): `await value` (and an async `return value`) in erased code:
    NewPromiseResolveThenableJob run at the `await` (erased code runs no other job in between, so
    Node's later job is not observable; AS1's package mode queues it). `then` is called once with
    two `_JsAdoptFn`, `this` the thenable; the first call wins: a value is adopted again, a
    rejection thrown. A `then` that settles neither before it returns stops loudly."""
    kind = type(value)
    if kind is dict:
        # The common case first: a plain object with no `then` is itself.
        if "then" not in value:
            return value
    elif kind in _JS_NO_THEN:
        return value
    then = _js_then_of(value)
    if then is None:
        if kind.__name__ == "_JsPromise":
            # J105-ASX: a package-mode promise reached erased code (a host file's): its JS jobs
            # and timers run until it settles, as `JsPromise.result()` runs them for Python.
            return _js_helper("_js_p_adopt_erased")(value)
        return value
    state: list = []
    try:
        _js_loosen(_js_with_this(then, value), 2)(_JsAdoptFn(state, True), _JsAdoptFn(state, False))
    except Exception as error:
        caught = _js_catch(error)
        if not state:
            state.append((False, caught))
    if not state:
        raise TypeError("crabpot: awaiting a thenable that does not settle at once is outside the subset")
    ok, settled = state[0]
    if not ok:
        raise _js_throw(settled)
    return _js_adopt(settled)


def _js_kept_return(value):
    """J105-FM3 (CMR M2): `return value` in a kept async function: a thenable (adopted in JS
    jobs whose turns are not modelled) stops loudly; any other value is itself."""
    if _js_then_of(value) is not None or type(value).__name__ == "_JsPromise":
        raise TypeError(
            "crabpot: returning a thenable from a function that runs work at once is outside the subset"
        )
    return value


async def _js_await(value):
    """`await value` in a kept function that runs work at once: one loop turn after `value` settles
    (at once when it is not a promise), then its value, or its rejection raised as itself. A
    coroutine (the answer of an `async def` reached through a value the compiler could not type,
    J103-UX F1) is started first: it is the promise JS's call would have answered."""
    import asyncio

    if _js_then_of(value) is not None:
        # J105-FM3 (CMR M2): Node's thenable job beside concurrent work is not modelled.
        raise TypeError(
            "crabpot: awaiting a thenable in a function that runs work at once is outside the subset"
        )
    host = _js_host(asyncio.get_running_loop())
    value = _js_started(value)
    if host is None:
        if asyncio.isfuture(value):
            if not value.done():
                return await value
            await asyncio.sleep(0)
            return value.result()
        await asyncio.sleep(0)
        return value
    # J103-UX3 (B1): on a host loop.
    if asyncio.isfuture(value) and not value.done():
        return await _js_host_wait(host, value)
    host.jobs += 1
    try:
        await asyncio.sleep(0)
    finally:
        host.jobs -= 1
    if asyncio.isfuture(value):
        return value.result()
    return value


async def _js_host_wait(host, future):
    """J103-UX3 (B1): a kept step waits on a pending promise, on a host loop. A kept promise:
    the step resumes as the JS job it is. A host awaitable: once it settles, the step goes on
    only when no kept JS job is ready, behind the host completions that arrived before it (it
    asks again each turn; it never holds the host's loop)."""
    import asyncio

    failed = None
    value = None
    key = host.wait(future)
    try:
        value = await future
    except Exception as error:  # noqa: BLE001 -- raised again below, once it may be observed
        failed = error
    finally:
        del host.waits[key]
    if host.of_host(future):
        token = host.arrived(future)
        if token is not None:
            try:
                while not host.may_go(token):
                    await asyncio.sleep(0)
            except BaseException:
                host.leave(token)
                raise
    if failed is not None:
        raise failed
    return value


_JS_UNOBSERVED: _Final = (
    "crabpot: a throw that leaves a promise held in a const rejected with nobody observing it is"
    " outside the subset (Node reports a rejection nobody observes and exits)"
)


_JS_UNOBSERVED_PENDING: _Final = (
    "crabpot: a throw that leaves a promise held in a const pending with nobody observing it, on"
    " a host's event loop, is outside the subset (should it reject, Node reports the rejection"
    " and exits, and no boundary is there to refuse it then)"
)


def _js_seen(live, promise):
    """J103-UX (F3, UM2 residual 3): a promise `const` observed: out of its block's live list."""
    for at, held in enumerate(live):
        if held is promise:
            del live[at]
            break
    return promise


def _js_unobserved(live):
    """J103-UX (F3): a throw leaves a block of a kept body while `live` holds promises it never
    observed. One fulfilled is harmless (Node answers the same); one rejected is refused: on Node
    its rejection goes unhandled and ends the process. J103-UX3 (M4): one still pending is
    watched under a boundary: fulfilled later it is harmless too, rejected before the kept call
    settles it is refused there (`_js_rejected_late`), still running then it is work left running
    (`_js_left_running`). On a host's loop no boundary reads the watch: refused at the throw."""
    import asyncio

    late = getattr(asyncio.get_running_loop(), "_js_rejected", None)
    refusal = None
    for promise in live:
        if not promise.done():
            if late is None:
                refusal = refusal or _JS_UNOBSERVED_PENDING
            continue
        if not promise.cancelled() and promise.exception() is not None:
            refusal = _JS_UNOBSERVED
            break
    if refusal is not None:
        for held in live:
            held.add_done_callback(_js_retrieve)
        raise TypeError(refusal)
    for promise in live:
        if not promise.done():
            promise.add_done_callback(_JsLate(late))


@_mypyc_attr(native_class=False)
class _JsLate:
    """J103-UX3 (M4): the watch on a promise a throw left pending: its rejection is noted for
    the boundary (and marked seen: the boundary reports it)."""

    def __init__(self, late):
        self.late = late

    def __call__(self, done):
        if not done.cancelled() and done.exception() is not None:
            self.late.append(done.exception())


def _js_retrieve(done):
    """Mark a refused promise's rejection as seen (the refusal reported it)."""
    if not done.cancelled():
        done.exception()


def _js_settle_like(target, source):
    """Settle `target` as `source` settled (a cancelled source cancels it)."""
    if source.cancelled():
        target.cancel()
    elif source.exception() is not None:
        target.set_exception(source.exception())
    else:
        target.set_result(source.result())


def _js_resolve(target, value):
    """A JS promise's resolve function: a promise (or the coroutine of an async handler, started at
    once) is adopted one job later (NewPromiseResolveThenableJob), anything else fulfils it."""
    import asyncio

    value = _js_started(value)
    if asyncio.isfuture(value):
        source = value

        def job():
            _js_react(source, lambda done: _js_settle_like(target, done))

        _js_soon(asyncio.get_running_loop(), job)
    else:
        target.set_result(value)


def _js_started(value):
    """An async handler's coroutine started at once; anything else as it is."""
    import asyncio

    if asyncio.iscoroutine(value):
        return _js_start(value)
    return value


def _js_settle_reason(error):
    """The JS value a rejection carries (J105-GF3): a thrown value that is no Error, or the Error."""
    return error.value if type(error) is _JsThrownValue else error


def _js_then(promise, on_fulfilled, on_rejected):
    """`promise.then(on_fulfilled, on_rejected)` (`.catch(g)` is `then(None, g)`): a new promise,
    settled by the handler's answer in a job after `promise` settles; a missing handler passes the
    value or the rejection on; a handler that throws rejects it."""
    import asyncio

    loop = asyncio.get_running_loop()
    out = _js_future(loop)
    promise = _js_promise(promise)
    if on_fulfilled is not None:
        on_fulfilled = _js_loosen(on_fulfilled, 1)
    if on_rejected is not None:
        on_rejected = _js_loosen(on_rejected, 1)
    reacted = getattr(loop, "_js_reacted", None)
    if reacted is not None:
        reacted.add(promise)

    def reaction(done):
        if done.cancelled():
            out.cancel()
            return
        error = done.exception()
        handler = on_rejected if error is not None else on_fulfilled
        if handler is None:
            _js_settle_like(out, done)
            return
        try:
            answer = handler(done.result() if error is None else _js_settle_reason(error))
        except Exception as thrown:  # noqa: BLE001 -- a handler's throw rejects the promise
            out.set_exception(thrown)
            return
        _js_resolve(out, answer)

    _js_react(promise, reaction)
    return out


def _js_finally(promise, on_finally):
    """`promise.finally(on_finally)`, as the spec builds it from `then`: the handler's answer is
    awaited, then the promise settles as `promise` did (or as the handler failed)."""
    on_finally = _js_loosen(on_finally, 0)

    def then_finally(value):
        return _js_then(_js_promise(_js_started(on_finally())), lambda *_: value, None)

    def catch_finally(error):
        def thrower(*_):
            raise error

        return _js_then(_js_promise(_js_started(on_finally())), thrower, None)

    return _js_then(promise, then_finally, catch_finally)


def _js_combine(items, kind):
    """`Promise.all` (`kind` "all"), `Promise.allSettled` ("settled") and `Promise.race` ("race")
    over a list: each member observed in a job after it settles, in list order. `all` answers the
    values in order or the first rejection in time and leaves the other members running (their
    later rejections observed, so never reported); `settled` answers a `{status, value | reason}`
    object per member; `race` the first member to settle."""
    import asyncio

    loop = asyncio.get_running_loop()
    out = _js_future(loop)
    try:
        iterated = list(_js_iterable(items))
    except _JsTypeError as error:
        # ADLC B3 (#27), X3: a value that does not iterate is a rejection, as in JS.
        out.set_exception(error)
        return out
    members = [_js_promise(item) for item in iterated]
    book = getattr(loop, "_js_members", None)
    if book is not None:
        for member in members:
            book.setdefault(member, []).append(out)
    values = [None] * len(members)
    left = [len(members)]
    if not members and kind != "race":
        out.set_result([])
        return out
    for at, member in enumerate(members):

        def reaction(done, at=at):
            if done.cancelled():
                if not out.done():
                    out.cancel()
                return
            error = done.exception()
            if kind == "race":
                if not out.done():
                    _js_settle_like(out, done)
                return
            if kind == "all":
                if error is not None:
                    if not out.done():
                        out.set_exception(error)
                    return
                values[at] = done.result()
            elif error is not None:
                values[at] = {"status": "rejected", "reason": _js_settle_reason(error)}
            else:
                values[at] = {"status": "fulfilled", "value": done.result()}
            left[0] -= 1
            if left[0] == 0 and not out.done():
                out.set_result(values)

        _js_react(member, reaction)
    return out


def _js_promise_all(items):
    return _js_combine(items, "all")


def _js_promise_all_settled(items):
    return _js_combine(items, "settled")


def _js_promise_race(items):
    return _js_combine(items, "race")


async def _js_anext(iterator):
    """The coroutine of one `next()` of an async iterator (an awaitable made a task)."""
    return await iterator.__anext__()


async def _js_aclose(aclose):
    """The coroutine of an async iterator's `aclose()`."""
    return await aclose()


@_mypyc_attr(native_class=False)
class _JsForAwait:
    """`for await (const x of it)`, entered by `async with`: a list through JS's async-from-sync
    iterator (each member awaited: two jobs after it settles, two at the end, one to close it
    early), anything else an async iterator (`__anext__`; `aclose` is JS's `return`): one job
    after each `next()` settles, and an early exit (break, return, a throw in the body) awaits its
    `aclose` on the way out (`__aexit__`). An iterator that ended or failed is not closed."""

    def __init__(self, iterable, call):
        """`call` names the call that answered `iterable` (`f(...)`, as V8 prints it), or is
        None for an array literal. Null or undefined throw V8's TypeError; any other value that
        is neither a list nor an async iterator is V8's TypeError when JS cannot iterate it, and
        outside the subset when JS iterates it synchronously (a string, a Map, a Set, a
        generator)."""
        self.items = None
        self.iterator = None
        if isinstance(iterable, list):
            self.items = iter(list(iterable))
        elif _js_b_hasattr(iterable, "__aiter__"):
            self.iterator = iterable.__aiter__()
        elif iterable is None or iterable is _JS_UNDEFINED:
            raise _JsTypeError(
                "Cannot read properties of "
                + _js_str(iterable)
                + " (reading 'Symbol(Symbol.asyncIterator)')"
            )
        elif isinstance(iterable, (str, _JsMap, _JsSet)) or (
            _js_b_hasattr(iterable, "__iter__") and not isinstance(iterable, dict)
        ):
            raise TypeError(
                "crabpot: for await over " + type(iterable).__name__ + " is outside the subset"
            )
        else:
            raise _JsTypeError(
                str(call) + " is not a function or its return value is not async iterable"
            )
        self.ended = False

    async def __aenter__(self):
        return self

    async def __aexit__(self, kind, thrown, trace):
        await self.close(thrown)
        return False

    async def next(self):
        if self.items is not None:
            try:
                item = _js_b_next(self.items)
            except _js_b_StopIteration:
                self.ended = True
                await _js_await(None)
                await _js_await(None)
                return _JS_DONE
            member = _js_promise(item)
            try:
                await _js_await(member)
            except BaseException:
                if not member.done() or member.cancelled():
                    raise
            await _js_await(None)
            if member.exception() is not None:
                self.ended = True
            return member.result()
        step = _js_task(_js_anext(self.iterator), False)
        try:
            return await _js_await(step)
        except _js_b_StopAsyncIteration:
            self.ended = True
            return _JS_DONE
        except BaseException:
            self.ended = True
            raise

    async def close(self, thrown):
        """Close an iterator left early; `thrown` what the body threw, if it did (what closing
        raises is then dropped: the body's throw leaves, as in JS). A coroutine being closed
        (`GeneratorExit`) may not wait."""
        if self.ended:
            return
        self.ended = True
        if isinstance(thrown, _js_b_GeneratorExit):
            return
        if self.items is not None:
            await _js_await(None)
            return
        aclose = getattr(self.iterator, "aclose", None)
        if aclose is None:
            return
        try:
            await _js_await(_js_task(_js_aclose(aclose), False))
        # what closing raises: see the docstring
        except Exception:
            if thrown is None:
                raise
