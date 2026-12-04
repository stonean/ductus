#!/usr/bin/env python3
"""Test surface for scripts/mutation/run.py's verdict (QUAL-TEST-001,
QUAL-CLAIM-001): a mutant's verdict from its `cargo test` run's output and
exit status, so a filter that ran no test never reads as a surviving mutant.

Coverage:
  A. a failing test kills the mutant, naming the test
  B. a filter whose tests ran and passed: SURVIVED
  C. a filter that matched no test: an ERROR, never SURVIVED
  D. a filter whose only tests are ignored: an ERROR
  E. a compile error: an ERROR, never KILLED

usage: python3 -I scripts/tests/test-mutation-run.py

Exits 0 when every case passes, 1 naming each failing case.
"""

import importlib.util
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


def main():
    failures = []
    for label, ((out, returncode), expected) in CASES.items():
        got = RUN.verdict_of(out, returncode)
        if got != expected:
            failures.append(f"case {label}: expected {expected}, got {got}")
    for failure in failures:
        print(failure)
    print(f"{len(CASES)} cases, {len(failures)} failed")
    return 1 if failures else 0


if __name__ == "__main__":
    sys.exit(main())
