//! A commit's tag: the spec its subject names, read by the template
//! `[review] commit-tag` (spec 083, AC24 and AC25).
//!
//! A template is literal text and `{name}` placeholders. `{spec}` appears
//! exactly once and holds the spec or specs the subject names; each other
//! placeholder is a label matching one word, the last one the rest of the
//! subject. The text `{spec}` matched is split on commas, and the tag is the
//! spec the first piece whose first word is a spec identifier names. With no
//! key the template is [`DEFAULT`], a leading `kind(scope)` such as
//! `feat(083): …`.
//!
//! The tag breaks only the ties a commit's tree leaves (`commit_attribution`):
//! a commit whose directory, checked box or single open plan decides it is
//! attributed whatever its tag names.

use std::path::Path;

use regex::Regex;

use super::{
    PrimitiveError, Result, contained_file, flatten_line, parse_feature_dir, read_text_if_present,
};
use crate::primitives::FeatureForm;
use crate::schema::paths;

/// The section holding the key.
pub(crate) const SECTION: &str = "review";

/// The key holding the template.
pub(crate) const KEY: &str = "commit-tag";

/// The template read when the key is absent: a leading `kind(scope)`, the scope
/// the tag, whatever follows it.
pub(crate) const DEFAULT: &str = "{kind}({spec}){message}";

/// The one placeholder whose text is read.
const SPEC: &str = "spec";

/// A parsed template, compiled to one anchored regular expression whose only
/// capture is `{spec}`'s text.
#[derive(Debug)]
pub(crate) struct Template {
    pattern: Regex,
}

