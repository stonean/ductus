#!/usr/bin/env bash
# Test surface for scripts/check-runtime-currency.sh's pins check (check 5),
# for check 3's version comparison, which uses the same `ver_lt`, for check
# 4's treatment of a warning-class advisory, and for checks 1, 2 and 4 reading
# cargo's colored output.
#
# The check exists so that a pin falling behind its upstream turns the weekly
# run red. A comparison that silently stops comparing reads exactly like a pin
# that is current, so the only evidence it works is that it FAILS on each case
# it claims to catch, and reports NOT EXAMINED, never current, when it cannot
# look. Each case runs the check in a throwaway git repository against a
# stubbed `curl`, which serves the GitHub API and the registries, so nothing
# here touches the network.
#
# Coverage:
#   A. a fixture whose pins all match upstream is current (control); it also
#      holds a local reusable workflow and a commented `cargo install`, neither
#      of which is a pin
#   B. an action whose latest release is newer is behind
#   C. an action whose tag now names another commit is behind
#   D. an action referenced by tag rather than commit SHA is behind
#   E. an action pin with no release tag comment is behind
#   F. a taiki-e tool behind crates.io is behind
#   G. a taiki-e tool with no version is behind
#   H. a `cargo install` behind crates.io is behind
#   I. a `cargo install` with no --version is behind
#   J. a hash-pinned pip requirement behind PyPI is behind
#   K. a pip install without --require-hashes is behind
#   L. a toolchain input that differs from rust-toolchain.toml is behind
#   M. a GitHub lookup that fails is NOT EXAMINED (exit 2), never current
#   N. a registry lookup that fails is NOT EXAMINED (exit 2), never current
#   O. a tree with no workflow is NOT EXAMINED rather than vacuously current
#   P. a behind pin outranks an unexamined one (exit 1)
#   Q. the CI template's ductus release behind the latest release is behind
#   R. a DUCTUS_SHA256 that is not the release's published sha256 is behind
#   S. a DUCTUS_VERSION with no DUCTUS_SHA256 beside it is behind
#   T. a published sha256 that cannot be read is NOT EXAMINED (exit 2)
#   U. an action written as a step's `uses:` key, under `- name:`, is read too
#   V. every lookup carries a connect timeout and a total timeout
#   W. an unknown check name is refused
#   X. a pin repeated across files is reported once, with its reference count
#   Y. check 3: a toolchain equal to the latest stable is current
#   Z. check 3: a toolchain behind the latest stable is behind, and one ahead
#      of it is current
#   AA. an `npm install -g` of a scoped package behind npm's latest is behind
#   AB. an `npm install -g` with no version is behind
#   AC. with GH_TOKEN set, every GitHub API call refuses redirects (no -L, no
#       --location; BE-DATA-013) and carries the token only as a header file
#   AD. a GitHub API redirect's answer (a renamed repository's 301) leaves the
#       pin NOT EXAMINED (exit 2), never current
#   AE. check 4: an audit reporting nothing is current (control)
#   AF. check 4: a warning-class advisory (unmaintained), which cargo audit
#       exits 0 on unless told to deny warnings, is behind
#   AG. check 4: a yanked crate, whose report carries no advisory ID, is behind
#   AH. check 4: an audit that could not run is NOT EXAMINED (exit 2), never
#       behind or current
#   AI. checks 1 and 2: a dry run with nothing to update is current (control)
#   AJ. check 1: under CARGO_TERM_COLOR=always, a compatible update is behind
#   AK. check 2: under CARGO_TERM_COLOR=always, a direct dependency's newer
#       major is behind
#   AL. check 4: under CARGO_TERM_COLOR=always, a warning-class advisory is
#       behind, not NOT EXAMINED
#   AM. every lookup carries the repository's User-Agent
#   AN. checks 1 and 2: a count of packages to lock beside no change line the
#       check reads is NOT EXAMINED (exit 2), never current
#   AO. check 1: a dry run printing no count at all is NOT EXAMINED
#
# Usage: scripts/tests/test-check-runtime-currency.sh

