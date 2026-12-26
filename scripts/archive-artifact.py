"""Create and verify a native archive (the binary and the licence texts it carries), without publishing."""
import hashlib
import json
import pathlib
import sys
import tarfile

ROOT = pathlib.Path(__file__).resolve().parents[1]
TARGETS = {target for _, target in json.loads((ROOT / 'config/platforms.json').read_text(encoding='utf-8'))}
LICENCES = ("LICENSE", "THIRD_PARTY_LICENSES.txt")

def require(condition):
    if not condition:
        raise ValueError('Artifact verification failed')

def digest(data):
    return hashlib.sha256(data).hexdigest()

def archive(target, binary, output, root=ROOT):
    if target not in TARGETS:
        raise ValueError("Unsupported target")
    if binary.name != "crabpot" or not binary.is_file() or not binary.stat().st_size:
        raise ValueError("Missing or invalid binary")
    for name in LICENCES:
        if not (root / name).is_file() or not (root / name).stat().st_size:
            raise ValueError("Missing licence file: " + name)
    output.mkdir(parents=True, exist_ok=True)
    dest = output / ("crabpot-" + target + ".tar.gz")
    with tarfile.open(dest, "x:gz") as t:
        info = t.gettarinfo(str(binary), "crabpot")
        info.mode = 0o755
        with binary.open("rb") as f:
            t.addfile(info, f)
        for name in LICENCES:
            t.add(root / name, arcname=name)
    with tarfile.open(dest, "r:gz") as t:
        require(sorted(t.getnames()) == sorted(["crabpot", *LICENCES]))
        require(t.getmember("crabpot").mode == 0o755)
        require(t.extractfile("crabpot").read() == binary.read_bytes())
        for name in LICENCES:
            require(t.extractfile(name).read() == (root / name).read_bytes())
    checksum = dest.with_name(dest.name + ".sha256")
    checksum.write_text(digest(dest.read_bytes()) + "  " + dest.name + "\n", encoding="ascii")
    require(checksum.read_text(encoding="ascii").split()[0] == digest(dest.read_bytes()))
    print(dest)

if __name__ == "__main__":
    target, binary, output = sys.argv[1:]
    archive(target, pathlib.Path(binary), pathlib.Path(output))
