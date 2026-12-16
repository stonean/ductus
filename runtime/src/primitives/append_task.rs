//! `append-task` — append a numbered task block to a feature's `tasks.md`.
//!
//! Computes the next task number as `max(existing) + 1` (or the `next-task:`
//! frontmatter counter when larger) so a tasks file with
//! `## 1.`, `## 3.` headings produces `## 4.` rather than overwriting `## 3.`.
//! Creates `tasks.md` with a derived heading when absent. Atomic write via
//! tempfile + rename, with the read and the write held under one advisory
//! lock (`BE-TXN-002`, [`crate::session::lock_append_task`]) so concurrent
//! calls on one `tasks.md` each land their task, and the write goes through
//! the compare-before-persist guard ([`crate::primitives::ReadSnapshot`]) so
//! a `mark-task`, `prune-tasks` or other runtime writer that holds no such
//! lock and lands in between is kept, the append refused (plan §Compare
//! before persist).

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use crate::primitives::{
    PhaseRange, PrimitiveError, ReadSnapshot, Result, TaskNumber, TasksStructure,
    detect_tasks_structure, guarded, iter_phase_ranges, parse_atx_heading, read_text, rel_path,
    split_frontmatter, strip_bullet_marker, validate_slug,
};
use crate::schema::primitives::{AppendTaskArgs, AppendTaskResult};

/// Execute the `append-task` primitive.
///
/// # Errors
///
/// Returns [`PrimitiveError::InvalidArgument`] when `title`, `done-when`,
/// or a `body` item carries an embedded newline (structure injection into
/// `tasks.md`) or has no text (an empty `title` or `done-when`, or an item
/// that is nothing but its marker), or when `body` is empty and no `slug` is
/// supplied, which would leave the task with no item,
/// [`PrimitiveError::FeaturePathNotFound`] when the resolved
/// feature directory does not exist, [`PrimitiveError::MalformedTasks`] when
/// the `next-task:` counter is not a positive integer, its frontmatter never
/// closes, or no number or counter can follow the highest `u32::MAX` one, or
/// [`PrimitiveError::ChangedSinceRead`] when another writer replaced
/// `tasks.md` between the read and the write (nothing is written; run it
/// again), or [`PrimitiveError::Io`] for filesystem failures.
pub fn run(args: &AppendTaskArgs, repo: &Path) -> Result<AppendTaskResult> {
    super::validate_feature_path(repo, &args.feature_path)?;
    // A feature path may name any directory inside the project, so refuse one
    // under an agent config directory or a host-protected path — a `tasks.md`
    // written there could load as a rule or lie in `.git`/`.cargo` (spec 022
    // tasks 11 and 20).
    super::host_config::check_no_destination(
        repo,
        &repo.join(&args.feature_path),
        &args.feature_path,
    )?;
    validate_task_args(args)?;
    let feature_dir = repo.join(&args.feature_path);
    if !feature_dir.is_dir() {
        return Err(PrimitiveError::FeaturePathNotFound {
            path: PathBuf::from(&args.feature_path),
        });
    }

    let tasks_path = feature_dir.join("tasks.md");
    // The read, the numbering and the replacing write below are one
    // read-modify-write: without the lock, two calls read the same file, pick
    // the same number, and the later rename drops the earlier call's task
    // (`BE-TXN-002`). Held until `run` returns, dedup returns included, so a
    // call that waited reads what the call before it wrote.
    let _lock = crate::session::lock_append_task(repo)?;
    // The lock excludes only other `append-task` calls. The snapshot, taken
    // inside it, makes the write refuse when a `mark-task`, `prune-tasks` or
    // any other runtime writer replaced `tasks.md` since the read, so that
    // writer's change is kept (`BE-TXN-002`; plan §Compare before persist).
    let snapshot = ReadSnapshot::read(repo, &rel_path(&tasks_path, repo))?;
    let (existing, created_now) = if let Some(text) = snapshot.text()? {
        (text.to_string(), false)
    } else {
        let heading = derive_tasks_heading(&feature_dir);
        let intro = if feature_dir.join("plan.md").exists() {
            "Tasks derived from the [plan](plan.md). Complete in order."
        } else {
            "Tasks. Complete in order."
        };
        (format!("{heading}\n\n{intro}\n"), true)
    };

    // Dedup guard: a `slug` renders a pointer at `scenarios/{slug}.md`, so
    // a pending task already carrying that pointer is this same work
    // already queued. Return its number rather than appending a second
    // task for it, which is what makes a re-run of an interrupted
    // `/{project}:fold`, `/{project}:groom`, or `/{project}:amend` converge
    // instead of doubling the list (spec 051, AC29). A completed task is no
    // queued work: `/{project}:amend`'s reconcile pass appends a task for a
    // scenario whose only tasks are complete, which the scenario
    // `extend-existing-scenario-task` requires (spec 023, AC33). The
    // slug-less case has no pointer to key on, so a caller-supplied body
    // appends as before — two custom bodies are not the same task merely
    // for landing on one spec.
    if let Some(slug) = &args.slug
        && let Some(existing_number) = pending_task_referencing_scenario(&existing, slug)
    {
        return Ok(AppendTaskResult {
            task_number: existing_number.to_string(),
            path: rel_path(&tasks_path, repo),
            created: created_now,
            appended: false,
        });
    }

    // Title dedup, opt-in (spec 058): a disposition task names a finding, not
    // a scenario, so the slug guard above cannot key on it. Only a *pending*
    // section with this title and body matches — see `pending_task_matching`.
    if args.dedup_title
        && let Some(existing_number) =
            pending_task_matching(&existing, args.title.trim(), &task_items(args))
    {
        return Ok(AppendTaskResult {
            task_number: existing_number.to_string(),
            path: rel_path(&tasks_path, repo),
            created: created_now,
            appended: false,
        });
    }

    // The `next-task:` counter (spec 041): a number a prune removed is never
    // reissued. Maintained only where a file already carries one, so a file
    // that was never pruned is written exactly as it always was.
    let counter = super::tasks_counter::read(&existing, &tasks_path)?;
    let next_number = next_task_number(&existing, counter, &tasks_path)?;
    let new_content = match detect_tasks_structure(&existing) {
        TasksStructure::Flat => {
            let block = render_flat_task_block(next_number, args);
            stitch(&existing, &block)
        }
        TasksStructure::Phased => insert_phased_task(&existing, next_number, args)?,
    };
    // The block above is rendered with `\n` throughout and the insert paths
    // push `\n` in a dozen places; normalize once here rather than threading
    // the ending through each, so appending a task cannot convert a CRLF
    // `tasks.md` to LF (or leave the appended block disagreeing with it).
    let new_content = match counter {
        Some(_) => super::tasks_counter::set(
            &new_content,
            super::tasks_counter::after(next_number, &tasks_path)?,
            &tasks_path,
        )?,
        None => new_content,
    };
    let new_content = super::with_line_ending(&new_content, super::line_ending_of(&existing));
    guarded::write_guarded(&snapshot, &new_content)?;

    Ok(AppendTaskResult {
        task_number: next_number.to_string(),
        path: rel_path(&tasks_path, repo),
        created: created_now,
        appended: true,
    })
}

/// The number of the first **pending** task whose block already points at
/// `scenarios/{slug}.md`, if any.
///
/// Matches the rendered pointer by its backticked path so a slug cannot
/// match inside a longer one — `retry` must not find `retry-budget`, the
/// same whole-token care [`parse_feature_dir`](super::parse_feature_dir)'s
/// callers take with directory names.
///
/// Pending means at least one unchecked checkbox in the block, read by
/// [`crate::primitives::checkbox::parse_checkbox_line`], as
/// [`pending_task_matching`] reads it: a spent task is work already done, and
/// a scenario extended after it is new work.
///
/// Walks both heading levels because `tasks.md` is flat (`## N.`) or phased
/// (`### N.`) and a pointer is equally findable in either.
fn pending_task_referencing_scenario(existing: &str, slug: &str) -> Option<TaskNumber> {
    use crate::primitives::{SkipScanner, checkbox, parse_atx_heading, split_numbered_heading};

    /// A task block being walked.
    struct Section {
        number: TaskNumber,
        references: bool,
        pending: bool,
    }

    let needle = format!("`scenarios/{slug}.md`");
    let found = |section: &Section| section.references && section.pending;
    let mut skip = SkipScanner::default();
    let mut current: Option<Section> = None;
    for line in existing.lines() {
        // The same fence- and comment-aware scanner the numbering walk uses,
        // so the `## 1.` examples inside the template's guidance comment are
        // as invisible here as they are there.
        if skip.skip(line) {
            continue;
        }
        if let Some((level, text)) = parse_atx_heading(line) {
            if level == 2 || level == 3 {
                if let Some(section) = current.take()
                    && found(&section)
                {
                    return Some(section.number);
                }
                current = split_numbered_heading(&text)
                    .and_then(|(number, _)| TaskNumber::parse(number))
                    .map(|number| Section {
                        number,
                        references: false,
                        pending: false,
                    });
            }
            continue;
        }
        if let Some(section) = current.as_mut() {
            section.references |= line.contains(&needle);
            if let Some((checked, _)) = checkbox::parse_checkbox_line(line) {
                section.pending |= !checked;
            }
        }
    }
    current.filter(found).map(|section| section.number)
}

