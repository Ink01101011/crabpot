"""Adapters of the host-layer fixture (tests/host.rs, J105-DX4)."""

import math
import posixpath


def math_expm1(x):
    """`Math.expm1` of a number, for the values a proof can pin exactly."""
    if x == -math.inf:
        return -1
    result = math.expm1(x)
    if result.is_integer() and not (result == 0 and math.copysign(1.0, result) < 0):
        return int(result)
    return result


def ext_name(path):
    """`path.extname` (POSIX)."""
    base = posixpath.basename(path.rstrip("/")) if path.strip("/") else ""
    dot = base.rfind(".")
    if dot <= 0:
        return ""
    return base[dot:]