set -euo pipefail
# The stub logs every curl's arguments, and a failing case prints them.
unset GH_TOKEN

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
REPO_ROOT="$(cd "$SCRIPT_DIR/../.." && pwd)"
CHECK="$REPO_ROOT/scripts/check-runtime-currency.sh"

failures=0
pass() { printf '  PASS  %s\n' "$1"; }
fail() { printf '  FAIL  %s\n' "$1" >&2; failures=$((failures + 1)); }

WORK="$(mktemp -d)"
trap 'rm -rf "$WORK"' EXIT

sha() { printf '%040d' "$1"; }

# --- the stubs ----------------------------------------------------------------
mkdir -p "$WORK/bin"
cat >"$WORK/bin/curl" <<'STUB'
#!/usr/bin/env bash
# Serves each https:// URL from $STUB_DIR/curl.tsv (url, file); unknown is a
# 404. Every call's arguments are logged to $STUB_DIR/calls.log.
printf '%s\n' "$*" >>"$STUB_DIR/calls.log"
url="" out=""
while [ $# -gt 0 ]; do
  case "$1" in
    https://*) url=$1 ;;
    -o) out=$2; shift ;;
  esac
  shift
done
file=$(awk -F'\t' -v u="$url" '$1 == u { print $2; found = 1 } END { exit !found }' "$STUB_DIR/curl.tsv") || exit 22
if [ -n "$out" ]; then cat "$STUB_DIR/$file" >"$out"; else cat "$STUB_DIR/$file"; fi
STUB
chmod +x "$WORK/bin/curl"

# --- the base fixture ---------------------------------------------------------
BASE="$WORK/base"
mkdir -p "$BASE/repo/runtime" "$BASE/repo/.github/workflows" "$BASE/repo/framework/templates/ci" "$BASE/stub"
printf '[toolchain]\nchannel = "1.99.1"\n' >"$BASE/repo/runtime/rust-toolchain.toml"
cat >"$BASE/repo/.github/workflows/ci.yml" <<EOF
name: fixture
on: push
jobs:
  build:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@$(sha 1) # v7.0.1
      - uses: dtolnay/rust-toolchain@$(sha 2) # v1
        with:
          toolchain: 1.99.1
      - uses: taiki-e/install-action@$(sha 3) # v2.87.29
        with:
          tool: cargo-audit@0.22.2
      - uses: actions/setup-node@$(sha 4) # v6.5.0
      - name: Stage
        uses: actions/upload-artifact@$(sha 6) # v4.6.2
      # a cargo install in a comment is not a pin
      - run: |
          printf '%s\n' 'ziglang==0.17.0 --hash=sha256:$(printf '%064d' 9)' > r.txt
          pip3 install --require-hashes -r r.txt
          cargo install --locked cargo-zigbuild --version 0.23.4
          npm install -g @scope/tool@1.2.3
  reuse:
    uses: ./.github/workflows/other.yml
EOF
cat >"$BASE/repo/framework/templates/ci/adopter.yml" <<EOF
name: template
on: push
jobs:
  check:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@$(sha 1) # v7.0.1
      - name: Install the ductus runtime
        env:
          DUCTUS_VERSION: 0.59.11
          DUCTUS_SHA256: $(printf '%064d' 7)
EOF
(cd "$BASE/repo" && git init -q && git add -A)

printf '%s\t%s\n' \
  https://crates.io/api/v1/crates/cargo-audit cargo-audit.json \
  https://crates.io/api/v1/crates/cargo-zigbuild cargo-zigbuild.json \
  https://pypi.org/pypi/ziglang/json ziglang.json \
  https://registry.npmjs.org/@scope%2ftool/latest scope-tool.json \
  https://github.com/stonean/ductus/releases/download/ductus-v0.59.11/ductus-x86_64-unknown-linux-gnu.tar.gz.sha256 \
  ductus.sha256 >"$BASE/stub/curl.tsv"