/// The number of a **pending** task section titled exactly `title` whose
/// checkbox items read exactly `items`, in order, if any.
///
/// The body is matched as well as the title because `/{project}:implement`
/// titles a disposition task by the finding's summary and puts `{path} —
/// {detail}` in its body: two findings can share a title, and matched on the
/// title alone the second returned the first's number and was written
/// nowhere. Each item compares as the checkbox grammar reads it back, trimmed.
///
/// Pending means at least one unchecked checkbox inside the section. A spent
/// section — every box checked — never matches: the same finding surfacing
/// again after it was dispositioned is new work, not a duplicate. Sections
/// and checkboxes are recognized by the grammars `prune-tasks` and
/// `read-tasks` use — [`crate::primitives::split_numbered_heading`] at the
/// file's task level, closed by any heading at or above it, and
/// [`crate::primitives::checkbox::parse_checkbox_line`] — so a task one of
/// them sees is the task this one sees. Fence- and comment-aware, as the
/// numbering walk is.
fn pending_task_matching(existing: &str, title: &str, items: &[String]) -> Option<TaskNumber> {
    use crate::primitives::{
        SkipScanner, TasksStructure, checkbox, detect_tasks_structure, parse_atx_heading,
        split_numbered_heading,
    };

    /// A task section being walked.
    struct Section {
        number: TaskNumber,
        titled: bool,
        /// Its checkbox items, as `(checked, text)`.
        items: Vec<(bool, String)>,
    }

    // The title as the heading the renderer writes for it reads back — the
    // heading parser trims a closing `#` run, so `… C#` is compared as `… C`
    // on both sides rather than never matching itself.
    let wanted = parse_atx_heading(&format!("## {title}")).map(|(_, text)| text)?;
    let matches = |section: &Section| {
        section.titled
            && section.items.iter().any(|(checked, _)| !checked)
            && section.items.iter().map(|(_, text)| text).eq(items.iter())
    };
    // Task sections as `prune-tasks` and `read-tasks` segment them: a task is
    // a numbered heading at the task level, and any heading at or above that
    // level closes it.
    let task_level: u8 = match detect_tasks_structure(existing) {
        TasksStructure::Flat => 2,
        TasksStructure::Phased => 3,
    };
    let mut skip = SkipScanner::default();
    let mut current: Option<Section> = None;
    for line in existing.lines() {
        if skip.skip(line) {
            continue;
        }
        if let Some((level, heading)) = parse_atx_heading(line)
            && level <= task_level
        {
            if let Some(section) = current.take()
                && matches(&section)
            {
                return Some(section.number);
            }
            current = (level == task_level)
                .then(|| split_numbered_heading(&heading))
                .flatten()
                .and_then(|(number, rest)| {
                    TaskNumber::parse(number).map(|number| Section {
                        number,
                        titled: rest == wanted,
                        items: Vec::new(),
                    })
                });
            continue;
        }
        if let Some(section) = current.as_mut()
            && let Some(item) = checkbox::parse_checkbox_line(line)
        {
            section.items.push(item);
        }
    }
    current
        .filter(|section| matches(section))
        .map(|section| section.number)
}

/// Refuse a text argument that would break `tasks.md`'s structure or render
/// a line, a title or a task with nothing in it, before anything is read.
fn validate_task_args(args: &AppendTaskArgs) -> Result<()> {
    // Text arguments are interpolated verbatim into tasks.md line
    // templates; an embedded newline would smuggle extra markdown
    // structure (phantom headings, checkboxes, Done-when lines) past the
    // renderer. Reject rather than flatten — the caller sees exactly
    // which argument to fix (scenario primitive-robustness-hardening).
    validate_single_line("title", &args.title)?;
    validate_single_line("done-when", &args.done_when)?;
    validate_not_empty("title", &args.title)?;
    validate_not_empty("done-when", &args.done_when)?;
    if let Some(items) = &args.body {
        for (idx, item) in items.iter().enumerate() {
            let argument = format!("body[{idx}]");
            validate_single_line(&argument, item)?;
            // The item as rendered: a bare marker (`- [ ]`) is no item.
            validate_not_empty(&argument, &strip_bullet_marker(item))?;
        }
    }
    // BE-INPUT-001: the `slug` argument is interpolated verbatim into the
    // default-body `scenarios/{slug}.md` line, but the other text arguments
    // above were the only ones screened. Validate it against the slug-grammar
    // allowlist (BE-INPUT-002) — mirroring `create-scenario` — so a slug like
    // `x\n## 99. Phantom` cannot smuggle a path segment or a phantom task
    // heading into tasks.md. Runs before the feature-dir check so the refusal
    // never touches disk.
    if let Some(slug) = &args.slug {
        validate_slug(slug)?;
    }
    // Q1 resolution: when body is omitted, slug is required. Refuse cleanly
    // rather than silently doubling the slug from the title (the bug the
    // 022/runtime-primitive-structural-bugs scenario closed).
    if args.body.is_none() && args.slug.is_none() {
        return Err(PrimitiveError::MissingArgument {
            primitive: "append-task".into(),
            argument: "slug".into(),
            reason:
                "the default body needs a slug to fill scenarios/{slug}.md; pass either 'slug' or an explicit 'body'"
                    .into(),
        });
    }
    // An empty `body` with no `slug` renders no item either. The task would
    // carry no checkbox, so the completion gate, which counts unchecked boxes,
    // would read its owed work as done.
    if args.slug.is_none() && args.body.as_ref().is_some_and(Vec::is_empty) {
        return Err(PrimitiveError::InvalidArgument {
            primitive: "append-task".into(),
            argument: "body".into(),
            reason: "is empty and no slug is supplied, so the task would have no item; pass a body item or a slug"
                .into(),
        });
    }
    Ok(())
}

/// Reject a single-line text argument that carries an embedded newline
/// (`\n` or `\r`). The renderer interpolates these values into one-line
/// templates; a newline injects task structure.
fn validate_single_line(argument: &str, value: &str) -> Result<()> {
    super::validate_single_line("append-task", argument, value)
}

/// Refuse a value with no text, which would render a task line or a title with
/// nothing in it ([`PrimitiveError::InvalidArgument`]).
fn validate_not_empty(argument: &str, value: &str) -> Result<()> {
    if value.trim().is_empty() {
        return Err(PrimitiveError::InvalidArgument {
            primitive: "append-task".into(),
            argument: argument.into(),
            reason: "is empty; supply the task's text".into(),
        });
    }
    Ok(())
}

/// Return the larger of the `next-task:` counter and the highest task number
/// present plus one, so a counter at or below the highest present never causes
/// a duplicate. The highest is read across both flat (`## N.`) and phased
/// (`### N.`) task headings in `tasks.md`, which makes the numbering robust to
/// mixed-structure files: an old `## 1.` flat task alongside a new `### 2.`
/// phased task produces `next = 3`, not `next = 2`.
///
/// # Errors
///
/// [`PrimitiveError::MalformedTasks`] when the highest number present is
/// `u32::MAX`, which no number follows.
fn next_task_number(content: &str, counter: Option<u32>, path: &Path) -> Result<u32> {
    let past = super::tasks_counter::after(super::tasks_counter::highest_present(content), path)?;
    Ok(past.max(counter.unwrap_or(0)))
}

/// Render the flat task block at ATX-2 (`## N. Title`). Always preceded
/// by a blank-line separator when stitched onto the existing file.
fn render_flat_task_block(number: u32, args: &AppendTaskArgs) -> String {
    render_task_block(number, args, /* heading_level= */ 2)
}

/// Render a task block at the requested heading level. Phased tasks live
/// at level 3 (`### N. Title`) under `## …` phase containers; flat tasks
/// live at level 2 (`## N. Title`) at the file's top scope.
fn render_task_block(number: u32, args: &AppendTaskArgs, heading_level: u8) -> String {
    let mut out = String::new();
    let hashes = "#".repeat(heading_level as usize);
    let _ = writeln!(out, "{hashes} {number}. {}\n", args.title);
    // A supplied `slug` is never silently discarded — it renders the scenario
    // pointer whether or not the caller also supplied a body, and when both
    // are given the pointer leads. `/ductus:groom` and `/ductus:amend` both
    // promise a task that references its scenario, and `slug` used to be
    // documented as "ignored when body is supplied", so a caller who assembled
    // its own body lost that linkage with nothing to catch it: the
    // `scenario-consistency` family reads the rendered `scenarios/{slug}.md`
    // line, so such a task looked like one with no scenario rather than one
    // whose link was dropped (scenario
    // `append-task-honours-slug-with-explicit-body`).
    //
    // The "scenarios/{slug}.md" pointer mirrors the convention
    // `/ductus:amend`'s scenario branch uses.
    for item in task_items(args) {
        let _ = writeln!(out, "- [ ] {item}");
    }
    // A block with no item is unreachable: run() refuses no `body` with no
    // `slug`, and an empty `body` with no `slug`, before calling this
    // function, so the invariant is enforced by the caller, not by a panic in
    // render code.
    out.push('\n');
    let _ = writeln!(out, "- **Done when**: {}", args.done_when.trim());
    out
}

/// The checkbox items a task block renders, in order: the `scenarios/{slug}.md`
/// pointer when a `slug` is supplied, then each `body` item with any
/// caller-supplied marker stripped. The one list the renderer writes and the
/// `dedup-title` match compares.
fn task_items(args: &AppendTaskArgs) -> Vec<String> {
    let pointer = args
        .slug
        .iter()
        .map(|slug| format!("Implement the behavior described in `scenarios/{slug}.md`"));
    let body = args
        .body
        .iter()
        .flatten()
        .map(|item| strip_bullet_marker(item));
    pointer.chain(body).collect()
}

/// Insert a `### N.` task into the phased `tasks.md` body. Behavior:
///
/// - When `parent_heading` is supplied, locate the named `## …` phase and
///   insert the task at the end of its content range. Refuses with
///   `ParentHeadingNotFound` when the heading does not match.
/// - When `parent_heading` is omitted, locate (or create) the default
///   follow-on phase: `## Phase {next-letter} — Follow-on scenarios`,
///   where `{next-letter}` is the next alphabetical letter after existing
///   `Phase X` labels (defaulting to `A` when none exist).
fn insert_phased_task(existing: &str, number: u32, args: &AppendTaskArgs) -> Result<String> {
    let phases = iter_phase_ranges(existing);
    let block = render_task_block(number, args, /* heading_level= */ 3);

    if let Some(target) = &args.parent_heading {
        let phase = phases
            .iter()
            .find(|p| p.heading == *target)
            .ok_or_else(|| PrimitiveError::ParentHeadingNotFound {
                heading: target.clone(),
                available: phases
                    .iter()
                    .map(|p| p.heading.as_str())
                    .collect::<Vec<_>>()
                    .join(", "),
            })?;
        return Ok(insert_inside_phase(existing, phase, &block));
    }

    // No parent_heading supplied — find or create the default follow-on phase.
    // First check for any existing `Phase X — Follow-on scenarios` phase and
    // extend it; only create a new phase when no follow-on phase exists yet.
    // This keeps the Phase-letter sequence bounded over multiple follow-on
    // appends (otherwise every `/ductus:amend` scenario branch would bump the
    // letter, exhausting A–Z over time).
    if let Some(phase) = phases.iter().find(|p| is_follow_on_phase(&p.heading)) {
        return Ok(insert_inside_phase(existing, phase, &block));
    }
    let default_heading = default_follow_on_phase_heading(&phases);
    if let Some(phase) = phases.iter().find(|p| p.heading == default_heading) {
        Ok(insert_inside_phase(existing, phase, &block))
    } else {
        // Phase does not yet exist; append phase header + task at file
        // bottom. Use the same trailing-newline normalization as the flat
        // stitch path so re-runs are idempotent.
        let trimmed = existing.trim_end_matches(['\n', '\r']);
        let mut out =
            String::with_capacity(trimmed.len() + default_heading.len() + block.len() + 8);
        out.push_str(trimmed);
        out.push_str("\n\n## ");
        out.push_str(&default_heading);
        out.push_str("\n\n");
        out.push_str(&block);
        if !out.ends_with('\n') {
            out.push('\n');
        }
        Ok(out)
    }
}

