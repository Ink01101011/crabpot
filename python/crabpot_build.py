"""J105-HP1 (crabpot #4): the in-tree PEP 517 backend of the `crabpot-runtime` distribution.

Standard library only, so a build needs no network and no installed build tool. The wheel holds the
package `crabpot_runtime`: `__init__.py` is `crabpot/runtime.py` byte for byte (the core, the text the
compiler embeds as `crabpot::RUNTIME`), then the two names the import-time check of a generated module
reads:

    __version__ = "<crabpot's version>"
    RUNTIME_SHA256 = "<sha256 of the core and its submodules' sources, as crabpot computes it>"

and each submodule of the core's index (J105-HP3), `crabpot_runtime/<name>.py`, importing the core as
`from . import (`, and `py.typed` (PEP 561), so mypy and mypyc read the package's own types.

The build is reproducible: the entries are sorted, their timestamps come from `SOURCE_DATE_EPOCH`
(1980-01-01 when it is unset), their modes are fixed, and the compression level is fixed.
"""

import base64
import hashlib
import io
import os
import re
import tarfile
import time
import zipfile

NAME = "crabpot-runtime"
MODULE = "crabpot_runtime"
SUMMARY = "The runtime support module of code compiled by crabpot (TypeScript to Python)."
REQUIRES_PYTHON = ">=3.10"
HERE = os.path.dirname(os.path.abspath(__file__))
_ROOT = os.path.dirname(HERE)


def version():
    """crabpot's version: the `VERSION` file an sdist carries, else `Cargo.toml` of the repository."""
    own = os.path.join(HERE, "VERSION")
    if os.path.isfile(own):
        with open(own, encoding="utf-8") as f:
            return f.read().strip()
    with open(os.path.join(_ROOT, "Cargo.toml"), encoding="utf-8") as f:
        m = re.search(r'^version = "([^"]+)"', f.read(), re.M)
    if not m:
        raise RuntimeError("no version in Cargo.toml")
    return m.group(1)


def _license():
    """The licence text: the sdist's own copy, else the repository's."""
    for base in (HERE, _ROOT):
        path = os.path.join(base, "LICENSE")
        if os.path.isfile(path):
            with open(path, "rb") as f:
                return f.read()
    return None


def runtime_source():
    with open(os.path.join(HERE, "crabpot", "runtime.py"), "rb") as f:
        return f.read()


def submodule_names(core):
    """J105-HP3: the runtime's submodules, in the order of the core's index `_JS_SUBMODULES`."""
    import ast

    for node in ast.parse(core).body:
        if isinstance(node, ast.AnnAssign) and getattr(node.target, "id", None) == "_JS_SUBMODULES":
            return [key.value for key in node.value.keys]
    raise RuntimeError("runtime.py has no _JS_SUBMODULES index")


def submodule_sources(core):
    """`[(name, source)]`: each submodule's source (`crabpot/<name>.py`), in index order."""
    out = []
    for name in submodule_names(core):
        with open(os.path.join(HERE, "crabpot", f"{name}.py"), "rb") as f:
            out.append((name, f.read()))
    return out


def module_text():
    """`(text, sha256)`: the core module as the wheel holds it, and the sha256 of the runtime: the
    core's source followed by each submodule's, in index order (`crabpot::runtime_sha256`)."""
    source = runtime_source()
    hashed = hashlib.sha256(source)
    for _, text in submodule_sources(source):
        hashed.update(text)
    digest = hashed.hexdigest()
    footer = f'\n\n__version__ = "{version()}"\nRUNTIME_SHA256 = "{digest}"\n'
    return source + footer.encode("ascii"), digest


def submodule_files():
    """`{path in the wheel: bytes}`: each submodule as `crabpot_runtime/<name>.py`, importing the core
    (the package itself) as `from . import (` (`crabpot::runtime_submodule`)."""
    files = {}
    for name, text in submodule_sources(runtime_source()):
        if text.count(b"from .runtime import (") < 1:
            raise RuntimeError(f"{name}.py does not import the core with `from .runtime import (`")
        files[f"{MODULE}/{name}.py"] = text.replace(b"from .runtime import (", b"from . import (", 1)
    return files


def _epoch():
    return int(os.environ.get("SOURCE_DATE_EPOCH", "315532800"))  # 1980-01-01, the zip minimum