# api <path> <json> serves https://api.github.com/<path> from stub/api-<path>.json,
# its slashes made underscores.
api() {
  f="api-$(printf '%s' "$1" | tr '/' '_').json"
  printf '%s\n' "$2" >"$BASE/stub/$f"
  printf 'https://api.github.com/%s\t%s\n' "$1" "$f" >>"$BASE/stub/curl.tsv"
}
api repos/actions/checkout/commits/v7.0.1 "{\"sha\":\"$(sha 1)\"}"
api repos/actions/checkout/releases/latest '{"tag_name":"v7.0.1"}'
api repos/dtolnay/rust-toolchain/commits/v1 "{\"sha\":\"$(sha 2)\"}"
api repos/dtolnay/rust-toolchain/releases/latest '{"tag_name":"v1"}'
api repos/taiki-e/install-action/commits/v2.87.29 "{\"sha\":\"$(sha 3)\"}"
api repos/taiki-e/install-action/releases/latest '{"tag_name":"v2.87.29"}'
api repos/actions/setup-node/commits/v6.5.0 "{\"sha\":\"$(sha 4)\"}"
api repos/actions/setup-node/releases/latest '{"tag_name":"v6.5.0"}'
api repos/actions/upload-artifact/commits/v4.6.2 "{\"sha\":\"$(sha 6)\"}"
api repos/actions/upload-artifact/releases/latest '{"tag_name":"v4.6.2"}'
api repos/stonean/ductus/releases/latest '{"tag_name":"ductus-v0.59.11"}'
printf '{"crate":{"max_stable_version":"0.22.2"}}\n' >"$BASE/stub/cargo-audit.json"
printf '{"crate":{"max_stable_version":"0.23.4"}}\n' >"$BASE/stub/cargo-zigbuild.json"
printf '{"info":{"version":"0.17.0"}}\n' >"$BASE/stub/ziglang.json"
printf '{"version":"1.2.3"}\n' >"$BASE/stub/scope-tool.json"
printf '%064d  ductus-x86_64-unknown-linux-gnu.tar.gz\n' 7 >"$BASE/stub/ductus.sha256"

# probe <case> [sed-edit-of-a-fixture-file ...] runs the pins check in a copy of
# the base fixture. Each edit is `file|sed-expression`, its file relative to
# the case directory (repo/... or stub/...). Sets $out and $code.
probe() {
  case_dir="$WORK/$1"
  shift
  cp -R "$BASE" "$case_dir"
  for edit in "$@"; do
    f="$case_dir/${edit%%|*}"
    sed "${edit#*|}" "$f" >"$f.new" && mv "$f.new" "$f"
  done
  (cd "$case_dir/repo" && git add -A)
  code=0
  out=$(cd "$case_dir/repo" && STUB_DIR="$case_dir/stub" PATH="$WORK/bin:$PATH" bash "$CHECK" pins 2>&1) || code=$?
}

# expect <label> <exit-code> <substring> checks the last probe's result.
expect() {
  if [ "$code" -eq "$2" ] && grep -qF -- "$3" < <(printf '%s\n' "$out"); then
    pass "$1"
  else
    fail "$1 — exit $code, wanted $2 and '$3' in: $out"
  fi
}

echo "Running check-runtime-currency pins tests..."

probe a-control
expect "A: a fixture matching upstream is current" 0 \
  "pins: current (5 action pin(s) and 6 tool pin(s) across 2 file(s))"

probe b-release 'stub/api-repos_actions_setup-node_releases_latest.json|s|v6.5.0|v7.1.0|'
expect "B: a newer release is behind" 1 \
  "actions/setup-node pins v6.5.0, latest release is v7.1.0 (1 reference(s), first at .github/workflows/ci.yml:14)"

probe c-moved "stub/api-repos_dtolnay_rust-toolchain_commits_v1.json|s|$(sha 2)|$(sha 5)|"
expect "C: a tag naming another commit is behind" 1 "but v1 now names $(sha 5)"

probe d-tag "repo/framework/templates/ci/adopter.yml|s|actions/checkout@[0-9]* # v7.0.1|actions/checkout@v7|"
expect "D: a tag reference is not a pin" 1 "actions/checkout@v7 is not pinned to a commit SHA"

probe e-nocomment 'repo/.github/workflows/ci.yml|s| # v6.5.0||'
expect "E: a pin with no tag comment is behind" 1 "has no release tag in a comment to compare"

