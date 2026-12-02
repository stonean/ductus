#!/usr/bin/env bash
# scripts/audit/transitional-bootstrap-parity.sh — Family 21 of /audit.
#
# The retired bootstrap path still tells a pre-rename adopter what to run.
#
# Every adopter's installed `/govern` command carries a hardcoded self-update
# fetch at the path it was published under:
#
#   https://raw.githubusercontent.com/stonean/govern/main/framework/bootstrap/govern.md
#
# GitHub resolves the *repository* half of that URL after a rename. The *path*
# half is not covered by anything: a file gone from its old path answers 404,
# and the bootstrap those adopters run then aborts with a network-error message
# that names no command, so they would be stranded with no way to learn what
# to run (spec 049, AC5).
#
# So `framework/bootstrap/govern.md` stays, as a stub rather than a copy of
# `framework/bootstrap/ductus.md` (049's AC14, the owner's decision of
# 2026-12-02). The old bootstrap byte-compares it with the adopter's installed
# command, finds it differs, writes it there verbatim, and restarts; the
# adopter's next `/govern` then reads the stub, which tells the agent to change
# nothing and the user to run the installer. Its post-write check looks for a
# `# govern` heading, and a stub that grew back into a bootstrap would be the
# second copy this family used to keep in step, so it checks three things:
#
#   - the stub is under 1,024 bytes;
#   - it has a `# govern` heading line;
#   - it carries, as a whole line, the `install.sh` one-liner README.md gives,
#     so the command a stranded adopter is told to run is the documented one.

set -uo pipefail
# shellcheck source-path=SCRIPTDIR source=lib.sh
. "$(dirname "${BASH_SOURCE[0]}")/lib.sh" || exit 1
audit_family transitional-bootstrap-parity

STUB_REL="framework/bootstrap/govern.md"
STUB="$ROOT/$STUB_REL"
README="$ROOT/README.md"
LIMIT=1024

if [ ! -f "$STUB" ]; then
  emit "$STUB_REL" \
    "the retired bootstrap path is absent — every pre-rename adopter's self-update fetch 404s, and their run aborts naming no command" \
    "restore the stub 049's AC14 describes (see this script's header for why the path cannot simply be dropped)"
  exit "$drift"
fi

if [ ! -f "$README" ]; then
  emit "README.md" \
    "README.md is absent, so the stub's installer line has nothing to be compared with, which is not the same as clean" \
    "restore README.md"
  exit "$drift"
fi

bytes="$(wc -c < "$STUB" | tr -d ' ')"
if [ "$bytes" -ge "$LIMIT" ]; then
  emit "$STUB_REL" \
    "the stub is $bytes bytes, at or over $LIMIT — it is growing back into a second copy of the bootstrap" \
    "cut it back to the frontmatter, the \`# govern\` heading and the installer line (049's AC14)"
fi

if ! grep -qx '# govern' "$STUB"; then
  emit "$STUB_REL" \
    "the stub has no \`# govern\` heading line, which the pre-rename bootstrap's post-write check requires" \
    "add the \`# govern\` heading after the frontmatter"
fi

installer="$(grep -E -m 1 '^curl .*/install\.sh \| sh$' "$README" || true)"
if [ -z "$installer" ]; then
  emit "README.md" \
    "README.md gives no \`curl … install.sh | sh\` line, so the stub's installer line has nothing to be compared with, which is not the same as clean" \
    "restore the Quick start installer line, or point this family at where it moved"
elif ! grep -qxF "$installer" "$STUB"; then
  emit "$STUB_REL" \
    "the stub does not carry README.md's installer line, so a stranded adopter would be told to run something else" \
    "copy README.md's line as a whole line: $installer"
fi

echo "transitional-bootstrap-parity: examined the $bytes-byte stub against README.md's installer line" >&2
exit "$drift"
