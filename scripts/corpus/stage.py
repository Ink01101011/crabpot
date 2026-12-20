"""Stage a corpus member (a moving project pinned by SHA, not vendored) and verify its input manifest.

A member is described by `tests/corpus/members/<name>.toml`: one or more `[[repo]]` pins (GitHub slug, full commit
SHA, the paths to extract) and a sha256 manifest of the inputs (`<name>.sha256` beside it, `sha256  path` lines,
paths relative to the stage root). Staging never reads a working tree: it extracts each pinned commit with
`git archive` from a local clone given on the command line, or, with `--from-github`, from the GitHub tarball of
that commit (network; CI only). Then every manifest entry must exist with its sha256.

    python3 -I scripts/corpus/stage.py MEMBER DEST --repo NAME=CLONE [--repo NAME=CLONE ...]
    python3 -I scripts/corpus/stage.py MEMBER DEST --from-github
    python3 -I scripts/corpus/stage.py MEMBER DEST --repo ... --write-manifest   # re-pin: rewrite the manifest

MEMBER is a name (`bantamkit`) or a path to its TOML. DEST must not exist. Python 3.11+ stdlib only.
"""

import argparse
import hashlib
import io
import os
import re
import subprocess
import sys
import tarfile
import tomllib
import urllib.request
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
MEMBERS = ROOT / "tests" / "corpus" / "members"
SHA = re.compile(r"[0-9a-f]{40}")


class StageError(Exception):
    pass


def require(cond, message):
    if not cond:
        raise StageError(message)


def digest(data):
    return hashlib.sha256(data).hexdigest()


def load_member(member):
    path = Path(member)
    if not path.suffix:
        path = MEMBERS / f"{member}.toml"
    require(path.is_file(), f"no member file {path}")
    spec = tomllib.loads(path.read_text(encoding="utf-8"))
    spec["_path"] = path
    require(spec.get("repo"), f"{path}: no [[repo]] pins")
    for repo in spec["repo"]:
        require(SHA.fullmatch(repo.get("sha", "")), f"{path}: repo {repo.get('name')} needs a full 40-hex sha")
        require(repo.get("paths"), f"{path}: repo {repo['name']} names no paths to extract")
    return spec


def manifest_path(spec):
    return spec["_path"].with_name(spec["manifest"])


def read_manifest(spec):
    path = manifest_path(spec)
    require(path.is_file(), f"missing manifest {path}")
    entries = []
    for number, line in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
        match = re.fullmatch(r"([0-9a-f]{64})  (\S+)", line)
        require(match, f"{path.name} line {number} is malformed: {line!r}")
        entries.append((match.group(1), match.group(2)))
    require(entries, f"{path.name} is empty")
    require(len({p for _, p in entries}) == len(entries), f"{path.name} lists a path twice")
    return entries


def extract_local(repo, clone, target):
    clone = Path(clone)
    require(clone.is_dir(), f"{repo['name']}: clone {clone} is not a directory")
    found = subprocess.run(["git", "-C", str(clone), "cat-file", "-t", repo["sha"]], capture_output=True, text=True)
    require(found.returncode == 0 and found.stdout.strip() == "commit",
            f"{repo['name']}: commit {repo['sha']} is not in {clone} (fetch it there first)")
    archive = subprocess.Popen(["git", "-C", str(clone), "archive", repo["sha"], *repo["paths"]],
                               stdout=subprocess.PIPE, stderr=subprocess.PIPE)
    untar = subprocess.run(["tar", "-xm", "-C", str(target)], stdin=archive.stdout, capture_output=True)
    archive.stdout.close()
    err = archive.stderr.read().decode(errors="replace").strip()
    archive.stderr.close()
    require(archive.wait() == 0, f"git archive {repo['name']}@{repo['sha'][:7]} failed: {err}")
    require(untar.returncode == 0, f"tar of {repo['name']} failed: {untar.stderr.decode(errors='replace').strip()}")


def extract_github(repo, target):
    url = f"https://codeload.github.com/{repo['github']}/tar.gz/{repo['sha']}"
    with urllib.request.urlopen(url, timeout=120) as response:  # noqa: S310 (fixed https host)
        data = response.read()
    wanted = [p.rstrip("/") for p in repo["paths"]]
    with tarfile.open(fileobj=io.BytesIO(data), mode="r:gz") as archive:
        for member in archive.getmembers():
            name = member.name.split("/", 1)[1] if "/" in member.name else ""
            if not member.isfile() or not any(name == w or name.startswith(w + "/") for w in wanted):
                continue
            require(".." not in Path(name).parts, f"unsafe path in tarball: {member.name}")
            dest = target / name
            dest.parent.mkdir(parents=True, exist_ok=True)
            dest.write_bytes(archive.extractfile(member).read())