probe f-tool 'stub/cargo-audit.json|s|0.22.2|0.23.0|'
expect "F: a taiki-e tool behind crates.io is behind" 1 "cargo-audit pins 0.22.2, latest is 0.23.0"

probe g-toolver 'repo/.github/workflows/ci.yml|s|cargo-audit@0.22.2|cargo-audit|'
expect "G: a taiki-e tool with no version is behind" 1 "tool cargo-audit has no pinned version"

probe h-crate 'stub/cargo-zigbuild.json|s|0.23.4|0.24.0|'
expect "H: a cargo install behind crates.io is behind" 1 "cargo-zigbuild pins 0.23.4, latest is 0.24.0"

probe i-nover 'repo/.github/workflows/ci.yml|s| --version 0.23.4||'
expect "I: a cargo install with no --version is behind" 1 "cargo install cargo-zigbuild has no pinned version"

probe j-pypi 'stub/ziglang.json|s|0.17.0|0.18.0|'
expect "J: a pip requirement behind PyPI is behind" 1 "ziglang pins 0.17.0, latest is 0.18.0"

probe k-nohash 'repo/.github/workflows/ci.yml|s|pip3 install --require-hashes -r r.txt|pip3 install ziglang|'
expect "K: a pip install without --require-hashes is behind" 1 "pip install without --require-hashes"

probe l-toolchain 'repo/.github/workflows/ci.yml|s|toolchain: 1.99.1|toolchain: 1.98.0|'
expect "L: a toolchain input off rust-toolchain.toml is behind" 1 \
  "toolchain: 1.98.0 differs from runtime/rust-toolchain.toml's 1.99.1"

probe m-github 'stub/curl.tsv|/install-action\/releases\/latest/d'
expect "M: a failed GitHub lookup is not examined" 2 "pins: NOT EXAMINED — 1 of"
if grep -q 'pins: current' < <(printf '%s\n' "$out"); then fail "M: a failed lookup still printed current"; fi

probe n-registry 'stub/curl.tsv|/cargo-audit/d'
expect "N: a failed registry lookup is not examined" 2 "cargo-audit 0.22.2"
if grep -q 'pins: current' < <(printf '%s\n' "$out"); then fail "N: a failed lookup still printed current"; fi

case_dir="$WORK/o-empty"
mkdir -p "$case_dir/runtime"
printf '[toolchain]\nchannel = "1.99.1"\n' >"$case_dir/runtime/rust-toolchain.toml"
(cd "$case_dir" && git init -q && git add -A)
code=0
out=$(cd "$case_dir" && STUB_DIR="$BASE/stub" PATH="$WORK/bin:$PATH" bash "$CHECK" pins 2>&1) || code=$?
expect "O: no workflow is not examined, not current" 2 "the enumeration is broken, not the pins"

probe p-both 'stub/cargo-audit.json|s|0.22.2|0.23.0|' 'stub/curl.tsv|/ziglang/d'
expect "P: behind outranks unexamined" 1 "pins: NOT EXAMINED — 1 of"

probe q-release 'stub/api-repos_stonean_ductus_releases_latest.json|s|ductus-v0.59.11|ductus-v0.60.0|'
expect "Q: a template release behind the latest release is behind" 1 "ductus pins 0.59.11, latest is 0.60.0"

probe r-hash 'stub/ductus.sha256|s|^0|1|'
expect "R: a hash the release did not publish is behind" 1 "is not the sha256 ductus 0.59.11 published"

probe s-nohash 'repo/framework/templates/ci/adopter.yml|/DUCTUS_SHA256/d'
expect "S: a release version with no hash is behind" 1 "ductus 0.59.11 has no DUCTUS_SHA256 beside it"

probe t-sidecar 'stub/curl.tsv|/ductus-v0.59.11/d'
expect "T: an unreadable published hash is not examined" 2 "could not read the release's published sha256"

probe u-stepkey 'stub/api-repos_actions_upload-artifact_releases_latest.json|s|v4.6.2|v7.0.2|'
expect "U: a step-key uses: is read too" 1 "actions/upload-artifact pins v4.6.2, latest release is v7.0.2"

