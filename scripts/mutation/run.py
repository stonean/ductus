#!/usr/bin/env python3
"""Mutation harness: prove that each named behaviour has a test that fails
when the behaviour is removed (QUAL-TEST-001, framework/rules/quality-cross.md).

usage: python3 scripts/mutation/run.py [--check] LIST [ID ...]

LIST is a mutation list such as scripts/mutation/destination-checks.py: a
file of Python literals assigning MUTATIONS and EXPECTED_SURVIVORS, read with
ast.literal_eval and never executed. Each mutation is a tuple
(name, file, old, new, filter):

  name    "M<n> <what it removes>"; the M-number is the mutation's stable id
  file    a path under runtime/
  old     the exact text the mutation replaces, or a list of texts replaced
          together; each must occur in the file exactly once
  new     the replacement, or a list matching old
  filter  the test-name filters passed to `cargo test --lib --locked --`, or,
          when it starts `--test NAME`, to `cargo test --locked --test NAME --`,
          or, when it starts `--bin NAME`, to `cargo test --locked --bin NAME --`
          (the unit tests in a binary crate's `src/main.rs`)

EXPECTED_SURVIVORS maps an id to the reason no portable test can kill it.

Before the first mutant, each distinct filter among the selected mutations
runs once on the unmutated tree, and the list errors, running no mutant, when
one is not green there: a test that already fails names the filter and the
test, since it would read every mutant under that filter KILLED, and a filter
that ran no test or did not compile is named with that reason.

Each selected mutation is written over its file, the filtered unit tests run
in the dev profile, and the file is restored, even when the run is
interrupted by an exception, Ctrl-C or SIGTERM. A run killed outright
(SIGKILL) skips the restore and leaves its mutant applied: compare
runtime/src and runtime/tests with the same directories of the newest
ductus-mutation-* copy under $TMPDIR and restore the differing file from it
before trusting the tree. A mutation is KILLED when
a test fails, SURVIVED when its filter ran at least one test and every one
passed, and an ERROR when cargo fails another way (a compile error, say) or
the filter ran no test, which proves nothing about the mutant; an ERROR is
never counted as killed or survived.
runtime/src and runtime/tests (a few mutants write there) are copied before
the first mutation and compared with the copies after the last.

--check validates every selected anchor and exits without running cargo.

The exit status is 0 only when at least one mutation is selected, every ID
names one, every anchor is valid, every filter is green on the unmutated tree,
both trees are restored byte for byte, no mutation errored, and the survivors are exactly the expected ones among those
selected. Do not edit anything under runtime/ while it runs:
each restore writes back the file as it was read before the mutation, so an
edit made in between is undone (.ductus/docs/agents/developing-ductus.md, "Proving a test
fails").
"""

import ast
import filecmp
import os
import re
import shutil
import signal
import subprocess
import sys
import tempfile
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
RUNTIME = ROOT / "runtime"
TREES = ("src", "tests")
TEST_RESULT = re.compile(r"^test result: \w+\. (\d+) passed; (\d+) failed;", re.MULTILINE)


def load(list_path):
    tree = ast.parse(Path(list_path).read_text(encoding="utf-8"))
    values = {}
    for node in tree.body:
        if isinstance(node, ast.Assign) and len(node.targets) == 1 and isinstance(node.targets[0], ast.Name):
            values[node.targets[0].id] = ast.literal_eval(node.value)
    if "MUTATIONS" not in values:
        sys.exit(f"{list_path}: no MUTATIONS list")
    return values["MUTATIONS"], values.get("EXPECTED_SURVIVORS", {})


def as_list(value):
    return value if isinstance(value, list) else [value]


def anchor_counts(mutation):
    _, rel, old, _, _ = mutation
    text = (RUNTIME / rel).read_text(encoding="utf-8")
    return [text.count(o) for o in as_list(old)]


def run_filter(filt):
    """Run the tests `filt` names on the tree as it stands: their combined
    output and `cargo test`'s exit status."""
    words = filt.split()
    if words[:1] == ["--test"]:
        command = ["cargo", "test", "--locked", "--test", words[1], "--", *words[2:]]
    elif words[:1] == ["--bin"]:
        command = ["cargo", "test", "--locked", "--bin", words[1], "--", *words[2:]]
    else:
        command = ["cargo", "test", "--lib", "--locked", "--", *words]
    result = subprocess.run(command, cwd=RUNTIME, capture_output=True, text=True)
    return result.stdout + result.stderr, result.returncode


def run_one(mutation):
    name, rel, old, new, filt = mutation
    target = RUNTIME / rel
    original = target.read_text(encoding="utf-8")
    mutated = original
    for o, n in zip(as_list(old), as_list(new)):
        mutated = mutated.replace(o, n)
    started = time.monotonic()
    try:
        target.write_text(mutated, encoding="utf-8")
        out, returncode = run_filter(filt)
    finally:
        target.write_text(original, encoding="utf-8")
    elapsed = time.monotonic() - started
    verdict, detail = verdict_of(out, returncode)
    return verdict, detail, elapsed


