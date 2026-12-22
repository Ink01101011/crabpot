def buffer_concat(items):
    out = bytearray()
    for x in items:
        out += bytes(x._js_view) if hasattr(x, "_js_view") else bytes(x)
    return out
