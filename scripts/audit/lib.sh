#!/usr/bin/env bash
# scripts/audit/lib.sh — shared boilerplate for the `/audit` check scripts.
#
# Sourced, never executed. Holds the three things every check script would
# otherwise re-declare: the repo root (plus the `cd` into it), the `drift`
# accumulator, and the `emit` function that renders the pipe-separated
# finding line specified in ./README.md §Contract. The finding shape is
# defined here once for every family that renders through `emit`, so a
# change to the contract is an edit here rather than a sweep across them.
# One family is the exception: marker-list-parity.sh builds the
# pipe-separated line in its embedded python (in its own `emit` there), so
# a format change is this file plus that one.
#
# Usage — the first three lines of a family script:
#
#     set -uo pipefail
#     . "$(dirname "${BASH_SOURCE[0]}")/lib.sh" || exit 1
#     audit_family cross-doc
#
# then `emit LOCATION MESSAGE SUGGESTED-FIX` per finding, and `exit "$drift"`
# at the end. Sourcing performs the `cd`, so a script stays directly
# invocable from any working directory — the per-family standalone contract
# in README.md is unchanged. The `|| exit 1` matters: without it a script
# that cannot find this file runs on with `emit` undefined, and a family
# that exits 0 by design (ssot-invariants) would report clean.
#
# Bash 3.2 compatible (macOS system bash): no associative arrays, no `local -n`.
#
# Embedded python passed as `python3 -c '...'` must hold no apostrophe,
# comments included: one closes the shell string (shellcheck SC1011,
# framework-checks step (j)). Rephrase rather than escape; shellcheck confirms,
# and `bash -n` does not when the apostrophes pair up.

# shellcheck disable=SC2034  # ROOT/drift are read by the sourcing script, not here

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$ROOT" || exit 1

# Set to 1 by `emit`. Every check script ends with `exit "$drift"`.
drift=0

# Leading column of each finding line. `audit_family` overwrites it; the
# placeholder default keeps `set -u` satisfied if a script emits before
# naming itself.
AUDIT_FAMILY="audit"

# audit_family NAME — set the family label for this script's findings.
audit_family() {
  AUDIT_FAMILY="$1"
}

# emit LOCATION MESSAGE SUGGESTED-FIX — one finding line, and mark drift.
emit() {
  echo "$AUDIT_FAMILY | $1 | $2 | $3"
  drift=1
}

# ductus_bin — echo the path to a usable runtime binary, or nothing.
#
# The two tiers in preference order: the adopter-owned pointer, then this
# repo's release build. A `ductus` on `PATH` is never used: the runtime is never
# whatever `PATH` resolves (§runtime-boundary). Declared here because several
# families need it and a copy per family is how the tiers drift — the same
# reasoning that put the directory-membership rule in one predicate (spec 051).
#
# Returns empty rather than failing: whether an unreachable runtime is a
# precondition finding or a silent skip is the caller's decision, not this
# helper's, and every family so far treats it as a finding.
ductus_bin() {
  if [ -x .ductus/bin/ductus ]; then
    echo ".ductus/bin/ductus"
  elif [ -x runtime/target/release/ductus ]; then
    echo "runtime/target/release/ductus"
  fi
}

# contained BASE PATH — exit 0 when PATH, canonicalized, lies inside BASE,
# canonicalized, compared by whole path components rather than as a string
# prefix, so `/srv/base2` is not inside `/srv/base` (BE-INPUT-004); 1 when it
# lies outside; 2 when that could not be told: python3 is missing, fails, or
# answers neither.
#
# A family that turns text committed to the repository into a path calls this
# before it probes, copies or opens the path: refusing `..` and absolute
# paths is a lexical screen, and a symbolic link under the base still
# resolves outside it. PATH need not exist; its existing prefix is resolved,
# which is what a probe or an open meets. The families computing in python
# inline the same comparison: `os.path.realpath` on both sides, then
# `os.path.commonpath`.
#
# The verdict is a word the python prints, never its exit status alone: a
# python3 that fails exits 1, which would read as outside, and one that exits
# 0 having compared nothing would read as inside. A caller branches on all
# three, and on 2 reports `containment_unchecked` and stops, as it reports a
# missing python3: a python3 that cannot canonicalize one path canonicalizes
# none, and an uncontained path is never touched.
contained() {
  command -v python3 > /dev/null 2>&1 || return 2
  local verdict
  verdict="$(python3 -I -c 'import os, sys
base, path = (os.path.realpath(p) for p in sys.argv[1:3])
print("inside" if os.path.commonpath([base, path]) == base else "outside")' "$1" "$2")" || return 2
  case "$verdict" in
    inside) return 0 ;;
    outside) return 1 ;;
    *) return 2 ;;
  esac
}

# containment_unchecked PATH — the finding for a path `contained` could not
# judge (its exit 2). The caller exits "$drift" after it.
containment_unchecked() {
  emit "$1" "could not tell whether this path resolves inside the repository, since python3 is missing or failed, so it was not examined and the family stopped" \
    "install python3, which contained in scripts/audit/lib.sh canonicalizes paths with, then run the family again"
}

