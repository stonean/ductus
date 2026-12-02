#!/usr/bin/env bash
# Test surface for scripts/lint-release-ordering.sh.
#
# The lint guards a property that fails silently — the crates.io publish must be
# attempted before the GitHub release is created — so the only evidence it works
# is that it FAILS on each regression it claims to catch. A guard that cannot
# fail is the false green framework/constitution.md §design-principles forbids, and
# is what this file exists to rule out.
#
# Coverage:
#   A. the committed workflow passes (control)
#   B. release-assets reverted to the pre-048 `needs` fails
#   C. release-assets renamed fails — a lint pointed at nothing asserts nothing
#   D. publish renamed fails, for the same reason
#   E. the release-upload action in another job fails
#   F. an absent workflow fails rather than passing vacuously
#   G. the block-sequence `needs:` form is read, not mistaken for an empty list
#   H. `on:`'s two-space children are not read as jobs
#   I. dropping the post-release acquisition check fails
#   J. moving that check ahead of the release fails
#   K. dropping the tag check fails
#   L. a tag check publish does not wait for fails, even through other jobs
#   M. a tag check publish reaches only through another job passes
#   N. a commented-out tag check fails, as a deleted one does
#   O. a trailing comment on `needs:`, inline or on a block item, names no job
#   P. dropping the call of each push CI workflow fails (spec 048, AC26)
#   Q. a push CI call publish does not wait for fails
#   R. a push CI call publish reaches only through another job passes
#   S. a commented-out push CI call fails, as a deleted one does
#   T. a quoted `uses:` with a trailing comment is read as the call
#
# Usage: scripts/tests/test-lint-release-ordering.sh

set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
REPO_ROOT="$(cd "$SCRIPT_DIR/../.." && pwd)"
LINT="$REPO_ROOT/scripts/lint-release-ordering.sh"
WORKFLOW="$REPO_ROOT/.github/workflows/runtime-release.yml"

failures=0
pass() { printf '  PASS  %s\n' "$1"; }
fail() { printf '  FAIL  %s\n' "$1" >&2; failures=$((failures + 1)); }

WORK="$(mktemp -d)"
trap 'rm -rf "$WORK"' EXIT

# Run the lint against a copy of the workflow with one sed edit applied. The
# lint resolves its subject relative to its own location, so each case gets a
# throwaway tree rather than a mutated checkout.
probe() {
  case_dir="$WORK/$1"
  mkdir -p "$case_dir/.github/workflows" "$case_dir/scripts"
  cp "$LINT" "$case_dir/scripts/"
  if [ -n "$2" ]; then
    sed "$2" "$WORKFLOW" > "$case_dir/.github/workflows/runtime-release.yml"
  fi
  bash "$case_dir/scripts/lint-release-ordering.sh" > "$case_dir/out" 2>&1
}

echo "Running lint-release-ordering tests..."

# A. control — the committed workflow is correctly ordered.
if probe a-control 's|^$|&|'; then
  pass "A: the committed workflow passes"
else
  fail "A: the committed workflow fails the lint: $(cat "$WORK/a-control/out")"
fi

# B. the actual regression: the ordering this spec reversed, put back.
if probe b-needs 's|^    needs: publish$|    needs: [audit, build]|'; then
  fail "B: release-assets not needing publish was accepted"
elif grep -q "does not need 'publish'" "$WORK/b-needs/out"; then
  pass "B: release-assets not needing publish is rejected"
else
  fail "B: rejected for the wrong reason: $(cat "$WORK/b-needs/out")"
fi

# C/D. a renamed job must break the lint loudly rather than silently vacate it.
if probe c-release-renamed 's|^  release-assets:$|  release-upload:|'; then
  fail "C: a renamed release job was accepted"
elif grep -q "no 'release-assets' job" "$WORK/c-release-renamed/out"; then
  pass "C: a renamed release job is rejected"
else
  fail "C: rejected for the wrong reason: $(cat "$WORK/c-release-renamed/out")"
fi

if probe d-publish-renamed 's|^  publish:$|  crate-publish:|'; then
  fail "D: a renamed publish job was accepted"
elif grep -q "no 'publish' job" "$WORK/d-publish-renamed/out"; then
  pass "D: a renamed publish job is rejected"
else
  fail "D: rejected for the wrong reason: $(cat "$WORK/d-publish-renamed/out")"
fi

# E. uploading to a release creates the release object, so the action in any
#    other job can bring the release into being ahead of its gates.
if probe e-stray-upload 's|^          name: release-asset-sbom$|          uses: softprops/action-gh-release@v3|'; then
  fail "E: the release-upload action in the sbom job was accepted"
elif grep -q "uses softprops/action-gh-release" "$WORK/e-stray-upload/out"; then
  pass "E: the release-upload action outside release-assets is rejected"
else
  fail "E: rejected for the wrong reason: $(cat "$WORK/e-stray-upload/out")"
fi

# F. no subject is not the same as a clean subject.
if probe f-absent ""; then
  fail "F: an absent workflow passed vacuously"
elif grep -q "not found" "$WORK/f-absent/out"; then
  pass "F: an absent workflow is rejected"
