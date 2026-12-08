#!/usr/bin/env bash
# Test surface for scripts/lint-rule-ids.sh.
#
# The lint holds every rule-ID heading in framework/rules/*.md to the grammar
# and to per-file uniqueness, and reads a line inside a fenced code block as
# the block's content, as the runtime's rule readers do (008's data model,
# Rule file structure; 008 task 52). The evidence it works is that it FAILS on
# each condition it claims to catch and passes a fenced example, and that a
# subject it cannot examine never reads as one that passed (QUAL-CLAIM-001).
#
# Coverage:
#   A. the committed tree passes and says how much it examined (control)
#   B. a malformed heading outside a fence fails, naming file and heading
#   C. the same heading, and a rule ID, inside a backtick or a tilde fence
#      pass, and the count leaves them out
#   D. a shorter run or one carrying an info string does not close a fence,
#      and a fence left open runs to the end of the file
#   E. a duplicate ID outside a fence fails
#   F. no rule file at all fails rather than passing vacuously
#   G. a fence reads as the runtime's FenceRun reads it: a backtick run whose
#      info string holds a backtick opens none; a closer trailed by spaces and
#      a tab, or by a form feed, closes; an opener led by a no-break space
#      opens; CRLF lines and a lone carriage return split as `str::lines`
#      splits them
#   H. a scan that cannot run, with no python3 on PATH or one that fails,
#      fails rather than counting the file as holding no heading
#
# Usage: scripts/tests/test-lint-rule-ids.sh

set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
REPO_ROOT="$(cd "$SCRIPT_DIR/../.." && pwd)"
LINT="$REPO_ROOT/scripts/lint-rule-ids.sh"

failures=0
pass() { printf '  PASS  %s\n' "$1"; }
fail() { printf '  FAIL  %s\n' "$1" >&2; failures=$((failures + 1)); }

WORK="$(mktemp -d)"
trap 'rm -rf "$WORK"' EXIT

# A throwaway tree holding a copy of the lint, which resolves its subject
# relative to its own location, and one rule file with the given content.
new_tree() {
  case_dir="$WORK/$1"
  mkdir -p "$case_dir/scripts" "$case_dir/framework/rules"
  cp "$LINT" "$case_dir/scripts/"
  if [ "$#" -gt 1 ]; then
    printf '%s' "$2" > "$case_dir/framework/rules/x-cross.md"
  fi
}

# Run the case's lint, capturing its exit status and its combined output.
run_lint() {
  out="$(bash "$case_dir/scripts/lint-rule-ids.sh" 2>&1)" && code=0 || code=$?
}

RULE='### SEC-TEST-001

> A MUST.

**Verification:** v
'

echo "A. the committed tree passes"
out="$(bash "$LINT" 2>&1)" && code=0 || code=$?
if [ "$code" -eq 0 ] && grep -q 'examined [1-9][0-9]* rule file(s), [1-9][0-9]* rule ID heading(s)' <<<"$out"; then
  pass "exit 0 with its counts"
else
  fail "committed tree: exit $code: $out"
fi

echo "B. a malformed heading outside a fence fails"
new_tree b "$RULE
### not-a-rule
"
run_lint
if [ "$code" -eq 1 ] && grep -q "x-cross.md: malformed rule ID heading: '### not-a-rule'" <<<"$out"; then
  pass "exit 1 naming the heading"
else
  fail "unfenced malformed heading: exit $code: $out"
fi

