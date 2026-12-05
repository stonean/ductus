//! `read-spec` — parse spec frontmatter and body sections.

use std::path::Path;

use crate::primitives::{
    PrimitiveError, Result, SkipScanner, checkbox, list_scenario_files, parse_atx_heading,
    read_text, rel_path, section_line_indices, split_frontmatter,
};
use crate::schema::paths;
use crate::schema::primitives::{
    AcceptanceCriterion, Frontmatter, ListsForm, OpenQuestion, ReadSpecArgs, ReadSpecResult,
    ReviewBlock, ScenarioOpenQuestion, SpecSection,
};

/// Execute the `read-spec` primitive: [`compute`], returned inline while it
/// fits `[artifacts] read-size-bytes`, and past it with its five lists in the
/// file it names and only their counts inline (`bounded_lists::place`; spec
/// 080, AC7).
///
/// # Errors
///
/// Every error [`compute`] returns, and those `bounded_lists::place` returns
/// for a malformed read size or a list file that cannot be written.
pub fn run(args: &ReadSpecArgs, repo: &Path) -> Result<ReadSpecResult> {
    let spec = compute(args, repo)?;
    let lists = serde_json::json!({
        "sections": spec.sections,
        "acceptance-criteria": spec.acceptance_criteria,
        "open-questions": spec.open_questions,
        "scenario-open-questions": spec.scenario_open_questions,
        "scenario-files-unreadable": spec.scenario_files_unreadable,
    });
    let unreadable = spec.scenario_files_unreadable;
    let mut result = ReadSpecResult {
        frontmatter: spec.frontmatter,
        sections_count: spec.sections.len(),
        sections: Some(spec.sections),
        acceptance_criteria_count: spec.acceptance_criteria.len(),
        acceptance_criteria: Some(spec.acceptance_criteria),
        open_questions_count: spec.open_questions.len(),
        open_questions: Some(spec.open_questions),
        scenario_open_questions_count: spec.scenario_open_questions.len(),
        scenario_open_questions: Some(spec.scenario_open_questions),
        scenario_files_unreadable_count: unreadable.len(),
        scenario_files_unreadable: (!unreadable.is_empty()).then_some(unreadable),
        path: spec.path,
        form: ListsForm::Inline,
        lists_file: None,
    };
    if let Some(file) =
        super::bounded_lists::place(repo, "read-spec", &args.feature, &result, &lists)?
    {
        result.form = ListsForm::File;
        result.sections = None;
        result.acceptance_criteria = None;
        result.open_questions = None;
        result.scenario_open_questions = None;
        result.scenario_files_unreadable = None;
        result.lists_file = Some(file);
    }
    Ok(result)
}

/// A spec read whole: what `read-spec` returns, before its result is
/// bounded, with the review record beside it. Each other field is
/// [`ReadSpecResult`]'s of the same name.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct SpecRead {
    pub(crate) frontmatter: Frontmatter,
    /// The review record, read from `review.md`, for `check-artifacts`' drift
    /// family. `read-spec`'s result does not carry it (spec 080's plan).
    pub(crate) review: Option<ReviewBlock>,
    /// `true` when `review.md` exists but its record would not parse, which
    /// `review` alone cannot tell from an absent file; `check-artifacts`
    /// records it as an unreadable artifact. `read-spec`'s result does not
    /// carry it.
    pub(crate) review_unreadable: bool,
    pub(crate) sections: Vec<SpecSection>,
    pub(crate) acceptance_criteria: Vec<AcceptanceCriterion>,
    pub(crate) open_questions: Vec<OpenQuestion>,
    pub(crate) scenario_open_questions: Vec<ScenarioOpenQuestion>,
    pub(crate) scenario_files_unreadable: Vec<String>,
    /// The path of each entry in `scenario_files_unreadable`, in its order
    /// ([`ScenarioQuestionScan::unreadable_paths`]), for `check-artifacts`
    /// to record; `read-spec`'s result does not carry it.
    pub(crate) scenario_unreadable_paths: Vec<std::path::PathBuf>,
    pub(crate) path: String,
}

/// Read the spec, every list whole. A caller in the runtime reads this,
/// never the bounded result.
///
/// # Errors
///
/// Returns [`PrimitiveError::FeatureNotFound`] when `specs/<feature>/` does
/// not exist, [`PrimitiveError::Io`] on filesystem failures,
/// [`PrimitiveError::MissingFrontmatter`] when the spec lacks `---` fences,
/// [`PrimitiveError::UnclosedFrontmatter`] when its block never closes,
/// [`PrimitiveError::InvalidPath`] when the feature escapes the spec root or
/// runs through a link leaving the project, [`PrimitiveError::InvalidSpecsRoot`]
/// or [`PrimitiveError::Toml`] when the project config is malformed, or
/// [`PrimitiveError::Yaml`] when the frontmatter is not valid YAML.
pub(crate) fn compute(args: &ReadSpecArgs, repo: &Path) -> Result<SpecRead> {
    let root = paths::Paths::load(repo)?.specs_root;
    super::validate_feature_argument(repo, &root, &args.feature)?;
    read_checked(args, repo, &root)
}

/// [`compute`] without its walk of the feature directory, for a caller that
/// has checked the feature argument itself and found the links that leave the
/// project: `check-artifacts`, which skips a linked file instead of refusing
/// the call (spec 067, scenario `sibling-symlink-trust-boundary`) and reads
/// its spec here through [`read_checked_unlinked`].
///
/// # Errors
///
/// As [`compute`], less the walk's refusal.
pub(crate) fn read_checked(args: &ReadSpecArgs, repo: &Path, root: &str) -> Result<SpecRead> {
    read_checked_unlinked(args, repo, root, &|_| false)
}

/// [`read_checked`] that opens no file `covered` names: `check-artifacts`
/// passes the links that leave the project, so a scenario or the review record
/// behind one is left unread (it records each as a skip) rather than read
/// through. `spec.md` itself is the caller's to check first.
pub(crate) fn read_checked_unlinked(
    args: &ReadSpecArgs,
    repo: &Path,
    root: &str,
    covered: &dyn Fn(&Path) -> bool,
) -> Result<SpecRead> {
    let feature_dir = repo.join(root).join(&args.feature);
    if !feature_dir.is_dir() {
        return Err(PrimitiveError::FeatureNotFound {
            root: root.to_string(),
            feature: args.feature.clone(),
        });
    }
    let spec_path = feature_dir.join("spec.md");
    let content = read_text(&spec_path)?;
    let (fm_text, body) = split_frontmatter(&content, &spec_path)?;
    let frontmatter: Frontmatter =
        serde_norway::from_str(fm_text).map_err(|source| PrimitiveError::Yaml {
            path: spec_path.clone(),
            source,
        })?;

    let sections = parse_sections(body, args.include_body);
    let acceptance_criteria = parse_checkboxes(body, "Acceptance Criteria");
    let open_questions = parse_open_questions(body, "Open Questions");
    let scan = collect_scenario_open_questions_unlinked(&feature_dir, covered);
    let scenario_open_questions = scan.questions;
    let scenario_files_unreadable = scan.unreadable;
    let scenario_unreadable_paths = scan.unreadable_paths;

    // The review record, from the artifact that owns it (spec 057), for
    // `check-artifacts`' drift family. `review` is `None` for an absent and an
    // unreadable record alike; `review_unreadable` tells them apart.
    let (review, review_unreadable) =
        if covered(&feature_dir.join(crate::primitives::REVIEW_RECORD_FILE)) {
            (None, false)
        } else {
            match crate::primitives::load_review_record(&feature_dir) {
                crate::primitives::RecordLoad::Present(record) => (Some(record), false),
                crate::primitives::RecordLoad::Unreadable(_) => (None, true),
                crate::primitives::RecordLoad::Absent => (None, false),
            }
        };

    Ok(SpecRead {
        frontmatter,
        review,
        review_unreadable,
        sections,
        acceptance_criteria,
        open_questions,
        scenario_open_questions,
        scenario_files_unreadable,
        scenario_unreadable_paths,
        path: rel_path(&spec_path, repo),
    })
}