else
  fail "F: rejected for the wrong reason: $(cat "$WORK/f-absent/out")"
fi

# G. `needs:` as a block sequence is the same graph written differently. A lint
#    that reads it as an empty list cries wolf on a correct workflow, and a lint
#    that cries wolf gets ignored.
if probe g-block-needs 's|^    needs: publish$|    needs:\
      - publish|'; then
  if cmp -s "$WORKFLOW" "$WORK/g-block-needs/.github/workflows/runtime-release.yml"; then
    fail "G: the edit matched nothing, so the block-sequence form was not tested"
  else
    pass "G: the block-sequence needs form is accepted"
  fi
else
  fail "G: block-sequence needs misread: $(cat "$WORK/g-block-needs/out")"
fi

# H. `on:` has two-space children (`  push:`) with exactly the shape of a job
#    key. Reading one as a job attributes every following line to it — here, a
#    release-upload mention inside the trigger block, which used to surface as
#    a finding against a job named "push".
if probe h-on-block "s|^      - 'ductus-v\*'\$|      - 'ductus-v*'  # softprops/action-gh-release|"; then
  if cmp -s "$WORKFLOW" "$WORK/h-on-block/.github/workflows/runtime-release.yml"; then
    fail "H: the edit matched nothing, so the on: block was not tested"
  else
    pass "H: on:'s children are not read as jobs"
  fi
else
  fail "H: a key under on: was read as a job: $(cat "$WORK/h-on-block/out")"
fi

# I. without a post-release check, nothing fetches the published asset over the
#    wire on a tag, and the constitution's acquisition invariant falls back to a
#    workflow someone has to remember to dispatch.
if probe i-no-published-check 's|^    uses: ./.github/workflows/runtime-acquisition.yml$|    runs-on: ubuntu-latest\
    steps:\
      - run: "true"|'; then
  fail "I: a workflow with no post-release acquisition check was accepted"
elif grep -q "no job runs after release-assets" "$WORK/i-no-published-check/out"; then
  pass "I: a missing post-release acquisition check is rejected"
else
  fail "I: rejected for the wrong reason: $(cat "$WORK/i-no-published-check/out")"
fi

# J. the check only means anything after the release exists. Called earlier it
#    would fetch a URL that is not there yet — a green job proving nothing.
if probe j-check-too-early 's|^    needs: release-assets$|    needs: build|'; then
  fail "J: an acquisition check running before the release was accepted"
elif grep -q "no job runs after release-assets" "$WORK/j-check-too-early/out"; then
  pass "J: an acquisition check ahead of the release is rejected"
else
  fail "J: rejected for the wrong reason: $(cat "$WORK/j-check-too-early/out")"
fi

# K. the tag check is the only comparison of the pushed tag with `version`
#    before the crates.io publish (spec 048, AC15).
if probe k-no-tag-check 's|bash scripts/check-release-tag.sh "$GITHUB_REF_NAME"|true|'; then
  fail "K: a workflow with no tag check was accepted"
elif grep -q "no job runs scripts/check-release-tag.sh" "$WORK/k-no-tag-check/out"; then
  pass "K: a missing tag check is rejected"
else
  fail "K: rejected for the wrong reason: $(cat "$WORK/k-no-tag-check/out")"
fi

# L. a check publish does not wait for runs too late to stop it: here audit is
#    dropped from acquire's and publish's needs, so nothing upstream of
#    publish reaches it.
if probe l-tag-check-unordered 's|^    needs: \[audit, cargo-audit, build\]$|    needs: [cargo-audit, build]|;s|^    needs: \[audit, cargo-audit, build, acquire, sbom, framework-checks, generators, runtime\]$|    needs: [cargo-audit, build, acquire, sbom, framework-checks, generators, runtime]|'; then
  fail "L: a tag check publish does not wait for was accepted"
elif grep -q "publish does not wait for the job that runs" "$WORK/l-tag-check-unordered/out"; then
  pass "L: a tag check publish does not wait for is rejected"
else
  fail "L: rejected for the wrong reason: $(cat "$WORK/l-tag-check-unordered/out")"
fi

# M. publish waiting on audit only through acquire is still gated, so the lint
#    follows needs transitively rather than crying wolf.
if probe m-tag-check-transitive 's|^    needs: \[audit, cargo-audit, build, acquire, sbom, framework-checks, generators, runtime\]$|    needs: [cargo-audit, build, acquire, sbom, framework-checks, generators, runtime]|'; then
  if cmp -s "$WORKFLOW" "$WORK/m-tag-check-transitive/.github/workflows/runtime-release.yml"; then
    fail "M: the edit matched nothing, so the transitive path was not tested"
  else
    pass "M: a tag check reached through acquire is accepted"
  fi
else
  fail "M: a transitively ordered tag check was rejected: $(cat "$WORK/m-tag-check-transitive/out")"
fi

# N. commenting the step out is how a gate gets switched off, and it leaves
#    nothing running the check.
if probe n-tag-check-commented 's|^      - name: Tag names the version$|      # - name: Tag names the version|;s|^        run: bash scripts/check-release-tag.sh "$GITHUB_REF_NAME"$|      #   run: bash scripts/check-release-tag.sh "$GITHUB_REF_NAME"|'; then
  fail "N: a commented-out tag check was accepted"
