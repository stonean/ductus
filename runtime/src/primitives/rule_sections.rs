//! The rule sections of a rule file — one reading of what a rule is.
//!
//! `check-rule-ids` and the exec `/{project}:analyze` walker both read rule
//! files, and they must agree on which headings define a rule. The walker
//! used to treat any level-3 heading as one while `check-rule-ids` matched
//! the rule-ID grammar, so the rules one assessed and the IDs the other knew
//! could differ over the same file. Both now take the heading grammar from
//! here (spec 060).
//!
//! A section's tier is derived from its Statement's RFC 2119 keyword, as the
//! rule-format data models state (`specs/008-security-rules/data-model.md`
//! §Severity classification): MUST or MUST NOT is MUST-tier, SHOULD or SHOULD
//! NOT is SHOULD-tier. The format keeps a Statement's keywords in one tier,
//! and the shipped rule files are held to it by a test below. A Statement in
//! a rule file a project authors or pins is not, so one carrying both still
//! states a blocking obligation and is read as MUST-tier. One carrying
//! neither has no tier, and the walker records it unexamined rather than
//! assessing it in a tier nobody stated.

#![allow(clippy::expect_used)]

use std::sync::OnceLock;

use regex::Regex;

use crate::primitives::parse_atx_heading;
use crate::schema::severity::RuleSeverity;

/// One rule section of a rule file.
#[derive(Debug)]
pub(crate) struct RuleSection {
    /// The rule ID its heading carries (e.g. `CFG-CONST-001`).
    pub(crate) id: String,
    /// Its heading line, trimmed, so a reader can check its level and that
    /// it holds the ID alone (spec 080).
    pub(crate) heading: String,
    /// The section's first block quote, `>` markers stripped and lines
    /// joined with single spaces. Empty when the section has none.
    pub(crate) statement: String,
    /// The section's first `**Verification:**` field, from its marker to the
    /// next `**Field:**` line or heading, blank lines and every block between
    /// included. Blocks are separated by a blank line; a wrapped paragraph's
    /// lines are joined with single spaces, while a table row, a list item
    /// and a fenced block keep their line breaks, so a table after the first
    /// blank line, as BE-API-001's header values follow its paragraph, stays
    /// readable. `None` when absent or empty.
    pub(crate) verification: Option<String>,
}

impl RuleSection {
    /// The rule's tier, from the RFC 2119 keyword in its Statement: MUST-tier
    /// when the Statement carries `MUST` (so `MUST NOT` too), otherwise
    /// SHOULD-tier when it carries `SHOULD`, otherwise `None`.
    ///
    /// Keywords are whole tokens matched case-sensitively. The rule files
    /// write them in capitals, and a lowercase "must" in a Statement's prose
    /// is not an obligation keyword.
    pub(crate) fn tier(&self) -> Option<RuleSeverity> {
        let mut should = false;
        for token in self.tokens() {
            match token {
                "MUST" => return Some(RuleSeverity::Must),
                "SHOULD" => should = true,
                _ => {}
            }
        }
        should.then_some(RuleSeverity::Should)
    }

    /// Whether the Statement carries both `MUST` and `SHOULD`: MUST-tier by
    /// [`Self::tier`], and able to fail on either clause (spec 082).
    pub(crate) fn carries_both_tiers(&self) -> bool {
        statement_carries_both_tiers(&self.statement)
    }

    /// The Statement's whole tokens, see [`statement_tokens`].
    fn tokens(&self) -> impl Iterator<Item = &str> {
        statement_tokens(&self.statement)
    }
}

/// Whether a Statement carries both `MUST` and `SHOULD`: the one reading of
/// "a rule that can fail in either tier", shared by [`RuleSection`], which
/// the record's refusal of a mislabelled finding uses, and the exec walker,
/// which counts a finding in the rule's own tier unless this holds.
pub(crate) fn statement_carries_both_tiers(statement: &str) -> bool {
    statement_tokens(statement).any(|token| token == "MUST")
        && statement_tokens(statement).any(|token| token == "SHOULD")
}

/// A Statement's whole tokens, split on every non-alphanumeric character.
/// Every keyword check reads the Statement through this, so two checks cannot
/// disagree about what counts as a keyword.
fn statement_tokens(statement: &str) -> impl Iterator<Item = &str> {
    statement.split(|c: char| !c.is_ascii_alphanumeric())
}

/// [`section_digests`]' file digest of `content`, the form the tests use.
#[cfg(test)]
pub(crate) fn rules_digest(content: &str) -> String {
    section_digests(&parse_rule_sections(content)).0
}

/// A digest of what a rule file asks of a spec, over the sections
/// [`parse_rule_sections`] parsed from it, the one reading of what a rule
/// is: each rule's ID, Statement and Verification, in heading order. A
/// Rationale or any prose between rules moves nothing, and neither does a
/// deprecation label; a Statement or Verification edit, a rule added,
/// removed or reordered, moves it (spec 082). Beside it, each rule's own text
/// digested the same way, by its ID, sections sharing an ID digested together
/// in order, so a rule whose digest is unchanged reads as it did (spec 088,
/// AC2).
///
/// Each field is length-prefixed, and a Verification's absence is its own
/// byte, so no two different rule sets hash alike by running a boundary
/// together. The digest of a file with no rule is the digest of nothing.
pub(crate) fn section_digests(
    sections: &[RuleSection],
) -> (String, std::collections::BTreeMap<String, String>) {
    use sha2::{Digest, Sha256};

    fn feed(hasher: &mut Sha256, section: &RuleSection) {
        let mut field = |bytes: &[u8]| {
            hasher.update((bytes.len() as u64).to_le_bytes());
            hasher.update(bytes);
        };
        field(section.id.as_bytes());
        field(section.statement.as_bytes());
        match &section.verification {
            Some(verification) => {
                field(b"1");
                field(verification.as_bytes());
            }
            None => field(b"0"),
        }
    }
    let mut file = Sha256::new();
    let mut by_rule: std::collections::BTreeMap<String, Sha256> = std::collections::BTreeMap::new();
    for section in sections {
        feed(&mut file, section);
        feed(by_rule.entry(section.id.clone()).or_default(), section);
    }
    let rules = by_rule
        .into_iter()
        .map(|(id, hasher)| (id, crate::primitives::hex(&hasher.finalize())))
        .collect();
    (crate::primitives::hex(&file.finalize()), rules)
}