/// One part of a template as written.
enum Part<'a> {
    Literal(&'a str),
    Placeholder(&'a str),
}

impl Template {
    /// The template `text` writes.
    ///
    /// Literal text matches itself; `{spec}` matches the shortest text of one or
    /// more characters that lets the rest match; each other placeholder before
    /// the last matches the shortest run of characters other than whitespace
    /// that does; and the last placeholder, when it is not `{spec}`, matches the
    /// rest of the subject. Adjacent placeholders and `{spec}` in last place are
    /// allowed.
    ///
    /// # Errors
    ///
    /// The reason, for a template with no `{spec}`, with more than one, or with
    /// a `{` no `}` follows.
    pub(crate) fn parse(text: &str) -> std::result::Result<Self, String> {
        let mut parts = Vec::new();
        let mut rest = text;
        while let Some(open) = rest.find('{') {
            if open > 0 {
                parts.push(Part::Literal(&rest[..open]));
            }
            let after = &rest[open + 1..];
            let Some(close) = after.find('}') else {
                return Err("a `{` has no `}` after it".to_owned());
            };
            parts.push(Part::Placeholder(&after[..close]));
            rest = &after[close + 1..];
        }
        if !rest.is_empty() {
            parts.push(Part::Literal(rest));
        }
        let specs = parts
            .iter()
            .filter(|part| matches!(part, Part::Placeholder(name) if *name == SPEC))
            .count();
        match specs {
            0 => return Err("it holds no `{spec}`".to_owned()),
            1 => {}
            _ => return Err("it holds `{spec}` more than once".to_owned()),
        }
        let last = parts
            .iter()
            .rposition(|part| matches!(part, Part::Placeholder(_)));
        let mut pattern = String::from("^");
        for (index, part) in parts.iter().enumerate() {
            match part {
                Part::Literal(literal) => pattern.push_str(&regex::escape(literal)),
                Part::Placeholder(name) if *name == SPEC => pattern.push_str("(.+?)"),
                Part::Placeholder(_) if Some(index) == last => pattern.push_str("(?:.*)"),
                Part::Placeholder(_) => pattern.push_str(r"(?:\S+?)"),
            }
        }
        pattern.push('$');
        let pattern = Regex::new(&pattern).map_err(|error| error.to_string())?;
        Ok(Self { pattern })
    }

    /// The template read when the key is absent ([`DEFAULT`]).
    pub(crate) fn default_template() -> Option<Self> {
        Self::parse(DEFAULT).ok()
    }

    /// The spec `subject` names as this template reads it: of the text `{spec}`
    /// matched, split on commas, the first piece whose first word is a spec
    /// identifier (`parse_feature_dir` of the word with a placeholder slug, so
    /// `1234.1` names a branch-scoped spec). `None` when the template does not
    /// match or no piece names a spec. Whether the commit's tree holds that spec
    /// is the caller's to ask.
    pub(crate) fn tag(&self, subject: &str) -> Option<FeatureForm> {
        let text = self.pattern.captures(subject)?.get(1)?.as_str();
        text.split(',')
            .filter_map(|piece| piece.split_whitespace().next())
            .find_map(|word| parse_feature_dir(&format!("{word}-x")))
    }
}

/// The template a configuration holds, read leniently for a walked commit: the
/// default when `table` holds no key, and `None`, so no tag, when its value is
/// not a string or does not parse.
pub(crate) fn lenient(table: &toml::Table) -> Option<Template> {
    match value_in(table) {
        None => Template::default_template(),
        Some(toml::Value::String(text)) => Template::parse(text).ok(),
        Some(_) => None,
    }
}

/// Check the template a configuration holds, for the configuration a primitive
/// ends at: an absent key is the default, and a present one must be a string
/// that parses.
///
/// # Errors
///
/// [`PrimitiveError::InvalidCommitTag`] naming `file`, the value flattened to one
/// line, and the reason.
pub(crate) fn strict(value: Option<&toml::Value>, file: &Path) -> Result<()> {
    let Some(value) = value else {
        return Ok(());
    };
    let reason = match value {
        toml::Value::String(text) => match Template::parse(text) {
            Ok(_) => return Ok(()),
            Err(reason) => reason,
        },
        _ => "it is not a string".to_owned(),
    };
    Err(PrimitiveError::InvalidCommitTag {
        path: file.to_path_buf(),
        value: flatten_line(&value.to_string()),
        reason,
    })
}

/// Check the template the working tree's configuration holds, for a primitive
/// that ends at the working tree and reads no other configuration strictly.
///
/// # Errors
///
/// As [`strict`]; [`PrimitiveError::Toml`] naming the file when it does not
/// parse; and [`PrimitiveError::InvalidPath`] or [`PrimitiveError::Io`] when the
/// file leaves the project or cannot be read.
pub(crate) fn working_tree(repo: &Path) -> Result<()> {
    let (file, name) = paths::resolve_config(repo);
    contained_file(repo, &file)?;
    let Some(text) = read_text_if_present(&file)? else {
        return Ok(());
    };
    let table: toml::Table = toml::from_str(&text).map_err(|source| PrimitiveError::Toml {
        path: Path::new(name).to_path_buf(),
        source,
    })?;
    strict(value_in(&table), Path::new(name))
}

/// The value of `[review] commit-tag` in `table`, when its `review` is a table
/// holding the key.
fn value_in(table: &toml::Table) -> Option<&toml::Value> {
    table.get(SECTION)?.as_table()?.get(KEY)
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;

    fn seq(number: u32) -> FeatureForm {
        parse_feature_dir(&format!("{number:03}-x")).unwrap()
    }

    fn tag(template: &str, subject: &str) -> Option<FeatureForm> {
        Template::parse(template).unwrap().tag(subject)
    }

    /// AC24: a work-item template reads the spec after the id, and a subject it
    /// does not match carries no tag.
    #[test]
    fn a_work_item_template_tags_the_spec_after_the_id() {
        let template = "{work item id} - {spec}: {message}";
        assert_eq!(tag(template, "123 - 022: x"), Some(seq(22)));
        assert_eq!(tag(template, "123 - x"), None);
        assert_eq!(tag(template, "123 - correct the parser"), None);
        assert_eq!(
            tag(template, "123 - 1234.1: a branch-scoped spec"),
            parse_feature_dir("1234.1-x")
        );
    }

    /// A tag's word is read as a directory's name is, so a word that opens with a
    /// spec's number and holds a `.` names that spec, as one holding none does
    /// (spec 051 task 40).
    #[test]
    fn a_word_holding_a_dot_after_a_number_names_that_spec() {
        let default = Template::default_template().unwrap();
        assert_eq!(default.tag("fix(022-mod.rs): x"), Some(seq(22)));
        assert_eq!(default.tag("fix(022-mod): x"), Some(seq(22)));
    }

    /// AC24: the default reads a leading `kind(scope)`'s first spec named, every
    /// piece's first word read in order.
    #[test]
    fn the_default_tags_the_first_spec_a_leading_scope_names() {
        let default = Template::default_template().unwrap();
        assert_eq!(default.tag("docs(agents, 063): x"), Some(seq(63)));
        assert_eq!(default.tag("fix(022, 030): x"), Some(seq(22)));
        assert_eq!(default.tag("impl(000) task 24: x"), Some(seq(0)));
        assert_eq!(default.tag("feat(083)"), Some(seq(83)));
        assert_eq!(default.tag("fix(022 analyze): x"), Some(seq(22)));
        // A kind holding a space is no leading scope, as the retired parser read it.
        assert_eq!(default.tag("agents: a rule (2026-11-25)"), None);
        assert_eq!(default.tag("123 - fix(022): x"), None);
        assert_eq!(default.tag("chore: x"), None);
        assert_eq!(default.tag("Merge branch 'main'"), None);
    }

    /// A placeholder before the last matches one word, so a template naming the
    /// spec after a label reads only a subject whose label is one word.
    #[test]
    fn each_placeholder_before_the_last_matches_one_word() {
        assert_eq!(
            tag("{id} - {spec} {message}", "PROJ-42 - 022 x"),
            Some(seq(22))
        );
        assert_eq!(tag("{id} - {spec} {message}", "two words - 022 x"), None);
        // `{spec}` last takes the rest of the subject.
        assert_eq!(tag("{id} - {spec}", "123 - 022, 030"), Some(seq(22)));
        // Adjacent placeholders take the shortest match that lets the rest match.
        assert_eq!(tag("{a}{spec}: {m}", "x022: y"), Some(seq(22)));
        assert_eq!(tag("[{spec}] {m}", "[022] y"), Some(seq(22)));
    }

    /// AC25: the three malformed forms are refused, each with its reason.
    #[test]
    fn a_template_with_no_spec_two_or_an_open_brace_is_refused() {
        assert_eq!(
            Template::parse("{kind}: {message}").unwrap_err(),
            "it holds no `{spec}`"
        );
        assert_eq!(
            Template::parse("{spec} {spec}").unwrap_err(),
            "it holds `{spec}` more than once"
        );
        assert_eq!(
            Template::parse("{kind}({spec").unwrap_err(),
            "a `{` has no `}` after it"
        );
        assert_eq!(
            Template::parse("{kind}({spec}){message").unwrap_err(),
            "a `{` has no `}` after it"
        );
        // A `}` with no `{` before it is literal text.
        assert_eq!(tag("{spec}} {m}", "022} y"), Some(seq(22)));
    }

    /// Literal text is matched as itself, never as a pattern.
    #[test]
    fn literal_text_is_escaped() {
        assert_eq!(tag("{id}.*{spec}", "1.*022"), Some(seq(22)));
        assert_eq!(tag("{id}.*{spec}", "1xx022"), None);
    }

    /// The lenient reading: an absent key is the default, a malformed or
    /// non-string one reads no tag.
    #[test]
    fn a_walked_commits_template_is_read_leniently() {
        let table = |text: &str| toml::from_str::<toml::Table>(text).unwrap();
        assert!(lenient(&table("")).unwrap().tag("feat(022): x").is_some());
        assert!(
            lenient(&table("[review]\n"))
                .unwrap()
                .tag("feat(022): x")
                .is_some()
        );
        let custom = lenient(&table("[review]\ncommit-tag = \"{id} - {spec}: {m}\"\n")).unwrap();
        assert_eq!(custom.tag("123 - 022: x"), Some(seq(22)));
        assert_eq!(custom.tag("feat(022): x"), None);
        assert!(lenient(&table("[review]\ncommit-tag = \"{id}\"\n")).is_none());
        assert!(lenient(&table("[review]\ncommit-tag = 3\n")).is_none());
    }

    /// The strict reading: a malformed template is an error naming the file, the
    /// value on one line, and the reason; an absent or valid one passes.
    #[test]
    fn the_end_trees_template_is_read_strictly() {
        let file = Path::new(".ductus/config.toml");
        assert!(strict(None, file).is_ok());
        let valid = toml::Value::String("{id} - {spec}: {m}".to_owned());
        assert!(strict(Some(&valid), file).is_ok());
        let error = strict(Some(&toml::Value::String("{id}\n- x".to_owned())), file)
            .unwrap_err()
            .to_string();
        assert!(error.contains(".ductus/config.toml"), "{error}");
        assert!(error.contains("it holds no `{spec}`"), "{error}");
        assert!(!error.contains('\n'), "{error}");
        let error = strict(Some(&toml::Value::Integer(3)), file)
            .unwrap_err()
            .to_string();
        assert!(error.contains("it is not a string"), "{error}");
    }
}
