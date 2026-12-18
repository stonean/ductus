#!/usr/bin/env bash
# Test surface for scripts/audit/transitional-bootstrap-parity.sh (Family 21).
#
# The family holds the retired bootstrap path framework/bootstrap/govern.md to
# the stub spec 049's AC14 describes. A pre-rename install self-updates from
# that path, so a stub that grows back into a copy, loses the heading the old
# bootstrap's post-write check reads, or stops naming README.md's installer
# strands that adopter. The evidence the family works is that it FAILS on each
# of those, and that a comparison it cannot make never reads as one that passed.
#
# Coverage:
#   A. the committed stub and README.md pass (control)
#   B. a stub of 1,023 bytes passes and one of 1,024 fails, naming the size
#   C. the limit is bytes, not characters: a multibyte stub of fewer than
#      1,024 characters and more than 1,024 bytes fails
#   D. a stub without the `# govern` heading line fails, a renamed heading
#      and one with no space after the hash alike
#   E. a stub without README.md's installer line as a whole line fails, the
#      line removed, altered, or carried after other text alike
#   F. an absent stub, an absent README.md, and a README.md with no installer
#      line each fail rather than passing vacuously
#
# Each case runs the family in a throwaway tree holding a copy of the family,
# its lib, a stub and a README.md, so nothing here touches the checkout.
#
# Usage: scripts/tests/test-transitional-bootstrap-parity.sh

set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
REPO_ROOT="$(cd "$SCRIPT_DIR/../.." && pwd)"

failures=0
pass() { printf '  PASS  %s\n' "$1"; }
fail() { printf '  FAIL  %s\n' "$1" >&2; failures=$((failures + 1)); }

WORK="$(mktemp -d)"
trap 'rm -rf "$WORK"' EXIT

# make_tree NAME — a fixture tree holding the family, its lib, the committed
# stub and README.md. Prints the directory.
make_tree() {
  local dir="$WORK/$1"
  mkdir -p "$dir/scripts/audit" "$dir/framework/bootstrap"
  cp "$REPO_ROOT/scripts/audit/transitional-bootstrap-parity.sh" "$REPO_ROOT/scripts/audit/lib.sh" "$dir/scripts/audit/"
  cp "$REPO_ROOT/framework/bootstrap/govern.md" "$dir/framework/bootstrap/govern.md"
  cp "$REPO_ROOT/README.md" "$dir/README.md"
  printf '%s\n' "$dir"
}

# run_family DIR — runs the family there; sets $out (stdout and stderr) and $code.
run_family() {
  code=0
  out=$(bash "$1/scripts/audit/transitional-bootstrap-parity.sh" 2>&1) || code=$?
}

# expect LABEL CODE SUBSTRING — checks the last run.
expect() {
  if [ "$code" -eq "$2" ] && grep -qF -- "$3" < <(printf '%s\n' "$out"); then
    pass "$1"
  else
    fail "$1 — exit $code, wanted $2 and '$3' in: $out"
  fi
}

# pad_to FILE BYTES — appends spaces to the stub's last line until it is BYTES long.
pad_to() {
  local have
  have=$(wc -c < "$1" | tr -d ' ')
  python3 -I -c 'import sys; open(sys.argv[1], "ab").write(b" " * int(sys.argv[2]))' "$1" "$(($2 - have))"
}

echo "Running transitional-bootstrap-parity tests..."

dir=$(make_tree a-control)
run_family "$dir"
expect "A: the committed stub passes" 0 "examined the"

dir=$(make_tree b-1023)
pad_to "$dir/framework/bootstrap/govern.md" 1023
run_family "$dir"
expect "B: a 1,023-byte stub passes" 0 "examined the 1023-byte stub"

dir=$(make_tree b-1024)
pad_to "$dir/framework/bootstrap/govern.md" 1024
run_family "$dir"
expect "B: a 1,024-byte stub fails" 1 "the stub is 1024 bytes, at or over 1024"

dir=$(make_tree c-multibyte)
stub="$dir/framework/bootstrap/govern.md"
python3 -I -c 'import sys; open(sys.argv[1], "a", encoding="utf-8").write("é" * 400 + "\n")' "$stub"
chars=$(python3 -I -c 'import sys; print(len(open(sys.argv[1], encoding="utf-8").read()))' "$stub")
bytes=$(wc -c < "$stub" | tr -d ' ')
run_family "$dir"
if [ "$chars" -lt 1024 ] && [ "$bytes" -ge 1024 ]; then
  expect "C: the limit counts bytes, not characters" 1 "the stub is $bytes bytes, at or over 1024"
else
  fail "C: the fixture did not land between the limits ($chars characters, $bytes bytes)"
fi

dir=$(make_tree d-renamed)
sed 's/^# govern$/# govern2/' "$dir/framework/bootstrap/govern.md" > "$dir/stub" && mv "$dir/stub" "$dir/framework/bootstrap/govern.md"
run_family "$dir"
expect "D: a renamed heading fails" 1 "has no \`# govern\` heading line"

dir=$(make_tree d-nospace)
sed 's/^# govern$/#govern/' "$dir/framework/bootstrap/govern.md" > "$dir/stub" && mv "$dir/stub" "$dir/framework/bootstrap/govern.md"
run_family "$dir"
expect "D: a heading with no space after the hash fails" 1 "has no \`# govern\` heading line"

dir=$(make_tree e-removed)
grep -v '^curl ' "$dir/framework/bootstrap/govern.md" > "$dir/stub" && mv "$dir/stub" "$dir/framework/bootstrap/govern.md"
run_family "$dir"
expect "E: a stub without the installer line fails" 1 "does not carry README.md's installer line"

dir=$(make_tree e-altered)
sed 's/ -sSfL / -sSL /' "$dir/framework/bootstrap/govern.md" > "$dir/stub" && mv "$dir/stub" "$dir/framework/bootstrap/govern.md"
if cmp -s "$dir/framework/bootstrap/govern.md" "$REPO_ROOT/framework/bootstrap/govern.md"; then
  fail "E: the alteration matched nothing, so an altered line was not tested"
else
  run_family "$dir"
  expect "E: a stub with an altered installer line fails" 1 "does not carry README.md's installer line"
fi

dir=$(make_tree e-embedded)
sed 's/^curl /Run: curl /' "$dir/framework/bootstrap/govern.md" > "$dir/stub" && mv "$dir/stub" "$dir/framework/bootstrap/govern.md"
run_family "$dir"
expect "E: an installer line with text before it fails" 1 "does not carry README.md's installer line"

dir=$(make_tree f-nostub)
rm "$dir/framework/bootstrap/govern.md"
run_family "$dir"
expect "F: an absent stub fails" 1 "the retired bootstrap path is absent"

dir=$(make_tree f-noreadme)
rm "$dir/README.md"
run_family "$dir"
expect "F: an absent README.md fails" 1 "README.md is absent"

dir=$(make_tree f-noinstaller)
grep -v '^curl .*/install\.sh | sh$' "$dir/README.md" > "$dir/readme" && mv "$dir/readme" "$dir/README.md"
run_family "$dir"
expect "F: a README.md with no installer line fails" 1 "README.md gives no"

echo
if [ "$failures" -ne 0 ]; then
  echo "$failures transitional-bootstrap-parity test(s) failed."
  exit 1
fi
echo "All transitional-bootstrap-parity tests passed."