/// The rule-ID grammar a rule heading is read by: one statement of it, which
/// [`heading_id_regex`] and [`named_rule_ids`] both build on.
const RULE_ID: &str = r"[A-Z]{2,5}-[A-Z][A-Z0-9]+-\d{3,4}";

/// Each rule ID `text` names, a token the rule-ID grammar matches, so a rule
/// whose Statement or Verification names another is judged again when that
/// one changes (spec 088).
pub(crate) fn named_rule_ids(text: &str) -> std::collections::BTreeSet<String> {
    static R: OnceLock<Regex> = OnceLock::new();
    R.get_or_init(|| Regex::new(&format!(r"\b({RULE_ID})\b")).expect("hard-coded regex compiles"))
        .captures_iter(text)
        .map(|found| found[1].to_string())
        .collect()
}

/// `### BE-AUTHN-001` — matches rule-ID headings inside a rule file. The
/// category segment follows the schema grammar `[A-Z][A-Z0-9]*` (digits are
/// permitted after the first letter, e.g. `FE-A11YFORM-001`), per
/// `specs/008-security-rules/data-model.md`.
///
/// What this gives up: a heading the grammar rejects opens no rule, so a
/// malformed rule heading, such as `### be-authn-001` or a rule at level 5,
/// is no rule to [`parse_rule_sections`] and no reader of it sees one.
/// Neither does a heading [`parse_atx_heading`] rejects, though `CommonMark`
/// renders it as one: a tab after the `#` run, as in `###\tBE-AUTHN-001`.
/// [`other_headings`] lists both kinds, so analyze's integrity checks can
/// find one (spec 080).
pub(crate) fn heading_id_regex() -> &'static Regex {
    static R: OnceLock<Regex> = OnceLock::new();
    R.get_or_init(|| {
        Regex::new(&format!(r"(?m)^#{{2,4}}\s+({RULE_ID})\b")).expect("hard-coded regex compiles")
    })
}

/// Each rule heading in `content`, in order, with the byte offset its line
/// starts at and the rule ID it defines: the headings [`parse_rule_sections`]
/// opens a section at, a line [`parse_atx_heading`] reads as a heading and
/// [`heading_id_regex`] matches. A line inside a fenced block is the block's
/// content, so a rule heading there, an example, defines no rule (008's data
/// model, Rule file structure). `check-rule-ids` and `read-deprecation-labels`
/// read a file's rules here, so every reader of one sees the same rules.
pub(crate) fn rule_headings(content: &str) -> Vec<(usize, String)> {
    let mut fences = Fences::default();
    let mut headings = Vec::new();
    let mut start = 0;
    for raw in content.split_inclusive('\n') {
        // The line as `str::lines` yields it, so offsets agree with readers
        // that walk `content.lines()`.
        let line = raw.strip_suffix('\n').unwrap_or(raw);
        let line = line.strip_suffix('\r').unwrap_or(line);
        if !fences.holds(line.trim())
            && parse_atx_heading(line).is_some()
            && let Some(cap) = heading_id_regex().captures(line)
        {
            headings.push((start, cap[1].to_string()));
        }
        start += raw.len();
    }
    headings
}

/// An ATX heading whose `#` run, one to six long, is followed by a tab.
fn tab_heading_regex() -> &'static Regex {
    static R: OnceLock<Regex> = OnceLock::new();
    R.get_or_init(|| Regex::new(r"^[ \t]*#{1,6}\t").expect("hard-coded regex compiles"))
}

/// Each ATX heading in `content` that opens no rule section, with its
/// 1-based line, its text, trimmed, and its body: what [`parse_rule_sections`]
/// gives up, a malformed rule heading among them. The body is the lines under
/// the heading up to the next heading of any level, blank lines at either end
/// dropped, so a reader judges whether the heading heads a rule without
/// reading the file (spec 080, task 57). A `#`-led line inside a fenced block
/// is the block's content, as [`parse_rule_sections`] reads it, so it is no
/// heading here either.
pub(crate) fn other_headings(content: &str) -> Vec<(usize, String, String)> {
    let lines: Vec<&str> = content.lines().collect();
    // A heading here is what `CommonMark` renders as one, which is wider than
    // what the shared parser takes: it also counts a `#` run followed by a
    // tab, which `parse_atx_heading` rejects, so that heading opens no rule
    // and is listed rather than seen nowhere. Kept local, since widening the
    // shared parser would change every reader of it. `fences` sees every line
    // in order, so it is asked first.
    let mut fences = Fences::default();
    let headings: Vec<usize> = (0..lines.len())
        .filter(|&i| {
            !fences.holds(lines[i].trim())
                && (parse_atx_heading(lines[i]).is_some() || tab_heading_regex().is_match(lines[i]))
        })
        .collect();
    let opens_rule =
        |line: &str| parse_atx_heading(line).is_some() && heading_id_regex().is_match(line);
    headings
        .iter()
        .enumerate()
        .filter(|&(_, &i)| !opens_rule(lines[i]))
        .map(|(k, &i)| {
            let end = headings.get(k + 1).copied().unwrap_or(lines.len());
            let mut under = &lines[i + 1..end];
            while let [first, rest @ ..] = under
                && first.trim().is_empty()
            {
                under = rest;
            }
            while let [rest @ .., last] = under
                && last.trim().is_empty()
            {
                under = rest;
            }
            (i + 1, lines[i].trim().to_owned(), under.join("\n"))
        })
        .collect()
}