/// Collect every unresolved question from this feature's `scenarios/*.md`,
/// tagged with its source scenario's slug and file name, in shared scenario
/// order.
///
/// Enumerates through [`list_scenario_files`] so the set and the order
/// match every other scenario-aware surface, and parses each file's
/// `## Open Questions` with the same [`parse_open_questions`] the spec body
/// uses — so one parser decides what counts as a question everywhere
/// (spec 046).
///
/// An absent `scenarios/` directory yields an empty scan. A scenario whose
/// file cannot be read, or that the listing could not offer (a dangling link,
/// a name that is not UTF-8), is **not** escalated into a `done`-blocking finding —
/// nothing can be proven about a file that will not parse — but it is
/// reported in [`ScenarioQuestionScan::unreadable`] rather than silently
/// dropped. Those are different obligations: the first is about blocking,
/// the second about distinguishability. Returning a bare empty list for both
/// "examined every scenario, found no questions" and "could not examine a
/// scenario" is `QUAL-CLAIM-001` — every consumer would report clean over a
/// subject it never read, and the reassuring reading is the dangerous one.
///
/// `pub(crate)`: shared with `check-review-gate`, whose completion check
/// MUST block on exactly the list this reader reports. A second, private
/// scenario-question reader could disagree with the count surfaced to the
/// user, so there is deliberately only one (spec 046).
pub(crate) fn collect_scenario_open_questions(feature_dir: &Path) -> ScenarioQuestionScan {
    collect_scenario_open_questions_unlinked(feature_dir, &|_| false)
}

/// [`collect_scenario_open_questions`] that opens no scenario `covered`
/// names, nor one beneath a covered `scenarios/`: the caller accounts for
/// each (`check-artifacts`, as a skip).
fn collect_scenario_open_questions_unlinked(
    feature_dir: &Path,
    covered: &dyn Fn(&Path) -> bool,
) -> ScenarioQuestionScan {
    let scenarios_dir = feature_dir.join("scenarios");
    // A covered `scenarios/` is never listed: listing it would open and stat
    // every entry of a directory outside the project before `covered` could
    // drop the names (`BE-INPUT-004`).
    if covered(&scenarios_dir) {
        return ScenarioQuestionScan {
            questions: Vec::new(),
            unreadable: Vec::new(),
            unreadable_paths: Vec::new(),
        };
    }
    let mut out = Vec::new();
    let mut unreadable = Vec::new();
    let mut unreadable_paths = Vec::new();
    // `list_scenario_files` lists a directory it cannot open as an empty one,
    // so a `scenarios/` that exists and refuses a listing would report zero
    // questions and zero unreadable (`QUAL-CLAIM-001`): name it. An absent
    // directory is the one genuinely empty case.
    if let Err(err) = std::fs::read_dir(&scenarios_dir)
        && err.kind() != std::io::ErrorKind::NotFound
    {
        unreadable.push("scenarios/".to_string());
        unreadable_paths.push(scenarios_dir.clone());
    }
    let listed = list_scenario_files(&scenarios_dir);
    // An entry the listing could not offer as a scenario is named unread, at
    // its own path, as a file that fails to read is; one the directory read
    // could not return has no name, so the directory is.
    for path in listed.unreadable {
        if covered(&path) {
            continue;
        }
        unreadable.push(if path == scenarios_dir {
            "scenarios/".to_string()
        } else {
            scenario_slug(&path.file_name().unwrap_or_default().to_string_lossy())
        });
        unreadable_paths.push(path);
    }
    for name in listed.files {
        let scenario_path = scenarios_dir.join(&name);
        if covered(&scenario_path) {
            continue;
        }
        let Ok(questions) = scenario_file_questions(&scenario_path, &name) else {
            unreadable.push(scenario_slug(&name));
            unreadable_paths.push(scenario_path);
            continue;
        };
        out.extend(questions);
    }
    ScenarioQuestionScan {
        questions: out,
        unreadable,
        unreadable_paths,
    }
}

/// The unresolved questions of the one scenario file at `path`, listed as
/// `name`, each tagged with its slug and file name: the parse every reader of
/// scenario questions shares, the feature's scan above and a
/// scenario-targeted `/{project}:clarify` walk (022 task 69), so both count a
/// file's questions alike (spec 046).
///
/// # Errors
///
/// [`PrimitiveError::Io`] when the file cannot be read, or is not UTF-8 text.
pub(crate) fn scenario_file_questions(
    path: &Path,
    name: &str,
) -> Result<Vec<ScenarioOpenQuestion>> {
    let content = read_text(path)?;
    // A scenario normally carries `section:` frontmatter, but a
    // hand-written one may not. Reuse the shared splitter and fall back
    // to the whole file when there is no frontmatter block — the
    // questions section is found by heading either way.
    let body = split_frontmatter(&content, path).map_or(content.as_str(), |(_, body)| body);
    let slug = scenario_slug(name);
    Ok(parse_open_questions(body, "Open Questions")
        .into_iter()
        .map(|q| ScenarioOpenQuestion {
            scenario: slug.clone(),
            file: name.to_string(),
            text: q.text,
        })
        .collect())
}

/// A scenario file name's slug: its stem, or the name itself when it has
/// none that is UTF-8: the slug `read-spec` and `/{project}:fold`'s
/// `routeFold` request both take, which `check-artifacts`' own file-stem
/// reading agrees with.
pub(crate) fn scenario_slug(name: &str) -> String {
    Path::new(name)
        .file_stem()
        .and_then(|stem| stem.to_str())
        .unwrap_or(name)
        .to_string()
}

/// The result of scanning a feature's `scenarios/` directory for open
/// questions: what was found, and what could not be examined.
///
/// The second field is the point. A scenario that cannot be read yields no
/// questions, which is indistinguishable from one that was read and carried
/// none unless the scan says so — and the states where a file will not parse
/// are disproportionately the states where something is wrong.
pub(crate) struct ScenarioQuestionScan {
    /// Unresolved questions, in shared scenario order, each tagged with its
    /// source scenario's slug and file name.
    pub(crate) questions: Vec<ScenarioOpenQuestion>,
    /// Slugs of scenario files that could not be read or that the listing
    /// could not offer (a dangling link, a name that is not UTF-8, named
    /// lossily), or `scenarios/` itself when the directory refuses a listing or
    /// an entry of it could not be returned. Never blocking — an
    /// unknown is not a defect — but always reported.
    pub(crate) unreadable: Vec<String>,
    /// The path of each entry in `unreadable`, in its order: the scenario
    /// file as the shared listing named it, or the `scenarios/` directory
    /// itself, so a reader that records the target names what could not be
    /// read rather than rebuilding it from the slug (spec 046, task 12).
    pub(crate) unreadable_paths: Vec<std::path::PathBuf>,
}