/// Insert `block` at the end of the named phase's content range. Preserves
/// content before and after the phase exactly; adds blank-line separation
/// before the inserted block and trims any trailing blank lines inside the
/// phase so re-runs are idempotent.
fn insert_inside_phase(existing: &str, phase: &PhaseRange, block: &str) -> String {
    let lines: Vec<&str> = existing.lines().collect();
    // `end_line` is 1-based, inclusive; convert to a slice end-exclusive.
    let mut before_end = phase.end_line.min(lines.len());
    // Trim trailing blank lines inside the phase range so we don't grow
    // unbounded vertical whitespace on repeated appends.
    while before_end > phase.start_line && lines[before_end - 1].trim().is_empty() {
        before_end -= 1;
    }
    let mut out = String::with_capacity(existing.len() + block.len() + 4);
    for (idx, line) in lines.iter().enumerate().take(before_end) {
        out.push_str(line);
        if idx + 1 < lines.len() || existing.ends_with('\n') {
            out.push('\n');
        }
    }
    // Ensure a blank line of separation before the inserted block.
    if !out.ends_with("\n\n") {
        if !out.ends_with('\n') {
            out.push('\n');
        }
        out.push('\n');
    }
    out.push_str(block);
    if !out.ends_with('\n') {
        out.push('\n');
    }
    // Re-attach the tail (lines after the phase's range).
    if before_end < lines.len() {
        out.push('\n');
        for (i, line) in lines.iter().enumerate().skip(before_end) {
            out.push_str(line);
            if i + 1 < lines.len() || existing.ends_with('\n') {
                out.push('\n');
            }
        }
    }
    out
}

/// `true` when `heading` matches the shape `Phase X — Follow-on scenarios`
/// (any single uppercase letter for X). Used to detect an existing follow-on
/// phase to extend rather than spawning a new Phase letter on every append.
fn is_follow_on_phase(heading: &str) -> bool {
    let rest = match heading.strip_prefix("Phase ") {
        Some(r) => r.trim_start(),
        None => return false,
    };
    let mut chars = rest.chars();
    let Some(letter) = chars.next() else {
        return false;
    };
    if !letter.is_ascii_uppercase() {
        return false;
    }
    let suffix: String = chars.collect();
    // Accept `Phase X — Follow-on scenarios` exactly, ignoring whether the
    // dash is an em-dash, en-dash, or ASCII hyphen (the spec uses em-dash;
    // adopters who type a hyphen by hand should still hit this branch).
    let normalized = suffix
        .trim()
        .trim_start_matches(['—', '–', '-'])
        .trim_start();
    normalized.eq_ignore_ascii_case("Follow-on scenarios")
}

/// Compute the default follow-on phase heading: `Phase {next-letter} —
/// Follow-on scenarios`. `{next-letter}` is the next ASCII uppercase letter
/// after the highest existing `Phase X` label (where X is a single uppercase
/// letter). Defaults to `A` when no such labels exist.
fn default_follow_on_phase_heading(phases: &[PhaseRange]) -> String {
    let mut max_letter: Option<char> = None;
    for phase in phases {
        // Match headings shaped like "Phase X" (any text after the X is
        // ignored — `Phase A — Refactor`, `Phase A`, `Phase A:`, etc. all
        // contribute the letter A to the max).
        let rest = phase.heading.strip_prefix("Phase ").map(str::trim_start);
        let Some(rest) = rest else { continue };
        let Some(letter) = rest.chars().next() else {
            continue;
        };
        if !letter.is_ascii_uppercase() {
            continue;
        }
        // The character after the letter (if any) should not itself be a
        // letter — otherwise "Phaser" would parse as letter 'r'. Allow
        // word-boundary chars: end-of-string, space, hyphen, em/en-dash,
        // colon, period.
        let next_char = rest.chars().nth(1);
        let is_boundary = match next_char {
            None => true,
            Some(c) => !c.is_alphanumeric(),
        };
        if !is_boundary {
            continue;
        }
        max_letter = match max_letter {
            None => Some(letter),
            Some(prev) if letter > prev => Some(letter),
            other => other,
        };
    }
    let next_letter = match max_letter {
        None => 'A',
        Some(c) if c < 'Z' => char::from(c as u8 + 1),
        Some(_) => 'Z', // saturate at Z; the unlikely "Phase Z" already exists case
    };
    format!("Phase {next_letter} — Follow-on scenarios")
}

/// Append `block` to `existing`, ensuring exactly one blank line of
/// separation and that the final file ends with a single trailing newline.
fn stitch(existing: &str, block: &str) -> String {
    let trimmed = existing.trim_end_matches(['\n', '\r']);
    let mut out = String::with_capacity(trimmed.len() + block.len() + 4);
    out.push_str(trimmed);
    out.push_str("\n\n");
    out.push_str(block);
    if !out.ends_with('\n') {
        out.push('\n');
    }
    out
}

