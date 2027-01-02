#!/usr/bin/env python3

# SPDX-FileCopyrightText: Distronode Corporation
#
# SPDX-License-Identifier: Apache-2.0

"""Fail unless crates/district-crash is the core's own crate plus changes.patch.

    python3 scripts/check-district-crash.py              # compare
    python3 scripts/check-district-crash.py --write      # write changes.patch again
    python3 scripts/check-district-crash.py --self-test  # prove the rule works

The core's copy is the one beside district-core in the checkout Cargo made for
the tag and commit Cargo.lock locks (`cargo metadata` names it), so nothing has
to be believed about where the files came from. The patch is applied to that
copy, and every file must then be byte for byte the one here. The core's tests
are not copied (see LEFT_OUT), and nothing else may be missing or added.

Python 3.11 or newer, standard library only, and git and cargo.
"""

from __future__ import annotations

import json
import re
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
COPY = ROOT / "crates" / "district-crash"
PATCH = "changes.patch"
# In the core and not here: its tests need crates this repository has no other use for.
LEFT_OUT = "tests/"
# What the patch file starts with; `git apply` passes over it.
HEADER = b"# SPDX-FileCopyrightText: Distronode Corporation\n#\n# SPDX-License-Identifier: Apache-2.0\n\n"
SOURCE = re.compile(
    r"git\+https://github\.com/distronode-corporation/district-core-rust\?tag=v[0-9]+\.[0-9]+\.[0-9]+#[0-9a-f]{40}"
)


def files(root: Path) -> dict[str, bytes]:
    """Every file under `root` but the patch and the tests left out, by its path."""
    found = {}
    for path in sorted(root.rglob("*")):
        name = path.relative_to(root).as_posix()
        if path.is_file() and name != PATCH and not name.startswith(LEFT_OUT):
            found[name] = path.read_bytes()
    return found


def upstream() -> tuple[Path, str]:
    """The core's district-crash as Cargo checked it out, and the source that names it."""
    metadata = json.loads(
        subprocess.run(
            ["cargo", "metadata", "--locked", "--format-version", "1"],
            cwd=ROOT, check=True, stdout=subprocess.PIPE,
        ).stdout
    )
    [core] = [package for package in metadata["packages"] if package["name"] == "district-core"]
    source = core["source"] or ""
    if not SOURCE.fullmatch(source):
        raise SystemExit(f"district-core does not come from a release of the core: {source}")
    return Path(core["manifest_path"]).parent.parent / "district-crash", source


def git(tree: Path, *command: str, text: bytes | None = None) -> subprocess.CompletedProcess[bytes]:
    return subprocess.run(["git", "-C", str(tree), *command], input=text, capture_output=True, check=False)


def write_files(tree: Path, content: dict[str, bytes]) -> None:
    for name, data in content.items():
        path = tree / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(data)


def differences(core: dict[str, bytes], patch: bytes, here: dict[str, bytes]) -> list[str]:
    """What keeps `here` from being `core` with `patch` applied."""
    if not core:
        return ["the core's own copy has no files"]
    with tempfile.TemporaryDirectory() as tmp:
        tree = Path(tmp)
        write_files(tree, core)
        # A repository of its own, so the patch is applied here and not in the
        # one this script is run from.
        git(tree, "init", "--quiet")
        applied = git(tree, "apply", "--whitespace=nowarn", "-", text=patch)
        if applied.returncode != 0:
            return [f"{PATCH} does not apply to the core's copy: {applied.stderr.decode().strip()}"]
        shutil.rmtree(tree / ".git")
        expected = files(tree)
    found = [f"{name}: missing here" for name in sorted(expected.keys() - here.keys())]
    found += [f"{name}: not in the core's copy, and not in {PATCH}" for name in sorted(here.keys() - expected.keys())]
    found += [
        f"{name}: not the core's copy with {PATCH} applied"
        for name in sorted(expected.keys() & here.keys())
        if expected[name] != here[name]
    ]
    return found


def make_patch(core: dict[str, bytes], here: dict[str, bytes]) -> bytes:
    with tempfile.TemporaryDirectory() as tmp:
        tree = Path(tmp)
        write_files(tree, core)
        git(tree, "init", "--quiet")
        git(tree, "add", "--all")
        for name in core:
            (tree / name).unlink()
        write_files(tree, here)
        git(tree, "add", "--all", "--intent-to-add")
        made = git(tree, "-c", "core.abbrev=40", "-c", "diff.noprefix=false", "diff", "--no-color", "--no-ext-diff")
        if made.returncode != 0:
            raise SystemExit(made.stderr.decode())
        return made.stdout


def self_test() -> int:
    core = {"Cargo.toml": b"[package]\n", "src/lib.rs": b"one\ntwo\nthree\n"}
    here = {"Cargo.toml": b"[package]\n", "src/lib.rs": b"one\n2\nthree\n"}
    patch = HEADER + make_patch(core, here)
    cases = [
        ("the copy with its patch", core, patch, here, False),
        ("no change at all", core, b"", core, True),
        ("a change that is not in the patch", core, patch, {**here, "src/lib.rs": b"one\n2\n3\n"}, True),
        ("a change that is not in the patch, in another file", core, patch, {**here, "Cargo.toml": b"[lib]\n"}, True),
        ("a file that is not in the patch", core, patch, {**here, "src/new.rs": b"new\n"}, True),
        ("a file that is gone", core, patch, {"src/lib.rs": here["src/lib.rs"]}, True),
        ("another core", {**core, "src/lib.rs": b"1\n2\n3\n"}, patch, here, True),
        ("no core", {}, patch, here, True),
    ]
    failed = 0
    for name, upstream_files, change, local, expected in cases:
        # `git apply` refuses an empty patch, which is the second case's point.
        caught = bool(differences(upstream_files, change, local))
        if caught != expected:
            failed += 1
            print(f"self-test: {name}: {'caught' if caught else 'let through'}", file=sys.stderr)
    good = f"git+https://github.com/distronode-corporation/district-core-rust?tag=v13.0.0#{'0' * 40}"
    for source, expected in ((good, True), (good.replace("tag=v13.0.0", "branch=main"), False), ("", False)):
        if bool(SOURCE.fullmatch(source)) != expected:
            failed += 1
            print(f"self-test: source {source!r}", file=sys.stderr)
    print(f"self-test: {len(cases) + 3 - failed} of {len(cases) + 3} cases answered as expected")
    return 1 if failed else 0


def main() -> int:
    if sys.argv[1:] == ["--self-test"]:
        return self_test()
    directory, source = upstream()
    core, here = files(directory), files(COPY)
    if sys.argv[1:] == ["--write"]:
        (COPY / PATCH).write_bytes(HEADER + make_patch(core, here))
    elif sys.argv[1:]:
        print(__doc__, file=sys.stderr)
        return 2
    found = differences(core, (COPY / PATCH).read_bytes(), here)
    for line in found:
        print(f"crates/district-crash/{line}", file=sys.stderr)
    if found:
        return 1
    print(f"crates/district-crash is {source} plus {PATCH}: {', '.join(here)}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