/// The distinct scenario slugs carrying questions, in the order they
/// appear — the name list every surface that reports scenario questions
/// renders.
///
/// `dedup` (not a sort-and-dedup) is correct because
/// [`collect_scenario_open_questions`] walks scenarios in shared order and
/// appends each file's questions together, so all entries for one scenario
/// are contiguous. That precondition is the reason this lives beside the
/// collector rather than being re-derived per call site: the gate, the
/// analyze finding, and the dashboard must render the same names in the
/// same order, and a change to the grouping has exactly one place to
/// follow (spec 046).
pub(crate) fn scenario_names(questions: &[ScenarioOpenQuestion]) -> Vec<&str> {
    let mut names: Vec<&str> = questions.iter().map(|q| q.scenario.as_str()).collect();
    names.dedup();
    names
}

/// Split a spec body into its `##`-and-deeper sections, in document order.
/// Headings inside fenced code blocks and HTML comments are not sections
/// ([`SkipScanner`] semantics, as for [`section_line_indices`]); those lines
/// stay in the enclosing section's body.
///
/// The single reader for the section scan, kept in one place because a
/// second splitter is a second answer to "what are this spec's sections", and
/// the two would drift on the first heading form one of them learned about.
pub(crate) fn parse_sections(body: &str, include_body: bool) -> Vec<SpecSection> {
    let mut sections: Vec<SpecSection> = Vec::new();
    let mut pending_body: Vec<&str> = Vec::new();
    let mut current: Option<(String, u8)> = None;
    let mut skip = SkipScanner::default();

    for line in body.lines() {
        // A line inside a fenced block or HTML comment is no heading, but it
        // still belongs to the enclosing section's body.
        if skip.skip(line) {
            if current.is_some() {
                pending_body.push(line);
            }
            continue;
        }
        if let Some((level, heading)) = parse_atx_heading(line)
            && level >= 2
        {
            if let Some((h, l)) = current.take() {
                sections.push(SpecSection {
                    heading: h,
                    level: l,
                    body: if include_body {
                        pending_body.join("\n").trim().to_string()
                    } else {
                        String::new()
                    },
                });
            }
            pending_body.clear();
            current = Some((heading, level));
            continue;
        }
        if current.is_some() {
            pending_body.push(line);
        }
    }
    if let Some((heading, level)) = current {
        sections.push(SpecSection {
            heading,
            level,
            body: if include_body {
                pending_body.join("\n").trim().to_string()
            } else {
                String::new()
            },
        });
    }
    sections
}

/// Parse the checkbox list under `section_heading` into criteria, walking the
/// section with comment/fence awareness
/// ([`section_line_indices`]): example checkboxes inside a template
/// guidance comment or a fenced code block are not criteria. The indexes
/// of the returned criteria form a contract with `mark-criterion`'s
/// addressing — both consume the same shared walker AND the same checkbox
/// grammar ([`checkbox::parse_checkbox_line`]), so index N here is the
/// checkbox index N flips.
///
/// A wrapped acceptance criterion spans multiple source lines: an indented
/// non-checkbox continuation line folds into the preceding criterion's
/// text (mirroring [`parse_open_questions`]) rather than being dropped
/// mid-sentence, and so does a line directly under the criterion, with no
/// blank line between, that starts no other block (a heading, list item,
/// thematic break, block quote or table row): its lazy continuation, which
/// `CommonMark` reads as part of the item. The index derivation stays keyed
/// to checkbox lines only — a continuation line never pushes a new entry —
/// so the read/mark index contract is preserved.
///
/// Kept in one place for the same reason as
/// [`parse_sections`]: it already skips comments and fenced blocks, and a
/// reconciliation that disagreed with `read-spec` about what a spec's
/// criteria *are* would classify claims the rest of the pipeline cannot see.
pub(crate) fn parse_checkboxes(body: &str, section_heading: &str) -> Vec<AcceptanceCriterion> {
    let lines: Vec<&str> = body.lines().collect();
    let mut out: Vec<AcceptanceCriterion> = Vec::new();
    // The line index of the criterion or continuation last pushed or folded,
    // so a line is "directly under" it only at the next index: a blank line, a
    // comment or a fence between them breaks the adjacency.
    let mut last: Option<usize> = None;
    for idx in section_line_indices(&lines, section_heading) {
        let line = lines[idx];
        if let Some((checked, text)) = checkbox::parse_checkbox_line(line) {
            // The label comes from the shared parser `mark-criterion` and
            // the labelling pass use, so every surface answering "what
            // label does this criterion carry?" agrees (spec 013).
            let label = checkbox::find_checkbox_line(line)
                .and_then(|(_bracket, marker_idx)| {
                    super::label_criteria::parse_label(line, marker_idx)
                })
                .map(|n| format!("AC{n}"));
            out.push(AcceptanceCriterion {
                checked,
                text,
                label,
            });
            last = Some(idx);
            continue;
        }
        // Fold a non-checkbox continuation line into the last criterion: an
        // indented one (markdown continuation lines are indented under their
        // list item), or a lazy one directly under it that starts no other
        // block. Any other non-checkbox line is ignored.
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let lazy = last.is_some_and(|previous| previous + 1 == idx)
            && parse_atx_heading(line).is_none()
            && list_item(line).is_none()
            && !is_thematic_break(trimmed)
            && !trimmed.starts_with(['>', '|']);
        if (line.starts_with([' ', '\t']) || lazy)
            && let Some(current) = out.last_mut()
        {
            current.text.push(' ');
            current.text.push_str(trimmed);
            last = Some(idx);
        }
    }
    out
}

/// Parse the list items of the named questions section into entries
/// (continuation lines fold in; the placeholder items
/// [`is_placeholder_question`] names are skipped). `pub(crate)`: shared with
/// `append-question`, whose dedup must see exactly the entries this
/// reader reports.
///
/// An entry starts at any list item — see [`list_item`] for the markers —
/// indented no deeper than the section's first entry. A deeper item is a
/// sub-item and folds into the entry above it, like any other continuation
/// line, so a question with nested options is one question. A paragraph is
/// not an entry: prose under the section is how "none" gets written, in
/// spellings no placeholder list could enumerate.
///
/// Walks [`section_line_indices`] — the comment- and fence-aware section
/// helper [`parse_checkboxes`] already uses — so the example questions a
/// freshly-scaffolded spec carries inside its template guidance comment,
/// and any question shown inside a fenced block, are not read as real
/// entries. Blank lines are still yielded by that helper, so the
/// blank-line terminator below is unaffected (spec 046).
///
/// A comment that opens and closes on one line stays *inline* per
/// [`SkipScanner`](super::SkipScanner)'s documented exemption, so a
/// standalone one-line comment after a question folds into that
/// question's text as a lazy list continuation. It adds no entry, so the
/// count this feeds is correct either way.
pub(crate) fn parse_open_questions(body: &str, section_heading: &str) -> Vec<OpenQuestion> {
    let mut out = Vec::new();
    let mut current: Option<String> = None;
    // The indentation of the section's first entry: the list's own level.
    let mut level: Option<usize> = None;
    let lines: Vec<&str> = body.lines().collect();
    for idx in section_line_indices(&lines, section_heading) {
        let trimmed = lines[idx].trim_start();
        let entry =
            list_item(lines[idx]).filter(|(indent, _)| level.is_none_or(|first| *indent <= first));
        if let Some((indent, rest)) = entry {
            level.get_or_insert(indent);
            if let Some(prev) = current.take() {
                push_question(&mut out, &prev);
            }
            current = Some(rest.trim().to_string());
        } else if !trimmed.is_empty()
            && let Some(buf) = current.as_mut()
        {
            buf.push(' ');
            buf.push_str(trimmed);
        } else if trimmed.is_empty()
            && let Some(prev) = current.take()
        {
            push_question(&mut out, &prev);
        }
    }
    if let Some(prev) = current {
        push_question(&mut out, &prev);
    }
    out
}

