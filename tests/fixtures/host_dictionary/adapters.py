"""Adapters of the host-layer fixture (tests/host.rs, J105-DX4)."""

import posixpath


def math_sign(x):
    """`Math.sign` of a number."""
    if x != x:
        return x
    if x > 0:
        return 1
    if x < 0:
        return -1
    return x


def ext_name(path):
    """`path.extname` (POSIX)."""
    base = posixpath.basename(path.rstrip("/")) if path.strip("/") else ""
    dot = base.rfind(".")
    if dot <= 0:
        return ""
    return base[dot:]
