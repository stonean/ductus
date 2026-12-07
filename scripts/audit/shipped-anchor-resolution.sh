#!/usr/bin/env bash
# scripts/audit/shipped-anchor-resolution.sh — Family 39 of /audit.
#
# Every `§` reference in a markdown file under framework/, and in every spec's
# spec.md, plan.md and scenarios, resolves under `resolve-anchor` against
# framework/constitution.md. The spec corpus joined the subject with 067's
# scenario `shared-constitution-references-are-judged` (owner, 2026-11-11):
# once the primitive judged references on lines naming other documents, 33 in
# spec.md files, 12 under framework/ and 128 in plans and scenarios matched no
# section, unseen by every check, and the owner chose to fix them all and gate
# the corpus so they cannot accumulate again.
#
# An adopter ran that check by hand over its installed
# `.claude/commands/ductus.md` against `.ductus/constitution.md`, because a
# decision it had stored named the check, and got six unresolved anchors it
# could not fix: the file is framework-managed, so the only repair is a ductus
# release. At the time the same file carried seventeen here, one of them added
# by the release two days earlier, and every family in this suite was green.
# `/{project}:analyze` runs `resolve-anchor` over the targeted spec alone, and
# nothing in this repository ran it over what ductus ships. That is the gap:
# the check existed, adopters could run it, and the only place its findings
# could be repaired never asked.
#
# THE SUBJECT IS framework/, WHOLE, ENUMERATED FROM GIT. Every file under it
# ships in the release archive a `/ductus` run extracts; the installed ones are
# a subset. Enumerating from `git ls-files` rather than from the manifest keeps
# the archive-half files in scope — `ductus-procedure.md` and the migration
# bodies, which a host reads during a run without installing — and they carried
# twenty of the references that did not resolve. `govern.md`, the stub
# pre-rename installs still fetch (049's AC14), is included: it ships in its
# own right.
#
# THE CHECK IS THE PRIMITIVE AND THIS IS THE ENTRY POINT — the Family 30 shape.
# A second anchor resolver here would drift from the one an adopter runs, and
# the report this family answers is about that one. So its limits are the
# primitive's, inherited rather than restated as policy: another document is
# recognised only by a filename or link on the same line, a line naming
# documents the Shared Files manifest does not map qualifies every `§` on it
# (a line naming exactly one mapped document, or an explicit pair, is judged
# as cross-document instead), and a reference meant for another file can
# resolve against a same-named local heading. The scenarios state each.
#
# Every judged reference can come back unresolved, and each is a finding: a
# `markers` one, a `cross-document` one, and since 067's
# `shared-constitution-references-are-judged` a `qualified` one, judged against
# the readable documents its line names, the citing file's headings and the
# markers. A reference the primitive could not judge carries `unjudged`:
# `anchor-target-unreadable` (a named document exists but could not be read) is
# a finding here, since in this repository it is a defect; and
# `anchor-target-unjudgeable` (only absent documents named, or a non-markdown
# file) is counted on stderr. `cross-document` (spec 071) is a
# pointer into a document the Shared Files manifest ships, judged against
# that document's framework source. Two shapes reach it: an explicit pair, a
# command step's **§X** in `.ductus/reference/<command>.md`, judged against
# that document's headings alone whatever else its line names; or any `§` on
# a line naming exactly one mapped document, which a heading in this file or
# a constitution marker also resolves. The counts go to stderr so a clean
# exit says what it examined.
#
# Past `[artifacts] read-size-bytes` the primitive moves `references` and
# `unresolved` to the file its `lists-file` names, relative to the repository
# root where this family runs (067 task 35, BE-PAYLOAD-001). The loop reads
# them there, and a file it cannot read, or one lacking a list, is a
# `(precondition)` finding saying that file's references were not checked,
# never an empty result.
#
# An empty enumeration, an unreachable runtime, a spec corpus the runtime could
# not list, and a file whose result could not be read or parsed are each
# findings. A family that examined nothing must
# not exit like one that examined everything.
#
# Bash 3.2 compatible (macOS system bash). The runtime emits JSON, so the loop
# computes in python3 and renders tab-separated records the shell feeds to
# `emit` — the convention ./README.md records for the families that compute in
# python.

set -uo pipefail
# shellcheck source-path=SCRIPTDIR source=lib.sh
. "$(dirname "${BASH_SOURCE[0]}")/lib.sh" || exit 1
audit_family shipped-anchors

MARKERS="framework/constitution.md"
SELF="scripts/audit/shipped-anchor-resolution.sh"

# git's pathspec `*` crosses `/`, so `framework/*.md` reaches every depth. The
# spec corpus is each feature's spec.md, plan.md and scenarios, its directories
# the runtime's own (`spec_corpus`), so this family carries no copy of the
# directory-membership rule and reads a branch-scoped or four-digit spec as it
# reads every other (spec 051, AC5 and AC15).
bin="$(ductus_bin)"
spec_paths=()
corpus_unread=0
if [ -n "$bin" ]; then
  if corpus="$(spec_corpus "$bin")"; then
    while IFS="$(printf '\t')" read -r slug _; do
      if [ -n "$slug" ]; then
        spec_paths+=("specs/$slug/spec.md" "specs/$slug/plan.md" "specs/$slug/scenarios/*.md")
      fi
    done <<< "$corpus"
  else
    corpus_unread=1
  fi