/// The indentation and text of a line that opens a list item, or `None`. A
/// marker is `-`, `*` or `+`, or one to nine digits followed by `.` or `)`,
/// followed by whitespace or by nothing — a bare marker opens an item whose
/// text its continuation lines supply. Emphasis at the start of a line
/// (`**Bold**`, `*None — all resolved.*`) opens nothing, since its `*` is
/// followed by text, and neither does a thematic break (`---`, `* * *`).
/// Indentation is counted in bytes, so a tab counts as one.
///
/// `append-question` strips a marker with it too, so what it writes and what
/// this reader counts agree. `mod.rs`'s `opens_list_item` is a different
/// question — where a list block starts for claim splitting, where a nested
/// marker is its own block — and keeps its own grammar.
pub(crate) fn list_item(line: &str) -> Option<(usize, &str)> {
    let rest = line.trim_start();
    let indent = line.len() - rest.len();
    if is_thematic_break(rest) {
        return None;
    }
    let after = if let Some(after) = rest.strip_prefix(['-', '*', '+']) {
        after
    } else {
        let digits = rest.bytes().take_while(u8::is_ascii_digit).count();
        if !(1..=9).contains(&digits) {
            return None;
        }
        rest[digits..].strip_prefix(['.', ')'])?
    };
    let text = if after.is_empty() {
        after
    } else {
        after.strip_prefix([' ', '\t'])?
    };
    Some((indent, text))
}

/// Whether `trimmed` is a thematic break: three or more of one of `-`, `*` or
/// `_`, optionally separated by spaces or tabs, and nothing else.
fn is_thematic_break(trimmed: &str) -> bool {
    let mut marks = trimmed.chars().filter(|c| !matches!(c, ' ' | '\t'));
    let Some(first) = marks.next() else {
        return false;
    };
    let mut count = 1;
    for mark in marks {
        if mark != first {
            return false;
        }
        count += 1;
    }
    matches!(first, '-' | '*' | '_') && count >= 3
}

/// The "no entries here" items a questions section may carry: the scaffold
/// placeholders (the spec template's, the one `create-scenario` compiles into
/// every new scenario's Open Questions, and its Resolved Questions twin) and
/// the ways an author writes "none" as a list item, the bullet form of the
/// prose spellings the reader already reads as no question (spec 046; spec 067
/// scenario `a-none-list-item-is-no-open-question`). Emphasis marks (wherever
/// they stand), a trailing period or exclamation mark and case are ignored. An item that merely begins with the word, or
/// that is a question, is a question.
fn is_placeholder_question(text: &str) -> bool {
    let bare = text
        .replace(['*', '_'], "")
        .trim()
        .trim_end_matches(['.', '!'])
        .trim()
        .to_lowercase();
    matches!(bare.as_str(), "none" | "n/a" | "none yet")
        || (bare.starts_with("none — ") && !bare.ends_with('?'))
}