def _metadata(ver):
    readme = ""
    path = os.path.join(HERE, "README.md")
    if os.path.isfile(path):
        with open(path, encoding="utf-8") as f:
            readme = f.read()
    head = (
        "Metadata-Version: 2.1\n"
        f"Name: {NAME}\nVersion: {ver}\nSummary: {SUMMARY}\n"
        "License: MIT\n"
        f"Requires-Python: {REQUIRES_PYTHON}\n"
        "Description-Content-Type: text/markdown\n\n"
    )
    return (head + readme).encode("utf-8")


def _zip_info(name, epoch):
    t = time.gmtime(max(epoch, 315532800))
    info = zipfile.ZipInfo(name, date_time=t[:6])
    info.compress_type = zipfile.ZIP_DEFLATED
    info.external_attr = 0o644 << 16
    info.create_system = 3
    return info


def wheel_name(ver):
    return f"{MODULE}-{ver}-py3-none-any.whl"


def build_wheel(wheel_directory, config_settings=None, metadata_directory=None):
    ver = version()
    text, _ = module_text()
    dist = f"{MODULE}-{ver}.dist-info"
    files = {
        f"{MODULE}/__init__.py": text,
        **submodule_files(),
        # J105-HP3 (F-HP2-1): PEP 561. Without it mypy reads `crabpot_runtime` as `Any` in a build that
        # imports it, and mypyc then drops the runtime base classes of compiled classes.
        f"{MODULE}/py.typed": b"",
        f"{dist}/METADATA": _metadata(ver),
        f"{dist}/WHEEL": b"Wheel-Version: 1.0\nGenerator: crabpot_build\nRoot-Is-Purelib: true\nTag: py3-none-any\n",
    }
    if _license() is not None:
        files[f"{dist}/licenses/LICENSE"] = _license()
    record = []
    for name in sorted(files):
        digest = base64.urlsafe_b64encode(hashlib.sha256(files[name]).digest()).rstrip(b"=").decode()
        record.append(f"{name},sha256={digest},{len(files[name])}")
    record.append(f"{dist}/RECORD,,")
    files[f"{dist}/RECORD"] = ("\n".join(record) + "\n").encode("utf-8")
    out = os.path.join(wheel_directory, wheel_name(ver))
    epoch = _epoch()
    with zipfile.ZipFile(out, "w") as z:
        for name in sorted(files):
            z.writestr(_zip_info(name, epoch), files[name], compresslevel=9)
    return os.path.basename(out)


def build_sdist(sdist_directory, config_settings=None):
    ver = version()
    base = f"{NAME.replace('-', '_')}-{ver}"
    files = {
        "pyproject.toml": _read("pyproject.toml"),
        "README.md": _read("README.md"),
        "crabpot_build.py": _read("crabpot_build.py"),
        "crabpot/runtime.py": runtime_source(),
        **{f"crabpot/{name}.py": src for name, src in submodule_sources(runtime_source())},
        "VERSION": (ver + "\n").encode("ascii"),
    }
    if _license() is not None:
        files["LICENSE"] = _license()
    files["PKG-INFO"] = _metadata(ver)
    out = os.path.join(sdist_directory, base + ".tar.gz")
    epoch = _epoch()
    raw = io.BytesIO()
    with tarfile.open(fileobj=raw, mode="w", format=tarfile.PAX_FORMAT) as tar:
        for name in sorted(files):
            info = tarfile.TarInfo(f"{base}/{name}")
            info.size = len(files[name])
            info.mtime = epoch
            info.mode = 0o644
            info.uid = info.gid = 0
            info.uname = info.gname = ""
            tar.addfile(info, io.BytesIO(files[name]))
    # gzip with a fixed header (no file name, the same mtime) so the bytes repeat.
    import gzip

    with open(out, "wb") as f, gzip.GzipFile(filename="", mode="wb", fileobj=f, mtime=epoch, compresslevel=9) as gz:
        gz.write(raw.getvalue())
    return os.path.basename(out)


def _read(name):
    with open(os.path.join(HERE, name), "rb") as f:
        return f.read()


def get_requires_for_build_wheel(config_settings=None):
    return []


def get_requires_for_build_sdist(config_settings=None):
    return []