/// The lines of the rule section whose heading [`rule_headings`] found at
/// `heading_start` that carry the deprecation label token `**DEPRECATED`, as
/// 0-based indices into `content.lines()`, in order.
///
/// The one label reader: `check-rule-ids` calls a rule deprecated when this is
/// non-empty, and `read-deprecation-labels` lists these lines, so the two
/// cannot disagree. The section runs from the heading to the next heading of
/// the same or higher level; deeper headings, another rule's included, stay
/// inside it, and an offset that opens no heading has no section. A line
/// inside a fenced block is the block's content, as [`rule_headings`] reads
/// it: a heading there ends no section and a label there labels nothing. The
/// bold-uppercase token avoids a prose mention of "deprecated". Slicing only
/// happens at line boundaries, so it cannot land inside a multi-byte
/// character.
pub(crate) fn section_label_lines(content: &str, heading_start: usize) -> Vec<usize> {
    let first = content[..heading_start].matches('\n').count();
    let mut lines = content[heading_start..].lines().enumerate();
    let Some((_, heading_line)) = lines.next() else {
        return Vec::new();
    };
    let Some((heading_level, _)) = parse_atx_heading(heading_line) else {
        return Vec::new();
    };
    let mut fences = Fences::default();
    let mut found = Vec::new();
    for (offset, line) in lines {
        if fences.holds(line.trim()) {
            continue;
        }
        if let Some((level, _)) = parse_atx_heading(line)
            && level <= heading_level
        {
            break;
        }
        if line.contains("**DEPRECATED") {
            found.push(first + offset);
        }
    }
    found
}

/// Every rule section in `content`, in heading order.
///
/// A section opens at a heading [`heading_id_regex`] matches and runs to the
/// next rule heading, or to the next heading of the same or higher level,
/// the boundary `check-rule-ids` uses to scope a deprecation label. A deeper
/// heading that is not a rule's is a subsection and stays in scope. The
/// Statement is the section's first block quote. The Verification runs to the
/// next `**Field:**` line or any heading, every block between included. A
/// line inside a fenced block, its delimiters included, is the block's content:
/// a `#`-led line there is no heading and a `**Field:**`-shaped one no field
/// ([`Fences`]).
pub(crate) fn parse_rule_sections(content: &str) -> Vec<RuleSection> {
    let mut sections = Vec::new();
    let mut open: Option<OpenSection> = None;
    let mut fences = Fences::default();
    for line in content.lines() {
        let trimmed = line.trim();
        let in_fence = fences.holds(trimmed);
        if !in_fence && let Some((level, _)) = parse_atx_heading(line) {
            let rule_id = heading_id_regex()
                .captures(line)
                .map(|cap| cap[1].to_string());
            let closes = rule_id.is_some() || open.as_ref().is_some_and(|s| level <= s.level);
            if closes && let Some(section) = open.take() {
                sections.push(section.finish());
            }
            match (rule_id, open.as_mut()) {
                (Some(id), _) => open = Some(OpenSection::new(id, line.trim().to_owned(), level)),
                // A subsection heading ends a paragraph in progress.
                (None, Some(section)) => section.end_paragraphs(),
                (None, None) => {}
            }
            continue;
        }
        if let Some(section) = open.as_mut() {
            section.read(trimmed, line, in_fence);
        }
    }
    if let Some(section) = open {
        sections.push(section.finish());
    }
    sections
}

/// Where a section's reader stands in its Statement block quote.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Quote {
    NotStarted,
    Reading,
    Done,
}

/// Where a section's reader stands in its Verification field.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Paragraph {
    NotStarted,
    Reading,
    Done,
}

/// A rule section being read, line by line.
struct OpenSection {
    id: String,
    heading: String,
    level: u8,
    statement: Vec<String>,
    quote: Quote,
    /// The field's lines as read, blank ones included, trailing whitespace
    /// trimmed: [`render_verification`] joins them at the end.
    verification: Vec<String>,
    paragraph: Paragraph,
}

impl OpenSection {
    fn new(id: String, heading: String, level: u8) -> Self {
        Self {
            id,
            heading,
            level,
            statement: Vec::new(),
            quote: Quote::NotStarted,
            verification: Vec::new(),
            paragraph: Paragraph::NotStarted,
        }
    }

    /// Read one non-heading line of the section, trimmed and as it stands.
    /// `in_fence` says it is a fenced block's line, which opens no quote, no
    /// Verification and no field.
    fn read(&mut self, trimmed: &str, raw: &str, in_fence: bool) {
        let quoted = if in_fence {
            None
        } else {
            trimmed.strip_prefix('>')
        };
        match (self.quote, quoted) {
            (Quote::NotStarted | Quote::Reading, Some(rest)) => {
                self.quote = Quote::Reading;
                let rest = rest.trim();
                if !rest.is_empty() {
                    self.statement.push(rest.to_string());
                }
            }
            (Quote::Reading, None) => self.quote = Quote::Done,
            _ => {}
        }
        match self.paragraph {
            Paragraph::NotStarted => {
                if !in_fence && let Some(rest) = trimmed.strip_prefix("**Verification:**") {
                    self.paragraph = Paragraph::Reading;
                    self.push_verification(rest.trim());
                }
            }
            Paragraph::Reading => {
                if !in_fence && is_field_line(trimmed) {
                    self.paragraph = Paragraph::Done;
                } else {
                    self.push_verification(raw.trim_end());
                }
            }
            Paragraph::Done => {}
        }
    }

    fn push_verification(&mut self, line: &str) {
        self.verification.push(line.to_string());
    }

