# J103-UX (F3): Python's side of `io.ts`. `wait` settles after a real loop timer; `read_one` after
# a socket pair's far end writes a byte (an I/O event the selector reads); `from_thread` after an
# executor call (its answer handed to the loop from another thread).
import asyncio
import os
import socket
import threading


async def wait(label, ms):
    await asyncio.sleep(ms / 1000)
    return label


async def read_one():
    loop = asyncio.get_running_loop()
    a, b = socket.socketpair()
    a.setblocking(False)
    b.setblocking(False)
    try:
        loop.call_soon(a.send, b"x")
        data = await loop.sock_recv(b, 1)
    finally:
        a.close()
        b.close()
    return data.decode()


async def from_thread():
    loop = asyncio.get_running_loop()
    gate = threading.Event()

    def stat_after_dispatch():
        if not gate.wait(5):
            raise TimeoutError("executor fixture was not dispatched")
        return os.stat(".")

    pending = loop.run_in_executor(None, stat_after_dispatch)
    # The Node oracle is asynchronous; ensure the Python adapter really yields,
    # even on a fast runner where stat would otherwise complete inline.
    loop.call_soon(gate.set)
    await pending
    return "f"
