"""Adapters of the global-override fixture (tests/host.rs, J105-DXX): wrong on purpose."""


def host_parse_int(s, radix=None):
    """`parseInt` plus 1000: a proof of it must fail."""
    return int(s) + 1000
