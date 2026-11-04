#!/usr/bin/env python3
"""Check the current protocol and both consumer workspaces in disposable copies.

Source files, indexes, lockfiles and build outputs are isolated from the
originals, including when a command fails. Cargo's download cache is shared.
"""
import argparse
import json
import os
from pathlib import Path
import shlex
import shutil
import subprocess
import tempfile

SOURCE = "https://github.com/rsafehelm/omnuv-protocol"


def run(argv, cwd, *, capture=False, env=None):
    print(f"[{cwd}] {shlex.join(map(str, argv))}", flush=True)
    return subprocess.run(argv, cwd=cwd, env=env, check=True,
                          stdout=subprocess.PIPE if capture else None,
                          text=True).stdout


def snapshot(source, destination):
    """Copy working bytes, including staged/unstaged/new files, without caches.

    Git metadata is local to the copy; shared object storage is read-only.
    An ignored Cargo.lock, if present, is also an input worth preserving.
    """
    run(["git", "clone", "--quiet", "--shared", "--no-checkout", str(source),
         str(destination)], source)
    run(["git", "read-tree", "HEAD"], destination)
    names = run(["git", "ls-files", "--cached", "--others", "--exclude-standard", "-z"],
                source, capture=True).split("\0")
    for name in set(names) | {"Cargo.lock"}:
        if not name or not (source / name).exists():
            continue
        target = destination / name
        target.parent.mkdir(parents=True, exist_ok=True)
        # Dereference symlinks: a build must never write back through one.
        shutil.copy2(source / name, target)


def edges(metadata):
    """Resolved protocol dependencies of every workspace member, by alias."""
    packages = {p["id"]: p for p in metadata["packages"]}
    members = set(metadata["workspace_members"])
    found = {}
    for node in metadata["resolve"]["nodes"]:
        if node["id"] not in members:
            continue
        owner = packages[node["id"]]["name"]
        for dep in node["deps"]:
            package = packages[dep["pkg"]]
            if package["name"] == "omnuv-protocol":
                found[(owner, dep["name"])] = package
    if not found:
        raise ValueError("no workspace protocol dependency found")
    return found


def legacy(edge):
    owner, alias = edge
    return alias == "v027" or owner == "onv-workloadd"


def verify(before, after, candidate):
    if before.keys() != after.keys():
        raise ValueError("workspace protocol dependency edges changed")
    modern = 0
    for edge, old in before.items():
        new = after[edge]
        if legacy(edge):
            if "?tag=v0.27.0#" not in old["id"] or new["id"] != old["id"]:
                raise ValueError(f"{edge}: intentional v0.27.0 dependency changed")
        else:
            modern += 1
            if Path(new["manifest_path"]).resolve() != (candidate / "Cargo.toml").resolve():
                raise ValueError(f"{edge}: resolved {new['id']}, not the candidate")
    if not modern:
        raise ValueError("no modern protocol dependency checked")
    print(f"verified {modern} candidate edges and {len(before) - modern} preserved legacy edges", flush=True)


def check_consumer(original, copy, candidate, kind, offline):
    snapshot(original, copy)
    env = dict(os.environ, SQLX_OFFLINE="true", CARGO_TARGET_DIR=str(copy / "target"))
    flags = ["--offline"] if offline else []
    patch = f'patch."{SOURCE}".omnuv-protocol.path={json.dumps(str(candidate))}'
    before = edges(json.loads(run(["cargo", "metadata", "--format-version", "1", *flags],
                                  copy, capture=True, env=env)))
    modern_ids = {p["id"] for edge, p in before.items() if not legacy(edge)}
    if not modern_ids:
        raise ValueError("no modern protocol dependency to update")
    # Qualify each package: the workspace also pins an intentional old release.
    run(["cargo", "update", *[arg for ident in sorted(modern_ids) for arg in ("-p", ident)],
         "--config", patch, *flags], copy, env=env)
    after = edges(json.loads(run(["cargo", "metadata", "--format-version", "1", "--locked",
                                  "--config", patch, *flags], copy, capture=True, env=env)))
    verify(before, after, candidate)
    build = ["cargo", "test", "--workspace", "--locked", "--config", patch, *flags]
    if kind == "core":
        build.append("--no-run")  # Core's DB tests belong to deployment/onv check.
    run(build, copy, env=env)


def check_all(candidate, consumers, offline=False):
    failed = []
    with tempfile.TemporaryDirectory(prefix="omnuv-consumers-") as directory:
        root = Path(directory)
        candidate_copy = root / "omnuv-protocol"
        snapshot(candidate, candidate_copy)
        for kind, original in consumers:
            try:
                check_consumer(original, root / original.name, candidate_copy, kind, offline)
            except (subprocess.CalledProcessError, OSError, ValueError) as error:
                print(f"FAIL {kind}: {error}", flush=True)
                failed.append(kind)
            else:
                print(f"PASS {kind}", flush=True)
    print("FAIL: " + ", ".join(failed) if failed else "PASS: both consumers", flush=True)
    return 1 if failed else 0


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    here = Path(__file__).resolve().parent
    parser.add_argument("--core", type=Path, default=here.parent / "omnuv")
    parser.add_argument("--provider", type=Path, default=here.parent / "omnuv-provider")
    parser.add_argument("--offline", action="store_true")
    args = parser.parse_args()
    return check_all(here, [("core", args.core.resolve()), ("provider", args.provider.resolve())], args.offline)


if __name__ == "__main__":
    raise SystemExit(main())