echo "C. a heading inside a fence is the fence's content"
new_tree c "$RULE
\`\`\`markdown
### not-a-rule
### SEC-TEST-001
\`\`\`

~~~
### not-a-rule
~~~
"
run_lint
if [ "$code" -eq 0 ] && grep -q 'examined 1 rule file(s), 1 rule ID heading(s)' <<<"$out"; then
  pass "exit 0, the fenced headings uncounted"
else
  fail "fenced headings: exit $code: $out"
fi

echo "D. only a bare run as long as the opening closes a fence"
new_tree d "$RULE
\`\`\`\`
\`\`\`
### not-a-rule
\`\`\`sh
### not-a-rule
\`\`\`\`

### not-a-rule-either
"
run_lint
if [ "$code" -eq 1 ] && grep -q "'### not-a-rule-either'" <<<"$out" \
  && ! grep -q "'### not-a-rule'" <<<"$out"; then
  pass "the shorter and the info-string runs stay inside, the heading after the close is read"
else
  fail "fence closing: exit $code: $out"
fi
new_tree d2 "$RULE
\`\`\`
### not-a-rule
"
run_lint
if [ "$code" -eq 0 ] && grep -q 'examined 1 rule file(s), 1 rule ID heading(s)' <<<"$out"; then
  pass "a fence left open runs to the end of the file"
else
  fail "open fence: exit $code: $out"
fi

echo "G. a fence reads as the runtime reads it"
# A backtick run with a backtick in its info string is no fence, so the
# heading after it is read and fails.
new_tree g1 "$RULE
\`\`\`a\`b
### not-a-rule
"
run_lint
if [ "$code" -eq 1 ] && grep -q "'### not-a-rule'" <<<"$out"; then
  pass "a backtick in a backtick fence's info string opens no fence"
else
  fail "backtick info string: exit $code: $out"
fi
# A closer trailed by spaces and a tab, and one trailed by a form feed, close
# their fences, so the heading after each is read.
new_tree g2 "$RULE
\`\`\`
### not-a-rule
\`\`\`  $(printf '\t')
### after-a-spaced-closer

~~~
### not-a-rule
~~~$(printf '\f')
### after-a-form-feed-closer
"
run_lint
if [ "$code" -eq 1 ] && grep -q "'### after-a-spaced-closer'" <<<"$out" \
  && grep -q "'### after-a-form-feed-closer'" <<<"$out" && ! grep -q "'### not-a-rule'" <<<"$out"; then
  pass "trailing whitespace, a form feed included, after a closing run still closes"
else
  fail "closer whitespace: exit $code: $out"
fi
# An opener led by a no-break space opens a fence, as the runtime's trim reads
# it, so the heading inside is the fence's content.
new_tree g3 "$RULE
$(printf '\302\240')\`\`\`
### not-a-rule
\`\`\`
"
run_lint
if [ "$code" -eq 0 ] && grep -q 'examined 1 rule file(s), 1 rule ID heading(s)' <<<"$out"; then
  pass "a no-break space before an opening run still opens a fence"
else
  fail "no-break space opener: exit $code: $out"
fi
# CRLF lines split at the LF and drop the CR, so a CRLF fence is a fence; a
# lone carriage return splits no line, so the heading after one is no heading.
new_tree g4 "$(printf '### SEC-TEST-001\r\n\r\n> A MUST.\r\n\r\n\x60\x60\x60\r\n### not-a-rule\r\n\x60\x60\x60\r\n\r\nText.\r### not-a-rule-either\n')"
run_lint
if [ "$code" -eq 0 ] && grep -q 'examined 1 rule file(s), 1 rule ID heading(s)' <<<"$out"; then
  pass "a CRLF fence holds its heading, and a lone carriage return splits no line"
else
  fail "line endings: exit $code: $out"
fi

echo "E. a duplicate ID outside a fence fails"
new_tree e "$RULE
$RULE"
run_lint
if [ "$code" -eq 1 ] && grep -q 'x-cross.md: duplicate rule ID: SEC-TEST-001' <<<"$out"; then
  pass "exit 1 naming the duplicate"
else
  fail "duplicate: exit $code: $out"
fi

echo "F. no rule file fails rather than passing vacuously"
new_tree f
run_lint
if [ "$code" -eq 1 ] && grep -q 'examined nothing' <<<"$out"; then
  pass "exit 1 saying it examined nothing"
else
  fail "no rule file: exit $code: $out"
fi

echo "H. a scan that cannot run fails rather than passing"
# A PATH holding only what the lint needs besides python3: dirname, which it
# resolves its root with.
nopy="$WORK/nopy"
mkdir -p "$nopy"
ln -s "$(command -v dirname)" "$nopy/dirname"
new_tree h "$RULE"
out="$(PATH="$nopy" "$BASH" "$case_dir/scripts/lint-rule-ids.sh" 2>&1)" && code=0 || code=$?
if [ "$code" -eq 1 ] && grep -q 'could not read the headings of framework/rules/x-cross.md' <<<"$out" \
  && grep -q 'examined nothing there' <<<"$out"; then
  pass "no python3 on PATH: exit 1, naming the file and that nothing was examined"
else
  fail "no python3: exit $code: $out"
fi
failpy="$WORK/failpy"
mkdir -p "$failpy"
ln -s "$(command -v dirname)" "$failpy/dirname"
printf '#!/bin/sh\nexit 3\n' > "$failpy/python3"
chmod +x "$failpy/python3"
out="$(PATH="$failpy" "$BASH" "$case_dir/scripts/lint-rule-ids.sh" 2>&1)" && code=0 || code=$?
if [ "$code" -eq 1 ] && grep -q 'could not read the headings of framework/rules/x-cross.md' <<<"$out"; then
  pass "a python3 that fails: exit 1, naming the file"
else
  fail "failing python3: exit $code: $out"
fi

if [ "$failures" -gt 0 ]; then
  echo "$failures case(s) failed" >&2
  exit 1
fi
echo "all cases passed"
