#!/usr/bin/env bash
# Test surface for scripts/gen-help-tables.sh — the command-group tables in
# framework/commands/help.md.
#
# Coverage:
#   A. on a complete scratch copy the generator exits 0 and leaves help.md as
#      committed (control: a refusal below is the missing file's)
#   B. a command source the two-column tables name and the tree lacks stops
#      it with exit 4, help.md left byte-identical, where a description read
#      inside a command substitution ran with errexit off and wrote a blank
#      row (067's review, 2026-12-09)
#   C. the same for a source the pipeline table names, which its own builder
#      reads
#
# Usage: scripts/tests/test-gen-help-tables.sh

set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
REPO_ROOT="$(cd "$SCRIPT_DIR/../.." && pwd)"

failures=0
pass() { printf '  PASS  %s\n' "$1"; }
fail() { printf '  FAIL  %s\n' "$1" >&2; failures=$((failures + 1)); }

echo "Running gen-help-tables tests..."

# The generator resolves its paths from its own location, so a scratch copy
# of what it reads runs it without touching this tree.
scratch="$(mktemp -d)"
trap 'rm -rf "$scratch"' EXIT
mkdir -p "$scratch/scripts" "$scratch/framework/bootstrap"
cp "$REPO_ROOT/scripts/gen-help-tables.sh" "$REPO_ROOT/scripts/maintainer-only-commands.txt" "$scratch/scripts/"
cp -R "$REPO_ROOT/framework/commands" "$scratch/framework/"
cp "$REPO_ROOT/framework/bootstrap/ductus.md" "$scratch/framework/bootstrap/"
cp -R "$REPO_ROOT/framework/bootstrap/configure" "$scratch/framework/bootstrap/"
help="$scratch/framework/commands/help.md"
gen="$scratch/scripts/gen-help-tables.sh"

# A. control
cp "$help" "$scratch/help.before"
if bash "$gen" >/dev/null 2>&1 && cmp -s "$help" "$scratch/help.before"; then
  pass "A: a complete scratch copy regenerates help.md unchanged"
else
  fail "A: the scratch copy did not regenerate help.md unchanged — the tree or the copy list drifted"
fi

# B and C. a missing command source, one per table builder: run the generator
# with `name` moved aside, then put it back.
missing_source_stops() {
  local case="$1" name="$2" rc=0
  mv "$scratch/framework/commands/$name" "$scratch/$name"
  bash "$gen" >/dev/null 2>&1 || rc=$?
  if [ "$rc" -eq 4 ] && cmp -s "$help" "$scratch/help.before"; then
    pass "$case: a missing $name exits 4 and writes nothing"
  else
    fail "$case: a missing $name exited $rc and left help.md $(cmp -s "$help" "$scratch/help.before" && echo unchanged || echo changed); want exit 4, unchanged"
  fi
  mv "$scratch/$name" "$scratch/framework/commands/$name"
  cp "$scratch/help.before" "$help"
}
missing_source_stops B log.md
missing_source_stops C plan.md

if [ "$failures" -ne 0 ]; then
  echo "$failures failure(s)" >&2
  exit 1
fi
echo "All gen-help-tables tests passed."