def baseline_error(filt, out, returncode):
    """Why `filt` cannot judge a mutant, from its run on the unmutated tree, or
    None when it is green there: at least one test ran and every one passed. A
    test that already fails would read every mutant under the filter KILLED, so
    it is named (QUAL-CLAIM-001)."""
    verdict, detail = verdict_of(out, returncode)
    if verdict == "SURVIVED":
        return None
    if verdict == "KILLED":
        return f"filter {filt!r} fails on the unmutated tree: {detail}"
    return f"filter {filt!r} is not green on the unmutated tree: {detail}"


def verdict_of(out, returncode):
    """A mutant's verdict and its detail, from its `cargo test` run's output and
    exit status. A filter that ran no test, every one it matched ignored
    included, proves nothing about the mutant, so it is an ERROR and never
    SURVIVED (QUAL-CLAIM-001)."""
    failed = [
        line.split()[1].split("::")[-1]
        for line in out.splitlines()
        if line.startswith("test ") and line.endswith("FAILED")
    ]
    if failed:
        return "KILLED", f"{len(failed)} {';'.join(failed)}"
    if returncode == 0:
        ran = sum(int(passed) + int(failing) for passed, failing in TEST_RESULT.findall(out))
        if ran == 0:
            return "ERROR", "the filter ran no test"
        return "SURVIVED", ""
    reason = "compile error" if "could not compile" in out or "error[" in out else f"cargo exit {returncode}"
    return "ERROR", reason


def same_tree(a, b):
    cmp = filecmp.dircmp(a, b)
    if cmp.left_only or cmp.right_only or cmp.funny_files:
        return False
    _, mismatch, errors = filecmp.cmpfiles(a, b, cmp.common_files, shallow=False)
    if mismatch or errors:
        return False
    return all(same_tree(os.path.join(a, d), os.path.join(b, d)) for d in cmp.common_dirs)


def main(argv):
    check = "--check" in argv
    args = [a for a in argv if a != "--check"]
    if not args:
        sys.exit(__doc__)
    mutations, expected = load(args[0])
    only = args[1:]
    selected = [m for m in mutations if not only or m[0].split()[0] in only]
    ids = [m[0].split()[0] for m in mutations]
    duplicates = sorted({i for i in ids if ids.count(i) > 1})
    if duplicates:
        sys.exit(f"duplicate mutation ids: {' '.join(duplicates)}")
    unknown = [i for i in only if i not in ids]
    if unknown:
        sys.exit(f"no mutation has the id: {' '.join(repr(i) for i in unknown)} (pass each id as its own argument)")
    if not selected:
        sys.exit(f"{args[0]}: no mutation to run")

    bad = [(m[0], anchor_counts(m)) for m in selected if any(c != 1 for c in anchor_counts(m))]
    for name, counts in bad:
        print(f"{name}: ANCHOR {counts} (each anchor must occur exactly once)")
    if check:
        print(f"{len(selected)} mutation(s), {len(bad)} with an invalid anchor")
        return 1 if bad else 0

    runnable = [m for m in selected if not any(m[0] == b[0] for b in bad)]
    filters = list(dict.fromkeys(m[4] for m in runnable))
    red = [e for e in (baseline_error(f, *run_filter(f)) for f in filters) if e]
    for error in red:
        print(error, flush=True)
    if red:
        print(f"{len(red)} of {len(filters)} filter(s) not green on the unmutated tree; no mutant was run")
        return 1
    print(f"{len(filters)} filter(s) green on the unmutated tree", flush=True)

    snapshot = Path(tempfile.mkdtemp(prefix="ductus-mutation-"))
    for tree in TREES:
        shutil.copytree(RUNTIME / tree, snapshot / tree)
    # SIGTERM raises like Ctrl-C does, so the `finally` blocks restore the file.
    signal.signal(signal.SIGTERM, lambda *_: sys.exit(143))
    results = []
    try:
        for mutation in runnable:
            verdict, detail, elapsed = run_one(mutation)
            results.append((mutation[0], verdict))
            print(f"{mutation[0]}: {verdict} {detail} ({elapsed:.0f}s)".replace("  ", " "), flush=True)
    finally:
        restored = all(same_tree(snapshot / tree, RUNTIME / tree) for tree in TREES)
        print(f"runtime/src and runtime/tests restored: {'yes' if restored else 'NO, compare them with ' + str(snapshot)}")

    survivors = {name.split()[0] for name, verdict in results if verdict == "SURVIVED"}
    errors = [name for name, verdict in results if verdict == "ERROR"]
    expected_here = {i for i in expected if i in {m[0].split()[0] for m in selected}}
    killed = sum(1 for _, verdict in results if verdict == "KILLED")
    print(f"{len(results)} run: {killed} killed, {len(survivors)} survived, {len(errors)} errored, {len(bad)} skipped for an invalid anchor")
    for i in sorted(survivors - expected_here):
        print(f"{i}: survived and is not an expected survivor")
    errored = {name.split()[0] for name in errors}
    for i in sorted(expected_here - survivors - errored):
        print(f"{i}: expected to survive ({expected[i]}) but did not; update the list")
    ok = restored and not bad and not errors and survivors == expected_here
    if restored:
        shutil.rmtree(snapshot)
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