log="$WORK/a-control/stub/calls.log"
if [ -s "$log" ] && ! grep -q . < <(grep -v -e '--connect-timeout' "$log") &&
  ! grep -q . < <(grep -v -e '--max-time' "$log"); then
  pass "V: every lookup carries a connect timeout and a total timeout"
else
  fail "V: a lookup ran without a timeout, or none ran: $(cat "$log" 2>/dev/null)"
fi

code=0
out=$(cd "$BASE/repo" && bash "$CHECK" pinz 2>&1) || code=$?
expect "W: an unknown check is refused" 2 "unknown check: pinz"

probe x-repeated 'stub/api-repos_actions_checkout_releases_latest.json|s|v7.0.1|v8.0.0|'
expect "X: a pin repeated across files is reported once" 1 \
  "actions/checkout pins v7.0.1, latest release is v8.0.0 (2 reference(s), first at .github/workflows/ci.yml:7)"

# toolchain <case> <stable> runs check 3 alone against a stubbed stable
# channel manifest naming <stable>; the fixture pins 1.99.1.
toolchain() {
  case_dir="$WORK/$1"
  cp -R "$BASE" "$case_dir"
  printf '[pkg.rust]\nversion = "%s (0000000 2026-10-13)"\n' "$2" >"$case_dir/stub/channel.toml"
  printf '%s\t%s\n' https://static.rust-lang.org/dist/channel-rust-stable.toml channel.toml >>"$case_dir/stub/curl.tsv"
  code=0
  out=$(cd "$case_dir/repo" && STUB_DIR="$case_dir/stub" PATH="$WORK/bin:$PATH" bash "$CHECK" toolchain 2>&1) || code=$?
}
toolchain y-equal 1.99.1
expect "Y: a toolchain equal to the latest stable is current" 0 "toolchain: current (1.99.1)"
toolchain z-behind 1.100.0
expect "Z: a toolchain behind the latest stable is behind" 1 \
  "toolchain: behind — runtime/rust-toolchain.toml pins 1.99.1, latest stable is 1.100.0"
toolchain z-ahead 1.98.0
expect "Z: a toolchain ahead of the latest stable is current" 0 "toolchain: current (1.99.1)"

# Every lookup the control and a toolchain case made, the GitHub API, crates.io,
# PyPI, npm, the release sidecar and the stable channel manifest among them,
# identifies itself by this repository's URL, never by a person (AGENTS.md).
ua_flag='-A ductus check-runtime-currency (https://github.com/stonean/ductus)'
ua_logs=("$WORK/a-control/stub/calls.log" "$WORK/y-equal/stub/calls.log")
if [ -s "${ua_logs[0]}" ] && [ -s "${ua_logs[1]}" ] && ! grep -q . < <(cat "${ua_logs[@]}" | grep -v -F -e "$ua_flag"); then
  pass "AM: every lookup carries the repository's User-Agent"
else
  fail "AM: a lookup ran without the User-Agent, or none ran: $(cat "${ua_logs[@]}" 2>/dev/null)"
fi

probe aa-npm 'stub/scope-tool.json|s|1.2.3|1.3.0|'
expect "AA: an npm install -g behind npm is behind" 1 "@scope/tool pins 1.2.3, latest is 1.3.0"

probe ab-npmnover 'repo/.github/workflows/ci.yml|s|@scope/tool@1.2.3|@scope/tool|'
expect "AB: an npm install -g with no version is behind" 1 "npm install -g @scope/tool has no pinned version"

case_dir="$WORK/ac-token"
cp -R "$BASE" "$case_dir"
: >"$case_dir/stub/calls.log"
code=0
out=$(cd "$case_dir/repo" && GH_TOKEN=stub-token-ac STUB_DIR="$case_dir/stub" PATH="$WORK/bin:$PATH" bash "$CHECK" pins 2>&1) || code=$?
expect "AC: with GH_TOKEN set, a fixture matching upstream is current" 0 "pins: current"
api_calls=$(grep -F 'https://api.github.com/' "$case_dir/stub/calls.log" || true)
if [ -z "$api_calls" ]; then
  fail "AC: no GitHub API call ran, so nothing was checked"
