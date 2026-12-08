#!/usr/bin/env bash
# Test surface for two audit families' own cases, each run in a scratch tree
# where it resolves its paths from its own location (scripts/audit/lib.sh).
#
# Coverage:
#   A. Family 29 (permission-wildcard-position) flags an allow entry whose
#      first token is a wildcard, `Bash(* ls)`, and passes the shipped set
#   B. Family 9 (primitive-promotion-candidates) runs to its result over an
#      empty legacy allowlist, the list's end state; a bash before 4.4 reads
#      the empty array as unbound under `set -u`, so the case can fail only
#      there, and a newer bash says so
#
# Usage: scripts/tests/test-audit-family-cases.sh

set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
failures=0
pass() { printf '  PASS  %s\n' "$1"; }
fail() { printf '  FAIL  %s\n' "$1" >&2; failures=$((failures + 1)); }

WORK="$(mktemp -d)"
trap 'rm -rf "$WORK"' EXIT

# new_tree NAME SCRIPT — a scratch repository holding lib.sh and SCRIPT.
new_tree() {
  local dir="$WORK/$1"
  mkdir -p "$dir/scripts/audit"
  cp "$REPO_ROOT/scripts/audit/lib.sh" "$REPO_ROOT/scripts/audit/$2" "$dir/scripts/audit/"
  echo "$dir"
}

# A. Family 29.
a="$(new_tree a permission-wildcard-position.sh)"
mkdir -p "$a/framework/bootstrap/configure"
cp "$REPO_ROOT/framework/bootstrap/ductus.md" "$a/framework/bootstrap/"
claude="$a/framework/bootstrap/configure/claude.md"
cp "$REPO_ROOT/framework/bootstrap/configure/claude.md" "$claude"
if "$BASH" "$a/scripts/audit/permission-wildcard-position.sh" > "$WORK/a.out" 2>&1; then
  pass "A: the shipped allow set passes"
else
  fail "A: the shipped allow set fails, so the case below proves nothing: $(head -n 1 "$WORK/a.out")"
fi
# The first bullet of the canonical allow section gains a leading-wildcard twin.
awk '/^[0-9]+\. Canonical `permissions\.allow` entries/ { s = 1 }
     s && /^[[:space:]]*- `Bash\(/ && !done { print "   - `Bash(* ls)`"; done = 1 }
     { print }' "$REPO_ROOT/framework/bootstrap/configure/claude.md" > "$claude"
if ! grep -qF -- '- `Bash(* ls)`' "$claude"; then
  fail "A: the entry was not planted, so the case proves nothing"
elif "$BASH" "$a/scripts/audit/permission-wildcard-position.sh" > "$WORK/a.out" 2>&1; then
  fail "A: a leading-wildcard allow entry passes"
elif grep -qF 'Bash(* ls)' "$WORK/a.out"; then
  pass "A: a leading-wildcard allow entry is a finding naming it"
else
  fail "A: the family failed without naming the entry: $(head -n 1 "$WORK/a.out")"
fi

# B. Family 9.
b="$(new_tree b primitive-promotion-candidates.sh)"
mkdir -p "$b/framework/commands" "$b/runtime"
cp "$REPO_ROOT/framework/runtime-tools.txt" "$b/framework/"
cp "$REPO_ROOT"/framework/commands/*.md "$b/framework/commands/"
printf '# no legacy prose command is left\n' > "$b/runtime/legacy-prose-commands.txt"
set +e
"$BASH" "$b/scripts/audit/primitive-promotion-candidates.sh" > "$WORK/b.out" 2>&1
code=$?
set -e
if grep -q 'unbound variable' "$WORK/b.out"; then
  fail "B: an empty legacy allowlist kills the family: $(grep -m1 'unbound variable' "$WORK/b.out")"
elif [ "$code" -gt 1 ]; then
  fail "B: the family exited $code over an empty legacy allowlist"
elif [ "${BASH_VERSINFO[0]}" -gt 4 ] || { [ "${BASH_VERSINFO[0]}" -eq 4 ] && [ "${BASH_VERSINFO[1]}" -ge 4 ]; }; then
  pass "B: the family runs over an empty legacy allowlist (bash $BASH_VERSION expands an empty array under set -u, so only a bash before 4.4 can fail this case)"
else
  pass "B: the family runs over an empty legacy allowlist under bash $BASH_VERSION"
fi

if [ "$failures" -gt 0 ]; then
  echo "$failures test(s) failed" >&2
  exit 1
fi
echo "All audit family case tests passed"
