//! Cross-service reference resolution: golden records + a recorded capture.
//!
//! Spec 030's deterministic resolution work — resolve each `references:`
//! entry against the project config's `[services]` registry — resolved
//! through `schema::paths`'s three-tier `CONFIG_CHAIN`; the fixture below
//! deliberately uses the legacy root `.govern.toml` tier — read the linked
//! spec's `status` from its local checkout, classify the outcome — runs
//! through the `resolve-references` runtime primitive, with or without the
//! MCP server. The classification is fully deterministic (no prose read for
//! intent), so its records can be pinned byte for byte.
//!
//! This test pins those records two ways against the `cross-service-basic`
//! fixture, whose `001-consumer` exercises every outcome (its `002-targets`
//! adds the entries that carry a `target`, pinned by the second test):
//!
//!   1. `resolve_references::run` serialized one
//!      `ResolutionRecord` per line equals `golden/cross-service-basic.jsonl`.
//!   2. Byte-identity: that golden equals the capture recorded under
//!      `parity/cross-service/expected.txt` when spec 030 shipped (`3f635df3`).
//!      No host produces those records by hand any more (spec 079), so this
//!      now guards only the bless: a re-blessed golden without an updated
//!      capture, or vice versa, fails the check.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::fs;
use std::path::PathBuf;

use ductus::primitives::resolve_references;
use ductus::schema::primitives::ResolveReferencesArgs;

fn manifest_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

/// `feature`'s records, one `ResolutionRecord` per line in the consumer's
/// `references:` order, from the `cross-service-basic` fixture. The fixture's
/// result fits the default read size, so its lists are inline.
fn records(feature: &str) -> String {
    let repo = manifest_dir().join("tests/fixtures/cross-service-basic");
    let args = ResolveReferencesArgs {
        feature: feature.into(),
    };
    let result = resolve_references::run(&args, &repo).expect("resolve-references runs clean");
    let references = result.references.expect("the fixture's result is inline");
    let mut actual = String::new();
    for record in &references {
        actual.push_str(&serde_json::to_string(record).expect("serialize record"));
        actual.push('\n');
    }
    actual
}

#[test]
fn cross_service_basic_records_match_golden_and_recorded_capture() {
    let actual = records("001-consumer");

    let golden = fs::read_to_string(manifest_dir().join("tests/golden/cross-service-basic.jsonl"))
        .expect("read golden");
    assert_eq!(
        actual, golden,
        "runtime resolution records must match golden/cross-service-basic.jsonl — \
         re-bless by overwriting the golden with the captured records"
    );

    // The recorded capture must be byte-identical to the golden, so a re-bless
    // has to move both; the module doc says why that is all it proves now.
    let capture =
        fs::read_to_string(manifest_dir().join("tests/parity/cross-service/expected.txt"))
            .expect("read recorded capture");
    assert_eq!(
        golden, capture,
        "recorded capture (parity/cross-service/expected.txt) must be byte-identical \
         to the golden — re-bless both together"
    );
}

/// A reference carrying `target` resolves by that path: the spec's own entry
/// beside it is unchanged, a scenario is `status-unreadable` and a wrong root
/// is `broken` (spec 030, scenario `malformed-and-scenario-links-are-reported`).
/// A separate consumer and golden, so `cross-service-basic.jsonl` and the
/// capture stay byte for byte what they were: a record without a target
/// serializes as it always has.
#[test]
fn a_target_resolves_by_its_path_and_a_record_without_one_is_unchanged() {
    let golden =
        fs::read_to_string(manifest_dir().join("tests/golden/cross-service-targets.jsonl"))
            .expect("read golden");
    assert_eq!(
        records("002-targets"),
        golden,
        "runtime resolution records must match golden/cross-service-targets.jsonl"
    );
}