    /// A heading inside the section ends the Statement and any Verification
    /// paragraph in progress.
    fn end_paragraphs(&mut self) {
        if self.quote == Quote::Reading {
            self.quote = Quote::Done;
        }
        if self.paragraph == Paragraph::Reading {
            self.paragraph = Paragraph::Done;
        }
    }

    fn finish(self) -> RuleSection {
        RuleSection {
            id: self.id,
            heading: self.heading,
            statement: self.statement.join(" "),
            verification: render_verification(&self.verification),
        }
    }
}

/// Whether `trimmed` opens a `**Field:**` paragraph, which ends a
/// Verification: `**Source:**`, `**Rationale:**`, `**DEPRECATED in 0.5.0:**`.
/// A line that merely begins with bold text is a continuation.
fn is_field_line(trimmed: &str) -> bool {
    static R: OnceLock<Regex> = OnceLock::new();
    R.get_or_init(|| Regex::new(r"^\*\*[A-Za-z][^*]*:\*\*").expect("hard-coded regex compiles"))
        .is_match(trimmed)
}

/// What kind of line an entry of a block was, which decides whether the next
/// line joins it.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Entry {
    Paragraph,
    Item,
    Row,
    Fence,
}

/// An open fence's delimiter: its character, a backtick or a tilde, and how
/// many of it the opening line ran.
#[derive(Clone, Copy)]
pub(crate) struct FenceRun {
    mark: u8,
    len: usize,
}

impl FenceRun {
    /// The fence `trimmed` opens: a run of three or more backticks or tildes,
    /// then an info string, which in a backtick fence holds no backtick, as
    /// `CommonMark`'s fenced code blocks open.
    pub(crate) fn opened_by(trimmed: &str) -> Option<Self> {
        let mark = *trimmed.as_bytes().first()?;
        if mark != b'`' && mark != b'~' {
            return None;
        }
        let len = trimmed.bytes().take_while(|&b| b == mark).count();
        // The run is ASCII, so `len` is a character boundary.
        let info_ok = mark == b'~' || !trimmed[len..].contains('`');
        (len >= 3 && info_ok).then_some(Self { mark, len })
    }

    /// Whether `trimmed` closes this fence: a run of its character at least as
    /// long as the opening one, with nothing after it, so a line such as
    /// ```` ```sh ```` inside a longer fence is the fence's content.
    pub(crate) fn closed_by(self, trimmed: &str) -> bool {
        let len = trimmed.bytes().take_while(|&b| b == self.mark).count();
        len >= self.len && trimmed[len..].trim().is_empty()
    }
}

/// Whether each line of a file, asked in order, belongs to a fenced block:
/// the opening delimiter, every line up to the closing one, and that one. A
/// fence opens and closes as [`FenceRun`] says, which [`render_verification`]
/// also reads, and one left open runs to the end of the file, as `CommonMark`
/// renders it.
#[derive(Default)]
pub(crate) struct Fences(Option<FenceRun>);

impl Fences {
    /// Whether `trimmed`, the next line, is a fenced block's line.
    pub(crate) fn holds(&mut self, trimmed: &str) -> bool {
        if let Some(open) = self.0 {
            if open.closed_by(trimmed) {
                self.0 = None;
            }
            return true;
        }
        self.0 = FenceRun::opened_by(trimmed);
        self.0.is_some()
    }
}

/// A list item line: a `-`, `*` or `+` bullet, or an `N.` marker, then a space.
fn is_list_item(trimmed: &str) -> bool {
    let digits = trimmed.bytes().take_while(u8::is_ascii_digit).count();
    ["- ", "* ", "+ "]
        .iter()
        .any(|marker| trimmed.starts_with(marker))
        || (digits > 0 && trimmed[digits..].starts_with(". "))
}

