#!/usr/bin/env python3
"""Test surface for scripts/mutation/run.py's verdict (QUAL-TEST-001,
QUAL-CLAIM-001): a mutant's verdict from its `cargo test` run's output and
exit status, so a filter that ran no test never reads as a surviving mutant,
and a filter that is not green on the unmutated tree stops the list before
any mutant, so a test already failing never reads as a kill.

Coverage:
  A. a failing test kills the mutant, naming the test
  B. a filter whose tests ran and passed: SURVIVED
  C. a filter that matched no test: an ERROR, never SURVIVED
  D. a filter whose only tests are ignored: an ERROR
  E. a compile error: an ERROR, never KILLED
  F. a baseline whose tests ran and passed is green
  G. a baseline with a failing test names the filter and the test
  H. a baseline that ran no test is not green
  I. a run whose filter fails on the unmutated tree errors and runs no mutant
  J. a run whose filter is green runs each mutant

usage: python3 -I scripts/tests/test-mutation-run.py

Exits 0 when every case passes, 1 naming each failing case.
"""

import contextlib
import importlib.util
import io
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
SPEC = importlib.util.spec_from_file_location("mutation_run", ROOT / "scripts/mutation/run.py")
RUN = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(RUN)


def result_line(passed, failed, ignored):
    return (f"test result: {'FAILED' if failed else 'ok'}. {passed} passed; {failed} failed; "
            f"{ignored} ignored; 0 measured; 4012 filtered out; finished in 0.01s")


CASES = {
    "A": (("running 2 tests\ntest primitives::x::tests::keeps ... ok\n"
           "test primitives::x::tests::drops ... FAILED\n\n" + result_line(1, 1, 0) + "\n", 101),
          ("KILLED", "1 drops")),
    "B": (("running 2 tests\ntest primitives::x::tests::keeps ... ok\n"
           "test primitives::x::tests::drops ... ok\n\n" + result_line(2, 0, 0) + "\n", 0),
          ("SURVIVED", "")),
    "C": (("running 0 tests\n\n" + result_line(0, 0, 0) + "\n", 0),
          ("ERROR", "the filter ran no test")),
    "D": (("running 1 test\ntest primitives::x::tests::slow ... ignored\n\n" + result_line(0, 0, 1) + "\n", 0),
          ("ERROR", "the filter ran no test")),
    "E": (("error[E0425]: cannot find value `x` in this scope\n"
           "error: could not compile `ductus` (lib test) due to 1 previous error\n", 101),
          ("ERROR", "compile error")),
}


FILTER = "primitives::x::tests::"

BASELINES = {
    "F": (CASES["B"][0], None),
    "G": (CASES["A"][0], f"filter {FILTER!r} fails on the unmutated tree: 1 drops"),
    "H": (CASES["C"][0], f"filter {FILTER!r} is not green on the unmutated tree: the filter ran no test"),
}


def run_main(baseline):
    """Run run.py's main over one mutation whose filter's unmutated run gives
    `baseline`, with cargo stubbed out: its exit status, its output, and how
    many mutants it ran."""
    mutation = ("M1 a mutation", "src/lib.rs", "old", "new", FILTER)
    ran = []
    stubs = {
        "load": lambda _: ([mutation], {}),
        "anchor_counts": lambda _: [1],
        "run_filter": lambda _: baseline,
        "run_one": lambda m: ran.append(m) or ("KILLED", "1 drops", 0.0),
    }
    saved = {name: getattr(RUN, name) for name in stubs}
    out = io.StringIO()
    try:
        for name, stub in stubs.items():
            setattr(RUN, name, stub)
        with contextlib.redirect_stdout(out):
            status = RUN.main(["list.py"])
    finally:
        for name, original in saved.items():
            setattr(RUN, name, original)
    return status, out.getvalue(), len(ran)


def main():
    failures = []
    for label, ((out, returncode), expected) in CASES.items():
        got = RUN.verdict_of(out, returncode)
        if got != expected:
            failures.append(f"case {label}: expected {expected}, got {got}")
    for label, ((out, returncode), expected) in BASELINES.items():
        got = RUN.baseline_error(FILTER, out, returncode)
        if got != expected:
            failures.append(f"case {label}: expected {expected!r}, got {got!r}")
    status, out, ran = run_main(CASES["A"][0])
    if (status, ran) != (1, 0) or BASELINES["G"][1] not in out:
        failures.append(f"case I: expected exit 1, no mutant run and the filter named, got exit {status}, {ran} run: {out!r}")
    status, out, ran = run_main(CASES["B"][0])
    if (status, ran) != (0, 1):
        failures.append(f"case J: expected exit 0 and one mutant run, got exit {status}, {ran} run: {out!r}")
    total = len(CASES) + len(BASELINES) + 2
    for failure in failures:
        print(failure)
    print(f"{total} cases, {len(failures)} failed")
    return 1 if failures else 0


if __name__ == "__main__":
    sys.exit(main())