fn push_question(out: &mut Vec<OpenQuestion>, text: &str) {
    let trimmed = text.trim();
    if trimmed.is_empty() || is_placeholder_question(trimmed) {
        return;
    }
    out.push(OpenQuestion {
        text: trimmed.to_string(),
    });
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    /// The review record `check-artifacts` reads is composed from the
    /// artifact that owns it (spec 057), while `read-spec`'s result carries
    /// neither record: nothing read them there, and in the file form they
    /// were what passed the read size (spec 080's plan).
    #[test]
    fn the_review_record_is_composed_and_the_result_carries_no_record() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path().join("specs/001-x");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join("spec.md"),
            "---\nstatus: done\ndependencies: []\n---\n\n# X\n",
        )
        .unwrap();
        std::fs::write(
            dir.join("review.md"),
            "---\nspec: 001-x\nlast-run: 2026-09-15T00:00:00Z\nmust-violations: 2\nblocking: true\n---\n\n# Review\n",
        )
        .unwrap();
        std::fs::write(
            dir.join("analysis.md"),
            "---\nspec: 001-x\nlast-run: 2026-09-15T01:00:00Z\nadvisory: 3\nblocking: false\n---\n\n# Analysis\n",
        )
        .unwrap();

        let args = ReadSpecArgs {
            feature: "001-x".into(),
            include_body: false,
        };
        let review = compute(&args, tmp.path())
            .unwrap()
            .review
            .expect("review record");
        assert_eq!(review.must_violations, 2);
        assert!(review.blocking);
        let result = serde_json::to_value(run(&args, tmp.path()).unwrap()).unwrap();
        assert!(result.get("review").is_none(), "{result}");
        assert!(result.get("analyze").is_none(), "{result}");
    }

    /// The file form fits the read size beside large audit records: with 474
    /// digest entries in each, the records alone pass 110,000 bytes, and none
    /// of them is in the result (spec 080, AC7).
    #[test]
    fn a_file_form_result_beside_large_records_fits_the_read_size() {
        use std::fmt::Write as _;
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path().join("specs/001-x");
        std::fs::create_dir_all(&dir).unwrap();
        let body = (0..1000).fold(String::new(), |mut out, i| {
            let _ = write!(
                out,
                "## Section {i}\n\nThe body text that fills section {i}.\n\n"
            );
            out
        });
        std::fs::write(
            dir.join("spec.md"),
            format!("---\nstatus: in-progress\ndependencies: []\n---\n\n# X\n\n{body}"),
        )
        .unwrap();
        let digest = (0..474).fold(String::new(), |mut out, i| {
            let _ = writeln!(
                out,
                "  scenarios/scenario-{i:03}-with-a-realistic-slug.md: {i:064x}"
            );
            out
        });
        std::fs::write(
            dir.join("review.md"),
            format!(
                "---\nspec: 001-x\nlast-run: 2026-11-10T00:00:00Z\nmust-violations: 0\n\
                 should-violations: 0\nlow-confidence: 0\nblocking: false\nreviewed-digest:\n\
                 {digest}---\n\n# Review\n"
            ),
        )
        .unwrap();
        std::fs::write(
            dir.join("analysis.md"),
            format!(
                "---\nspec: 001-x\nlast-run: 2026-11-10T00:00:00Z\nhard-fail: 0\n\
                 blocking-findings: 0\nadvisory: 0\nunexamined: 0\nblocking: false\n\
                 analyzed-digest:\n{digest}---\n\n# Analysis\n"
            ),
        )
        .unwrap();
        let args = ReadSpecArgs {
            feature: "001-x".into(),
            include_body: true,
        };
        let digests = compute(&args, tmp.path())
            .unwrap()
            .review
            .and_then(|review| review.reviewed_digest)
            .map(|digest| digest.len());
        assert_eq!(digests, Some(474), "the fixture's record parses");
        let result = run(&args, tmp.path()).unwrap();
        assert_eq!(result.form, ListsForm::File);
        let size = serde_json::to_vec(&result).unwrap().len();
        assert!(size <= 50_000, "a {size}-byte file-form result");
    }

    /// No artifact, no record — and no error. An unreviewed feature is a
    /// state, not a failure.
    #[test]
    fn a_feature_with_no_review_artifact_reports_none() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path().join("specs/001-x");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join("spec.md"),
            "---\nstatus: draft\ndependencies: []\n---\n\n# X\n",
        )
        .unwrap();

        let result = compute(
            &ReadSpecArgs {
                feature: "001-x".into(),
                include_body: false,
            },
            tmp.path(),
        )
        .unwrap();
        assert!(result.review.is_none());
    }

    use std::path::PathBuf;

    fn fixture_repo() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/primitives/sample-repo")
    }

    #[test]
    fn parses_basic_spec() {
        let repo = fixture_repo();
        let result = compute(
            &ReadSpecArgs {
                feature: "001-basic".into(),
                include_body: false,
            },
            &repo,
        )
        .unwrap();

        assert_eq!(result.frontmatter.status, "clarified");
        assert_eq!(result.frontmatter.dependencies, [] as [String; 0]);
        assert_eq!(result.path, "specs/001-basic/spec.md");

        let section_headings: Vec<&str> =
            result.sections.iter().map(|s| s.heading.as_str()).collect();
        assert_eq!(
            section_headings,
            vec![
                "Motivation",
                "Acceptance Criteria",
                "Open Questions",
                "Resolved Questions",
            ]
        );
        for section in &result.sections {
            assert!(
                section.body.is_empty(),
                "body skipped when include_body=false"
            );
        }

        assert_eq!(result.acceptance_criteria.len(), 3);
        assert!(!result.acceptance_criteria[0].checked);
        assert!(result.acceptance_criteria[1].checked);
        assert!(!result.acceptance_criteria[2].checked);

        assert_eq!(result.open_questions.len(), 1);
        assert!(
            result.open_questions[0]
                .text
                .starts_with("Should fixtures embed binary assets")
        );
    }

    #[test]
    fn include_body_populates_section_text() {
        let repo = fixture_repo();
        let result = compute(
            &ReadSpecArgs {
                feature: "001-basic".into(),
                include_body: true,
            },
            &repo,
        )
        .unwrap();
        let motivation = result
            .sections
            .iter()
            .find(|s| s.heading == "Motivation")
            .unwrap();
        assert!(motivation.body.contains("deterministic input"));
    }

    #[test]
    fn dependent_spec_lists_dependencies() {
        let repo = fixture_repo();
        let result = compute(
            &ReadSpecArgs {
                feature: "002-dependent".into(),
                include_body: false,
            },
            &repo,
        )
        .unwrap();
        assert_eq!(result.frontmatter.status, "planned");
        assert_eq!(result.frontmatter.dependencies, vec!["001-basic"]);
    }

    #[test]
    fn template_state_spec_reports_zero_criteria() {
        // The shipped spec template embeds example `- [ ]` checkboxes inside
        // the Acceptance Criteria guidance comment; a template-state spec
        // must report zero criteria (scenario spec-side-parser-hardening).
        let repo_root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .to_path_buf();
        let template =
            std::fs::read_to_string(repo_root.join("framework/templates/spec/spec.md")).unwrap();
        let tmp = tempfile::tempdir().unwrap();
        let feature_dir = tmp.path().join("specs/042-fresh");
        std::fs::create_dir_all(&feature_dir).unwrap();
        std::fs::write(feature_dir.join("spec.md"), template).unwrap();

        let result = compute(
            &ReadSpecArgs {
                feature: "042-fresh".into(),
                include_body: false,
            },
            tmp.path(),
        )
        .unwrap();
        assert!(
            result.acceptance_criteria.is_empty(),
            "template guidance-comment checkboxes counted as criteria: {:?}",
            result.acceptance_criteria
        );
    }

    #[test]
    fn headings_inside_fences_and_comments_are_not_sections() {
        let body = "# T\n\n## Real\n\nintro\n```text\n## Fenced\n```\n<!--\n## Commented\n-->\ntail\n\n## Next\n\nend\n";
        let sections = parse_sections(body, true);
        let headings: Vec<&str> = sections.iter().map(|s| s.heading.as_str()).collect();
        assert_eq!(headings, vec!["Real", "Next"]);
        let real = &sections[0].body;
        assert!(real.contains("## Fenced"), "{real}");
        assert!(real.contains("## Commented"), "{real}");
        assert!(real.ends_with("tail"), "{real}");
    }

    #[test]
    fn criteria_inside_comments_and_fences_are_skipped() {
        let tmp = tempfile::tempdir().unwrap();
        let feature_dir = tmp.path().join("specs/042-fresh");
        std::fs::create_dir_all(&feature_dir).unwrap();
        let spec = "---\nstatus: draft\ndependencies: []\n---\n\n# T\n\n\
                    ## Acceptance Criteria\n\n\
                    <!--\n- [ ] Example inside comment\n-->\n\
                    - [ ] Real criterion.\n\
                    ```text\n- [ ] Example inside fence\n```\n\
                    - [x] Second real criterion.\n";
        std::fs::write(feature_dir.join("spec.md"), spec).unwrap();

        let result = compute(
            &ReadSpecArgs {
                feature: "042-fresh".into(),
                include_body: false,
            },
            tmp.path(),
        )
        .unwrap();
        let texts: Vec<&str> = result
            .acceptance_criteria
            .iter()
            .map(|c| c.text.as_str())
            .collect();
        assert_eq!(texts, vec!["Real criterion.", "Second real criterion."]);
        assert!(!result.acceptance_criteria[0].checked);
        assert!(result.acceptance_criteria[1].checked);
    }

    #[test]
    fn folds_wrapped_continuation_into_criterion_text() {
        // A multi-line acceptance criterion must reach verifyCriteria whole,
        // not truncated mid-sentence. The index contract is preserved: the
        // wrapped criterion is still one entry at its checkbox index.
        let tmp = tempfile::tempdir().unwrap();
        let feature_dir = tmp.path().join("specs/042-fresh");
        std::fs::create_dir_all(&feature_dir).unwrap();
        let spec = "---\nstatus: draft\ndependencies: []\n---\n\n# T\n\n\
                    ## Acceptance Criteria\n\n\
                    - [ ] A criterion that wraps across\n  two source lines.\n\
                    - [x] A single-line criterion.\n";
        std::fs::write(feature_dir.join("spec.md"), spec).unwrap();

        let result = compute(
            &ReadSpecArgs {
                feature: "042-fresh".into(),
                include_body: false,
            },
            tmp.path(),
        )
        .unwrap();
        let texts: Vec<&str> = result
            .acceptance_criteria
            .iter()
            .map(|c| c.text.as_str())
            .collect();
        assert_eq!(
            texts,
            vec![
                "A criterion that wraps across two source lines.",
                "A single-line criterion.",
            ]
        );
        assert_eq!(
            result.acceptance_criteria.len(),
            2,
            "wrap must not add an entry"
        );
        assert!(!result.acceptance_criteria[0].checked);
        assert!(result.acceptance_criteria[1].checked);
    }

    /// A criterion's text and checked flag, in order, as `read-spec` reports them.
    fn criteria_of(section: &str) -> Vec<(bool, String)> {
        let body = format!("# T\n\n## Acceptance Criteria\n\n{section}");
        parse_checkboxes(&body, "Acceptance Criteria")
            .into_iter()
            .map(|c| (c.checked, c.text))
            .collect()
    }

    #[test]
    fn a_lazy_continuation_line_folds_into_its_criterion() {
        let found = criteria_of("- [x] AC1: The thing must\nreturn 200 on success.\n- [ ] Next.\n");
        assert_eq!(
            found,
            vec![
                (
                    true,
                    "AC1: The thing must return 200 on success.".to_string()
                ),
                (false, "Next.".to_string()),
            ]
        );
    }

    #[test]
    fn a_line_after_a_blank_or_a_list_item_is_not_a_continuation() {
        for (section, text) in [
            ("- [ ] One.\n\nstray prose\n", "One."),
            ("- [ ] One.\n- a list item\n", "One."),
            ("- [ ] One.\n> a quote\n", "One."),
            ("- [ ] One.\n| a | row |\n", "One."),
            ("- [ ] One.\n---\n", "One."),
            ("- [ ] One.\n### Sub\n", "One."),
            ("- [ ] One.\n<!--\nhidden\n-->\nstray prose\n", "One."),
        ] {
            assert_eq!(
                criteria_of(section),
                vec![(false, text.to_string())],
                "{section:?}"
            );
        }
    }

    #[test]
    fn a_continuation_never_adds_an_entry_so_the_mark_index_holds() {
        let found = criteria_of(
            "- [ ] A,\nwrapped lazily\nand again\n  and indented.\n- [x] B.\n- [ ] C.\n",
        );
        let checked: Vec<bool> = found.iter().map(|(c, _)| *c).collect();
        assert_eq!(checked, vec![false, true, false]);
        assert_eq!(found[0].1, "A, wrapped lazily and again and indented.");
    }

    #[test]
    fn missing_feature_errors() {
        let repo = fixture_repo();
        let err = run(
            &ReadSpecArgs {
                feature: "999-nonexistent".into(),
                include_body: false,
            },
            &repo,
        )
        .unwrap_err();
        assert!(matches!(err, PrimitiveError::FeatureNotFound { .. }));
    }

    #[test]
    fn commented_out_example_questions_are_not_counted() {
        // The shipped spec template carries its example questions inside an
        // HTML comment. A freshly-scaffolded spec must report zero open
        // questions — before spec 046 the non-comment-aware walker read all
        // three as real, so every new spec looked like it had questions.
        let body = "\
## Open Questions

<!-- Uncertainties, unresolved decisions, and areas needing investigation.

- Should rate limits be configurable per tenant or fixed globally?
- What is the retention policy for audit log entries?
- What happens when the sessions table grows unbounded?

     When a question is resolved, move it to a \"Resolved Questions\" section.
-->
";
        assert_eq!(
            parse_open_questions(body, "Open Questions"),
            [] as [OpenQuestion; 0]
        );
    }

    #[test]
    fn fenced_questions_are_not_counted() {
        let body = "\
## Open Questions

```markdown
- A question shown as an example, not asked
```

- A real question
";
        let questions = parse_open_questions(body, "Open Questions");
        assert_eq!(questions.len(), 1);
        assert_eq!(questions[0].text, "A real question");
    }

    #[test]
    fn single_line_comment_after_a_question_does_not_change_the_count() {
        // A comment opening and closing on one line is *inline* by
        // SkipScanner's documented exemption — the line is not skipped, so
        // its surrounding markdown survives (that exemption is what keeps
        // `- [ ] criterion <!-- note -->` intact). A standalone one-line
        // comment after a question therefore folds into that question's
        // text as a lazy list continuation. The entry count — the value the
        // spec 046 completion gate reads — is unaffected, which is the
        // contract that matters here.
        let body = "\
## Open Questions

- A real question
<!-- an authoring note -->
";
        let questions = parse_open_questions(body, "Open Questions");
        assert_eq!(questions.len(), 1, "count must not gain a phantom entry");
        assert!(questions[0].text.starts_with("A real question"));
    }

    #[test]
    fn a_none_list_item_is_no_open_question() {
        for none in [
            "None",
            "None.",
            "**None**",
            "N/A",
            "n/a.",
            "None — all resolved during clarification",
            "**None** — all resolved during clarification",
            "None!",
        ] {
            let body = format!("## Open Questions\n\n- {none}\n");
            assert!(
                parse_open_questions(&body, "Open Questions").is_empty(),
                "not skipped: {none}"
            );
        }
    }

    #[test]
    fn a_question_starting_with_none_is_still_a_question() {
        for question in [
            "None of the queues cover retries?",
            "None — which queue covers retries?",
            "Nothing",
        ] {
            let body = format!("## Open Questions\n\n- {question}\n");
            assert_eq!(
                parse_open_questions(&body, "Open Questions").len(),
                1,
                "skipped: {question}"
            );
        }
    }

    #[test]
    fn a_scenario_whose_open_questions_is_a_none_item_has_no_question() {
        let dir = tempfile::tempdir().unwrap();
        let scenarios = dir.path().join("scenarios");
        std::fs::create_dir_all(&scenarios).unwrap();
        std::fs::write(
            scenarios.join("s.md"),
            "---\nsection: \"X\"\n---\n\n# S\n\n## Open Questions\n\n- None\n",
        )
        .unwrap();
        let scan = collect_scenario_open_questions(dir.path());
        assert!(scan.questions.is_empty() && scan.unreadable.is_empty());
    }

    #[test]
    fn every_placeholder_is_skipped_even_as_a_bullet() {
        for placeholder in [
            "*None — all resolved.*",
            "*None — captured during scenario authoring.*",
            "*None yet.*",
        ] {
            let plain = format!("## Open Questions\n\n{placeholder}\n");
            assert!(
                parse_open_questions(&plain, "Open Questions").is_empty(),
                "bare placeholder not skipped: {placeholder}"
            );

            let bulleted = format!("## Open Questions\n\n- {placeholder}\n");
            assert!(
                parse_open_questions(&bulleted, "Open Questions").is_empty(),
                "bulleted placeholder not skipped: {placeholder}"
            );
        }
    }

    #[test]
    fn wrapped_question_still_folds_its_continuation() {
        // The blank-line terminator and continuation folding must survive
        // the switch to the comment-aware walker.
        let body = "\
## Open Questions

- A question that wraps
  onto a second line

- A second question
";
        let questions = parse_open_questions(body, "Open Questions");
        assert_eq!(questions.len(), 2);
        assert_eq!(
            questions[0].text,
            "A question that wraps onto a second line"
        );
        assert_eq!(questions[1].text, "A second question");
    }

    // --- the list grammar (022 scenario open-questions-are-any-list-item) --

    #[test]
    fn every_list_marker_starts_an_entry() {
        for (marker_a, marker_b) in [("1.", "2."), ("1)", "2)"), ("*", "*"), ("+", "+")] {
            let body = format!(
                "## Open Questions\n\n{marker_a} A first question\n{marker_b} A second question\n"
            );
            let questions = parse_open_questions(&body, "Open Questions");
            let texts: Vec<&str> = questions.iter().map(|q| q.text.as_str()).collect();
            assert_eq!(
                texts,
                ["A first question", "A second question"],
                "marker {marker_a}"
            );
        }
    }

    #[test]
    fn a_nested_item_folds_into_the_question_above_it() {
        let body = "\
## Open Questions

1. Which store?
   - option a
   - option b
2. Which cache?
";
        let questions = parse_open_questions(body, "Open Questions");
        let texts: Vec<&str> = questions.iter().map(|q| q.text.as_str()).collect();
        assert_eq!(
            texts,
            ["Which store? - option a - option b", "Which cache?"]
        );
    }

    #[test]
    fn a_nested_item_after_a_blank_line_adds_no_entry() {
        let body = "\
## Open Questions

- Which store?

  - option a
";
        let questions = parse_open_questions(body, "Open Questions");
        assert_eq!(questions.len(), 1, "{questions:?}");
        assert_eq!(questions[0].text, "Which store?");
    }

    #[test]
    fn a_list_indented_as_a_whole_reads_as_unindented() {
        let body = "## Open Questions\n\n  - A first question\n  - A second question\n";
        assert_eq!(parse_open_questions(body, "Open Questions").len(), 2);
    }

    #[test]
    fn a_thematic_break_is_not_a_question() {
        let body = "## Open Questions\n\n- A question\n\n* * *\n\n- - -\n\n- Another\n";
        let questions = parse_open_questions(body, "Open Questions");
        let texts: Vec<&str> = questions.iter().map(|q| q.text.as_str()).collect();
        assert_eq!(texts, ["A question", "Another"]);
    }

    #[test]
    fn a_bare_marker_takes_its_text_from_the_next_line() {
        let body = "## Open Questions\n\n1.\n   Which store?\n2. Which cache?\n";
        let questions = parse_open_questions(body, "Open Questions");
        let texts: Vec<&str> = questions.iter().map(|q| q.text.as_str()).collect();
        assert_eq!(texts, ["Which store?", "Which cache?"]);
    }

    #[test]
    fn markers_may_mix_in_one_section() {
        // A numbered list with a `-` appended by `append-question`.
        let body =
            "## Open Questions\n\n1. Which store?\n2) Which cache?\n- Which queue?\n* Which log?\n";
        assert_eq!(parse_open_questions(body, "Open Questions").len(), 4);
    }

    #[test]
    fn an_ordered_marker_has_at_most_nine_digits() {
        let body = "## Open Questions\n\n123456789. Nine digits\n1234567890. Ten digits\n";
        let questions = parse_open_questions(body, "Open Questions");
        let texts: Vec<&str> = questions.iter().map(|q| q.text.as_str()).collect();
        // The ten-digit line is no marker, so it continues the entry above.
        assert_eq!(texts, ["Nine digits 1234567890. Ten digits"]);
    }

    #[test]
    fn emphasis_at_the_start_of_a_line_is_not_a_marker() {
        let body = "## Open Questions\n\n**Not a question**\n\n- A question\n";
        let questions = parse_open_questions(body, "Open Questions");
        let texts: Vec<&str> = questions.iter().map(|q| q.text.as_str()).collect();
        assert_eq!(texts, ["A question"]);
    }

    /// Build a throwaway repo with one feature, optionally seeding
    /// `scenarios/` files as `(filename, contents)` pairs. Kept local to
    /// these tests so the shared `sample-repo` fixture — which several
    /// other primitives enumerate — gains no new feature directory.
    fn seed_feature(spec_body: &str, scenarios: &[(&str, &str)]) -> tempfile::TempDir {
        let tmp = tempfile::tempdir().unwrap();
        let feature = tmp.path().join("specs/046-probe");
        std::fs::create_dir_all(&feature).unwrap();
        std::fs::write(feature.join("spec.md"), spec_body).unwrap();
        if !scenarios.is_empty() {
            let dir = feature.join("scenarios");
            std::fs::create_dir_all(&dir).unwrap();
            for (name, body) in scenarios {
                std::fs::write(dir.join(name), body).unwrap();
            }
        }
        tmp
    }

    fn probe(tmp: &tempfile::TempDir) -> SpecRead {
        compute(
            &ReadSpecArgs {
                feature: "046-probe".into(),
                include_body: false,
            },
            tmp.path(),
        )
        .unwrap()
    }

    const SPEC_NO_QUESTIONS: &str = "\
---
status: in-progress
dependencies: []
---

