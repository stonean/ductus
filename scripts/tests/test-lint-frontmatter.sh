#!/usr/bin/env bash
# Test surface for scripts/lint-frontmatter.sh.
#
# The lint is CI's frontmatter smoke test, so the evidence it works is that it
# FAILS on a malformed file, and that a subject it cannot examine never reads
# as one that passed (QUAL-CLAIM-001): a run that examined no spec or scenario
# file exits 2, and a passing run says how many it examined.
#
# Coverage:
#   A. the committed tree passes and says how many files it examined (control)
#   B. a tree with one well-formed spec and one scenario passes, counting 2
#   C. a tree whose spec opens with no frontmatter fails, naming the file
#   D. a tree with no spec directory fails rather than passing vacuously
#   E. a tree whose only spec directory the feature-directory grammar rejects
#      fails rather than passing vacuously
#
# Usage: scripts/tests/test-lint-frontmatter.sh

set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
REPO_ROOT="$(cd "$SCRIPT_DIR/../.." && pwd)"
LINT="$REPO_ROOT/scripts/lint-frontmatter.sh"

failures=0
pass() { printf '  PASS  %s\n' "$1"; }
fail() { printf '  FAIL  %s\n' "$1" >&2; failures=$((failures + 1)); }

WORK="$(mktemp -d)"
trap 'rm -rf "$WORK"' EXIT

# A throwaway tree holding a copy of the lint, which resolves its subject,
# `specs/`, relative to its own location.
new_tree() {
  case_dir="$WORK/$1"
  mkdir -p "$case_dir/scripts" "$case_dir/specs"
  cp "$LINT" "$case_dir/scripts/lint-frontmatter.sh"
}

# run_lint SCRIPT — run it; sets out, err and code.
run_lint() {
  set +e
  out="$(bash "$1" 2> "$WORK/stderr")"
  code=$?
  set -e
  err="$(cat "$WORK/stderr")"
}

# expect NAME CODE [SUBSTRING...] — check the last run.
expect() {
  local name="$1" want="$2" ok=1 needle
  shift 2
  [ "$code" -eq "$want" ] || ok=0
  for needle in "$@"; do
    case "$out$err" in *"$needle"*) ;; *) ok=0 ;; esac
  done
  if [ "$ok" -eq 1 ]; then pass "$name"; else
    fail "$name (exit $code)"
    printf '%s\n%s\n' "$out" "$err" >&2
  fi
}

# A. the committed tree
run_lint "$LINT"
expect "A. the committed tree passes and counts what it examined" 0 "spec and scenario file(s) examined"

# B. one well-formed spec and one scenario
new_tree b
mkdir -p "$case_dir/specs/001-a/scenarios"
printf -- '---\nstatus: draft\ndependencies: []\n---\n\n# A\n' > "$case_dir/specs/001-a/spec.md"
printf -- '---\nsection: Behavior\n---\n\n# S\n' > "$case_dir/specs/001-a/scenarios/s.md"
run_lint "$case_dir/scripts/lint-frontmatter.sh"
expect "B. a well-formed tree passes, counting 2" 0 "lint-frontmatter: 2 spec and scenario file(s) examined"

# C. a spec with no frontmatter
new_tree c
mkdir -p "$case_dir/specs/001-a"
printf '# A\n' > "$case_dir/specs/001-a/spec.md"
run_lint "$case_dir/scripts/lint-frontmatter.sh"
expect "C. a spec with no frontmatter fails, naming it" 1 "specs/001-a/spec.md: missing opening ---" "1 error(s) in 1"

# D. no spec directory at all
new_tree d
run_lint "$case_dir/scripts/lint-frontmatter.sh"
expect "D. an empty spec root fails rather than passing" 2 "examined no spec or scenario file"

# E. only a directory the grammar rejects
new_tree e
mkdir -p "$case_dir/specs/notes-draft"
printf -- '---\nstatus: draft\ndependencies: []\n---\n' > "$case_dir/specs/notes-draft/spec.md"
run_lint "$case_dir/scripts/lint-frontmatter.sh"
expect "E. a spec root of rejected directories fails rather than passing" 2 "examined no spec or scenario file"

if [ "$failures" -ne 0 ]; then
  echo "$failures case(s) failed" >&2
  exit 1
fi
echo "All lint-frontmatter cases passed."