elif grep -q -E '(^| )(-[A-Za-z]*L[A-Za-z]*|--location(-trusted)?)( |$)' < <(printf '%s\n' "$api_calls"); then
  fail "AC: a GitHub API call follows redirects with the token: $api_calls"
elif grep -v -q -F -e '-H @' < <(printf '%s\n' "$api_calls"); then
  fail "AC: a GitHub API call carries no token header file: $api_calls"
elif grep -q -F stub-token-ac "$case_dir/stub/calls.log"; then
  fail "AC: the token appears in curl's arguments"
else
  pass "AC: every GitHub API call refuses redirects and carries the token as a header file"
fi

probe ad-redirect 'stub/api-repos_actions_setup-node_releases_latest.json|s|.*|{"message":"Moved Permanently","url":"https://api.github.com/repositories/1/releases/latest"}|'
expect "AD: a redirect's answer is not examined" 2 "could not read the tag's commit or the latest release from GitHub"
if grep -q 'pins: current' < <(printf '%s\n' "$out"); then fail "AD: a redirect's answer still printed current"; fi

# A stubbed `cargo`, on its own PATH entry so no other case sees it.
#
# `cargo audit` answers as cargo-audit 0.23.0 did (measured 2026-12-02): an
# unmaintained chrono 0.4.45 and a yanked sha2 0.1.0 each print as an allowed
# warning and exit 0, and only `--deny warnings` makes them exit 1; the yanked
# one carries no `ID:` line. $STUB_DIR/audit is `clean`, `warning`, `yanked`,
# or `failed` for an audit that could not run, whose advisory database fetch
# failed.
#
# `cargo update --dry-run --verbose` reads $STUB_DIR/update: `current`,
# `behind` (a compatible update), `major` (a direct dependency with a newer
# major), `unread` (a count of packages to lock beside a change line in a form
# the check does not know) or `uncounted` (no `Locking` line at all), and
# prints cargo 1.100.1's `Locking N packages` count (measured 2026-12-15).
# `cargo metadata` names walkdir as the one direct dependency.
#
# Under CARGO_TERM_COLOR=always both color every line as cargo 1.100.1 and
# cargo-audit 0.23.0 do (measured 2026-12-15): an escape sequence opens the
# line, before the right-aligned status word or the `Crate:` label.
mkdir -p "$WORK/cargo-bin"
cat >"$WORK/cargo-bin/cargo" <<'STUB'
#!/usr/bin/env bash
color() {
  if [ "${CARGO_TERM_COLOR:-}" = always ]; then sed -E $'s/^/\033[1m\033[92m/'; else cat; fi
}
case "$1" in
  update)
    {
      echo '    Updating crates.io index'
      case "$(cat "$STUB_DIR/update")" in
        current) echo '     Locking 0 packages to highest Rust 1.89 compatible versions' ;;
        behind)
          echo '     Locking 1 package to highest Rust 1.89 compatible versions'
          echo '    Updating cc v1.13.0 -> v1.14.0'
          ;;
        major)
          echo '     Locking 0 packages to highest Rust 1.89 compatible versions'
          echo '   Unchanged walkdir v2.5.1 (available: v3.1.1)'
          ;;
        unread)
          echo '     Locking 1 package to highest Rust 1.89 compatible versions'
          echo '    Upgrade cc 1.13.0 => 1.14.0'
          ;;
      esac
      echo 'warning: not updating lockfile due to dry run'
    } | color
    exit 0
    ;;
  metadata) echo '{"packages":[{"dependencies":[{"name":"walkdir"}]}]}'; exit 0 ;;
  audit) shift ;;
  *) exit 101 ;;
esac
if [ "${1:-}" = --version ]; then echo 'cargo-audit-audit 0.23.0'; exit 0; fi
deny=0
if [ "${1:-}" = --deny ] && [ "${2:-}" = warnings ]; then deny=1; fi
mode=$(cat "$STUB_DIR/audit")
if [ "$mode" = failed ]; then echo "error: couldn't fetch advisory database" >&2; exit 1; fi
{
  echo '    Scanning Cargo.lock for vulnerabilities (262 crate dependencies)'
  case "$mode" in
    warning)
      cat <<'OUT'