# contained_each BASE — `contained` over a list in one python3 call, for a
# family that holds many paths (a tracked-file list, a glob's matches), where
# a process per path costs minutes. Reads PATHs from stdin, one per line, and
# writes one line per PATH: `inside`, `outside` or `unchecked`, a tab, the
# path. The comparison is `contained`'s. A python3 that is missing, fails, or
# prints any line that is not a verdict and a path, or a different number of
# lines than it was given, leaves every path `unchecked`, and a caller treats
# any word but `inside` and `outside` as `unchecked`: it reports the first
# through `containment_unchecked` and stops, as for `contained`'s exit 2.
contained_each() {
  local base="$1" input verdicts want line
  input="$(grep -v '^$' || true)"
  [ -n "$input" ] || return 0
  want="$(printf '%s\n' "$input" | wc -l | tr -d ' ')"
  if command -v python3 > /dev/null 2>&1 \
    && verdicts="$(printf '%s\n' "$input" | python3 -I -c 'import os, sys
base = os.path.realpath(sys.argv[1])
for line in sys.stdin.read().split("\n"):
    if line:
        inside = os.path.commonpath([base, os.path.realpath(line)]) == base
        print("inside" if inside else "outside", line, sep="\t")' "$base")" \
    && [ "$(printf '%s\n' "$verdicts" | grep -cE $'^(inside|outside)\t.')" -eq "$want" ]; then
    printf '%s\n' "$verdicts"
  else
    while IFS= read -r line; do
      printf 'unchecked\t%s\n' "$line"
    done <<< "$input"
  fi
}

# specs_root — echo the spec root `.ductus/config.toml` configures as
# `[paths] specs-root` (spec 040), or `specs` when none is set. A family
# splicing a feature slug under the root reads it here rather than assuming
# `specs`, and contains the path it builds, since the value is committed text
# (BE-INPUT-004): this reads it and does not contain it.
specs_root() {
  local configured
  configured="$(sed -n -E 's/^[[:space:]]*specs-root[[:space:]]*=[[:space:]]*"([^"]+)".*/\1/p' .ductus/config.toml 2> /dev/null | head -1)"
  echo "${configured:-specs}"
}

# maintainer_only_commands — echo the base name of each command deliberately
# withheld from adopters, one per line.
#
# Read from `scripts/maintainer-only-commands.txt` rather than restated here.
# The list had already been copied once — Family 16 held it and
# gen-help-tables.sh held a second with a comment saying it mirrored the first
# — and Family 33 would have made three. A set restated once per consumer is
# exactly the drift these parity families exist to catch, so keeping it in one
# file is the same reasoning that put the runtime-resolution tiers in
# `ductus_bin` above.
#
# A missing or unreadable file echoes nothing, which every caller must treat
# as a finding rather than as "nothing is excluded": an empty exclusion set
# silently converts a deliberate omission into a reported defect.
maintainer_only_commands() {
  local file="$ROOT/scripts/maintainer-only-commands.txt"
  [ -f "$file" ] || return 0
  sed -E 's/#.*//; s/[[:space:]]//g' "$file" | grep -v '^$' | sort -u
}

# agent_config_dirs — echo each registered agent's config dir (`.claude`,
# `.pi`), one per line, sorted.
#
# DERIVED from the Agent Registry table in framework/bootstrap/ductus.md — the
# canonical source per the constitution's canonical-sources map — rather than
# listed by each family that needs it. `config_dir` is the table's third
# column, so with a leading `|` it is awk's field 4. A family holding its own
# copy keeps exiting 0 when a third agent is registered, checking a set that
# no longer matches the registry (QUAL-GROUND-001).
#
# An unreadable or reshaped table echoes nothing, which every caller must
# treat as a finding: an empty set would check nothing and pass.
agent_config_dirs() {
  awk -F'|' '
    /^\| *`key` *\| *`name` *\| *`config_dir`/ { intable = 1; next }
    intable && /^\| *-/                        { next }
    intable && !/^\|/                          { exit }
    intable { gsub(/[` ]/, "", $4); if ($4 != "") print $4 }
  ' "$ROOT/framework/bootstrap/ductus.md" 2> /dev/null | sort -u
}

# spec_corpus BIN — echo `slug<TAB>status` for every feature directory the
# runtime recognizes, one per line.
#
# The corpus comes from `dashboard`, so a family never carries its own copy
# of the directory-membership rule and never hand-rolls a frontmatter
# `status:` scan. Both were real defects: a `[0-9][0-9][0-9]-*` glob skips
# the 1000th spec entirely, and a hand-rolled `\s*`-based scalar read walked
# past an empty value onto the next line and produced a confidently-wrong
# finding (framework/constitution.md §runtime-boundary).
#
# **Exit status, not emptiness, is the failure signal.** A project with no
# specs at all is a legitimately empty corpus, not a broken run — the python
# below exits non-zero only when the JSON does not parse, which is what an
# unusable `dashboard` produces. A caller testing `-z` instead would report a
# precondition failure at every fresh adopter, inventing a finding out of an
# empty repository.
#
# Past `[artifacts] read-size-bytes`, `dashboard` moves `specs` to the file its
# `lists-file` names (spec 080), so the list is read there; a file that cannot
# be read, or holds no `specs`, exits non-zero too, rather than reading as an
# empty corpus.
spec_corpus() {
  "$1" dashboard 2> /dev/null | python3 -c '
import json, sys
try:
    data = json.load(sys.stdin)
    if data.get("form") == "file":
        with open(data["lists-file"], encoding="utf-8") as handle:
            data = json.load(handle)
        if not isinstance(data.get("specs"), list):
            sys.exit(1)
except (ValueError, KeyError, TypeError, OSError):
    sys.exit(1)
for spec in data.get("specs", []):
    print("%s\t%s" % (spec.get("slug", ""), spec.get("status", "")))
'
}
