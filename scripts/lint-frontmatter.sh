#!/usr/bin/env bash
# Verify the frontmatter shape of every spec and scenario file.
#
# For each specs/**/spec.md, specs/**/spec-and-plan.md, and
# specs/**/scenarios/*.md file:
#   1. The file starts with a `---` delimited frontmatter block.
#   2. If a `status:` field is present, its value is one of:
#      draft, clarified, planned, in-progress, done.
#   3. If a `dependencies:` field is present, it parses as either an
#      inline bracketed list (`dependencies: [...]`) or a YAML block
#      list (`dependencies:` followed by `- item` lines).
#
# Shape-only — not a full YAML parser. /ductus:analyze's hard-fail tier
# is the rigorous check; this lint is a CI-side smoke test.
#
# Source of truth: framework/constitution.md §runtime-boundary
# Consumed by: .github/workflows/framework-checks.yml

set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"

for arg in "$@"; do
  case "$arg" in
    -h|--help)
      sed -n '2,17p' "$0" | sed 's/^# \{0,1\}//'
      echo
      echo "Usage: $(basename "$0")"
      echo "  Exits 0 when every spec and scenario file passes shape checks,"
      echo "  printing how many it examined."
      echo "  Exits 1 when any file fails (errors printed to stdout)."
      echo "  Exits 2 when it examined no file, never read as a pass (QUAL-CLAIM-001)."
      exit 0
      ;;
    *) echo "Unknown argument: $arg" >&2; exit 2 ;;
  esac
done

shopt -s nullglob

# A feature directory takes either form `parse_feature_dir` accepts:
# sequential `NNN-slug`, where the digit run is a *minimum* of three (the
# 1000th spec is `1000-slug`), or branch-scoped `{identifier}.{n}-slug`
# (spec 051). The glob below is a deliberate superset — globs cannot express
# either rule — so the loop filters each candidate against the same
# alternation the pre-commit hooks carry, keeping this lint's corpus
# identical to the runtime's.
#
# Pattern rather than a runtime call, and the reason is this lint's own job:
# it exists to find malformed frontmatter, so it must keep working on a
# corpus a frontmatter-parsing primitive would refuse to read. Its agreement
# with `parse_feature_dir` is held through the shipped pre-commit hook: audit
# Family 22 drives that hook against both directory forms, and Family 41
# (`scripts/audit/feature-dir-grammar-parity.sh`) holds this pattern identical
# to the hook's.
FEATURE_DIR_RE='^(([0-9][0-9][0-9]|[1-9][0-9][0-9][0-9]+)|[a-z0-9]+(-[a-z0-9]+)*\.[1-9][0-9]*)-'

errors=0
examined=0
files=(
  "$ROOT"/specs/*-*/spec.md
  "$ROOT"/specs/*-*/spec-and-plan.md
  "$ROOT"/specs/*-*/scenarios/*.md
)

# `${files[@]+...}`: under `set -u`, bash before 4.4 (macOS's /bin/bash 3.2)
# reads an empty array as unbound, which would end an empty run with that
# error in place of the examined-nothing check below.
for f in ${files[@]+"${files[@]}"}; do
  [ -f "$f" ] || continue
  rel="${f#"$ROOT"/}"

  # Drop the superset's extras: a directory the runtime would not recognize
  # is not this lint's subject either, or the two disagree in the opposite
  # direction and CI reports on a directory no corpus reader can see.
  feature_dir="${rel#*/}"
  feature_dir="${feature_dir%%/*}"
  if ! grep -Eq "$FEATURE_DIR_RE" < <(printf '%s' "$feature_dir"); then
    continue
  fi
  examined=$((examined + 1))

  # Check 1: frontmatter delimited block at top.
  first_line="$(head -n 1 "$f")"
  if [ "$first_line" != "---" ]; then
    echo "$rel: missing opening --- frontmatter delimiter on line 1"
    errors=$((errors + 1))
    continue
  fi

  # Find closing --- (line number of second occurrence).
  close_line="$(awk 'NR>1 && /^---[[:space:]]*$/ { print NR; exit }' "$f")"
  if [ -z "$close_line" ]; then
    echo "$rel: missing closing --- frontmatter delimiter"
    errors=$((errors + 1))
    continue
  fi

  fm="$(sed -n "2,$((close_line - 1))p" "$f")"

  # Check 2: status field, if present, is in the enum.
  status_value="$(printf '%s\n' "$fm" | awk -F: '/^status:/ { sub(/^[[:space:]]+/, "", $2); sub(/[[:space:]]+$/, "", $2); print $2; exit }')"
  if [ -n "$status_value" ]; then
    case "$status_value" in
      draft|clarified|planned|in-progress|done) ;;
      *) echo "$rel: status '$status_value' is not one of draft|clarified|planned|in-progress|done"; errors=$((errors + 1)) ;;
    esac
  fi

  # Check 3: dependencies field, if present, is a list (inline or block).
  if grep -q '^dependencies:' < <(printf '%s\n' "$fm"); then
    deps_line="$(printf '%s\n' "$fm" | grep '^dependencies:' | head -n 1)"
    rest="${deps_line#dependencies:}"
    rest="${rest# }"
    if [ -z "$rest" ]; then
      # Block-list form — verify next non-blank line is `- item` or end of fm.
      block_ok=0
      after_deps="$(printf '%s\n' "$fm" | awk '/^dependencies:[[:space:]]*$/ { found = 1; next } found { print }')"
      first_after="$(printf '%s\n' "$after_deps" | awk 'NF { print; exit }')"
      if [ -z "$first_after" ] || [[ "$first_after" =~ ^[[:space:]]*-[[:space:]] ]]; then
        block_ok=1
      fi
      if [ "$block_ok" -ne 1 ]; then
        echo "$rel: dependencies has no inline list and no block list following"
        errors=$((errors + 1))
      fi
    elif [[ "$rest" =~ ^\[.*\]$ ]]; then
      : # inline list — OK
    else
      echo "$rel: dependencies value '$rest' is not a list (expected [..] or block-list form)"
      errors=$((errors + 1))
    fi
  fi
done

# A run that examined nothing is no pass: a glob matching nothing and a
# filter dropping every candidate would otherwise exit 0 silently, exactly as
# a clean corpus does (QUAL-CLAIM-001).
if [ "$examined" -eq 0 ]; then
  echo "lint-frontmatter: examined no spec or scenario file under specs/" >&2
  exit 2
fi
if [ "$errors" -gt 0 ]; then
  echo "lint-frontmatter: $errors error(s) in $examined spec and scenario file(s) examined"
  exit 1
fi
echo "lint-frontmatter: $examined spec and scenario file(s) examined"
exit 0