Crate:     chrono
Version:   0.4.45
Warning:   unmaintained
Title:     chrono is unmaintained
ID:        RUSTSEC-2026-0543
Solution:  No fixed upgrade is available!
OUT
      ;;
    yanked)
      cat <<'OUT'
Crate:     sha2
Version:   0.1.0
Warning:   yanked
OUT
      ;;
  esac
} | color
case "$mode" in warning | yanked) ;; *) exit 0 ;; esac
if [ "$deny" -eq 1 ]; then echo 'error: 1 denied warning found!' | color; exit 1; fi
echo 'warning: 1 allowed warning found' | color
STUB
chmod +x "$WORK/cargo-bin/cargo"

# advisories <case> <clean|warning|yanked|failed> [CARGO_TERM_COLOR] runs check
# 4 alone against the stub.
advisories() {
  case_dir="$WORK/$1"
  cp -R "$BASE" "$case_dir"
  printf '%s\n' "$2" >"$case_dir/stub/audit"
  code=0
  out=$(cd "$case_dir/repo" && CARGO_TERM_COLOR="${3:-}" STUB_DIR="$case_dir/stub" PATH="$WORK/cargo-bin:$PATH" bash "$CHECK" advisories 2>&1) || code=$?
}
# lockfile <case> <current|behind|major|unread|uncounted> runs checks 1 and 2 against the stub
# with CARGO_TERM_COLOR=always, as CI's environment sets it.
lockfile() {
  case_dir="$WORK/$1"
  cp -R "$BASE" "$case_dir"
  printf '%s\n' "$2" >"$case_dir/stub/update"
  code=0
  out=$(cd "$case_dir/repo" && CARGO_TERM_COLOR=always STUB_DIR="$case_dir/stub" PATH="$WORK/cargo-bin:$PATH" bash "$CHECK" lockfile majors 2>&1) || code=$?
}
advisories ae-clean clean
expect "AE: an audit reporting nothing is current" 0 "advisories: none (262 crates scanned)"
advisories af-warning warning
expect "AF: a warning-class advisory is behind" 1 "advisories: 1 found by cargo audit:"
expect "AF: the report names the warning's kind" 1 "Warning:   unmaintained"
advisories ag-yanked yanked
expect "AG: a yanked crate, which carries no ID, is behind" 1 "advisories: 1 found by cargo audit:"
expect "AG: the report names the yanked crate" 1 "Warning:   yanked"
advisories ah-failed failed
expect "AH: an audit that could not run is not examined" 2 "advisories: NOT EXAMINED — cargo audit exited 1:"
lockfile ai-current current
expect "AI: a lockfile with nothing to update is current" 0 "lockfile: current"
expect "AI: with no newer major, majors are current" 0 "majors: current (1 direct dependencies examined)"
lockfile aj-behind behind
expect "AJ: under CARGO_TERM_COLOR=always, a compatible update is behind" 1 \
  "lockfile: behind — \`cargo update\` would make 1 change(s):"
lockfile ak-major major
expect "AK: under CARGO_TERM_COLOR=always, a newer major is behind" 1 \
  "majors: behind — direct dependencies with a newer major release:"
advisories al-warning-colored warning always
expect "AL: under CARGO_TERM_COLOR=always, a warning-class advisory is behind" 1 \
  "advisories: 1 found by cargo audit:"
lockfile an-unread unread
expect "AN: a count to lock beside no change line it reads is not examined" 2 \
  "lockfile: NOT EXAMINED — cargo update --dry-run printed a count of 1 package(s) to lock but no change line this check reads:"
expect "AN: majors, read from the same dry run, is not examined either" 2 \
  "majors: NOT EXAMINED — it reads the same dry run"
lockfile ao-uncounted uncounted
expect "AO: a dry run printing no count is not examined" 2 \
  "lockfile: NOT EXAMINED — cargo update --dry-run printed no change line this check reads:"

echo
if [ "$failures" -ne 0 ]; then
  echo "$failures check-runtime-currency test(s) failed."
  exit 1
fi
echo "All check-runtime-currency tests passed."