fi
files="$(git ls-files 'framework/*.md' ${spec_paths[@]+"${spec_paths[@]}"} 2> /dev/null)"
if [ "$corpus_unread" -eq 1 ]; then
  emit "$SELF" \
    "the runtime's dashboard gave no readable spec corpus, so no § reference in the spec corpus was resolved" \
    "run '$bin dashboard' by hand and resolve the failure"
fi
count="$(printf '%s\n' "$files" | grep -c '[^[:space:]]')"
examined=0
refs=0
qualified=0
intra=0
marker_refs=0
cross=0
unjudgeable=0
unreadable=0

if [ "$count" -eq 0 ]; then
  emit "framework/" \
    "no tracked markdown file under framework/ or the spec corpus was enumerated — no § reference was resolved" \
    "confirm git is available and this is a ductus checkout; an empty subject is not a clean one"
elif [ ! -f "$MARKERS" ]; then
  emit "$MARKERS" \
    "the constitution is missing, so no § reference has markers to resolve against" \
    "restore $MARKERS"
else
  if [ -z "$bin" ]; then
    emit "$SELF" \
      "no ductus runtime reachable — anchor resolution over framework/ and the spec corpus did not run" \
      "build the runtime (cargo build --release --manifest-path runtime/Cargo.toml) or run /ductus to acquire the pinned binary"
  else
    records="$(printf '%s\n' "$files" | python3 -c '
import json, os, re, subprocess, sys

PAIR = re.compile(r"\*\*§([^*]+)\*\* in `([^`]+)`")
WORD = re.compile(r"[A-Za-z][A-Za-z0-9_-]*")


def pair_document(path, number, anchor):
    # The document an unresolved reference names as an explicit pair, when
    # every reference on its line beginning with this anchor is a pair into
    # one document; else empty. The runtime reports only the anchor first
    # word and the line, so the pair is re-read from the line text.
    try:
        with open(path, encoding="utf-8", errors="replace") as handle:
            line = handle.read().splitlines()[int(number) - 1]
    except (OSError, ValueError, IndexError):
        return ""
    in_pairs = {}
    for match in PAIR.finditer(line):
        word = WORD.match(match.group(1))
        if word and word.group(0) == anchor:
            in_pairs[match.start() + 2] = match.group(2)
    every = [m.start() for m in re.finditer("§" + re.escape(anchor) + "(?![A-Za-z0-9_-])", line)]
    documents = set(in_pairs.get(at) for at in every)
    if every and len(documents) == 1 and None not in documents:
        return documents.pop()
    return ""


binary, markers = sys.argv[1], sys.argv[2]
examined = refs = qualified = intra = marker_refs = cross = unjudgeable = unreadable = 0
repo = os.path.realpath(".")
for path in (line.strip() for line in sys.stdin):
    if not path:
        continue
    # A tracked symbolic link resolving outside the repository is reported and
    # never opened, here or by the runtime (026 plan, BE-INPUT-004).
    if os.path.commonpath([repo, os.path.realpath(path)]) != repo:
        print("outside\t%s" % path)
        continue
    try:
        run = subprocess.run(
            [binary, "resolve-anchor", "--path", path, "--markers-path", markers],
            capture_output=True, text=True, timeout=60,
        )
    except (OSError, subprocess.TimeoutExpired) as err:
        print("unexamined\t%s\t%s" % (path, type(err).__name__))
        continue
    if run.returncode != 0:
        lines = run.stderr.strip().splitlines() or ["exit %d" % run.returncode]
        print("unexamined\t%s\t%s" % (path, lines[-1].replace("\t", " ")))
        continue
    try:
        data = json.loads(run.stdout[run.stdout.find("{"):])
    except (ValueError, TypeError):
        print("unexamined\t%s\tunparseable result" % path)
        continue
    # Past [artifacts] read-size-bytes the lists are in the file lists-file
    # names (067 task 35): read them there, or say nothing was checked. A list
    # the file lacks would read as none found, so it halts too.
    if isinstance(data, dict) and data.get("form") == "file":
        try:
            with open(data["lists-file"], encoding="utf-8") as handle:
                lists = json.load(handle)
            missing = [key for key in ("references", "unresolved") if not isinstance(lists.get(key), list)]
            if missing:
                raise ValueError("it holds no %s list" % ", ".join(missing))
            data.update(lists)
        except (AttributeError, KeyError, TypeError, OSError, ValueError) as err:
            print("precondition\t%s\t%s" % (path, str(err).replace("\t", " ")))
            continue
    try:
        references = data["references"]
    except (KeyError, TypeError):
        print("unexamined\t%s\tunparseable result" % path)
        continue
    examined += 1
    for ref in references:
        refs += 1
        kind = ref.get("kind")
        unjudged = ref.get("unjudged")
        if unjudged == "anchor-target-unjudgeable":
            unjudgeable += 1
        elif unjudged == "anchor-target-unreadable":
            unreadable += 1
            print("unreadable\t%s:%s\t%s" % (path, ref.get("line", ""), ref.get("anchor", "")))
        if kind == "qualified":
            qualified += 1
            if not unjudged and not ref.get("resolved"):
                print("unresolved-qualified\t%s:%s\t%s" % (path, ref.get("line", ""), ref.get("anchor", "")))
        elif kind == "intra-document":
            intra += 1
        elif kind == "cross-document":
            cross += 1
            if not ref.get("resolved"):
                anchor = ref.get("anchor", "")
                document = pair_document(path, ref.get("line", 0), anchor)
                print("unresolved-cross\t%s:%s\t%s\t%s" % (path, ref.get("line", ""), anchor, document))
        else:
            marker_refs += 1
            if not ref.get("resolved"):
                print("unresolved\t%s:%s\t%s" % (path, ref.get("line", ""), ref.get("anchor", "")))
