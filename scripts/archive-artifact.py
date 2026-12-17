"""Create and verify a native archive, without publishing."""
import hashlib
import json
import pathlib
import sys
import tarfile
import zipfile

TARGETS = {target for _, target in json.loads((pathlib.Path(__file__).resolve().parents[1] / 'config/platforms.json').read_text(encoding='utf-8'))}

def require(condition):
    if not condition:
        raise ValueError('Artifact verification failed')

def digest(data):
    return hashlib.sha256(data).hexdigest()

def archive(target, binary, output):
    if target not in TARGETS:
        raise ValueError("Unsupported target")
    windows = target.endswith("windows-msvc")
    expected = "crabpot.exe" if windows else "crabpot"
    if binary.name != expected or not binary.is_file() or not binary.stat().st_size:
        raise ValueError("Missing or invalid binary")
    license_file = pathlib.Path(__file__).resolve().parents[1] / "LICENSE"
    output.mkdir(parents=True, exist_ok=True)
    dest = output / ("crabpot-" + target + (".zip" if windows else ".tar.gz"))
    if dest.exists():
        raise FileExistsError(dest)
    if windows:
        with zipfile.ZipFile(dest, "x", compression=zipfile.ZIP_DEFLATED) as z:
            z.write(binary, expected)
            z.write(license_file, "LICENSE")
        with zipfile.ZipFile(dest) as z:
            require(sorted(z.namelist()) == sorted([expected, "LICENSE"]))
            require(z.read(expected) == binary.read_bytes())
            require(z.read("LICENSE") == license_file.read_bytes())
    else:
        with tarfile.open(dest, "x:gz") as t:
            info = t.gettarinfo(str(binary), expected)
            info.mode = 0o755
            with binary.open("rb") as f:
                t.addfile(info, f)
            t.add(license_file, arcname="LICENSE")
        with tarfile.open(dest, "r:gz") as t:
            require(sorted(t.getnames()) == sorted([expected, "LICENSE"]))
            require(t.getmember(expected).mode == 0o755)
            require(t.extractfile(expected).read() == binary.read_bytes())
            require(t.extractfile("LICENSE").read() == license_file.read_bytes())
    checksum = dest.with_name(dest.name + ".sha256")
    checksum.write_text(digest(dest.read_bytes()) + "  " + dest.name + "\n", encoding="ascii")
    require(checksum.read_text().split()[0] == digest(dest.read_bytes()))
    print(dest)

if __name__ == "__main__":
    target, binary, output = sys.argv[1:]
    archive(target, pathlib.Path(binary), pathlib.Path(output))