/// Render a Verification's lines (blank ones included, as read) as its text:
/// blocks split at blank lines outside a fence and joined with one blank line;
/// within a block a wrapped paragraph or list item's continuation joins with a
/// single space, and a table row, list item or fence line keeps its own line.
/// `None` when nothing is left.
fn render_verification(lines: &[String]) -> Option<String> {
    let mut blocks: Vec<Vec<String>> = Vec::new();
    let mut block: Vec<String> = Vec::new();
    let mut last = Entry::Paragraph;
    let mut fence: Option<FenceRun> = None;
    for line in lines {
        let trimmed = line.trim();
        if let Some(open) = fence {
            block.push(line.clone());
            if open.closed_by(trimmed) {
                fence = None;
            }
            continue;
        }
        if trimmed.is_empty() {
            if !block.is_empty() {
                blocks.push(std::mem::take(&mut block));
            }
            continue;
        }
        if let Some(run) = FenceRun::opened_by(trimmed) {
            fence = Some(run);
            block.push(line.clone());
            last = Entry::Fence;
        } else if trimmed.starts_with('|') {
            block.push(trimmed.to_string());
            last = Entry::Row;
        } else if is_list_item(trimmed) {
            block.push(line.clone());
            last = Entry::Item;
        } else if matches!(last, Entry::Paragraph | Entry::Item)
            && let Some(previous) = block.last_mut()
        {
            previous.push(' ');
            previous.push_str(trimmed);
        } else {
            block.push(trimmed.to_string());
            last = Entry::Paragraph;
        }
    }
    if !block.is_empty() {
        blocks.push(block);
    }
    let text = blocks
        .iter()
        .map(|block| block.join("\n"))
        .collect::<Vec<_>>()
        .join("\n\n");
    (!text.is_empty()).then_some(text)
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;

    fn rule(id: &str, statement: &str, verification: &str) -> String {
        format!(
            "### {id}\n\n> {statement}\n\n**Rationale:** Why.\n\n**Verification:** {verification}\n"
        )
    }

    fn only(content: &str) -> RuleSection {
        let sections = parse_rule_sections(content);
        assert_eq!(sections.len(), 1, "{sections:?}");
        sections.into_iter().next().unwrap()
    }

    fn tier_of(statement: &str) -> Option<RuleSeverity> {
        only(&rule("TS-RULE-001", statement, "v")).tier()
    }

    /// Whether a section's Statement carries keywords of both tiers, read
    /// through the same tokens [`RuleSection::tier`] reads.
    fn mixes_tiers(section: &RuleSection) -> bool {
        section.tokens().any(|token| token == "MUST")
            && section.tokens().any(|token| token == "SHOULD")
    }

    fn statement_mixes_tiers(statement: &str) -> bool {
        mixes_tiers(&only(&rule("TS-RULE-001", statement, "v")))
    }

    /// Every rule file shipped under `framework/rules/`, sorted.
    fn shipped_rule_files() -> Vec<std::path::PathBuf> {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../framework/rules");
        let mut files: Vec<_> = std::fs::read_dir(&dir)
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .filter(|path| path.extension().is_some_and(|ext| ext == "md"))
            .collect();
        files.sort();
        assert!(!files.is_empty(), "no rule files under {}", dir.display());
        files
    }

    /// A rule file's digest covers each rule's ID, Statement and Verification
    /// and nothing else: a Rationale edit and prose between rules leave it, a
    /// Statement edit, a Verification edit, a rule added and a rule reordered
    /// move it (spec 082, AC5).
    #[test]
    fn a_rationale_edit_leaves_the_rules_digest_and_a_statement_or_verification_edit_moves_it() {
        let base = format!(
            "# Rules\n\n{}\n{}",
            rule("TS-RULE-001", "A MUST b.", "Check one."),
            rule("TS-RULE-002", "A SHOULD c.", "Check two.")
        );
        let digest = rules_digest(&base);
        assert_eq!(digest, rules_digest(&base), "a digest is deterministic");

        let rationale = base.replace("**Rationale:** Why.", "**Rationale:** A different why.");
        assert_ne!(rationale, base);
        assert_eq!(
            digest,
            rules_digest(&rationale),
            "a Rationale edit must not move it"
        );
        let prose = base.replace("# Rules\n", "# Rules\n\nSome new introductory prose.\n");
        assert_eq!(
            digest,
            rules_digest(&prose),
            "prose between rules must not move it"
        );

        for edited in [
            base.replace("A MUST b.", "A MUST NOT b."),
            base.replace("Check two.", "Check two, and three."),
            format!("{base}\n{}", rule("TS-RULE-003", "A MAY d.", "Check.")),
            format!(
                "# Rules\n\n{}\n{}",
                rule("TS-RULE-002", "A SHOULD c.", "Check two."),
                rule("TS-RULE-001", "A MUST b.", "Check one.")
            ),
            base.replace("TS-RULE-002", "TS-RULE-009"),
        ] {
            assert_ne!(digest, rules_digest(&edited), "{edited}");
        }
    }

    /// The digest frames each field, so a boundary moved between two fields
    /// is a different rule set, and a file with no rule digests as nothing.
    #[test]
    fn the_rules_digest_frames_each_field() {
        let none = "### TS-RULE-001\n\n> A MUST b.\n";
        let moved = "### TS-RULE-001\n\n> A MUST\n\n**Verification:** b.\n";
        assert_ne!(rules_digest(none), rules_digest(moved));
        let split = format!(
            "{}\n{}",
            rule("TS-RULE-001", "a", "1b"),
            rule("TS-RULE-002", "d", "e")
        );
        let joined = format!(
            "{}\n{}",
            rule("TS-RULE-001", "a1", "b"),
            rule("TS-RULE-002", "d", "e")
        );
        assert_ne!(rules_digest(&split), rules_digest(&joined));
        assert_eq!(rules_digest("# No rules\n"), rules_digest(""));
    }

    /// A rule heading with a tab after its `#` run renders as a heading but
    /// opens no rule, since the shared heading parser rejects it, so
    /// `other_headings` lists it with its body rather than leaving it in no
    /// part of the result (spec 080; `QUAL-DELEG-001`).
    #[test]
    fn a_tab_separated_rule_heading_is_an_other_heading() {
        let content = format!(
            "{}\n###\tTS-RULE-002\n\n> Tests MUST run.\n",
            rule("TS-RULE-001", "Tests SHOULD fail.", "v")
        );
        assert_eq!(parse_rule_sections(&content).len(), 1);
        let other = other_headings(&content);
        assert!(
            other
                .iter()
                .any(|(_, heading, body)| heading == "###\tTS-RULE-002"
                    && body == "> Tests MUST run."),
            "{other:?}"
        );
    }

    #[test]
    fn a_statement_s_keyword_gives_its_tier() {
        assert_eq!(tier_of("Tokens MUST expire."), Some(RuleSeverity::Must));
        assert_eq!(
            tier_of("Tokens MUST NOT be logged."),
            Some(RuleSeverity::Must)
        );
        assert_eq!(tier_of("Tokens SHOULD rotate."), Some(RuleSeverity::Should));
        assert_eq!(
            tier_of("Tokens SHOULD NOT be reused."),
            Some(RuleSeverity::Should)
        );
    }

    /// A Statement carrying both keywords states a blocking obligation, in
    /// either order. No shipped rule has one; this is the reading for a rule
    /// file a project authors or pins.
    #[test]
    fn a_statement_carrying_both_keywords_is_must_tier() {
        assert_eq!(
            tier_of("Lists MUST paginate and SHOULD use cursors."),
            Some(RuleSeverity::Must)
        );
        assert_eq!(
            tier_of("Images SHOULD lazy-load; scripts MUST be split."),
            Some(RuleSeverity::Must)
        );
    }

    /// No keyword, or only a lowercase one, is no tier — never a guessed one.
    #[test]
    fn a_statement_with_no_keyword_has_no_tier() {
        assert_eq!(tier_of("Constants live in one module."), None);
        assert_eq!(tier_of("Callers must not drift apart."), None);
        assert_eq!(tier_of("MUSTARD and SHOULDERS are not keywords."), None);
    }

    #[test]
    fn a_prefixed_statement_is_read_after_its_label() {
        let section = only(
            "### CFG-CONST-001\n\n> **Statement:** Constants MUST live in a single\n> central module.\n\n**Verification:** v\n",
        );
        assert_eq!(
            section.statement,
            "**Statement:** Constants MUST live in a single central module."
        );
        assert_eq!(section.tier(), Some(RuleSeverity::Must));
    }

    #[test]
    fn a_wrapped_verification_is_joined() {
        let section = only(
            "### TS-RULE-001\n\n> A MUST.\n\n**Verification:** Every literal\nthat varies across\n  environments is named.\n\n**Source:** x\n",
        );
        assert_eq!(
            section.verification.as_deref(),
            Some("Every literal that varies across environments is named.")
        );
    }

    /// A Verification runs to the next field, every block after its first
    /// blank line included: a table keeps its rows, as BE-API-001's header
    /// values do, so a reader of the rules listing or an exec-path request
    /// gets it without the rule file (spec 060, scenario
    /// `an-assessment-sees-the-rule-it-asks-about`).
    #[test]
    fn a_table_after_the_verification_is_part_of_it() {
        let section = only(
            "### TS-RULE-001\n\n> A MUST.\n\n**Verification:** The values:\n\n| a | b |\n| --- | --- |\n| 1 | 2 |\n\n**Source:** s\n",
        );
        assert_eq!(
            section.verification.as_deref(),
            Some("The values:\n\n| a | b |\n| --- | --- |\n| 1 | 2 |")
        );
        let shipped = shipped_rule_files()
            .iter()
            .flat_map(|path| parse_rule_sections(&std::fs::read_to_string(path).unwrap()))
            .find(|section| section.id == "BE-API-001")
            .expect("BE-API-001 is shipped");
        let verification = shipped.verification.unwrap();
        assert!(
            verification.contains("their values:\n\n| Header | Value | Applies to |")
                && verification.contains("| `Content-Type` |"),
            "{verification}"
        );
    }

    /// A paragraph or list after the first blank line is the Verification's
    /// too, not only a table: a list keeps its line breaks, a wrapped
    /// paragraph is joined with single spaces, and a wrapped list item's
    /// continuation joins its item.
    #[test]
    fn a_paragraph_or_list_after_the_first_blank_line_is_part_of_it() {
        let section = only(
            "### TS-RULE-001\n\n> A MUST.\n\n**Verification:** v one\nwrapped.\n\nThen a note\nthat wraps.\n\n- first item\n  continued\n- second item\n\n1. ordered\n\n**Source:** s\n",
        );
        assert_eq!(
            section.verification.as_deref(),
            Some(
                "v one wrapped.\n\nThen a note that wraps.\n\n- first item continued\n- second item\n\n1. ordered"
            )
        );
    }

    /// A fenced block keeps its lines and its blank lines.
    #[test]
    fn a_fenced_block_in_a_verification_keeps_its_lines() {
        let section = only(
            "### TS-RULE-001\n\n> A MUST.\n\n**Verification:** v:\n\n```text\na\n\nb\n```\n\nafter\n\n**Source:** s\n",
        );
        assert_eq!(
            section.verification.as_deref(),
            Some("v:\n\n```text\na\n\nb\n```\n\nafter")
        );
    }

    /// A fenced block's `#`-led line and `**Field:**`-shaped line are its
    /// content: neither ends the Verification or closes the rule,
    /// `other_headings` lists neither, and a rule after the closed fence still
    /// opens (060's review, 2026-11-15).
    #[test]
    fn a_fenced_heading_or_field_line_stays_in_the_verification() {
        let content = "### TS-RULE-001\n\n> A MUST.\n\n**Verification:** v:\n\n```sh\n# a comment\n**Note:** x\n> quoted\n```\n\nafter\n\n**Source:** s\n";
        let section = only(content);
        assert_eq!(
            section.verification.as_deref(),
            Some("v:\n\n```sh\n# a comment\n**Note:** x\n> quoted\n```\n\nafter")
        );
        assert_eq!(section.statement, "A MUST.");
        assert_eq!(other_headings(content), Vec::new());
        let next = format!("{content}\n### TS-RULE-002\n\n> B MUST.\n");
        let ids: Vec<String> = parse_rule_sections(&next)
            .into_iter()
            .map(|s| s.id)
            .collect();
        assert_eq!(ids, ["TS-RULE-001", "TS-RULE-002"]);
    }

    /// A fence before the Statement holding a `>` line and a
    /// `**Verification:**` line opens neither the Statement nor the
    /// Verification: both are read from the lines after it.
    #[test]
    fn a_fenced_quote_or_verification_marker_opens_neither() {
        let section = only(
            "### TS-RULE-001\n\n```text\n> not the statement\n**Verification:** not this\n```\n\n> The real MUST.\n\n**Verification:** v\n",
        );
        assert_eq!(section.statement, "The real MUST.");
        assert_eq!(section.verification.as_deref(), Some("v"));
    }

    /// A fence closes only at a bare run of its own character at least as
    /// long as the opening one: a shorter run, or one carrying an info string,
    /// is the fence's content, so a markdown example nesting a fence keeps its
    /// `#` lines inside the Verification (060's review, fix round 1).
    #[test]
    fn a_fence_closes_only_at_a_bare_run_as_long_as_its_opening() {
        let section = only(
            "### TS-RULE-001\n\n> A MUST.\n\n**Verification:** v:\n\n````md\n```\n# a heading in the example\n```\n````\n\n```sh\n```sh\n# b\n```\n\nafter\n\n**Source:** s\n",
        );
        assert_eq!(
            section.verification.as_deref(),
            Some(
                "v:\n\n````md\n```\n# a heading in the example\n```\n````\n\n```sh\n```sh\n# b\n```\n\nafter"
            )
        );
    }

    /// A line of backticks whose info string holds another backtick is no
    /// fence, as `CommonMark` has it, so the field and the rule after it are
    /// read as such.
    #[test]
    fn a_backtick_line_holding_another_backtick_opens_no_fence() {
        let content = "### TS-RULE-001\n\n> A MUST.\n\n**Verification:** v\n```inline``` code\n\n**Source:** s\n\n### TS-RULE-002\n\n> B MUST.\n";
        let sections = parse_rule_sections(content);
        assert_eq!(sections.len(), 2, "{sections:?}");
        assert_eq!(
            sections[0].verification.as_deref(),
            Some("v ```inline``` code")
        );
    }

    /// A line that merely begins with bold text continues the paragraph; only
    /// a `**Field:**` line ends it.
    #[test]
    fn a_bold_led_line_continues_the_verification_and_a_field_ends_it() {
        let section = only(
            "### TS-RULE-001\n\n> A MUST.\n\n**Verification:** a\n**bold** continues\n**Source:** s\n",
        );
        assert_eq!(
            section.verification.as_deref(),
            Some("a **bold** continues")
        );
    }

    #[test]
    fn a_verification_ends_at_the_next_field() {
        let section = only("### TS-RULE-001\n\n> A MUST.\n\n**Verification:** v\n**Source:** s\n");
        assert_eq!(section.verification.as_deref(), Some("v"));
    }

    #[test]
    fn a_missing_or_empty_verification_is_none() {
        assert_eq!(
            only("### TS-RULE-001\n\n> A MUST.\n\n**Rationale:** r\n").verification,
            None
        );
        assert_eq!(
            only("### TS-RULE-001\n\n> A MUST.\n\n**Verification:**\n\n**Source:** s\n")
                .verification,
            None
        );
    }

    /// Deprecation does not change what a section is: the walker still asks
    /// about a deprecated rule, which binds until it is removed.
    #[test]
    fn a_deprecated_section_parses_like_any_other() {
        let section = only(
            "### TS-OLD-001\n\n**DEPRECATED in 0.5.0:** replaced by TS-NEW-002.\n\n> Old MUST.\n\n**Verification:** v\n",
        );
        assert_eq!(section.id, "TS-OLD-001");
        assert_eq!(section.tier(), Some(RuleSeverity::Must));
        assert_eq!(section.verification.as_deref(), Some("v"));
    }

    /// A category heading carries no rule ID, and it ends the rule before it
    /// rather than folding the next category's prose into that rule.
    #[test]
    fn a_category_heading_is_not_a_rule_and_ends_the_one_before_it() {
        let content = format!(
            "# Rules\n\n## CFG-CONST — Constants\n\n{}\n## CFG-ENV — Environment\n\n> Stray MUST quote.\n\n**Verification:** stray\n\n{}",
            rule("CFG-CONST-001", "A MUST.", "first"),
            rule("CFG-ENV-001", "An env SHOULD.", "second"),
        );
        let sections = parse_rule_sections(&content);
        let ids: Vec<&str> = sections.iter().map(|s| s.id.as_str()).collect();
        assert_eq!(ids, ["CFG-CONST-001", "CFG-ENV-001"]);
        assert_eq!(sections[0].verification.as_deref(), Some("first"));
        assert_eq!(sections[1].tier(), Some(RuleSeverity::Should));
    }

    /// A deeper heading is a subsection: it ends the paragraph in progress
    /// but not the rule, while a same-level heading ends the rule.
    #[test]
    fn a_section_ends_at_the_next_same_or_higher_heading() {
        let sections = parse_rule_sections(
            "### TS-RULE-001\n\n> A MUST.\n\n#### Notes\n\n**Verification:** in the subsection\n\n### Not a rule\n\n**Verification:** outside\n",
        );
        assert_eq!(sections.len(), 1, "{sections:?}");
        assert_eq!(
            sections[0].verification.as_deref(),
            Some("in the subsection")
        );
    }

    /// Only the first block quote is the Statement; a later one — a signpost,
    /// a note — is not folded into it.
    #[test]
    fn only_the_first_block_quote_is_the_statement() {
        let section = only(
            "### TS-RULE-001\n\n> Keys MUST rotate.\n\n**Verification:** v\n\n> Note: SHOULD is discussed elsewhere.\n",
        );
        assert_eq!(section.statement, "Keys MUST rotate.");
    }

    /// The rules a file defines are one set to every reader: a heading or a
    /// label inside a fenced block is the block's content, and a tab after
    /// the `#` run opens no rule, so [`rule_headings`] lists what
    /// [`parse_rule_sections`] opens and [`section_label_lines`] passes over
    /// a fenced line (008's data model, Rule file structure; 008 task 52).
    #[test]
    fn every_reader_sees_the_same_rules() {
        let content = "### TS-RULE-001\n\n> A MUST.\n\n**Verification:** v\n\n```\n### TS-RULE-002\n**DEPRECATED in 1.0.0:** x\n```\n\n**DEPRECATED in 1.0.0:** y\n\n###\tTS-RULE-003\n\n### TS-RULE-004\n\n> A MUST.\n\n**Verification:** v\n";
        let headings = rule_headings(content);
        let ids: Vec<&str> = headings.iter().map(|(_, id)| id.as_str()).collect();
        assert_eq!(ids, ["TS-RULE-001", "TS-RULE-004"]);
        let sections: Vec<String> = parse_rule_sections(content)
            .into_iter()
            .map(|section| section.id)
            .collect();
        assert_eq!(sections, ids);
        assert_eq!(section_label_lines(content, headings[0].0), [11]);
    }

    /// Every rule `check-rule-ids` recognizes in the shipped rule files is a
    /// section the walker can assess: it parses, carries a Verification, and
    /// has a tier. A shipped rule failing any of the three would be recorded
    /// unexamined on every exec analyze.
    #[test]
    fn every_shipped_rule_is_assessable() {
        let mut total = 0;
        for file in &shipped_rule_files() {
            let content = std::fs::read_to_string(file).unwrap();
            let headings = rule_headings(&content).len();
            let sections = parse_rule_sections(&content);
            assert_eq!(sections.len(), headings, "{}", file.display());
            for section in &sections {
                assert!(
                    section.verification.is_some() && section.tier().is_some(),
                    "{} {} is not assessable: {section:?}",
                    file.display(),
                    section.id
                );
            }
            total += sections.len();
        }
        assert!(total > 0, "no rule sections in the shipped rule files");
    }

    /// The check below keeps a subject once the shipped files are clean: a
    /// Statement spanning both tiers is caught in either order, and one that
    /// pairs two keywords of a single tier, or adds MAY, is not.
    #[test]
    fn a_statement_mixing_tiers_is_caught_and_a_single_tier_one_is_not() {
        assert!(statement_mixes_tiers(
            "Lists MUST paginate and SHOULD use cursors."
        ));
        assert!(statement_mixes_tiers(
            "Images SHOULD lazy-load; scripts MUST NOT block."
        ));
        assert!(!statement_mixes_tiers(
            "Cookies MUST be Secure and MUST NOT be readable."
        ));
        assert!(!statement_mixes_tiers(
            "Fonts SHOULD be subset and SHOULD NOT be inlined."
        ));
        assert!(!statement_mixes_tiers(
            "Traffic MUST use TLS; loopback MAY use plaintext."
        ));
    }

    /// No shipped rule's Statement spans both tiers. The rule format keeps a
    /// Statement's keywords in one tier (`specs/008-security-rules/data-model.md`
    /// §Severity classification) because a review waiver and cross-pass dedup
    /// both key on the rule ID, so a mixed rule would waive or collapse a
    /// blocking clause together with an advisory one. Every offender is named.
    #[test]
    fn no_shipped_statement_mixes_tiers() {
        let mut total = 0;
        let mut mixed = Vec::new();
        for file in &shipped_rule_files() {
            let content = std::fs::read_to_string(file).unwrap();
            for section in parse_rule_sections(&content) {
                total += 1;
                if mixes_tiers(&section) {
                    mixed.push(section.id);
                }
            }
        }
        assert!(total > 0, "no rule sections in the shipped rule files");
        assert!(
            mixed.is_empty(),
            "{} shipped Statement(s) carry both MUST and SHOULD: {mixed:?}",
            mixed.len()
        );
    }

    /// The list of values a log rule's Statement bars: from the word after
    /// the one word following the first `MUST NOT `, read as the verb,
    /// through the closing "other sensitive field values". `None` when
    /// `MUST NOT ` or the closing phrase is missing.
    fn barred_values(statement: &str) -> Option<&str> {
        const END: &str = "other sensitive field values";
        let (_, after) = statement.split_once("MUST NOT ")?;
        let (_, list) = after.split_once(' ')?;
        let end = list.find(END)? + END.len();
        Some(&list[..end])
    }

    /// The rule section `id` in the shipped rule file `file`, which must
    /// exist: a rule renamed or removed fails the test that reads it.
    fn shipped_section(file: &str, id: &str) -> RuleSection {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../framework/rules")
            .join(file);
        let content = std::fs::read_to_string(&path)
            .unwrap_or_else(|err| panic!("{}: {err}", path.display()));
        parse_rule_sections(&content)
            .into_iter()
            .find(|section| section.id == id)
            .unwrap_or_else(|| panic!("{id} not found in {}", path.display()))
    }

    /// The check below keeps a subject once the shipped lists agree: two
    /// lists that match are equal whatever verb precedes them, one that
    /// lacks a value is caught, and a Statement with no list reads as none.
    #[test]
    fn a_barred_value_list_is_read_and_a_differing_one_is_caught() {
        let logs =
            "Logs MUST NOT contain passwords, session IDs, or other sensitive field values. More.";
        let carriers = "Logs and spans MUST NOT carry passwords, session IDs, or other sensitive field values, wherever.";
        let fewer = "Logs MUST NOT contain passwords, or other sensitive field values.";
        assert_eq!(
            barred_values(logs),
            Some("passwords, session IDs, or other sensitive field values")
        );
        assert_eq!(barred_values(logs), barred_values(carriers));
        assert_ne!(barred_values(logs), barred_values(fewer));
        assert_eq!(barred_values("Logs MUST be structured."), None);
        assert_eq!(barred_values("Logs MUST NOT contain passwords."), None);
    }

    /// `security-cross.md` `SEC-LOG-001` copies `security-backend.md`
    /// `BE-LOG-002`'s list of the values kept out of logs, so a project that
    /// does not install `security-backend.md` is held to the same set (spec
    /// 077's plan, Trade-offs). Neither rule's text points an editor of
    /// `BE-LOG-002` at the copy, so this keeps an edit to one list from
    /// reaching only some project shapes.
    #[test]
    fn sec_log_001_bars_the_values_be_log_002_bars() {
        let backend = shipped_section("security-backend.md", "BE-LOG-002");
        let cross = shipped_section("security-cross.md", "SEC-LOG-001");
        let backend_list = barred_values(&backend.statement)
            .unwrap_or_else(|| panic!("no value list in BE-LOG-002: {}", backend.statement));
        let cross_list = barred_values(&cross.statement)
            .unwrap_or_else(|| panic!("no value list in SEC-LOG-001: {}", cross.statement));
        assert_eq!(
            cross_list, backend_list,
            "SEC-LOG-001's value list has drifted from BE-LOG-002's"
        );
    }
}