# 046 — Probe

## Open Questions

*None — all resolved.*
";

    #[test]
    fn an_unreadable_scenario_is_reported_rather_than_read_as_clean() {
        // The QUAL-CLAIM-001 case: a scenario that cannot be read yields no
        // questions, which without this field is indistinguishable from a
        // scenario that was read and carried none. Invalid UTF-8 is the
        // reachable form of unreadable.
        let tmp = seed_feature(SPEC_NO_QUESTIONS, &[]);
        let dir = tmp.path().join("specs/046-probe/scenarios");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("broken.md"), [0xff, 0xfe, 0xfd]).unwrap();
        std::fs::write(
            dir.join("fine.md"),
            "---\nsection: Behavior\n---\n\n# Fine\n\n## Open Questions\n\n*None — all resolved.*\n",
        )
        .unwrap();

        let result = probe(&tmp);
        assert!(
            result.scenario_open_questions.is_empty(),
            "an unreadable scenario contributes no questions — it is not escalated into a defect"
        );
        assert_eq!(
            result.scenario_files_unreadable,
            vec!["broken".to_string()],
            "…but it is reported, so a caller can tell this from a fully-examined clean result"
        );
    }

    #[cfg(unix)]
    #[test]
    fn a_scenarios_directory_that_refuses_a_listing_is_reported_not_read_as_clean() {
        use std::os::unix::fs::PermissionsExt;
        let tmp = seed_feature(SPEC_NO_QUESTIONS, &[("fine.md", "# Fine\n")]);
        let dir = tmp.path().join("specs/046-probe/scenarios");
        std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o000)).unwrap();
        // A privileged user (a root CI container) lists it anyway: nothing to prove.
        let lists = std::fs::read_dir(&dir).is_ok();
        let result = probe(&tmp);
        std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o755)).unwrap();
        if !lists {
            assert_eq!(
                result.scenario_files_unreadable,
                vec!["scenarios/".to_string()],
                "a directory that cannot be listed is named, so a zero count means every scenario was read"
            );
        }
    }

    /// A dangling `.md` link is not a regular file, so the listing drops it
    /// from the scenarios it offers; it is named unread, never read as a clean
    /// scan (scenario `unreadable-scenario-is-reported`: "a dangling symlink
    /// takes the same branch").
    #[cfg(unix)]
    #[test]
    fn a_dangling_scenario_link_is_reported_not_read_as_clean() {
        let tmp = seed_feature(SPEC_NO_QUESTIONS, &[("real.md", "# Real\n")]);
        let dir = tmp.path().join("specs/046-probe/scenarios");
        std::os::unix::fs::symlink(tmp.path().join("gone"), dir.join("dangling.md")).unwrap();
        let result = probe(&tmp);
        assert_eq!(
            result.scenario_files_unreadable,
            vec!["dangling".to_string()]
        );
    }

    /// A `.md` name that is not UTF-8 is named unread, lossily, as its slug.
    /// Linux only: APFS refuses the name.
    #[cfg(target_os = "linux")]
    #[test]
    fn a_scenario_whose_name_is_not_utf8_is_reported_not_read_as_clean() {
        use std::os::unix::ffi::OsStrExt;
        let tmp = seed_feature(SPEC_NO_QUESTIONS, &[("real.md", "# Real\n")]);
        let dir = tmp.path().join("specs/046-probe/scenarios");
        std::fs::write(
            dir.join(std::ffi::OsStr::from_bytes(b"caf\xe9.md")),
            "# Odd\n",
        )
        .unwrap();
        let result = probe(&tmp);
        assert_eq!(
            result.scenario_files_unreadable,
            vec!["caf\u{fffd}".to_string()]
        );
    }

    #[test]
    fn an_absent_scenarios_directory_reports_nothing_unreadable() {
        let tmp = seed_feature(SPEC_NO_QUESTIONS, &[]);
        let result = probe(&tmp);
        assert_eq!(result.scenario_files_unreadable, [] as [String; 0]);
    }

    #[test]
    fn a_fully_examined_feature_reports_nothing_unreadable() {
        // The other half of the distinction: the field is empty only when
        // every scenario really was read, so it is evidence rather than noise.
        let tmp = seed_feature(
            SPEC_NO_QUESTIONS,
            &[(
                "fine.md",
                "---\nsection: Behavior\n---\n\n# Fine\n\n## Open Questions\n\n*None — all resolved.*\n",
            )],
        );
        let result = probe(&tmp);
        assert_eq!(
            result.scenario_open_questions,
            [] as [ScenarioOpenQuestion; 0]
        );
        assert_eq!(result.scenario_files_unreadable, [] as [String; 0]);
    }

    /// Each entry carries the file name the shared listing gave, so a reader
    /// that needs the file never rebuilds it from the slug: an `.MD`
    /// extension and a leading dot, both names the listing accepts, come
    /// through as written (spec 046, AC33).
    #[test]
    fn scenario_questions_name_the_file_the_listing_names() {
        let body = "---\nsection: Behavior\n---\n\n# S\n\n## Open Questions\n\n- Which limit?\n";
        let tmp = seed_feature(SPEC_NO_QUESTIONS, &[("Retry.MD", body), (".hid.md", body)]);
        let result = probe(&tmp);
        let named: Vec<(&str, &str)> = result
            .scenario_open_questions
            .iter()
            .map(|q| (q.scenario.as_str(), q.file.as_str()))
            .collect();
        assert_eq!(named, [(".hid", ".hid.md"), ("Retry", "Retry.MD")]);
    }

    #[test]
    fn scenario_questions_are_reported_separately_from_the_body_count() {
        let tmp = seed_feature(
            SPEC_NO_QUESTIONS,
            &[(
                "wire-contract.md",
                "---\nsection: Behavior\n---\n\n# Wire contract\n\n## Open Questions\n\n- Bracket operator or empty operand?\n- Does the filter apply to joins?\n",
            )],
        );
        let result = probe(&tmp);

        // The spec body's own count is untouched — this is the whole point
        // of keeping the two signals separate.
        assert!(
            result.open_questions.is_empty(),
            "spec-body count must stay zero"
        );
        assert_eq!(result.scenario_open_questions.len(), 2);
        assert!(
            result
                .scenario_open_questions
                .iter()
                .all(|q| q.scenario == "wire-contract"),
            "each entry carries its source scenario slug"
        );
        assert_eq!(
            result.scenario_open_questions[0].text,
            "Bracket operator or empty operand?"
        );
    }

    #[test]
    fn scenario_names_collapses_runs_and_keeps_collection_order() {
        // The helper the gate, the analyze finding, and the dashboard all
        // render from. `dedup` (not sort-and-dedup) is only correct while
        // entries stay grouped by scenario, so pin both halves: adjacent
        // duplicates collapse, and a scenario reappearing after another
        // would NOT collapse — which is exactly why the collector must keep
        // each file's questions contiguous.
        let q = |scenario: &str| ScenarioOpenQuestion {
            scenario: scenario.into(),
            file: format!("{scenario}.md"),
            text: "?".into(),
        };
        assert_eq!(
            scenario_names(&[q("alpha"), q("alpha"), q("beta"), q("beta"), q("beta")]),
            vec!["alpha", "beta"]
        );
        assert_eq!(scenario_names(&[]), [] as [&str; 0]);
        // Ungrouped input is not silently repaired — the precondition is
        // the collector's to hold, and this documents the consequence.
        assert_eq!(
            scenario_names(&[q("alpha"), q("beta"), q("alpha")]),
            vec!["alpha", "beta", "alpha"]
        );
    }

    /// A covered `scenarios/` is not listed, so nothing beneath it is read
    /// even when the predicate names the directory alone (`BE-INPUT-004`,
    /// spec 067's review).
    #[test]
    fn a_covered_scenarios_directory_is_never_listed() {
        let tmp = seed_feature(
            SPEC_NO_QUESTIONS,
            &[(
                "a.md",
                "---\nsection: Behavior\n---\n\n# A\n\n## Open Questions\n\n- Is it?\n",
            )],
        );
        let feature_dir = tmp.path().join("specs/046-probe");
        let scenarios = feature_dir.join("scenarios");
        // Uncovered, the scenario is listed and its question read.
        let open = collect_scenario_open_questions_unlinked(&feature_dir, &|_| false);
        assert_eq!(open.questions.len(), 1);
        let scan = collect_scenario_open_questions_unlinked(&feature_dir, &|p: &Path| {
            p == scenarios.as_path()
        });
        assert!(scan.questions.is_empty(), "{:?}", scan.questions);
        assert!(scan.unreadable.is_empty(), "{:?}", scan.unreadable);
    }

    #[test]
    fn feature_without_scenarios_reports_no_scenario_questions() {
        let tmp = seed_feature(SPEC_NO_QUESTIONS, &[]);
        assert_eq!(
            probe(&tmp).scenario_open_questions,
            [] as [ScenarioOpenQuestion; 0]
        );
    }

    #[test]
    fn scenario_placeholder_and_resolved_sections_yield_no_questions() {
        // What `create-scenario` compiles into every new scenario must read
        // as zero, or every scenario would block its parent spec's `done`.
        let tmp = seed_feature(
            SPEC_NO_QUESTIONS,
            &[(
                "fresh.md",
                "---\nsection: Behavior\n---\n\n# Fresh\n\n## Open Questions\n\n*None — captured during scenario authoring.*\n\n## Resolved Questions\n\n*None yet.*\n",
            )],
        );
        assert_eq!(
            probe(&tmp).scenario_open_questions,
            [] as [ScenarioOpenQuestion; 0]
        );
    }

    #[test]
    fn scenario_questions_follow_shared_case_insensitive_order() {
        let tmp = seed_feature(
            SPEC_NO_QUESTIONS,
            &[
                (
                    "Beta.md",
                    "---\nsection: B\n---\n\n## Open Questions\n\n- from beta\n",
                ),
                (
                    "alpha.md",
                    "---\nsection: A\n---\n\n## Open Questions\n\n- from alpha\n",
                ),
            ],
        );
        let result = probe(&tmp);
        let slugs: Vec<&str> = result
            .scenario_open_questions
            .iter()
            .map(|q| q.scenario.as_str())
            .collect();
        // Case-insensitive: `alpha` precedes `Beta`. A byte-order sort would
        // invert these.
        assert_eq!(slugs, vec!["alpha", "Beta"]);
    }

    #[test]
    fn scenario_without_a_questions_section_contributes_nothing() {
        let tmp = seed_feature(
            SPEC_NO_QUESTIONS,
            &[(
                "plain.md",
                "---\nsection: Behavior\n---\n\n# Plain\n\n## Behavior\n\nNo questions section at all.\n",
            )],
        );
        assert_eq!(
            probe(&tmp).scenario_open_questions,
            [] as [ScenarioOpenQuestion; 0]
        );
    }

    #[test]
    fn resolved_questions_section_is_not_read_as_open() {
        let body = "\
## Open Questions

- Still open

## Resolved Questions

- Already answered
";
        let questions = parse_open_questions(body, "Open Questions");
        assert_eq!(questions.len(), 1);
        assert_eq!(questions[0].text, "Still open");
    }
}