elif grep -q "no job runs scripts/check-release-tag.sh" "$WORK/n-tag-check-commented/out"; then
  pass "N: a commented-out tag check is rejected"
else
  fail "N: rejected for the wrong reason: $(cat "$WORK/n-tag-check-commented/out")"
fi

# O. a trailing YAML comment is not part of the job it follows. Read as one,
#    `needs: publish # gate` names a job `publish#gate`, and the lint cries wolf
#    on a correctly ordered workflow.
for form in inline block; do
  if [ "$form" = inline ]; then
    edit='s|^    needs: publish$|    needs: publish # gate|'
  else
    edit='s|^    needs: publish$|    needs:\
      - publish # gate|'
  fi
  if probe "o-comment-$form" "$edit"; then
    if cmp -s "$WORKFLOW" "$WORK/o-comment-$form/.github/workflows/runtime-release.yml"; then
      fail "O ($form): the edit matched nothing, so the trailing comment was not tested"
    else
      pass "O ($form): a trailing comment on needs is not read as a job"
    fi
  else
    fail "O ($form): a trailing comment was read as part of the job: $(cat "$WORK/o-comment-$form/out")"
  fi
done

# P. without the call, the push CI does not run on the tagged commit, and the
#    crate publishes whether or not it would pass (spec 048, AC26).
for wf in framework-checks generators runtime; do
  if probe "p-no-$wf" "s|^    uses: ./.github/workflows/$wf.yml\$|    runs-on: ubuntu-latest|"; then
    fail "P ($wf): a release run that does not call $wf.yml was accepted"
  elif grep -q "no job calls ./.github/workflows/$wf.yml" "$WORK/p-no-$wf/out"; then
    pass "P ($wf): a release run that does not call $wf.yml is rejected"
  else
    fail "P ($wf): rejected for the wrong reason: $(cat "$WORK/p-no-$wf/out")"
  fi
done

# Q. a call publish does not wait for runs beside the publish rather than ahead
#    of it: here runtime is dropped from publish's needs, and nothing else
#    upstream of publish reaches it.
q_edit='s|^    needs: \[audit, cargo-audit, build, acquire, sbom, framework-checks, generators, runtime\]$|    needs: [audit, cargo-audit, build, acquire, sbom, framework-checks, generators]|'
if probe q-ci-unordered "$q_edit"; then
  fail "Q: a push CI call publish does not wait for was accepted"
elif grep -q "publish does not wait for the job that calls runtime.yml" "$WORK/q-ci-unordered/out"; then
  pass "Q: a push CI call publish does not wait for is rejected"
else
  fail "Q: rejected for the wrong reason: $(cat "$WORK/q-ci-unordered/out")"
fi

# R. publish waiting on runtime only through sbom is still gated, so property 5
#    follows needs transitively, as property 4 does.
if probe r-ci-transitive "$q_edit;s|^    needs: acquire\$|    needs: [acquire, runtime]|"; then
  if ! grep -q '^    needs: \[acquire, runtime\]$' "$WORK/r-ci-transitive/.github/workflows/runtime-release.yml"; then
    fail "R: the edit matched nothing, so the transitive path was not tested"
  else
    pass "R: a push CI call reached through sbom is accepted"
  fi
else
  fail "R: a transitively ordered push CI call was rejected: $(cat "$WORK/r-ci-transitive/out")"
fi

# S. commenting the call out leaves the job calling nothing.
if probe s-ci-commented 's|^    uses: ./.github/workflows/generators.yml$|    # uses: ./.github/workflows/generators.yml\
    runs-on: ubuntu-latest|'; then
  fail "S: a commented-out generators call was accepted"
elif grep -q "no job calls ./.github/workflows/generators.yml" "$WORK/s-ci-commented/out"; then
  pass "S: a commented-out push CI call is rejected"
else
  fail "S: rejected for the wrong reason: $(cat "$WORK/s-ci-commented/out")"
fi

# T. a quoted path and a trailing comment are the same call written
#    differently; reading neither would cry wolf on a correct workflow.
if probe t-ci-quoted "s|^    uses: ./.github/workflows/framework-checks.yml\$|    uses: \"./.github/workflows/framework-checks.yml\" # push CI|;s|^    uses: ./.github/workflows/runtime.yml\$|    uses: './.github/workflows/runtime.yml'|"; then
  if ! grep -q "^    uses: './.github/workflows/runtime.yml'\$" "$WORK/t-ci-quoted/.github/workflows/runtime-release.yml"; then
    fail "T: the edit matched nothing, so the quoted forms were not tested"
  else
    pass "T: quoted push CI calls with a trailing comment are read"
  fi
else
  fail "T: a quoted push CI call was misread: $(cat "$WORK/t-ci-quoted/out")"
fi

echo
if [ "$failures" -gt 0 ]; then
  echo "$failures test(s) failed" >&2
  exit 1
fi
echo "All lint-release-ordering tests passed."