def stage(spec, dest, clones=None, from_github=False, verify=True):
    """Extract every pin into dest/<repo dir>; verify the manifest. Returns the manifest's paths."""
    dest = Path(dest)
    require(not dest.exists(), f"{dest} exists; staging needs a fresh directory")
    for repo in spec["repo"]:
        target = dest / repo.get("dir", repo["name"])
        target.mkdir(parents=True)
        if from_github:
            extract_github(repo, target)
        else:
            require(clones and repo["name"] in clones, f"no clone for {repo['name']}: pass --repo {repo['name']}=PATH")
            extract_local(repo, clones[repo["name"]], target)
    if not verify:
        return []
    entries = read_manifest(spec)
    for expected, path in entries:
        file = dest / path
        require(file.is_file(), f"staged member lacks {path}")
        actual = digest(file.read_bytes())
        require(actual == expected, f"sha256 mismatch for {path}: manifest {expected}, staged {actual}")
    return [p for _, p in entries]


IMPORT = re.compile(r"""(?:import|export)[^'";]*?from\s*['"]([^'"]+)['"]|import\s*['"]([^'"]+)['"]""")


def closure(dest, spec):
    """The import closure of the member's entry points (relative imports and the named `packages`)."""
    cwd = dest / spec["closure"]["cwd"]
    packages = spec["closure"].get("packages", {})

    def resolve(base, spec_text):
        if spec_text.startswith("."):
            p = os.path.normpath(os.path.join(os.path.dirname(base), spec_text))
        else:
            head = spec_text.split("/")[0]
            if head not in packages:
                return None
            p = os.path.normpath(os.path.join(packages[head], spec_text[len(head) + 1:] or "index.ts"))
        for c in (p, re.sub(r"\.js$", ".ts", p), p + ".ts", os.path.join(p, "index.ts")):
            if (cwd / c).is_file():
                return c
        return None

    seen, todo = [], list(spec["closure"]["entry_points"])
    while todo:
        f = todo.pop()
        if f in seen:
            continue
        seen.append(f)
        for m in IMPORT.finditer((cwd / f).read_text(encoding="utf-8")):
            r = resolve(f, next(g for g in m.groups() if g))
            if r and r not in seen:
                todo.append(r)
    rel = os.path.relpath(cwd, dest)
    return sorted(os.path.normpath(os.path.join(rel, f)) for f in seen)


def write_manifest(spec, dest):
    dest = Path(dest)
    if "closure" in spec:
        files = closure(dest, spec)
    else:
        files = sorted(str(p.relative_to(dest)) for p in dest.rglob("*") if p.is_file())
    lines = [f"{digest((dest / f).read_bytes())}  {f}" for f in files]
    manifest_path(spec).write_text("\n".join(lines) + "\n", encoding="utf-8")
    return files


def parse_clones(values):
    clones = {}
    for value in values or []:
        name, sep, path = value.partition("=")
        require(sep and name and path, f"--repo wants NAME=PATH, got {value!r}")
        clones[name] = path
    return clones


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    parser.add_argument("member")
    parser.add_argument("dest")
    parser.add_argument("--repo", action="append", metavar="NAME=CLONE", help="local clone of a pinned repo")
    parser.add_argument("--from-github", action="store_true", help="extract from GitHub tarballs (network)")
    parser.add_argument("--write-manifest", action="store_true", help="re-pin: rewrite the manifest from this stage")
    args = parser.parse_args(argv)
    try:
        spec = load_member(args.member)
        clones = parse_clones(args.repo)
        if args.write_manifest:
            stage(spec, args.dest, clones, args.from_github, verify=False)
            files = write_manifest(spec, args.dest)
            print(f"{spec['name']}: wrote {manifest_path(spec).name} ({len(files)} files)")
        else:
            files = stage(spec, args.dest, clones, args.from_github)
            print(f"{spec['name']}: staged {len(files)} manifest files, all sha256 verified")
    except StageError as error:
        print(f"stage.py: {error}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