/// Read the feature's spec to compose the new tasks.md H1 ("# NNN — Feature
/// Tasks"). Falls back to a minimal heading when the spec cannot be read.
fn derive_tasks_heading(feature_dir: &Path) -> String {
    if let Ok(spec) = read_text(&feature_dir.join("spec.md"))
        && let Ok((_fm, body)) = split_frontmatter(&spec, &feature_dir.join("spec.md"))
    {
        for line in body.lines() {
            if let Some((level, text)) = parse_atx_heading(line)
                && level == 1
            {
                return format!("# {text} Tasks");
            }
        }
    }
    "# Tasks".to_string()
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use std::fs;
    use tempfile::tempdir;

    fn args(feature_path: &str, title: &str, done_when: &str) -> AppendTaskArgs {
        AppendTaskArgs {
            feature_path: feature_path.into(),
            title: title.into(),
            done_when: done_when.into(),
            body: None,
            // Explicit slug is required when body is None; tests that
            // exercise default-body behavior pass a clean slug here.
            slug: Some(slug_default_for(title)),
            // Phased-structure routing is tested separately; flat tests
            // leave this unset.
            parent_heading: None,
            dedup_title: false,
        }
    }

    /// Test helper: produce a sensible default slug for the test's title so
    /// the default-body assertions remain readable. Production callers pass
    /// `slug` explicitly; this helper is only for compactness in tests.
    fn slug_default_for(title: &str) -> String {
        title
            .split([':', ' '])
            .rfind(|part| !part.is_empty())
            .unwrap_or("scenario")
            .to_lowercase()
    }

    fn make_feature_with_spec(tmp: &Path, feature_path: &str, h1: &str) {
        fs::create_dir_all(tmp.join(feature_path)).unwrap();
        let body = format!("---\nstatus: in-progress\ndependencies: []\n---\n\n# {h1}\n\nIntro.\n");
        fs::write(tmp.join(feature_path).join("spec.md"), body).unwrap();
    }

    /// 023's AC33: a scenario whose only task is complete gets a new task,
    /// since a spent task is work already done and the scenario extended
    /// after it is new work, which `/{project}:amend`'s reconcile pass
    /// appends with the scenario's slug.
    #[test]
    fn a_completed_task_for_the_scenario_does_not_stop_a_new_one() {
        let tmp = tempdir().unwrap();
        make_feature_with_spec(tmp.path(), "specs/042-foo", "042 — Foo");
        let tasks_path = tmp.path().join("specs/042-foo/tasks.md");
        let implement = args("specs/042-foo", "Implement retry", "done.");
        assert!(run(&implement, tmp.path()).unwrap().appended);
        let pending = fs::read_to_string(&tasks_path).unwrap();
        assert_eq!(pending.matches("- [ ] ").count(), 1, "{pending}");
        fs::write(&tasks_path, pending.replace("- [ ] ", "- [x] ")).unwrap();

        let extend = args("specs/042-foo", "Implement retry", "the extension is done.");
        let result = run(&extend, tmp.path()).unwrap();

        assert!(result.appended, "a completed task is not queued work");
        assert_eq!(result.task_number, "2");
        let after = fs::read_to_string(&tasks_path).unwrap();
        assert_eq!(after.matches("`scenarios/retry.md`").count(), 2, "{after}");
    }

    /// AC29: a re-run of an interrupted fold must converge rather than
    /// double the task list. The `slug` renders a pointer, and a pending task
    /// already carrying that pointer is this same work already queued.
    #[test]
    fn a_second_append_for_the_same_scenario_appends_nothing() {
        let tmp = tempdir().unwrap();
        make_feature_with_spec(tmp.path(), "specs/042-foo", "042 — Foo");
        let tasks_path = tmp.path().join("specs/042-foo/tasks.md");

        let first = run(
            &args(
                "specs/042-foo",
                "Implement retry",
                "the scenario is implemented.",
            ),
            tmp.path(),
        )
        .unwrap();
        assert!(first.appended);
        let after_first = fs::read_to_string(&tasks_path).unwrap();

        let second = run(
            &args(
                "specs/042-foo",
                "Implement retry",
                "the scenario is implemented.",
            ),
            tmp.path(),
        )
        .unwrap();
        assert!(!second.appended, "the second call must not append");
        assert_eq!(
            second.task_number, first.task_number,
            "the existing task's number is what the caller gets back"
        );
        assert_eq!(
            fs::read_to_string(&tasks_path).unwrap(),
            after_first,
            "tasks.md must be byte-identical after the deduped call"
        );
    }

    /// The guard keys on the whole rendered pointer, so a slug that is a
    /// prefix of an existing one is still its own task — the same
    /// whole-token care the feature-directory match takes.
    #[test]
    fn a_prefix_slug_is_not_treated_as_the_same_scenario() {
        let tmp = tempdir().unwrap();
        make_feature_with_spec(tmp.path(), "specs/042-foo", "042 — Foo");

        let mut budget = args("specs/042-foo", "Budget", "done.");
        budget.slug = Some("retry-budget".into());
        run(&budget, tmp.path()).unwrap();

        let mut retry = args("specs/042-foo", "Retry", "done.");
        retry.slug = Some("retry".into());
        let result = run(&retry, tmp.path()).unwrap();

        assert!(result.appended, "`retry` must not match `retry-budget`");
        assert_eq!(result.task_number, "2");
    }

    /// Without a slug there is no pointer to key on, so two custom bodies
    /// are two tasks — the dedup is deliberately narrow.
    #[test]
    fn a_slugless_body_still_appends_every_time() {
        let tmp = tempdir().unwrap();
        make_feature_with_spec(tmp.path(), "specs/042-foo", "042 — Foo");

        let mut a = args("specs/042-foo", "Custom", "done.");
        a.slug = None;
        a.body = Some(vec!["do the thing".into()]);

        assert!(run(&a, tmp.path()).unwrap().appended);
        let second = run(&a, tmp.path()).unwrap();
        assert!(second.appended);
        assert_eq!(second.task_number, "2");
    }

    fn disposition_args(title: &str) -> AppendTaskArgs {
        let mut a = args("specs/042-foo", title, "the finding is dispositioned.");
        a.slug = None;
        a.body = Some(vec!["src/a.rs — leaks a handle".into()]);
        a.dedup_title = true;
        a
    }

    #[test]
    fn dedup_title_returns_the_pending_task_instead_of_appending_again() {
        let tmp = tempdir().unwrap();
        make_feature_with_spec(tmp.path(), "specs/042-foo", "042 — Foo");
        let a = disposition_args("Disposition out-of-spec finding: handle leak");
        let first = run(&a, tmp.path()).unwrap();
        assert!(first.appended);
        let second = run(&a, tmp.path()).unwrap();
        assert!(!second.appended, "an interrupted run's re-append converges");
        assert_eq!(second.task_number, first.task_number);
        let tasks = fs::read_to_string(tmp.path().join("specs/042-foo/tasks.md")).unwrap();
        assert_eq!(tasks.matches("handle leak").count(), 1, "{tasks}");
    }

    /// `/{project}:implement` titles a disposition task by the finding's
    /// summary and puts `{path} — {detail}` in its body, so two findings can
    /// share a title. Matched on the title alone, the second returned the
    /// first's number and was written nowhere; a pending task matches on its
    /// title and its body.
    #[test]
    fn dedup_title_matches_the_body_too() {
        let tmp = tempdir().unwrap();
        make_feature_with_spec(tmp.path(), "specs/042-foo", "042 — Foo");
        let first = disposition_args("Disposition out-of-spec finding: handle leak");
        let mut second = first.clone();
        second.body = Some(vec!["src/b.rs — leaks a handle".into()]);

        assert_eq!(run(&first, tmp.path()).unwrap().task_number, "1");
        let other = run(&second, tmp.path()).unwrap();
        assert!(other.appended, "a second finding sharing the summary");
        assert_eq!(other.task_number, "2");
        for (again, number) in [(&second, "2"), (&first, "1")] {
            let rerun = run(again, tmp.path()).unwrap();
            assert!(!rerun.appended);
            assert_eq!(rerun.task_number, number);
        }
    }

    #[test]
    fn dedup_title_never_matches_a_spent_section() {
        let tmp = tempdir().unwrap();
        make_feature_with_spec(tmp.path(), "specs/042-foo", "042 — Foo");
        fs::write(
            tmp.path().join("specs/042-foo/tasks.md"),
            "# 042 — Foo Tasks\n\n## 1. Disposition out-of-spec finding: handle leak\n\n\
             - [x] src/a.rs — leaks a handle (waived: fixed upstream)\n\n\
             - **Done when**: the finding is dispositioned.\n",
        )
        .unwrap();
        let result = run(
            &disposition_args("Disposition out-of-spec finding: handle leak"),
            tmp.path(),
        )
        .unwrap();
        assert!(result.appended, "the finding surfacing again is new work");
        assert_eq!(result.task_number, "2");
    }

    /// The renderer writes the title verbatim and the heading parser trims a
    /// closing `#` run, so a title ending in `#` must be compared as the
    /// heading reads back — otherwise it never matched itself and every
    /// re-run appended it again.
    #[test]
    fn dedup_title_matches_a_title_ending_in_a_hash() {
        let tmp = tempdir().unwrap();
        make_feature_with_spec(tmp.path(), "specs/042-foo", "042 — Foo");
        let a = disposition_args("Disposition out-of-spec finding: leak in C#");
        let first = run(&a, tmp.path()).unwrap();
        let second = run(&a, tmp.path()).unwrap();
        assert!(!second.appended);
        assert_eq!(second.task_number, first.task_number);
    }

    /// Sections and checkboxes follow the grammars `prune-tasks` and
    /// `read-tasks` use: a tab after the dash is still a pending checkbox, a
    /// `## 12.Title` heading is still a task, and an unnumbered `###` inside
    /// a flat file does not close the task it sits in.
    #[test]
    fn dedup_title_uses_the_shared_task_and_checkbox_grammars() {
        let tmp = tempdir().unwrap();
        make_feature_with_spec(tmp.path(), "specs/042-foo", "042 — Foo");
        fs::write(
            tmp.path().join("specs/042-foo/tasks.md"),
            "# 042 — Foo Tasks\n\n## 7.Disposition out-of-spec finding: handle leak\n\n\
             ### Notes\n\n-\t[ ] src/a.rs — leaks a handle\n\n\
             - **Done when**: the finding is dispositioned.\n",
        )
        .unwrap();
        let result = run(
            &disposition_args("Disposition out-of-spec finding: handle leak"),
            tmp.path(),
        )
        .unwrap();
        assert!(!result.appended, "the pending section is the same task");
        assert_eq!(result.task_number, "7");
    }

    #[test]
    fn dedup_title_is_exact_and_ignores_a_different_title() {
        let tmp = tempdir().unwrap();
        make_feature_with_spec(tmp.path(), "specs/042-foo", "042 — Foo");
        run(
            &disposition_args("Disposition out-of-spec finding: handle leak"),
            tmp.path(),
        )
        .unwrap();
        let other = run(
            &disposition_args("Disposition out-of-spec finding: handle leak in b.rs"),
            tmp.path(),
        )
        .unwrap();
        assert!(other.appended);
        // Exact, not normalized (data model): a title differing only in case
        // or inner whitespace is a different title and appends.
        for variant in [
            "Disposition out-of-spec finding: Handle leak",
            "Disposition out-of-spec finding:  handle leak",
        ] {
            assert!(
                run(&disposition_args(variant), tmp.path())
                    .unwrap()
                    .appended,
                "{variant:?} must append"
            );
        }
    }

    #[test]
    fn appends_to_existing_tasks() {
        let tmp = tempdir().unwrap();
        make_feature_with_spec(tmp.path(), "specs/042-foo", "042 — Foo");
        let tasks_path = tmp.path().join("specs/042-foo/tasks.md");
        fs::write(
            &tasks_path,
            "# 042 — Foo Tasks\n\n## 1. First\n\n- [x] do thing\n\n- **Done when**: it is done.\n",
        )
        .unwrap();
        let result = run(
            &args(
                "specs/042-foo",
                "Implement scenario: retry",
                "the scenario is implemented.",
            ),
            tmp.path(),
        )
        .unwrap();
        assert_eq!(result.task_number, "2");
        assert!(!result.created);
        let body = fs::read_to_string(&tasks_path).unwrap();
        assert!(body.contains("## 1. First"));
        assert!(body.contains("## 2. Implement scenario: retry"));
        assert!(body.contains("- [ ] Implement the behavior described in `scenarios/retry.md`"));
        assert!(body.contains("- **Done when**: the scenario is implemented."));
    }

    /// A caller that prefixes its own `- [ ] ` must not produce
    /// `- [ ] - [ ] text`: the primitive renders the marker, so a supplied
    /// one is stripped. Content whose leading dash is not a list marker
    /// (`--fix …`) survives untouched.
    #[test]
    fn body_items_strip_a_caller_supplied_marker() {
        let tmp = tempdir().unwrap();
        make_feature_with_spec(tmp.path(), "specs/042-foo", "042 — Foo");
        let tasks_path = tmp.path().join("specs/042-foo/tasks.md");
        fs::write(&tasks_path, "# 042 — Foo Tasks\n").unwrap();
        let mut a = args("specs/042-foo", "Harden", "it is hardened.");
        a.body = Some(vec![
            "- [ ] already prefixed".into(),
            "- [x] checked prefix".into(),
            "- plain bullet prefix".into(),
            "unprefixed".into(),
            "--fix reverts a drifted done spec".into(),
        ]);
        run(&a, tmp.path()).unwrap();
        let body = fs::read_to_string(&tasks_path).unwrap();
        assert!(!body.contains("- [ ] - [ ]"), "marker was doubled: {body}");
        assert!(body.contains("- [ ] already prefixed"));
        // A checked box becomes unchecked: a newly appended task is
        // unchecked by definition.
        assert!(body.contains("- [ ] checked prefix"));
        assert!(body.contains("- [ ] plain bullet prefix"));
        assert!(body.contains("- [ ] unprefixed"));
        assert!(body.contains("- [ ] --fix reverts a drifted done spec"));
    }

    #[test]
    fn next_number_uses_max_not_count() {
        let tmp = tempdir().unwrap();
        make_feature_with_spec(tmp.path(), "specs/042-foo", "042 — Foo");
        let tasks_path = tmp.path().join("specs/042-foo/tasks.md");
        fs::write(
            &tasks_path,
            "# Tasks\n\n## 1. First\n\n## 3. Third (with a gap)\n",
        )
        .unwrap();
        let result = run(&args("specs/042-foo", "Fourth", "done."), tmp.path()).unwrap();
        assert_eq!(result.task_number, "4");
    }

    #[test]
    fn creates_tasks_md_when_absent_using_spec_heading() {
        let tmp = tempdir().unwrap();
        make_feature_with_spec(tmp.path(), "specs/042-foo", "042 — Foo");
        let result = run(
            &args("specs/042-foo", "Bootstrap", "the crate builds."),
            tmp.path(),
        )
        .unwrap();
        assert_eq!(result.task_number, "1");
        assert!(result.created);
        let body = fs::read_to_string(tmp.path().join("specs/042-foo/tasks.md")).unwrap();
        assert!(body.starts_with("# 042 — Foo Tasks"));
        assert!(body.contains("## 1. Bootstrap"));
    }

    #[test]
    fn creates_tasks_md_with_fallback_heading_when_spec_unreadable() {
        let tmp = tempdir().unwrap();
        fs::create_dir_all(tmp.path().join("specs/042-foo")).unwrap();
        let result = run(&args("specs/042-foo", "First", "done."), tmp.path()).unwrap();
        assert!(result.created);
        let body = fs::read_to_string(tmp.path().join("specs/042-foo/tasks.md")).unwrap();
        assert!(body.starts_with("# Tasks"));
        assert!(body.contains("## 1. First"));
    }

    #[test]
    fn uses_explicit_body_when_supplied() {
        let tmp = tempdir().unwrap();
        make_feature_with_spec(tmp.path(), "specs/042-foo", "042 — Foo");
        let mut a = args("specs/042-foo", "Manual", "done.");
        a.body = Some(vec!["Sub-item one".into(), "Sub-item two".into()]);
        // When body is supplied, slug is ignored.
        a.slug = None;
        run(&a, tmp.path()).unwrap();
        let body = fs::read_to_string(tmp.path().join("specs/042-foo/tasks.md")).unwrap();
        assert!(body.contains("- [ ] Sub-item one"));
        assert!(body.contains("- [ ] Sub-item two"));
        assert!(!body.contains("- [ ] Implement the behavior"));
    }

    #[test]
    fn refuses_when_body_and_slug_both_omitted() {
        let tmp = tempdir().unwrap();
        make_feature_with_spec(tmp.path(), "specs/042-foo", "042 — Foo");
        let mut a = args("specs/042-foo", "Implement scenario: retry", "done.");
        a.slug = None;
        a.body = None;
        let err = run(&a, tmp.path()).unwrap_err();
        assert!(
            matches!(&err, PrimitiveError::MissingArgument { primitive, argument, .. }
                if primitive == "append-task" && argument == "slug"),
            "expected MissingArgument for slug, got: {err:?}"
        );
    }

    #[test]
    fn explicit_slug_drives_default_body_not_title() {
        let tmp = tempdir().unwrap();
        make_feature_with_spec(tmp.path(), "specs/042-foo", "042 — Foo");
        let mut a = args(
            "specs/042-foo",
            "Implement scenarios/living-specs.md",
            "done.",
        );
        // The title carries scenarios/...md text; under the old bug the
        // primitive would derive a broken slug from it ("scenarios/living-specs.md"
        // → doubled prefix/extension). With the explicit slug arg, the body
        // points at the canonical scenarios/{slug}.md path.
        a.slug = Some("living-specs".into());
        a.body = None;
        run(&a, tmp.path()).unwrap();
        let body = fs::read_to_string(tmp.path().join("specs/042-foo/tasks.md")).unwrap();
        assert!(
            body.contains("- [ ] Implement the behavior described in `scenarios/living-specs.md`"),
            "expected clean scenarios/living-specs.md pointer, got:\n{body}"
        );
        // No doubled prefix or extension.
        assert!(
            !body.contains("scenarios/scenarios/"),
            "doubled prefix slipped in"
        );
        assert!(
            !body.contains(".md.md"),
            "doubled extension slipped in: {body}"
        );
    }

    #[test]
    fn refuses_when_feature_path_is_missing() {
        let tmp = tempdir().unwrap();
        let err = run(&args("specs/999-nope", "x", "done."), tmp.path()).unwrap_err();
        assert!(matches!(err, PrimitiveError::FeaturePathNotFound { .. }));
    }

    #[test]
    fn rejects_structure_injection_via_title_newline() {
        // A title smuggling `\n## 99. Phantom task` would append a second
        // task heading through one call. Must refuse before any write.
        let tmp = tempdir().unwrap();
        make_feature_with_spec(tmp.path(), "specs/042-foo", "042 — Foo");
        let tasks_path = tmp.path().join("specs/042-foo/tasks.md");
        fs::write(&tasks_path, "# Tasks\n\n## 1. First\n").unwrap();
        let original = fs::read_to_string(&tasks_path).unwrap();

        let a = args(
            "specs/042-foo",
            "Innocent\n\n## 99. Phantom task\n\n- [ ] injected",
            "done.",
        );
        let err = run(&a, tmp.path()).unwrap_err();
        assert!(
            matches!(&err, PrimitiveError::InvalidArgument { primitive, argument, .. }
                if primitive == "append-task" && argument == "title"),
            "expected InvalidArgument for title, got {err:?}"
        );
        assert_eq!(
            fs::read_to_string(&tasks_path).unwrap(),
            original,
            "tasks.md must be untouched"
        );
    }

    #[test]
    fn rejects_slug_injection_before_write() {
        // BE-INPUT-001: a slug smuggling `\n## 99. …` would append a
        // phantom task heading through the default-body line. The slug
        // allowlist must refuse it before any write.
        let tmp = tempdir().unwrap();
        make_feature_with_spec(tmp.path(), "specs/042-foo", "042 — Foo");
        let tasks_path = tmp.path().join("specs/042-foo/tasks.md");
        fs::write(&tasks_path, "# Tasks\n\n## 1. First\n").unwrap();
        let original = fs::read_to_string(&tasks_path).unwrap();

        let mut a = args("specs/042-foo", "Innocent", "done.");
        a.body = None;
        a.slug = Some("x\n## 99. Phantom\n- [ ] injected".into());
        let err = run(&a, tmp.path()).unwrap_err();
        assert!(
            matches!(&err, PrimitiveError::InvalidSlug { .. }),
            "expected InvalidSlug, got {err:?}"
        );
        assert_eq!(
            fs::read_to_string(&tasks_path).unwrap(),
            original,
            "tasks.md must be untouched"
        );
    }

    #[test]
    fn rejects_an_item_title_or_done_when_with_no_text() {
        let tmp = tempdir().unwrap();
        make_feature_with_spec(tmp.path(), "specs/042-foo", "042 — Foo");
        let tasks_path = tmp.path().join("specs/042-foo/tasks.md");
        fs::write(&tasks_path, "# Tasks\n\n## 1. First\n").unwrap();
        let original = fs::read_to_string(&tasks_path).unwrap();

        for bare in ["- [ ]", "- [ ] ", "- ", "", "   "] {
            let mut a = args("specs/042-foo", "Fine title", "done.");
            a.body = Some(vec![bare.into()]);
            a.slug = None;
            let err = run(&a, tmp.path()).unwrap_err();
            assert!(
                matches!(&err, PrimitiveError::InvalidArgument { argument, .. }
                    if argument == "body[0]"),
                "body {bare:?}: expected InvalidArgument for body[0], got {err:?}"
            );
        }
        let err = run(&args("specs/042-foo", "  ", "done."), tmp.path()).unwrap_err();
        assert!(
            matches!(&err, PrimitiveError::InvalidArgument { argument, .. }
                if argument == "title"),
            "expected InvalidArgument for title, got {err:?}"
        );
        let err = run(&args("specs/042-foo", "Fine title", ""), tmp.path()).unwrap_err();
        assert!(
            matches!(&err, PrimitiveError::InvalidArgument { argument, .. }
                if argument == "done-when"),
            "expected InvalidArgument for done-when, got {err:?}"
        );
        assert_eq!(
            fs::read_to_string(&tasks_path).unwrap(),
            original,
            "tasks.md must be untouched"
        );
    }

    #[test]
    fn rejects_newlines_in_done_when_and_body_items() {
        let tmp = tempdir().unwrap();
        make_feature_with_spec(tmp.path(), "specs/042-foo", "042 — Foo");

        let mut a = args("specs/042-foo", "Fine title", "done.\n- [ ] extra");
        let err = run(&a, tmp.path()).unwrap_err();
        assert!(
            matches!(&err, PrimitiveError::InvalidArgument { argument, .. }
                if argument == "done-when"),
            "expected InvalidArgument for done-when, got {err:?}"
        );

        a = args("specs/042-foo", "Fine title", "done.");
        a.body = Some(vec!["ok item".into(), "bad\r\nitem".into()]);
        a.slug = None;
        let err = run(&a, tmp.path()).unwrap_err();
        assert!(
            matches!(&err, PrimitiveError::InvalidArgument { argument, .. }
                if argument == "body[1]"),
            "expected InvalidArgument for body[1], got {err:?}"
        );
    }

    #[test]
    fn ignores_task_numbers_inside_fenced_code() {
        let tmp = tempdir().unwrap();
        make_feature_with_spec(tmp.path(), "specs/042-foo", "042 — Foo");
        let tasks_path = tmp.path().join("specs/042-foo/tasks.md");
        fs::write(
            &tasks_path,
            "# Tasks\n\n## 1. First\n\n```text\n## 99. fake\n```\n",
        )
        .unwrap();
        let result = run(&args("specs/042-foo", "Second", "done."), tmp.path()).unwrap();
        assert_eq!(result.task_number, "2");
    }

    #[test]
    #[cfg(unix)]
    fn a_failed_write_leaves_the_tasks_unchanged_and_no_tempfile() {
        use crate::primitives::unwritable_dir::{entries, while_unwritable};
        let tmp = tempdir().unwrap();
        make_feature_with_spec(tmp.path(), "specs/042-foo", "042 — Foo");
        let dir = tmp.path().join("specs/042-foo");
        fs::write(dir.join("tasks.md"), "# Tasks\n\n## 1. First\n").unwrap();
        let original = fs::read_to_string(dir.join("tasks.md")).unwrap();
        let before = entries(&dir);
        let err = while_unwritable(&dir, || {
            run(&args("specs/042-foo", "Second", "done."), tmp.path())
        })
        .unwrap_err();
        assert!(matches!(err, PrimitiveError::Io { .. }), "{err:?}");
        assert_eq!(original, fs::read_to_string(dir.join("tasks.md")).unwrap());
        assert_eq!(before, entries(&dir), "a tempfile was left behind");
    }

    #[test]
    fn refuses_when_feature_path_has_parent_component() {
        let tmp = tempdir().unwrap();
        let err = run(&args("specs/../target", "x", "done."), tmp.path()).unwrap_err();
        assert!(matches!(err, PrimitiveError::InvalidPath { .. }));
    }

    #[test]
    fn refuses_when_feature_path_is_absolute() {
        let tmp = tempdir().unwrap();
        let err = run(&args("/tmp/x", "x", "done."), tmp.path()).unwrap_err();
        assert!(matches!(err, PrimitiveError::InvalidPath { .. }));
    }

    #[test]
    fn newly_created_tasks_omits_plan_link_when_plan_missing() {
        let tmp = tempdir().unwrap();
        fs::create_dir_all(tmp.path().join("specs/042-foo")).unwrap();
        // No spec.md, no plan.md — only the feature dir.
        run(&args("specs/042-foo", "First", "done."), tmp.path()).unwrap();
        let body = fs::read_to_string(tmp.path().join("specs/042-foo/tasks.md")).unwrap();
        assert!(!body.contains("[plan](plan.md)"));
        assert!(body.contains("Tasks. Complete in order."));
    }

    #[test]
    fn newly_created_tasks_includes_plan_link_when_plan_present() {
        let tmp = tempdir().unwrap();
        make_feature_with_spec(tmp.path(), "specs/042-foo", "042 — Foo");
        fs::write(tmp.path().join("specs/042-foo/plan.md"), "# Plan\n").unwrap();
        run(&args("specs/042-foo", "First", "done."), tmp.path()).unwrap();
        let body = fs::read_to_string(tmp.path().join("specs/042-foo/tasks.md")).unwrap();
        assert!(body.contains("[plan](plan.md)"));
    }

    // --- slug/body interaction ------------------------------------------------

    #[test]
    fn a_supplied_slug_renders_even_when_body_is_supplied() {
        let tmp = tempdir().unwrap();
        make_feature_with_spec(tmp.path(), "specs/042-foo", "042 — Foo");
        let tasks_path = tmp.path().join("specs/042-foo/tasks.md");
        fs::write(&tasks_path, "# 042 — Foo Tasks\n").unwrap();
        let mut a = args("specs/042-foo", "Custom", "it is done.");
        a.slug = Some("my-scenario".into());
        a.body = Some(vec!["first custom item".into(), "second".into()]);
        run(&a, tmp.path()).unwrap();
        let body = fs::read_to_string(&tasks_path).unwrap();

        let pointer = "- [ ] Implement the behavior described in `scenarios/my-scenario.md`";
        assert!(body.contains(pointer), "scenario pointer dropped:\n{body}");
        assert!(body.contains("- [ ] first custom item"), "{body}");
        assert!(body.contains("- [ ] second"), "{body}");
        // The pointer leads; the caller's items follow.
        assert!(
            body.find(pointer).unwrap() < body.find("- [ ] first custom item").unwrap(),
            "pointer did not lead the body:\n{body}"
        );
    }

    #[test]
    fn a_body_without_a_slug_renders_no_pointer() {
        // The caller named no scenario, so there is none to link. This is how
        // a caller asks for a bare custom body.
        let tmp = tempdir().unwrap();
        make_feature_with_spec(tmp.path(), "specs/042-foo", "042 — Foo");
        let tasks_path = tmp.path().join("specs/042-foo/tasks.md");
        fs::write(&tasks_path, "# 042 — Foo Tasks\n").unwrap();
        let mut a = args("specs/042-foo", "Custom", "it is done.");
        a.slug = None;
        a.body = Some(vec!["only this".into()]);
        run(&a, tmp.path()).unwrap();
        let body = fs::read_to_string(&tasks_path).unwrap();
        assert!(body.contains("- [ ] only this"), "{body}");
        assert!(
            !body.contains("Implement the behavior described in"),
            "pointer rendered with no slug supplied:\n{body}"
        );
    }

    #[test]
    fn an_empty_body_with_a_slug_renders_the_pointer_alone() {
        // Same output as omitting `body` entirely — the consistent reading
        // rather than a special case.
        let tmp = tempdir().unwrap();
        make_feature_with_spec(tmp.path(), "specs/042-foo", "042 — Foo");
        let tasks_path = tmp.path().join("specs/042-foo/tasks.md");
        fs::write(&tasks_path, "# 042 — Foo Tasks\n").unwrap();
        let mut a = args("specs/042-foo", "Custom", "it is done.");
        a.slug = Some("only-scenario".into());
        a.body = Some(Vec::new());
        run(&a, tmp.path()).unwrap();
        let body = fs::read_to_string(&tasks_path).unwrap();
        assert!(
            body.contains("- [ ] Implement the behavior described in `scenarios/only-scenario.md`"),
            "{body}"
        );
    }

    #[test]
    fn an_empty_body_without_a_slug_is_refused() {
        // It would render a task with no checkbox, whose owed work the
        // completion gate, counting unchecked boxes, reads as done.
        let tmp = tempdir().unwrap();
        make_feature_with_spec(tmp.path(), "specs/042-foo", "042 — Foo");
        let tasks_path = tmp.path().join("specs/042-foo/tasks.md");
        fs::write(&tasks_path, "# 042 — Foo Tasks\n").unwrap();
        let original = fs::read_to_string(&tasks_path).unwrap();
        let mut a = args("specs/042-foo", "Empty body", "it is done.");
        a.slug = None;
        a.body = Some(Vec::new());
        let err = run(&a, tmp.path()).unwrap_err();
        assert!(
            matches!(&err, PrimitiveError::InvalidArgument { argument, .. } if argument == "body"),
            "expected InvalidArgument for body, got {err:?}"
        );
        assert_eq!(
            fs::read_to_string(&tasks_path).unwrap(),
            original,
            "tasks.md must be untouched"
        );
    }

    #[test]
    fn the_default_body_path_is_unchanged() {
        let tmp = tempdir().unwrap();
        make_feature_with_spec(tmp.path(), "specs/042-foo", "042 — Foo");
        let tasks_path = tmp.path().join("specs/042-foo/tasks.md");
        fs::write(&tasks_path, "# 042 — Foo Tasks\n").unwrap();
        let mut a = args("specs/042-foo", "Plain", "it is done.");
        a.slug = Some("plain-scenario".into());
        a.body = None;
        run(&a, tmp.path()).unwrap();
        let body = fs::read_to_string(&tasks_path).unwrap();
        assert!(
            body.contains(
                "- [ ] Implement the behavior described in `scenarios/plain-scenario.md`"
            ),
            "{body}"
        );
        // Exactly one sub-item.
        let items = body.lines().filter(|l| l.starts_with("- [ ] ")).count();
        assert_eq!(items, 1, "expected a single default sub-item:\n{body}");
    }

    #[test]
    fn the_phased_path_renders_the_pointer_too() {
        // Flat and phased share one renderer, so the prepend cannot diverge
        // between them — asserted rather than assumed.
        let tmp = tempdir().unwrap();
        make_feature_with_spec(tmp.path(), "specs/042-foo", "042 — Foo");
        let tasks_path = tmp.path().join("specs/042-foo/tasks.md");
        fs::write(&tasks_path, phased_tasks_md()).unwrap();
        let mut a = args("specs/042-foo", "Ship it", "shipped.");
        a.slug = Some("phased-scenario".into());
        a.body = Some(vec!["custom phased item".into()]);
        a.parent_heading = Some("Phase B — Implementation".into());
        run(&a, tmp.path()).unwrap();
        let body = fs::read_to_string(&tasks_path).unwrap();
        assert!(
            body.contains(
                "- [ ] Implement the behavior described in `scenarios/phased-scenario.md`"
            ),
            "scenario pointer dropped on the phased path:\n{body}"
        );
        assert!(body.contains("- [ ] custom phased item"), "{body}");
    }

    // --- phased-structure tests -----------------------------------------------

    fn phased_tasks_md() -> &'static str {
        "# 042 — Foo Tasks\n\n\
         ## Phase A — Bootstrap\n\n\
         ### 1. Wire up the crate\n\n\
         - [x] do thing\n\n\
         - **Done when**: it is done.\n\n\
         ## Phase B — Implementation\n\n\
         ### 2. Build the thing\n\n\
         - [x] do other thing\n\n\
         - **Done when**: it is done.\n"
    }

    #[test]
    fn phased_append_under_explicit_parent_heading() {
        let tmp = tempdir().unwrap();
        make_feature_with_spec(tmp.path(), "specs/042-foo", "042 — Foo");
        let tasks_path = tmp.path().join("specs/042-foo/tasks.md");
        fs::write(&tasks_path, phased_tasks_md()).unwrap();
        let mut a = args("specs/042-foo", "Ship the thing", "shipped.");
        a.slug = Some("ship-it".into());
        a.parent_heading = Some("Phase B — Implementation".into());
        let result = run(&a, tmp.path()).unwrap();
        assert_eq!(result.task_number, "3");
        let body = fs::read_to_string(&tasks_path).unwrap();
        // New task uses ### N. (phased convention), not ## N. Match line
        // starts to avoid the `### 3. Ship` heading being a substring hit
        // for `## 3. Ship`.
        assert!(
            body.contains("### 3. Ship the thing"),
            "expected ### 3. heading under phased structure, got:\n{body}"
        );
        assert!(
            !body.lines().any(|l| l.starts_with("## 3. Ship the thing")),
            "found a flat-style ## 3. task in a phased file"
        );
        // The new task lands under Phase B, not Phase A or a new phase.
        let phase_b_idx = body.find("## Phase B").unwrap();
        let new_task_idx = body.find("### 3. Ship the thing").unwrap();
        assert!(
            new_task_idx > phase_b_idx,
            "new task should appear after the Phase B heading"
        );
        // No new Phase C — Follow-on scenarios phase was created.
        assert!(!body.contains("Follow-on scenarios"));
        // Existing tasks preserved verbatim.
        assert!(body.contains("### 1. Wire up the crate"));
        assert!(body.contains("### 2. Build the thing"));
    }

    #[test]
    fn phased_append_creates_default_follow_on_phase_when_no_parent_heading() {
        let tmp = tempdir().unwrap();
        make_feature_with_spec(tmp.path(), "specs/042-foo", "042 — Foo");
        let tasks_path = tmp.path().join("specs/042-foo/tasks.md");
        fs::write(&tasks_path, phased_tasks_md()).unwrap();
        let mut a = args("specs/042-foo", "Follow-on", "follow-on done.");
        a.slug = Some("follow-on".into());
        a.parent_heading = None;
        let result = run(&a, tmp.path()).unwrap();
        assert_eq!(result.task_number, "3");
        let body = fs::read_to_string(&tasks_path).unwrap();
        // Default phase letter is C (next after A and B).
        assert!(
            body.contains("## Phase C — Follow-on scenarios"),
            "expected default Phase C follow-on header, got:\n{body}"
        );
        // New task is ### 3. under the new phase.
        let phase_c_idx = body.find("## Phase C — Follow-on scenarios").unwrap();
        let new_task_idx = body.find("### 3. Follow-on").unwrap();
        assert!(new_task_idx > phase_c_idx);
    }

    #[test]
    fn phased_append_extends_existing_follow_on_phase() {
        // Second invocation should land under the same Phase C — Follow-on
        // scenarios rather than creating Phase D.
        let tmp = tempdir().unwrap();
        make_feature_with_spec(tmp.path(), "specs/042-foo", "042 — Foo");
        let tasks_path = tmp.path().join("specs/042-foo/tasks.md");
        let seed = format!(
            "{}\n## Phase C — Follow-on scenarios\n\n\
             ### 3. First follow-on\n\n\
             - [x] done.\n\n\
             - **Done when**: done.\n",
            phased_tasks_md()
        );
        fs::write(&tasks_path, &seed).unwrap();
        let mut a = args("specs/042-foo", "Second follow-on", "done.");
        a.slug = Some("second-follow-on".into());
        a.parent_heading = None;
        let result = run(&a, tmp.path()).unwrap();
        assert_eq!(result.task_number, "4");
        let body = fs::read_to_string(&tasks_path).unwrap();
        // Single Phase C header, two tasks under it.
        assert_eq!(
            body.matches("## Phase C — Follow-on scenarios").count(),
            1,
            "should not create a duplicate Phase C header"
        );
        assert!(body.contains("### 3. First follow-on"));
        assert!(body.contains("### 4. Second follow-on"));
        // No Phase D was created.
        assert!(!body.contains("## Phase D"));
    }

    #[test]
    fn phased_append_creates_phase_a_when_no_phase_letters_exist() {
        // A phased file whose `## …` headings are non-letter (e.g., a stage
        // label like `## Stage 1 — Foo`) should not collide with the
        // default Phase A — Follow-on scenarios on first follow-on.
        let tmp = tempdir().unwrap();
        make_feature_with_spec(tmp.path(), "specs/042-foo", "042 — Foo");
        let tasks_path = tmp.path().join("specs/042-foo/tasks.md");
        let seed = "# 042 — Foo Tasks\n\n\
                    ## Stage 1 — Bootstrap\n\n\
                    ### 1. Wire up\n\n\
                    - [x] done.\n\n\
                    - **Done when**: done.\n";
        fs::write(&tasks_path, seed).unwrap();
        let mut a = args("specs/042-foo", "First follow-on", "done.");
        a.slug = Some("first".into());
        a.parent_heading = None;
        run(&a, tmp.path()).unwrap();
        let body = fs::read_to_string(&tasks_path).unwrap();
        assert!(
            body.contains("## Phase A — Follow-on scenarios"),
            "expected default Phase A when no Phase letters exist, got:\n{body}"
        );
    }

    #[test]
    fn phased_append_refuses_unknown_parent_heading() {
        let tmp = tempdir().unwrap();
        make_feature_with_spec(tmp.path(), "specs/042-foo", "042 — Foo");
        let tasks_path = tmp.path().join("specs/042-foo/tasks.md");
        fs::write(&tasks_path, phased_tasks_md()).unwrap();
        let mut a = args("specs/042-foo", "Misrouted", "done.");
        a.slug = Some("misrouted".into());
        a.parent_heading = Some("Phase Z — does not exist".into());
        let err = run(&a, tmp.path()).unwrap_err();
        let PrimitiveError::ParentHeadingNotFound {
            heading, available, ..
        } = err
        else {
            panic!("expected ParentHeadingNotFound, got: {err:?}");
        };
        assert_eq!(heading, "Phase Z — does not exist");
        assert!(available.contains("Phase A — Bootstrap"));
        assert!(available.contains("Phase B — Implementation"));
        // File unchanged (the primitive refused before write).
        assert_eq!(fs::read_to_string(&tasks_path).unwrap(), phased_tasks_md());
    }

    #[test]
    fn mixed_structure_treated_as_phased() {
        // A file with both ## N. (flat) and ### N. (phased) is phased per
        // the scenario's edge case. The next task should land under the
        // appropriate phase, not at file bottom as ## N.
        let tmp = tempdir().unwrap();
        make_feature_with_spec(tmp.path(), "specs/042-foo", "042 — Foo");
        let tasks_path = tmp.path().join("specs/042-foo/tasks.md");
        let seed = "# 042 — Foo Tasks\n\n\
                    ## 1. Legacy flat task\n\n\
                    - [x] done.\n\n\
                    - **Done when**: done.\n\n\
                    ## Phase A — New work\n\n\
                    ### 2. First phased task\n\n\
                    - [x] done.\n\n\
                    - **Done when**: done.\n";
        fs::write(&tasks_path, seed).unwrap();
        let mut a = args("specs/042-foo", "Third task", "done.");
        a.slug = Some("third".into());
        a.parent_heading = Some("Phase A — New work".into());
        let result = run(&a, tmp.path()).unwrap();
        // Max across ## 1. and ### 2. is 2, so next is 3.
        assert_eq!(result.task_number, "3");
        let body = fs::read_to_string(&tasks_path).unwrap();
        assert!(body.contains("### 3. Third task"));
        assert!(body.contains("## 1. Legacy flat task"));
    }

    #[test]
    fn flat_file_ignores_parent_heading_arg() {
        // In a flat file, parent_heading is informational only — the task
        // still lands at file bottom as ## N.
        let tmp = tempdir().unwrap();
        make_feature_with_spec(tmp.path(), "specs/042-foo", "042 — Foo");
        let tasks_path = tmp.path().join("specs/042-foo/tasks.md");
        fs::write(&tasks_path, "# 042 — Foo Tasks\n\n## 1. First\n").unwrap();
        let mut a = args("specs/042-foo", "Second", "done.");
        a.parent_heading = Some("Phase A — does not matter".into());
        let result = run(&a, tmp.path()).unwrap();
        assert_eq!(result.task_number, "2");
        let body = fs::read_to_string(&tasks_path).unwrap();
        assert!(body.contains("## 2. Second"));
        assert!(!body.contains("### 2. Second"));
    }

    /// A feature path under an agent config directory or a host-protected path
    /// is refused, before the directory is read (spec 022 tasks 11 and 20) —
    /// a `tasks.md` there could load as a rule (`.claude/rules`) or lie in a
    /// protected directory (`.git`).
    #[test]
    fn a_feature_path_under_a_config_or_protected_directory_is_refused() {
        let tmp = tempdir().unwrap();
        for path in [".claude/rules", ".git/hooks", ".cargo"] {
            let err = run(&args(path, "T", "done"), tmp.path()).unwrap_err();
            assert!(
                matches!(&err, PrimitiveError::InvalidPath { reason, .. }
                    if reason.contains("task 11") || reason.contains("task 20")),
                "{path}: {err:?}"
            );
        }
    }

    fn write_tasks(tmp: &Path, body: &str) {
        make_feature_with_spec(tmp, "specs/042-foo", "042 — Foo");
        fs::write(tmp.join("specs/042-foo/tasks.md"), body).unwrap();
    }

    const SUFFIXED: &str = "# T\n\n## Phase 1\n\n### 10. Ten\n\n- [x] a\n- **Done when**: done.\n\n### 11a. Inserted\n\nSee `scenarios/inserted.md`.\n\n- [ ] b\n- **Done when**: done.\n";

    /// A suffixed number's digits count: with `11a` the highest, the next
    /// task is `12`, and no suffix is ever written.
    #[test]
    fn suffixed_task_is_counted_by_its_digits_when_numbering() {
        let tmp = tempdir().unwrap();
        write_tasks(tmp.path(), SUFFIXED);
        let mut a = args("specs/042-foo", "Next", "done.");
        a.parent_heading = Some("Phase 1".into());
        let result = run(&a, tmp.path()).unwrap();
        assert!(result.appended);
        assert_eq!(result.task_number, "12");
    }

    /// The slug guard names the existing task by its own number: `11a`, not
    /// `11`, which is another task.
    #[test]
    fn suffixed_task_is_reported_whole_by_the_slug_guard() {
        let tmp = tempdir().unwrap();
        write_tasks(tmp.path(), SUFFIXED);
        let mut a = args("specs/042-foo", "Inserted", "done.");
        a.slug = Some("inserted".into());
        let result = run(&a, tmp.path()).unwrap();
        assert!(!result.appended);
        assert_eq!(result.task_number, "11a");
    }

    #[test]
    fn suffixed_task_is_reported_whole_by_the_title_guard() {
        let tmp = tempdir().unwrap();
        write_tasks(tmp.path(), SUFFIXED);
        let mut a = args("specs/042-foo", "Inserted", "done.");
        a.slug = None;
        a.body = Some(vec!["b".into()]);
        a.dedup_title = true;
        let result = run(&a, tmp.path()).unwrap();
        assert!(!result.appended);
        assert_eq!(result.task_number, "11a");
    }

    const COUNTED: &str = "---\nnext-task: 7\n---\n\n# T\n\n## 1. One\n\n- [ ] a\n- **Done when**: done.\n\n## 2. Two\n\n- [ ] b\n- **Done when**: done.\n";

    /// A pruned number is never reissued: with the counter past the highest
    /// number present, the append takes the counter and advances it.
    #[test]
    fn a_counter_past_the_highest_number_is_assigned_and_advanced() {
        let tmp = tempdir().unwrap();
        write_tasks(tmp.path(), COUNTED);
        let result = run(&args("specs/042-foo", "Next", "done."), tmp.path()).unwrap();
        assert_eq!(result.task_number, "7");
        let body = fs::read_to_string(tmp.path().join("specs/042-foo/tasks.md")).unwrap();
        assert!(
            body.starts_with("---\nnext-task: 8\n---\n\n# T\n"),
            "{body}"
        );
        assert!(body.contains("## 7. Next"));
        let again = run(&args("specs/042-foo", "Another", "done."), tmp.path()).unwrap();
        assert_eq!(again.task_number, "8");
    }

    /// A counter at or below the highest number present (a hand edit, a
    /// merge) never causes a duplicate: the highest plus one wins.
    #[test]
    fn a_counter_at_or_below_the_highest_number_never_duplicates() {
        let tmp = tempdir().unwrap();
        write_tasks(tmp.path(), &COUNTED.replace("next-task: 7", "next-task: 2"));
        let result = run(&args("specs/042-foo", "Next", "done."), tmp.path()).unwrap();
        assert_eq!(result.task_number, "3");
        let body = fs::read_to_string(tmp.path().join("specs/042-foo/tasks.md")).unwrap();
        assert!(body.contains("next-task: 4\n"), "{body}");
    }

    /// A file with no counter numbers as it always has and gains no
    /// frontmatter: the counter is maintained where it exists, never created
    /// by an append.
    #[test]
    fn a_file_without_a_counter_gains_none() {
        let tmp = tempdir().unwrap();
        write_tasks(
            tmp.path(),
            &COUNTED.replace("---\nnext-task: 7\n---\n\n", ""),
        );
        let result = run(&args("specs/042-foo", "Next", "done."), tmp.path()).unwrap();
        assert_eq!(result.task_number, "3");
        let body = fs::read_to_string(tmp.path().join("specs/042-foo/tasks.md")).unwrap();
        assert!(body.starts_with("# T\n"), "{body}");
    }

    /// A phased file takes the counter at its own task level.
    #[test]
    fn a_phased_file_honours_the_counter() {
        let tmp = tempdir().unwrap();
        write_tasks(
            tmp.path(),
            "---\nnext-task: 9\n---\n\n# T\n\n## Phase A\n\n### 1. One\n\n- [ ] a\n- **Done when**: done.\n",
        );
        let result = run(&args("specs/042-foo", "Next", "done."), tmp.path()).unwrap();
        assert_eq!(result.task_number, "9");
        let body = fs::read_to_string(tmp.path().join("specs/042-foo/tasks.md")).unwrap();
        assert!(
            body.contains("### 9. Next") && body.contains("next-task: 10\n"),
            "{body}"
        );
    }

    /// A counter that cannot be read stops the append: reading it as absent
    /// would reissue a number it may have been written to keep.
    #[test]
    fn an_unreadable_counter_stops_the_append() {
        let tmp = tempdir().unwrap();
        write_tasks(
            tmp.path(),
            &COUNTED.replace("next-task: 7", "next-task: soon"),
        );
        let err = run(&args("specs/042-foo", "Next", "done."), tmp.path()).unwrap_err();
        assert!(
            matches!(err, PrimitiveError::MalformedTasks { .. }),
            "{err:?}"
        );
    }

    /// A task numbered `u32::MAX` leaves no number to assign, and a counter at
    /// it no counter to write past the task it assigns: either way the append
    /// refuses with the file untouched, since a wrapped `0` is a counter its
    /// own reader refuses (spec 041, review).
    #[test]
    fn a_number_with_no_successor_stops_the_append() {
        for tasks in [
            "# T\n\n## 4294967295. Last\n\n- [ ] a\n- **Done when**: done.\n",
            "---\nnext-task: 4294967295\n---\n\n# T\n\n## 1. One\n\n- [ ] a\n- **Done when**: done.\n",
        ] {
            let tmp = tempdir().unwrap();
            write_tasks(tmp.path(), tasks);
            let err = run(&args("specs/042-foo", "Next", "done."), tmp.path()).unwrap_err();
            assert!(
                matches!(&err, PrimitiveError::MalformedTasks { reason, .. } if reason.contains("4294967295")),
                "{err:?}"
            );
            let body = fs::read_to_string(tmp.path().join("specs/042-foo/tasks.md")).unwrap();
            assert_eq!(body, tasks, "nothing written");
        }
    }

    /// Of many concurrent appends on one `tasks.md`, every task lands, each
    /// under its own number: without the lock, calls that read the same file
    /// pick the same number and the last rename drops the others
    /// (`BE-TXN-002`; spec 022, task 35).
    #[test]
    fn concurrent_appends_on_one_tasks_md_each_land_their_task() {
        use std::sync::{Arc, Barrier};
        let tmp = tempdir().unwrap();
        make_feature_with_spec(tmp.path(), "specs/042-foo", "042 — Foo");
        let racers = 16;
        let barrier = Arc::new(Barrier::new(racers));
        let repo = Arc::new(tmp.path().to_path_buf());
        let handles: Vec<_> = (0..racers)
            .map(|n| {
                let barrier = Arc::clone(&barrier);
                let repo = Arc::clone(&repo);
                std::thread::spawn(move || {
                    let mut a = args("specs/042-foo", &format!("Racer {n}"), "done.");
                    a.slug = Some(format!("racer-{n}"));
                    barrier.wait();
                    run(&a, &repo).unwrap()
                })
            })
            .collect();
        let mut numbers: Vec<String> = handles
            .into_iter()
            .map(|h| h.join().unwrap().task_number)
            .collect();
        numbers.sort_by_key(|n| n.parse::<u32>().unwrap());
        let expected: Vec<String> = (1..=racers).map(|n| n.to_string()).collect();
        assert_eq!(numbers, expected, "every call took its own number");
        let body = fs::read_to_string(tmp.path().join("specs/042-foo/tasks.md")).unwrap();
        for n in 0..racers {
            assert!(
                body.contains(&format!("Racer {n}")),
                "task {n} lost:\n{body}"
            );
        }
    }

    /// The deterministic half: an append waits while another process holds
    /// the lock, and writes nothing until it is released, then reads what the
    /// holder left. A stress run alone could pass without the lock.
    #[test]
    fn an_append_waits_for_the_lock_and_writes_after_it() {
        let tmp = tempdir().unwrap();
        make_feature_with_spec(tmp.path(), "specs/042-foo", "042 — Foo");
        let tasks_path = tmp.path().join("specs/042-foo/tasks.md");
        let held = crate::session::lock_append_task(tmp.path()).unwrap();

        let repo = tmp.path().to_path_buf();
        let waiter = std::thread::spawn(move || {
            run(&args("specs/042-foo", "Waits", "done."), &repo).unwrap()
        });
        std::thread::sleep(std::time::Duration::from_millis(300));
        assert!(
            !tasks_path.exists(),
            "the append wrote while another call held the lock"
        );
        drop(held);
        let result = waiter.join().unwrap();
        assert!(result.appended && result.created);
        assert!(fs::read_to_string(&tasks_path).unwrap().contains("Waits"));
    }

    /// A `mark-task` landing between the read and the write holds no
    /// `append-task` lock, so only the guard keeps it: the append is
    /// refused, the tick stays, and a re-run lands the task (`BE-TXN-002`).
    #[test]
    fn a_mark_task_between_the_read_and_the_write_keeps_both_changes() {
        let tmp = tempdir().unwrap();
        make_feature_with_spec(tmp.path(), "specs/042-foo", "042 — Foo");
        let tasks = tmp.path().join("specs/042-foo/tasks.md");
        fs::write(
            &tasks,
            "# 042\n\n## 1. First\n\n- [ ] Only subtask.\n- **Done when**: ticked.\n",
        )
        .unwrap();
        let repo = tmp.path().to_path_buf();
        let err = guarded::between_read_and_write(
            move || {
                crate::primitives::mark_task::run(
                    &crate::schema::primitives::MarkTaskArgs {
                        feature: "042-foo".into(),
                        task_number: "1".into(),
                        subtask_index: 0,
                        checked: true,
                    },
                    &repo,
                )
                .unwrap();
            },
            || {
                run(
                    &args(
                        "specs/042-foo",
                        "Implement retry",
                        "the scenario is implemented.",
                    ),
                    tmp.path(),
                )
            },
        )
        .unwrap_err();
        assert!(
            matches!(err, PrimitiveError::ChangedSinceRead { .. }),
            "{err:?}"
        );
        let after_refusal = fs::read_to_string(&tasks).unwrap();
        assert!(
            after_refusal.contains("- [x] Only subtask."),
            "{after_refusal}"
        );
        assert!(
            !after_refusal.contains("Implement retry"),
            "{after_refusal}"
        );

        let rerun = run(
            &args(
                "specs/042-foo",
                "Implement retry",
                "the scenario is implemented.",
            ),
            tmp.path(),
        )
        .unwrap();
        assert!(rerun.appended);
        let landed = fs::read_to_string(&tasks).unwrap();
        assert!(landed.contains("- [x] Only subtask."), "{landed}");
        assert!(landed.contains("Implement retry"), "{landed}");
    }
}
