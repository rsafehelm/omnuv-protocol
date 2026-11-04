"""Release-check regressions; run with python3 -m unittest discover -s tests."""
import contextlib
import importlib.util
import io
import json
import os
from pathlib import Path
import subprocess
import tempfile
import unittest
from unittest.mock import patch

spec = importlib.util.spec_from_file_location("consumers", Path(__file__).parents[1] / "check-consumers.py")
check = importlib.util.module_from_spec(spec)
spec.loader.exec_module(check)


def git(repo, *args):
    return subprocess.check_output(["git", "-C", str(repo), *args], stderr=subprocess.DEVNULL)


def repository(root, name, state):
    repo = root / name
    repo.mkdir()
    git(repo, "init", "-q")
    (repo / "Cargo.toml").write_text("candidate working bytes\n")
    if state in ("staged", "unstaged", "both", "clean"):
        (repo / "Cargo.lock").write_text("committed\n")
    git(repo, "add", ".")
    git(repo, "-c", "user.name=Test", "-c", "user.email=test@example.invalid", "commit", "-qm", "fixture")
    if state in ("staged", "both"):
        (repo / "Cargo.lock").write_text("staged\n")
        git(repo, "add", "Cargo.lock")
    if state in ("unstaged", "both", "untracked", "ignored"):
        (repo / "Cargo.lock").write_text("working\n")
    if state == "ignored":
        (repo / ".gitignore").write_text("Cargo.lock\n")
    return repo


def state(repo):
    lock = repo / "Cargo.lock"
    return (git(repo, "status", "--porcelain=v1", "-z"), git(repo, "diff", "--binary"),
            git(repo, "diff", "--cached", "--binary"), (repo / ".git/index").read_bytes(),
            lock.read_bytes() if lock.exists() else None)


def graph(candidate, patched, wrong=False, legacy_changed=False):
    modern = {"id": "git+protocol?tag=v0.31.0#0.7.1", "name": "omnuv-protocol",
              "manifest_path": "/old/Cargo.toml"}
    if patched and not wrong:
        modern = dict(modern, id="path+candidate#0.7.1", manifest_path=str(candidate / "Cargo.toml"))
    old = {"id": "git+protocol?tag=v0.27.0#0.4.0", "name": "omnuv-protocol", "manifest_path": "/legacy/Cargo.toml"}
    if patched and legacy_changed:
        old = modern
    owner = {"id": "workspace", "name": "consumer"}
    return {"packages": [owner, modern, old], "workspace_members": ["workspace"],
            "resolve": {"nodes": [{"id": "workspace", "deps": [
                {"name": "omnuv_protocol", "pkg": modern["id"]}, {"name": "v027", "pkg": old["id"]}]}]}}


class Consumers(unittest.TestCase):
    def exercise(self, state_name, fail=None, wrong=False, legacy_changed=False):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            candidate = repository(root, "omnuv-protocol", "ignored")
            core = repository(root, "omnuv", state_name)
            provider = repository(root, "omnuv-provider", state_name)
            initial = {repo: state(repo) for repo in (candidate, core, provider)}
            actual_run = check.run
            calls = []

            def run(argv, cwd, **kwargs):
                if argv[0] != "cargo":
                    return actual_run(argv, cwd, **kwargs)
                kind = "core" if cwd.name == "omnuv" else "provider"
                self.assertNotIn(cwd, initial)
                self.assertEqual(kwargs["env"]["CARGO_TARGET_DIR"], str(cwd / "target"))
                # Exercise the exact mutation which used to discard lock edits.
                (cwd / "Cargo.lock").write_text("generated lock\n")
                calls.append((kind, argv))
                if fail == (kind, argv[1]):
                    raise subprocess.CalledProcessError(7, argv)
                if argv[1] == "metadata":
                    return json.dumps(graph(cwd.parent / "omnuv-protocol", "--config" in argv,
                                            wrong=wrong, legacy_changed=legacy_changed))
                if argv[1] == "test":
                    self.assertIn("--workspace", argv)
                    self.assertEqual("--no-run" in argv, kind == "core")
                return ""

            with patch.object(check, "run", side_effect=run), contextlib.redirect_stdout(io.StringIO()):
                code = check.check_all(candidate, [("core", core), ("provider", provider)], True)
            for repo, before in initial.items():
                self.assertEqual(before, state(repo), repo)
            return code, calls

    def test_lockfile_states_survive_success_and_failed_update_or_build(self):
        for name in ("clean", "staged", "unstaged", "both", "untracked", "ignored", "absent"):
            for fail in (None, ("core", "update"), ("core", "test"), ("provider", "test")):
                with self.subTest(state=name, fail=fail):
                    code, calls = self.exercise(name, fail)
                    self.assertEqual(code, int(fail is not None))
                    # First consumer failure never skips the second consumer.
                    self.assertTrue(any(kind == "provider" and argv[1] == "test" for kind, argv in calls))

    def test_silent_unused_patch_fails_before_build(self):
        code, calls = self.exercise("both", wrong=True)
        self.assertEqual(code, 1)
        self.assertFalse(any(argv[1] == "test" for _, argv in calls))

    def test_old_release_edges_cannot_be_retargeted(self):
        code, calls = self.exercise("both", legacy_changed=True)
        self.assertEqual(code, 1)
        self.assertFalse(any(argv[1] == "test" for _, argv in calls))

    def test_snapshot_keeps_working_bytes_and_ignored_lock_without_writing_source(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            source = repository(root, "original", "ignored")
            (source / "Cargo.toml").write_text("uncommitted candidate\n")
            before = state(source)
            with contextlib.redirect_stdout(io.StringIO()):
                check.snapshot(source, root / "copy")
            self.assertEqual((root / "copy/Cargo.toml").read_bytes(), (source / "Cargo.toml").read_bytes())
            self.assertEqual((root / "copy/Cargo.lock").read_bytes(), (source / "Cargo.lock").read_bytes())
            self.assertEqual(before, state(source))


if __name__ == "__main__":
    unittest.main()