print("counts\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d" % (examined, refs, qualified, intra, marker_refs, cross, unjudgeable, unreadable))
' "$bin" "$MARKERS")"

    while IFS=$'\t' read -r kind f1 f2 f3 f4 f5 f6 f7 f8; do
      case "$kind" in
        unresolved)
          case "$f1" in
            framework/*) why="resolve-anchor reports it to anyone who runs the check over what ductus ships, and only a ductus release repairs it" ;;
            *) why="a reader following it finds no such section" ;;
          esac
          emit "$f1" \
            "the § reference beginning \`§$f2\` names no heading in this file and no marker in $MARKERS — $why" \
            "spell a local heading as it reads, name the other markdown document on the same line, or drop the § for a section of a non-markdown document"
          ;;
        unresolved-cross)
          # The runtime reports only the anchor's first word, so the message
          # says where the reference begins rather than quoting a name it
          # may have cut. A pair whose document the line text yields names
          # it; otherwise the message holds for either shape.
          if [ -n "$f3" ]; then
            what="is written as a pair into \`$f3\` and names none of its headings — a pair is judged against that document alone"
          else
            what="names no heading of the shipped document it points into (a pair is judged against that document alone; otherwise a heading in this file or a marker in $MARKERS would also resolve it)"
          fi
          emit "$f1" \
            "the § reference beginning \`§$f2\` $what" \
            "spell the target section's heading in full, as it reads in the framework source the Shared Files manifest maps that document to"
          ;;
        outside)
          emit "$f1" \
            "tracked markdown file resolves outside the repository, so it was not read and its § references were not examined" \
            "replace the symbolic link with the file, or untrack it"
          ;;
        unresolved-qualified)
          emit "$f1" \
            "the § reference beginning \`§$f2\` names no heading of a document its line names, no heading in this file and no marker in $MARKERS" \
            "spell the target section's heading in full, name the document it is in on the same line, write it as a **§Heading** in \`path\` pair, or drop the § where the section no longer exists"
          ;;
        unreadable)
          emit "$f1" \
            "the § reference beginning \`§$f2\` names a document that exists but could not be read, so it was not judged" \
            "make the named document readable, or correct the path the line names"
          ;;
        precondition)
          emit "(precondition)" \
            "resolve-anchor moved its lists to a file that could not be read ($f2), so no § reference in $f1 was checked" \
            "run '$bin resolve-anchor --path $f1 --markers-path $MARKERS' by hand and read the file its lists-file names"
          ;;
        unexamined)
          emit "$f1" \
            "resolve-anchor produced no usable result for this file ($f2) — its § references were not examined" \
            "run '$bin resolve-anchor --path $f1 --markers-path $MARKERS' by hand and resolve the failure"
          ;;
        counts)
          examined="$f1"
          refs="$f2"
          qualified="$f3"
          intra="$f4"
          marker_refs="$f5"
          cross="$f6"
          unjudgeable="$f7"
          unreadable="$f8"
          ;;
      esac
    done <<< "$records"

    if [ "$examined" -eq 0 ]; then
      emit "$SELF" \
        "resolve-anchor examined none of the $count enumerated file(s) — the subject was not checked, not clean" \
        "run the primitive by hand over one framework file and inspect its output"
    fi
  fi
fi

echo "shipped-anchors: ${examined} of ${count} framework/ and spec-corpus markdown file(s) examined; ${refs} § reference(s) — ${marker_refs} against constitution markers, ${cross} cross-document (judged against a shipped document's source), ${intra} intra-document, ${qualified} qualified (judged against the documents their lines name); ${unjudgeable} not judgeable by construction, ${unreadable} naming an unreadable document" >&2

exit "$drift"
