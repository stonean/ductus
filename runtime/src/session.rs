//! Session core — per-process session targets (spec 062).
//!
//! The shared default, `.ductus/session.toml`, holds one target for the whole
//! working tree. Two agent processes in one tree used to share it, so a target
//! written by one silently moved the other. This module gives each *identified*
//! process its own target, at `.ductus/sessions/{key}.toml`, while the default
//! keeps its path, keys and resolution chain.
//!
//! Everything that reads or writes session state goes through here —
//! `write-session`, `resolve-session`, `retarget-sessions`, `dashboard` and the
//! `ductus exec` seed — because pin-on-first-resolution and once-only notices
//! hold only if every reader follows the same rule.
//!
//! The identity is a **parameter** to every operation. Only the edges (the MCP
//! handlers, the CLI entry, the exec seed) ask for this process's own, through
//! [`process_identity`], which answers from the variables the binary captured
//! once at startup ([`init_process_identity`]); tests pass identities directly
//! rather than mutating the environment, which is `unsafe` in edition 2024 and
//! racy across parallel tests, and an in-process caller that never captured
//! them is unidentified.

use std::fs::{File, OpenOptions, TryLockError};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

use crate::primitives::{PrimitiveError, Result, derive_slug, validate_contained, write_atomic};
use crate::schema::paths;
use crate::schema::primitives::{
    SessionNotice, SessionNoticeKind, SessionPeer, SessionSource, SessionTarget,
};

/// The environment variable an operator sets at launch to name a session.
pub const DUCTUS_SESSION_VAR: &str = "DUCTUS_SESSION";

/// The source recorded for an identity taken from [`DUCTUS_SESSION_VAR`].
pub const NAMED_SOURCE: &str = "named";

/// Platform session identities, checked in order after [`DUCTUS_SESSION_VAR`]:
/// the environment variable an agent passes to the processes it spawns, and
/// the source label recorded for it.
///
/// One row per agent whose variable has been **verified**, never guessed.
/// Claude Code places `CLAUDE_CODE_SESSION_ID` in both its MCP servers' and
/// its shell tool's environment (spec 062, Resolved Questions, grounded
/// 2026-09-29). An agent with no row still gets isolation through
/// `DUCTUS_SESSION`.
pub const PLATFORM_IDENTITIES: &[(&str, &str)] = &[("CLAUDE_CODE_SESSION_ID", "claude-code")];

/// How many characters of a platform key a display label shows.
const PLATFORM_LABEL_CHARS: usize = 8;

/// One process's session identity: the sanitized key that names its file, and
/// where the identity came from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Identity {
    /// The sanitized identity — the stem of `.ductus/sessions/{key}.toml`.
    /// Always matches the slug grammar, so it can never escape the directory.
    pub key: String,
    /// [`NAMED_SOURCE`] or a platform source from [`PLATFORM_IDENTITIES`].
    pub source: String,
}

impl Identity {
    /// A named identity, sanitized with the slug rule. `None` when the name
    /// sanitizes to nothing.
    #[must_use]
    pub fn named(name: &str) -> Option<Self> {
        Self::from_raw(name, NAMED_SOURCE)
    }

    fn from_raw(raw: &str, source: &str) -> Option<Self> {
        let key = derive_slug(raw.trim());
        (!key.is_empty()).then(|| Self {
            key,
            source: source.to_owned(),
        })
    }

    /// The label a notice shows an operator: the name for a named session, and
    /// the source plus the key's first characters for a platform one — a UUID
    /// in full is noise, and its prefix is enough to tell sessions apart.
    #[must_use]
    pub fn label(&self) -> String {
        if self.source == NAMED_SOURCE {
            self.key.clone()
        } else {
            let prefix: String = self.key.chars().take(PLATFORM_LABEL_CHARS).collect();
            format!("{}:{prefix}", self.source)
        }
    }
}

/// Resolve the session identity from an environment `lookup`.
///
/// In order: an operator-set [`DUCTUS_SESSION_VAR`]; otherwise the first
/// [`PLATFORM_IDENTITIES`] variable present; otherwise `None`, and the process
/// uses the shared default exactly as before spec 062.
///
/// An empty `DUCTUS_SESSION` is unset. A value is sanitized with the slug rule
/// before use, so it can never name a path outside the sessions directory.
///
/// # Errors
///
/// Returns [`PrimitiveError::InvalidArgument`] naming `DUCTUS_SESSION` when its
/// value sanitizes to nothing: the operator asked for a session and would
/// otherwise silently get none. A platform value that sanitizes to nothing is
/// passed over instead — it is not the operator's to fix.
pub fn identity_from_env(lookup: impl Fn(&str) -> Option<String>) -> Result<Option<Identity>> {
    if let Some(raw) = lookup(DUCTUS_SESSION_VAR)
        && !raw.trim().is_empty()
    {
        return Identity::named(&raw)
            .map(Some)
            .ok_or_else(|| PrimitiveError::InvalidArgument {
                primitive: "session".into(),
                argument: DUCTUS_SESSION_VAR.into(),
                reason: format!(
                    "{raw:?} sanitizes to an empty session name (no ASCII letters or \
                     digits); set a name such as `review`, or unset the variable"
                ),
            });
    }
    Ok(PLATFORM_IDENTITIES
        .iter()
        .find_map(|(var, source)| lookup(var).and_then(|raw| Identity::from_raw(&raw, source))))
}

/// The identity variables as this process's environment held them at startup,
/// captured once by [`init_process_identity`] (`CFG-ENV-001`: read once at
/// startup and cached). Only the variables that were set are held.
static STARTUP_ENV: OnceLock<Vec<(&'static str, String)>> = OnceLock::new();

/// Capture the identity variables from this process's environment — once, at
/// startup. The binary's entry point calls this before it dispatches anything,
/// so the CLI, `ductus exec` and the MCP server all answer from one reading;
/// a later call is a no-op.
pub fn init_process_identity() {
    STARTUP_ENV.get_or_init(|| {
        std::iter::once(DUCTUS_SESSION_VAR)
            .chain(PLATFORM_IDENTITIES.iter().map(|(var, _)| *var))
            .filter_map(|var| std::env::var(var).ok().map(|value| (var, value)))
            .collect()
    });
}

/// This process's identity: [`identity_from_env`] over the variables
/// [`init_process_identity`] captured at startup — the one call the edges
/// make. A process that never captured them, such as an in-process test or
/// walk, is **unidentified**, so its result never depends on the shell that
/// runs it.
///
/// # Errors
///
/// As [`identity_from_env`]: an invalid `DUCTUS_SESSION` fails each call that
/// asks, naming the variable, rather than stopping the process at startup — a
/// session setting must not take down the MCP server's other tools.
pub fn process_identity() -> Result<Option<Identity>> {
    let Some(env) = STARTUP_ENV.get() else {
        return Ok(None);
    };
    identity_from_env(|var| {
        env.iter()
            .find(|(name, _)| *name == var)
            .map(|(_, value)| value.clone())
    })
}

/// Whether this repo can hold per-process targets: only on the `.ductus/`
/// layout. When the active session file is a legacy tier, creating
/// `.ductus/sessions/` would put `.ductus/` state beside a lingering legacy
/// file, which 042's cutover rule forbids ([`paths::session_path_for_write`]);
/// the process is treated as unidentified until `/ductus` migrates the repo.
#[must_use]
pub fn per_process_enabled(repo: &Path) -> bool {
    paths::session_path_for_write(repo) == repo.join(paths::SESSION_FILE)
}

/// The identity to act under in `repo`: `identity`, unless the layout cannot
/// hold per-process targets.
#[must_use]
pub fn effective<'a>(repo: &Path, identity: Option<&'a Identity>) -> Option<&'a Identity> {
    identity.filter(|_| per_process_enabled(repo))
}

/// `.ductus/sessions/` under `repo`.
#[must_use]
pub fn sessions_dir(repo: &Path) -> PathBuf {
    repo.join(paths::SESSIONS_DIR)
}

/// The per-process file for `identity` under `repo`.
#[must_use]
pub fn own_path(repo: &Path, identity: &Identity) -> PathBuf {
    sessions_dir(repo).join(format!("{}.toml", identity.key))
}

/// A pending removal notice: what a fold or consolidation did to a session's
/// target, delivered by that session's next resolution.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct RemovalNotice {
    /// `fold` or `consolidate`.
    pub cause: String,
    /// The removed feature the session had targeted.
    pub from: String,
    /// The feature the session now targets; absent for a consolidation.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub to: Option<String>,
    /// Label of the session whose command removed the target.
    pub by: String,
}

/// On-disk shape of `.ductus/sessions/{key}.toml` (spec 062 data model).
///
/// Field order is the serialized order. `notice` is last because it is a TOML
/// table, and a table must follow every plain key.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct ProcessRecord {
    /// [`NAMED_SOURCE`] or a platform source; used to render the label.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    /// Targeted feature; absent when cleared.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub feature: Option<String>,
    /// Repo-relative spec directory; absent when cleared.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    /// Targeted scenario slug, when one is targeted.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scenario: Option<String>,
    /// Repo-relative scenario file, with `scenario`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scenario_path: Option<String>,
    /// When this process last wrote its target (ISO 8601 UTC).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub set_at: Option<String>,
    /// When this process last resolved or wrote its target; drives expiry.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub used_at: Option<String>,
    /// The process cleared its target: it has none, and never adopts the
    /// default in its place.
    #[serde(default, skip_serializing_if = "is_false")]
    pub cleared: bool,
    /// Labels of the sessions sharing this feature that this session was last
    /// told about.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub seen_peers: Vec<String>,
    /// A removal notice not yet delivered.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notice: Option<RemovalNotice>,
}

#[allow(clippy::trivially_copy_pass_by_ref)] // serde's `skip_serializing_if` passes a reference
fn is_false(value: &bool) -> bool {
    !*value
}

/// Refuse `file`, a path under `repo`, when it or a directory above it is a
/// symbolic link leaving the project (`BE-INPUT-004`), through
/// [`validate_contained`]. Every open of a session file — read, lock, listing
/// and store — calls this first, so a link planted in `.ductus/` is never
/// followed out. A link that stays inside the project is followed. The check
/// runs once, so a link created between it and the open is not caught; a
/// path not under `repo` is refused as absolute. Public for the readers of the
/// shared default outside this module (`Host::load`, the `exec` seed,
/// `migrate-session-file`).
///
/// # Errors
///
/// [`PrimitiveError::InvalidPath`] for a link leaving `repo`, or
/// [`PrimitiveError::Io`] when `repo` cannot be resolved.
pub fn contained(repo: &Path, file: &Path) -> Result<()> {
    let rel = file.strip_prefix(repo).unwrap_or(file).to_string_lossy();
    validate_contained(repo, &rel)
}

impl ProcessRecord {
    /// Read and parse the per-process file `path` under `repo`.
    ///
    /// # Errors
    ///
    /// [`PrimitiveError::InvalidPath`] when `path` leads out of `repo` through
    /// a symbolic link (not read); [`PrimitiveError::Io`] or
    /// [`PrimitiveError::Toml`], each naming the file: an unreadable record is
    /// reported, never treated as absent (AC22).
    pub fn load(repo: &Path, path: &Path) -> Result<Self> {
        contained(repo, path)?;
        let text = std::fs::read_to_string(path).map_err(|source| PrimitiveError::Io {
            path: path.into(),
            source,
        })?;
        toml::from_str(&text).map_err(|source| PrimitiveError::Toml {
            path: path.into(),
            source,
        })
    }

    /// Atomically write this record to `path` under `repo`.
    ///
    /// # Errors
    ///
    /// [`PrimitiveError::InvalidPath`] when `path` leads out of `repo`
    /// through a symbolic link (not written); [`PrimitiveError::Io`] on a
    /// failed write.
    ///
    /// # Panics
    ///
    /// Never in practice: the record holds only strings, a bool, a string
    /// list and a table of strings, none of which TOML cannot represent.
    pub fn store(&self, repo: &Path, path: &Path) -> Result<()> {
        contained(repo, path)?;
        // A struct of strings, bools, a string list and a string table has no
        // unrepresentable value, so serialization cannot fail.
        #[allow(clippy::expect_used)]
        let body = toml::to_string(self).expect("process record serializes infallibly");
        write_atomic(path, &body)
    }
}

/// An exclusive hold on the session lock, released when dropped.
#[derive(Debug)]
pub struct SessionLock {
    _file: File,
}

/// How long a session operation waits for another process to release the
/// session lock (`BE-TIMEOUT-001`). A hold lasts one small read-modify-write,
/// milliseconds; a wait this long means the holder is stalled — stopped at a
/// terminal, or on a hung filesystem — and failing with the lock file named
/// beats hanging every agent behind it.
pub const SESSION_LOCK_TIMEOUT: Duration = Duration::from_secs(10);

/// The bound on the first wait while another process holds the lock. Each
/// later bound doubles, up to [`LOCK_RETRY_CAP`], and each wait is drawn
/// uniformly from zero to its bound, so contenders that met the lock together
/// do not retry in step (`BE-RETRY-001`'s backoff with jitter);
/// [`SESSION_LOCK_TIMEOUT`] and [`LOCK_MAX_ATTEMPTS`] bound the attempts.
const LOCK_RETRY_FIRST: Duration = Duration::from_millis(1);

/// The largest bound on one wait between attempts. A hold lasts one small
/// read-modify-write, so a waiter rechecks at least this often.
const LOCK_RETRY_CAP: Duration = Duration::from_millis(50);

/// The most attempts one wait for the lock makes (`BE-RETRY-001`'s attempt
/// bound), whichever of it and [`SESSION_LOCK_TIMEOUT`] comes first. The
/// backoff above makes about 400 attempts in ten seconds on average; a
/// jittered wait can be zero, so the count needs a bound of its own.
const LOCK_MAX_ATTEMPTS: u32 = 1_000;

/// The bound on the wait after the `attempt`-th failed `try_lock`, counting
/// from zero: [`LOCK_RETRY_FIRST`] doubled `attempt` times, never more than
/// [`LOCK_RETRY_CAP`].
fn retry_bound(attempt: u32) -> Duration {
    LOCK_RETRY_FIRST
        .saturating_mul(1_u32 << attempt.min(16))
        .min(LOCK_RETRY_CAP)
}

/// A wait drawn uniformly from zero to `bound` inclusive, from `seed`.
fn jittered(bound: Duration, seed: u64) -> Duration {
    let nanos = u64::try_from(bound.as_nanos()).unwrap_or(u64::MAX);
    Duration::from_nanos(seed % nanos.saturating_add(1))
}

/// A seed for [`jittered`]: the standard library seeds every `RandomState`
/// from the operating system's randomness and varies each one after, so two
/// processes, or two waits in one, draw different values without a
/// dependency.
fn jitter_seed() -> u64 {
    use std::hash::BuildHasher;
    std::collections::hash_map::RandomState::new().hash_one(0_u8)
}

/// Take the exclusive advisory lock on `.ductus/sessions/.lock`, creating the
/// directory first and, once the lock is held, its `.gitignore`. Waits up to
/// [`SESSION_LOCK_TIMEOUT`], or [`LOCK_MAX_ATTEMPTS`] attempts, for another
/// holder; the OS releases the lock if its holder dies, so there is no
/// stale-lock recovery to get wrong.
///
/// # Errors
///
/// [`PrimitiveError::Io`] naming the lock file when it cannot be opened or
/// locked, or when another process holds it past the timeout or the attempt
/// bound; [`PrimitiveError::InvalidPath`] when the sessions directory or the
/// lock file is a symbolic link leaving the project.
pub fn lock(repo: &Path) -> Result<SessionLock> {
    lock_within(repo, SESSION_LOCK_TIMEOUT)
}

/// Take the exclusive advisory lock `append-task` holds across its read of a
/// `tasks.md` and the write that replaces it (`BE-TXN-002`), on
/// `.ductus/locks/append-task.lock`: one lock for the project's every
/// `tasks.md`, since a hold lasts one small read-modify-write. The directory
/// is created and self-ignored as [`lock`]'s is, and the wait, its bound and
/// its refusal of a link leaving the project are [`lock`]'s.
///
/// # Errors
///
/// As [`lock`], for `.ductus/locks`.
pub fn lock_append_task(repo: &Path) -> Result<SessionLock> {
    lock_file_waiting(
        repo,
        &repo.join(paths::LOCKS_DIR),
        &repo.join(paths::APPEND_TASK_LOCK),
        SESSION_LOCK_TIMEOUT,
        std::thread::sleep,
    )
}

/// Take the exclusive advisory lock a guarded rewrite holds across its re-read
/// of a file and the rename that replaces it (`BE-TXN-002`,
/// [`crate::primitives::ReadSnapshot::write_if_unchanged`]), on
/// `.ductus/locks/compare-and-set.lock`: one lock for the project's every
/// guarded file, since a hold lasts one re-read and one rename per file it
/// changes. When a caller holds [`lock_append_task`] too it took that one
/// first. The directory is created and self-ignored, and the wait, its bound
/// and its refusal of a link leaving the project are [`lock_append_task`]'s.
/// It waits at most `timeout`:
/// [`SESSION_LOCK_TIMEOUT`] in production, shortened by a test to meet a holder
/// without waiting it out.
///
/// # Errors
///
/// As [`lock`], for `.ductus/locks`.
pub(crate) fn lock_compare_and_set(repo: &Path, timeout: Duration) -> Result<SessionLock> {
    lock_file_waiting(
        repo,
        &repo.join(paths::LOCKS_DIR),
        &repo.join(paths::COMPARE_AND_SET_LOCK),
        timeout,
        std::thread::sleep,
    )
}

/// [`lock`], waiting at most `timeout`.
fn lock_within(repo: &Path, timeout: Duration) -> Result<SessionLock> {
    lock_waiting(repo, timeout, std::thread::sleep)
}

/// [`lock_within`], pausing between attempts through `pause`, which a test
/// replaces to see the waits the loop takes.
fn lock_waiting(
    repo: &Path,
    timeout: Duration,
    pause: impl FnMut(Duration),
) -> Result<SessionLock> {
    lock_file_waiting(
        repo,
        &sessions_dir(repo),
        &repo.join(paths::SESSIONS_LOCK),
        timeout,
        pause,
    )
}

/// Take the exclusive advisory lock on `path`, in the self-ignoring directory
/// `dir`, waiting at most `timeout` and pausing through `pause`. The one loop
/// behind [`lock`], [`lock_append_task`] and [`lock_compare_and_set`].
fn lock_file_waiting(
    repo: &Path,
    dir: &Path,
    path: &Path,
    timeout: Duration,
    mut pause: impl FnMut(Duration),
) -> Result<SessionLock> {
    // Judged before the directory is created and before the lock file is
    // opened, since both follow a link (`BE-INPUT-004`).
    contained(repo, dir)?;
    std::fs::create_dir_all(dir).map_err(|source| PrimitiveError::Io {
        path: dir.into(),
        source,
    })?;
    contained(repo, path)?;
    let io = |source| PrimitiveError::Io {
        path: path.into(),
        source,
    };
    let file = OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(path)
        .map_err(io)?;
    let deadline = Instant::now() + timeout;
    let mut attempt: u32 = 0;
    loop {
        match file.try_lock() {
            Ok(()) => {
                let held = SessionLock { _file: file };
                // The directory's self-ignoring `.gitignore` (spec 062 plan,
                // §Gitignore), created exclusively: `.ductus/locks` holds two
                // lock files that do not exclude each other, so this lock does
                // not serialize every writer of the file, and a rename-based
                // write let Windows refuse the loser's rename (*Access is
                // denied*, os error 5). A writer that finds it present, a link
                // at that name included, leaves it.
                crate::primitives::fix_rounds::ignore_everything(dir)?;
                return Ok(held);
            }
            // Only a lock another process holds is retried; any other error
            // is surfaced at once, below (`BE-RETRY-003`). A failed
            // `try_lock` changes nothing, so the retry is safe.
            Err(TryLockError::WouldBlock)
                if Instant::now() < deadline && attempt + 1 < LOCK_MAX_ATTEMPTS =>
            {
                let wait = jittered(retry_bound(attempt), jitter_seed());
                pause(wait.min(deadline.saturating_duration_since(Instant::now())));
                attempt = attempt.saturating_add(1);
            }
            Err(TryLockError::WouldBlock) => {
                return Err(io(std::io::Error::new(
                    std::io::ErrorKind::TimedOut,
                    format!(
                        "another process held the lock past {}s or {LOCK_MAX_ATTEMPTS} attempts",
                        timeout.as_secs()
                    ),
                )));
            }
            Err(TryLockError::Error(source)) => return Err(io(source)),
        }
    }
}

/// The lock for a writer: always on the `.ductus/` layout, where an identified
/// process may be writing too — even before `.ductus/sessions/` exists, since
/// the first identified write is what creates it (`BE-TXN-002`). On a legacy
/// layout every process is unidentified and nothing is per process, so the
/// default is written as before spec 062, and no `.ductus/` state is created
/// beside the legacy file.
///
/// # Errors
///
/// As [`lock`].
fn lock_for_write(repo: &Path) -> Result<Option<SessionLock>> {
    if per_process_enabled(repo) {
        lock(repo).map(Some)
    } else {
        Ok(None)
    }
}

/// Take the lock only when per-process state exists to race with: the
/// read-only [`peek`]'s lock, so a view in a repo nobody has used per-process
/// targets in creates nothing.
///
/// # Errors
///
/// As [`lock`].
pub fn lock_if_shared(repo: &Path) -> Result<Option<SessionLock>> {
    if sessions_dir(repo).is_dir() {
        lock(repo).map(Some)
    } else {
        Ok(None)
    }
}

// -- time ---------------------------------------------------------------------

/// How long a per-process target may go neither resolved nor written before
/// the next write removes it: seven days (spec 062, Resolved Questions).
pub const IDLE_EXPIRY: Duration = Duration::from_secs(7 * 86_400);

/// Format `now` as an RFC 3339 / ISO 8601 UTC timestamp
/// (`YYYY-MM-DDTHH:MM:SSZ`) — the shape `set-at` has always had.
///
/// Uses Howard Hinnant's date algorithms — the standard branchless
/// civil-from-days computation. A `now` earlier than the epoch falls back to
/// `1970-01-01T00:00:00Z`, which a session file never produces in practice.
#[must_use]
pub fn iso8601_utc(now: SystemTime) -> String {
    let secs = now.duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs());
    let days = secs / 86_400;
    let tod = secs % 86_400;
    let hour = tod / 3600;
    let min = (tod / 60) % 60;
    let sec = tod % 60;

    // `days` from a post-1970 SystemTime fits in i64 with enormous headroom.
    #[allow(clippy::cast_possible_wrap)]
    let (year, month, day) = civil_from_days(days as i64);
    format!("{year:04}-{month:02}-{day:02}T{hour:02}:{min:02}:{sec:02}Z")
}

/// Parse a timestamp [`iso8601_utc`] wrote back into a `SystemTime`. `None`
/// for any other shape: a hand-edited or foreign value is not guessed at.
#[must_use]
pub fn parse_iso8601_utc(text: &str) -> Option<SystemTime> {
    let b = text.as_bytes();
    let shape_ok = b.len() == 20
        && b[4] == b'-'
        && b[7] == b'-'
        && b[10] == b'T'
        && b[13] == b':'
        && b[16] == b':'
        && b[19] == b'Z';
    if !shape_ok {
        return None;
    }
    let num = |range: std::ops::Range<usize>| text.get(range)?.parse::<u32>().ok();
    let (year, month, day) = (num(0..4)?, num(5..7)?, num(8..10)?);
    let (hour, min, sec) = (num(11..13)?, num(14..16)?, num(17..19)?);
    if !(1..=12).contains(&month) || !(1..=31).contains(&day) || hour > 23 || min > 59 || sec > 59 {
        return None;
    }
    let days = u64::try_from(days_from_civil(i64::from(year), month, day)).ok()?;
    let secs = days * 86_400 + u64::from(hour) * 3600 + u64::from(min) * 60 + u64::from(sec);
    Some(UNIX_EPOCH + Duration::from_secs(secs))
}

/// Convert days-since-1970-01-01 (Gregorian) into `(year, month, day)`.
///
/// Howard Hinnant's standard civil-from-days algorithm. The intermediate
/// casts are part of the algorithm and safe for any post-1970, pre-year-9999
/// input a session file will ever produce.
#[allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_possible_wrap
)]
#[must_use]
pub fn civil_from_days(days: i64) -> (i64, u32, u32) {
    let z = days + 719_468;
    let era = if z >= 0 {
        z / 146_097
    } else {
        (z - 146_096) / 146_097
    };
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = y + i64::from(month <= 2);
    (year, month as u32, day as u32)
}

/// The inverse of [`civil_from_days`]: Howard Hinnant's days-from-civil.
fn days_from_civil(year: i64, month: u32, day: u32) -> i64 {
    let y = year - i64::from(month <= 2);
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let mp = i64::from((month + 9) % 12);
    let doy = (153 * mp + 2) / 5 + i64::from(day) - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

/// Whether a target last used at `used_at` has been idle past
/// [`IDLE_EXPIRY`] at `now`. `None` when `used_at` is missing or unparseable:
/// idleness that cannot be established is never assumed.
fn idle_past_expiry(used_at: Option<&str>, now: SystemTime) -> Option<bool> {
    let used = parse_iso8601_utc(used_at?)?;
    Some(
        now.duration_since(used)
            .is_ok_and(|idle| idle > IDLE_EXPIRY),
    )
}

// -- the shared default ---------------------------------------------------------

/// On-disk shape of the shared default, `.ductus/session.toml`. Field order is
/// the wire contract — the parity byte-equality check depends on it — and is
/// unchanged by spec 062. `cli-config-dir` is serialized last so the target
/// block keeps its byte-for-byte order.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
struct DefaultRecord {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    feature: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    path: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    scenario: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    scenario_path: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    set_at: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    cli_config_dir: Option<String>,
}

impl DefaultRecord {
    fn target(&self) -> Option<SessionTarget> {
        Some(SessionTarget {
            feature: self.feature.clone()?,
            path: self.path.clone().unwrap_or_default(),
            scenario: self.scenario.clone(),
            scenario_path: self.scenario_path.clone(),
        })
    }

    fn set_target(&mut self, target: Option<&SessionTarget>, set_at: Option<String>) {
        self.feature = target.map(|t| t.feature.clone());
        self.path = target.map(|t| t.path.clone());
        self.scenario = target.and_then(|t| t.scenario.clone());
        self.scenario_path = target.and_then(|t| t.scenario_path.clone());
        self.set_at = set_at;
    }

    /// Atomically write this record to `path`. Every caller has refused a
    /// `path` leading out of the project already, through
    /// [`read_default_lenient`] or [`read_default_strict`] or `retarget`'s own
    /// check; the write replaces a link at `path` rather than following it.
    fn store(&self, path: &Path) -> Result<()> {
        // A struct of `Option<String>` has no unrepresentable value.
        #[allow(clippy::expect_used)]
        let body = toml::to_string(self).expect("session TOML serializes infallibly");
        write_atomic(path, &body)
    }
}

/// Best-effort read for a *write*: a missing or malformed default yields an
/// empty record, so a write simply has nothing to preserve rather than failing
/// — the write replaces the broken file, as it always has. The flag is `true`
/// when a file was there that could not be read, so the write names it as
/// replaced rather than reading it as absent (AC22).
///
/// # Errors
///
/// [`PrimitiveError::InvalidPath`] when `path` leads out of `repo` through a
/// symbolic link: refused, not read as an empty record to replace.
fn read_default_lenient(repo: &Path, path: &Path) -> Result<(DefaultRecord, bool)> {
    contained(repo, path)?;
    Ok(match std::fs::read_to_string(path) {
        Ok(content) => toml::from_str(&content)
            .map_or((DefaultRecord::default(), true), |record| (record, false)),
        Err(_) => (
            DefaultRecord::default(),
            !crate::primitives::is_missing(path),
        ),
    })
}

/// Strict read for a *resolution*: `None` when no default exists, an error
/// naming the file when it does not parse — reported, never treated as absent
/// (AC22), exactly as `dashboard` has always treated it — and an
/// [`PrimitiveError::InvalidPath`] when the file is a symbolic link leaving
/// the project.
fn read_default_strict(repo: &Path) -> Result<Option<DefaultRecord>> {
    let path = paths::session_path(repo);
    contained(repo, &path)?;
    if crate::primitives::is_missing(&path) {
        return Ok(None);
    }
    let content = std::fs::read_to_string(&path).map_err(|source| PrimitiveError::Io {
        path: path.clone(),
        source,
    })?;
    toml::from_str(&content)
        .map(Some)
        .map_err(|source| PrimitiveError::Toml { path, source })
}

// -- per-process files ----------------------------------------------------------

impl ProcessRecord {
    fn target(&self) -> Option<SessionTarget> {
        if self.cleared {
            return None;
        }
        Some(SessionTarget {
            feature: self.feature.clone()?,
            path: self.path.clone().unwrap_or_default(),
            scenario: self.scenario.clone(),
            scenario_path: self.scenario_path.clone(),
        })
    }

    fn set_target(&mut self, target: Option<&SessionTarget>) {
        self.feature = target.map(|t| t.feature.clone());
        self.path = target.map(|t| t.path.clone());
        self.scenario = target.and_then(|t| t.scenario.clone());
        self.scenario_path = target.and_then(|t| t.scenario_path.clone());
        self.cleared = target.is_none();
    }
}

/// Every per-process file under `repo`, as `(identity, path)`, sorted by key
/// so every scan visits them in one order. Dotfiles — the lock and the
/// `.gitignore` — are not sessions. A listed file that is a symbolic link
/// leaving the project is listed, and [`ProcessRecord::load`] then refuses
/// it, so each scan reports it unreadable; a sessions directory that is such
/// a link fails the scan.
fn session_files(repo: &Path) -> Result<Vec<(Identity, PathBuf)>> {
    let dir = sessions_dir(repo);
    contained(repo, &dir)?;
    let entries = match std::fs::read_dir(&dir) {
        Ok(entries) => entries,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(source) => return Err(PrimitiveError::Io { path: dir, source }),
    };
    let mut files: Vec<(Identity, PathBuf)> = entries
        .filter_map(std::result::Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "toml"))
        .filter_map(|path| {
            let key = path.file_stem()?.to_str()?.to_owned();
            (!key.starts_with('.')).then(|| {
                (
                    Identity {
                        key,
                        source: NAMED_SOURCE.to_owned(),
                    },
                    path,
                )
            })
        })
        .collect();
    files.sort_by(|a, b| a.0.key.cmp(&b.0.key));
    Ok(files)
}

impl Identity {
    /// Recover an identity from a per-process file's stem and recorded source.
    fn with_source(mut self, source: Option<&str>) -> Self {
        if let Some(source) = source {
            source.clone_into(&mut self.source);
        }
        self
    }
}

/// Other unexpired sessions whose target names `feature`, and the files that
/// could not be parsed on the way. `own` is excluded.
fn peers_of(
    repo: &Path,
    own: Option<&Identity>,
    feature: &str,
    now: SystemTime,
) -> Result<(Vec<SessionPeer>, Vec<PathBuf>)> {
    let mut peers = Vec::new();
    let mut unreadable = Vec::new();
    for (identity, path) in session_files(repo)? {
        if own.is_some_and(|own| own.key == identity.key) {
            continue;
        }
        let Ok(record) = ProcessRecord::load(repo, &path) else {
            unreadable.push(path);
            continue;
        };
        let Some(target) = record.target() else {
            continue;
        };
        if target.feature != feature
            || idle_past_expiry(record.used_at.as_deref(), now) == Some(true)
        {
            continue;
        }
        peers.push(SessionPeer {
            session: identity.with_source(record.source.as_deref()).label(),
            feature: target.feature,
            scenario: target.scenario,
            last_used: record.used_at,
        });
    }
    Ok((peers, unreadable))
}

/// Remove every per-process file idle past [`IDLE_EXPIRY`], never `keep`'s.
/// Returns the removed sessions' labels and the files that could not be
/// examined — unparseable, or with no parseable `used-at` — which are left in
/// place: a file that cannot be read cannot be proven idle.
///
/// Callers hold the lock, and resolutions refresh `used-at` under the same
/// lock, so a target used after this read its `used-at` cannot be removed
/// (AC18).
fn sweep(
    repo: &Path,
    keep: Option<&Identity>,
    now: SystemTime,
) -> Result<(Vec<String>, Vec<PathBuf>)> {
    let mut expired = Vec::new();
    let mut unreadable = Vec::new();
    for (identity, path) in session_files(repo)? {
        if keep.is_some_and(|keep| keep.key == identity.key) {
            continue;
        }
        let Ok(record) = ProcessRecord::load(repo, &path) else {
            unreadable.push(path);
            continue;
        };
        match idle_past_expiry(record.used_at.as_deref(), now) {
            Some(true) => {
                std::fs::remove_file(&path).map_err(|source| PrimitiveError::Io {
                    path: path.clone(),
                    source,
                })?;
                expired.push(identity.with_source(record.source.as_deref()).label());
            }
            Some(false) => {}
            None => unreadable.push(path),
        }
    }
    Ok((expired, unreadable))
}

// -- notices --------------------------------------------------------------------

fn adopted_notice(identity: &Identity, target: &SessionTarget) -> SessionNotice {
    SessionNotice {
        kind: SessionNoticeKind::Adopted,
        message: format!(
            "Session {} had no target of its own and adopted {} from the shared default.",
            identity.label(),
            target.display()
        ),
    }
}

/// [`adopted_notice`] as a [`peek`] reports it: the adoption has not happened
/// yet, and the next resolution is what performs it.
fn pending_adoption_notice(identity: &Identity, target: &SessionTarget) -> SessionNotice {
    SessionNotice {
        kind: SessionNoticeKind::Adopted,
        message: format!(
            "Session {} has no target of its own and will adopt {} from the shared default at \
             its next command.",
            identity.label(),
            target.display()
        ),
    }
}

fn co_target_notice(feature: &str, peers: &[SessionPeer]) -> SessionNotice {
    let described: Vec<String> = peers
        .iter()
        .map(|peer| match &peer.last_used {
            Some(when) => format!("{} (last used {when})", peer.session),
            None => peer.session.clone(),
        })
        .collect();
    let (noun, verb) = if peers.len() == 1 {
        ("Session", "also targets")
    } else {
        ("Sessions", "also target")
    };
    SessionNotice {
        kind: SessionNoticeKind::CoTarget,
        message: format!("{noun} {} {verb} {feature}.", described.join(", ")),
    }
}

/// The `by` recorded when the acting process is unidentified.
const UNIDENTIFIED_ACTOR: &str = "unidentified";

fn describe_actor(by: &str) -> String {
    if by == UNIDENTIFIED_ACTOR {
        "an unidentified session".to_owned()
    } else {
        format!("session {by}")
    }
}

fn removal_notice(notice: &RemovalNotice) -> SessionNotice {
    let by = describe_actor(&notice.by);
    match &notice.to {
        Some(to) => SessionNotice {
            kind: SessionNoticeKind::Folded,
            message: format!(
                "Target {} was folded into {to} by {by}; this session now targets {to}.",
                notice.from
            ),
        },
        None => SessionNotice {
            kind: SessionNoticeKind::Consolidated,
            message: format!(
                "Target {} was removed by a consolidation in {by}; this session's target is \
                 cleared — set a new one with the target command.",
                notice.from
            ),
        },
    }
}

/// What resolving a record delivers, and what that resolution records.
struct Due {
    /// The record's pending removal notice, then a co-target notice when its
    /// peers differ from the set it was last told about (AC19).
    notices: Vec<SessionNotice>,
    /// The peer labels the resolution records as told. A set that empties is
    /// recorded silently: nobody left to name.
    seen_peers: Vec<String>,
    /// Peer files that could not be parsed, and so could not be checked for
    /// the same feature — named, never read as "no co-target" (AC22).
    unreadable: Vec<PathBuf>,
}

/// What resolving `record` delivers and records.
///
/// Shared by [`resolve`], which delivers the notices and records the labels,
/// and [`peek`], which only reports them, so a view cannot show a notice the
/// next resolution would not deliver, or miss one it would.
fn due_notices(
    repo: &Path,
    identity: &Identity,
    record: &ProcessRecord,
    now: SystemTime,
) -> Result<Due> {
    let mut notices: Vec<SessionNotice> = record.notice.iter().map(removal_notice).collect();
    let Some(target) = record.target() else {
        return Ok(Due {
            notices,
            seen_peers: Vec::new(),
            unreadable: Vec::new(),
        });
    };
    let (peers, unreadable) = peers_of(repo, Some(identity), &target.feature, now)?;
    let seen_peers: Vec<String> = peers.iter().map(|peer| peer.session.clone()).collect();
    if seen_peers != record.seen_peers && !peers.is_empty() {
        notices.push(co_target_notice(&target.feature, &peers));
    }
    Ok(Due {
        notices,
        seen_peers,
        unreadable,
    })
}

/// The record a process with no file of its own pins on its first resolution:
/// the shared default's target, as its own. `None` when the default holds no
/// target to adopt.
fn adoption(
    repo: &Path,
    identity: &Identity,
    now: SystemTime,
) -> Result<Option<(SessionTarget, ProcessRecord)>> {
    let default = read_default_strict(repo)?;
    let Some(target) = default.as_ref().and_then(DefaultRecord::target) else {
        return Ok(None);
    };
    let mut record = ProcessRecord {
        source: Some(identity.source.clone()),
        set_at: default.and_then(|d| d.set_at),
        used_at: Some(iso8601_utc(now)),
        ..ProcessRecord::default()
    };
    record.set_target(Some(&target));
    Ok(Some((target, record)))
}

// -- resolve --------------------------------------------------------------------

/// The outcome of resolving a process's target.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Resolution {
    /// The acting identity's display label; `None` when unidentified.
    pub identity: Option<String>,
    /// Where the target came from.
    pub source: SessionSource,
    /// The resolved target; `None` for [`SessionSource::Cleared`] and
    /// [`SessionSource::None`].
    pub target: Option<SessionTarget>,
    /// Notices to display once.
    pub notices: Vec<SessionNotice>,
    /// Per-process files that could not be parsed while checking for other
    /// sessions on the same feature — named rather than read as "none"
    /// (AC22). Empty when nothing was checked: unidentified, cleared, or no
    /// target.
    pub unreadable: Vec<PathBuf>,
}

/// Resolve the target of the process acting as `identity` in `repo`.
///
/// Unidentified (or on a legacy layout): the shared default, read-only. An
/// identified process with a file of its own gets its own target — or none,
/// when cleared — with `used-at` refreshed, a pending removal notice delivered
/// and removed, and a co-target notice when its peers changed. One with no file
/// adopts the shared default, pins it as its own and says so (AC17); with no
/// default there is nothing to adopt and nothing is written.
///
/// # Errors
///
/// [`PrimitiveError::Toml`] naming the file when the process's own file, or the
/// default it would adopt, does not parse — never adoption in its place (AC22);
/// [`PrimitiveError::Io`] on a failed read, lock or write;
/// [`PrimitiveError::InvalidPath`] when the process's own file, the default or
/// the sessions directory is a symbolic link leaving the project. Another
/// session's file that is one is left unread and listed in `unreadable`.
pub fn resolve(repo: &Path, identity: Option<&Identity>, now: SystemTime) -> Result<Resolution> {
    let Some(identity) = effective(repo, identity) else {
        return resolve_unidentified(repo);
    };

    let _lock = lock(repo)?;
    let own = own_path(repo, identity);

    if !crate::primitives::is_missing(&own) {
        let mut record = ProcessRecord::load(repo, &own)?;
        let due = due_notices(repo, identity, &record, now)?;
        record.notice = None;
        record.seen_peers = due.seen_peers;
        record.used_at = Some(iso8601_utc(now));
        record.store(repo, &own)?;
        return Ok(own_resolution(
            identity,
            record.target(),
            due.notices,
            due.unreadable,
        ));
    }

    let Some((target, mut record)) = adoption(repo, identity, now)? else {
        return Ok(no_target(identity));
    };
    let due = due_notices(repo, identity, &record, now)?;
    record.seen_peers = due.seen_peers;
    record.store(repo, &own)?;
    let mut notices = vec![adopted_notice(identity, &target)];
    notices.extend(due.notices);
    Ok(Resolution {
        identity: Some(identity.label()),
        source: SessionSource::Adopted,
        target: Some(target),
        notices,
        unreadable: due.unreadable,
    })
}

/// An identified process's resolution from a file of its own: `own`, or
/// `cleared` when that file holds no target.
fn own_resolution(
    identity: &Identity,
    target: Option<SessionTarget>,
    notices: Vec<SessionNotice>,
    unreadable: Vec<PathBuf>,
) -> Resolution {
    Resolution {
        identity: Some(identity.label()),
        source: if target.is_some() {
            SessionSource::Own
        } else {
            SessionSource::Cleared
        },
        target,
        notices,
        unreadable,
    }
}

/// An identified process with no file of its own and no default to adopt.
fn no_target(identity: &Identity) -> Resolution {
    Resolution {
        identity: Some(identity.label()),
        source: SessionSource::None,
        target: None,
        notices: Vec::new(),
        unreadable: Vec::new(),
    }
}

/// An unidentified process's resolution: the shared default, read-only.
fn resolve_unidentified(repo: &Path) -> Result<Resolution> {
    let target = read_default_strict(repo)?.and_then(|record| record.target());
    Ok(Resolution {
        identity: None,
        source: if target.is_some() {
            SessionSource::Default
        } else {
            SessionSource::None
        },
        target,
        notices: Vec::new(),
        unreadable: Vec::new(),
    })
}

/// What [`resolve`] would answer for `identity` at `now`, with **no session
/// record written and nothing consumed**: no adoption pinned, no `used-at`
/// refreshed, no notice delivered, and no sessions directory created. When the
/// sessions directory already exists the view takes its lock, which can create
/// `.lock` and, once held, the directory's self-ignoring `.gitignore` (see
/// [`lock_if_shared`]).
///
/// For a caller that must not perform the resolution a command owns: the
/// `ductus exec` seed, which runs before the walked command's own
/// `resolve-session` step, and `dashboard`, which is also called for data —
/// `scripts/audit/lib.sh` enumerates the corpus with it. A delivering read in
/// either would consume the once-only notices and pin the adoption unseen.
///
/// The notices are the ones the next resolution will deliver, computed by the
/// same builders, so a view shows exactly what the next command reports. A
/// process with no file of its own peeks the default with source `adopted`,
/// since that is what its first real resolution will pin, and its adoption
/// notice is worded as pending.
///
/// # Errors
///
/// As [`resolve`], minus the write failures it cannot have.
pub fn peek(repo: &Path, identity: Option<&Identity>, now: SystemTime) -> Result<Resolution> {
    let Some(identity) = effective(repo, identity) else {
        return resolve_unidentified(repo);
    };
    let own = own_path(repo, identity);
    // A view reads no record it did not contain: a link at the caller's own
    // file, or a sessions directory, that leaves the project is refused here,
    // whether or not its target exists, and is not read as no record.
    contained(repo, &own)?;
    let _lock = lock_if_shared(repo)?;
    if !crate::primitives::is_missing(&own) {
        let record = ProcessRecord::load(repo, &own)?;
        let due = due_notices(repo, identity, &record, now)?;
        return Ok(own_resolution(
            identity,
            record.target(),
            due.notices,
            due.unreadable,
        ));
    }
    let Some((target, record)) = adoption(repo, identity, now)? else {
        return Ok(no_target(identity));
    };
    let due = due_notices(repo, identity, &record, now)?;
    let mut notices = vec![pending_adoption_notice(identity, &target)];
    notices.extend(due.notices);
    Ok(Resolution {
        identity: Some(identity.label()),
        source: SessionSource::Adopted,
        target: Some(target),
        notices,
        unreadable: due.unreadable,
    })
}

// -- retarget -------------------------------------------------------------------

/// Why a feature directory was removed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RemovalCause {
    /// A fold moved the content upstream: sessions follow it.
    Fold,
    /// A consolidation removed a spec nobody chose to work on: sessions are
    /// cleared.
    Consolidate,
}

impl RemovalCause {
    fn as_str(self) -> &'static str {
        match self {
            Self::Fold => "fold",
            Self::Consolidate => "consolidate",
        }
    }
}

/// What a removal did to the working tree's sessions.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RetargetOutcome {
    /// Labels of the sessions re-pointed; `default` for the shared default.
    pub retargeted: Vec<String>,
    /// Labels of the sessions cleared; `default` for the shared default.
    pub cleared: Vec<String>,
    /// Files that could not be parsed, left in place — a removal cannot prove
    /// they do not name the removed feature.
    pub unreadable: Vec<PathBuf>,
}

/// Re-point (`to` supplied) or clear (`to` absent) every session in `repo`
/// whose target names `from`, and the shared default when it does (AC5,
/// AC21). §concurrent-features' removal rule, extended from the acting
/// session to every session the working tree holds.
///
/// Every session but the acting one gets a pending notice naming the cause
/// and the acting session, delivered by its next resolution. Sessions naming
/// another feature are not written at all. `set-at` and `used-at` are left
/// alone: this is not the other session's own write or use.
///
/// # Errors
///
/// [`PrimitiveError::Io`] on a failed lock, read or write;
/// [`PrimitiveError::InvalidPath`] when the shared default, the caller's own
/// file or the sessions directory is a symbolic link leaving the project. A
/// file of another session that is one is left unread and listed in
/// `unreadable`.
pub fn retarget(
    repo: &Path,
    identity: Option<&Identity>,
    from: &str,
    to: Option<&SessionTarget>,
    cause: RemovalCause,
    now: SystemTime,
) -> Result<RetargetOutcome> {
    let identity = effective(repo, identity);
    let _lock = lock_for_write(repo)?;
    let mut outcome = RetargetOutcome::default();
    let mut record_outcome = |label: String| {
        if to.is_some() {
            outcome.retargeted.push(label);
        } else {
            outcome.cleared.push(label);
        }
    };

    let default_path = paths::session_path_for_write(repo);
    // The default and the caller's own file are refused when a link leaves
    // the project; another session's is reported unreadable below.
    contained(repo, &default_path)?;
    if let Some(identity) = identity {
        contained(repo, &own_path(repo, identity))?;
    }
    if !crate::primitives::is_missing(&default_path) {
        match read_default_strict(repo) {
            Ok(Some(mut default)) if default.feature.as_deref() == Some(from) => {
                default.set_target(to, to.map(|_| iso8601_utc(now)));
                default.store(&default_path)?;
                record_outcome("default".to_owned());
            }
            Ok(_) => {}
            Err(_) => outcome.unreadable.push(default_path),
        }
    }

    let actor = identity.map_or_else(|| UNIDENTIFIED_ACTOR.to_owned(), Identity::label);
    for (file_identity, path) in session_files(repo)? {
        let Ok(mut record) = ProcessRecord::load(repo, &path) else {
            outcome.unreadable.push(path);
            continue;
        };
        if record.target().is_none_or(|target| target.feature != from) {
            continue;
        }
        record.set_target(to);
        let is_caller = identity.is_some_and(|caller| caller.key == file_identity.key);
        let label = file_identity.with_source(record.source.as_deref()).label();
        if !is_caller {
            record.notice = Some(RemovalNotice {
                cause: cause.as_str().to_owned(),
                from: from.to_owned(),
                to: to.map(|t| t.feature.clone()),
                by: actor.clone(),
            });
        }
        record.store(repo, &path)?;
        record_outcome(label);
    }
    Ok(outcome)
}

// -- write ----------------------------------------------------------------------

/// The three write shapes `write-session` has always had.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WriteShape {
    /// Set the target.
    Target(SessionTarget),
    /// Remove the target.
    Clear,
    /// Set only `cli-config-dir`, preserving the default's target.
    HostConfig,
}

/// What a write did.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WriteOutcome {
    /// The shared default written.
    pub default_path: PathBuf,
    /// `true` when the default did not exist before the write.
    pub created: bool,
    /// The acting identity's display label; `None` when unidentified.
    pub identity: Option<String>,
    /// The per-process file written, when the process is identified.
    pub own_path: Option<PathBuf>,
    /// Other sessions targeting the written feature.
    pub peers: Vec<SessionPeer>,
    /// Labels of per-process targets the expiry sweep removed.
    pub expired: Vec<String>,
    /// Session files the write could not read — a file that does not parse
    /// or cannot be read, a dangling link included, or whose `used-at` the
    /// sweep cannot read: another session's are left in
    /// place, and the caller's own record and the shared default are replaced
    /// by this write (the default's `cli-config-dir` is then not carried
    /// forward).
    pub unreadable: Vec<PathBuf>,
    /// A pending removal notice this write replaced with the process's new
    /// target — delivered here, since the replaced record was its only copy.
    pub notices: Vec<SessionNotice>,
}

/// Write the target of the process acting as `identity` in `repo`.
///
/// A target or clear write updates the shared default exactly as before spec
/// 062 — preserving `cli-config-dir` unless `cli_config_dir` overrides it — and,
/// for an identified process, its own file too, so the default always holds the
/// working tree's most recent target change (AC16). A clear leaves the process
/// with no target that never adopts the default (AC20). A host-config write
/// touches the default alone. Target and clear writes then run the expiry sweep.
///
/// # Errors
///
/// [`PrimitiveError::Io`] on a failed lock, read or write;
/// [`PrimitiveError::InvalidPath`] when the shared default, or this process's
/// own file, is a symbolic link leaving the project: refused, never replaced
/// as if it did not parse.
pub fn write(
    repo: &Path,
    identity: Option<&Identity>,
    shape: &WriteShape,
    cli_config_dir: Option<String>,
    now: SystemTime,
) -> Result<WriteOutcome> {
    let identity = effective(repo, identity);
    let lock = lock_for_write(repo)?;

    let default_path = paths::session_path_for_write(repo);
    let created = crate::primitives::is_missing(&default_path);
    let (mut default, default_unreadable) = read_default_lenient(repo, &default_path)?;
    let stamp = iso8601_utc(now);

    let mut outcome = WriteOutcome {
        default_path: default_path.clone(),
        created,
        identity: identity.map(Identity::label),
        own_path: None,
        peers: Vec::new(),
        expired: Vec::new(),
        unreadable: Vec::new(),
        notices: Vec::new(),
    };
    // A target or clear write replaces this process's own record, and with it
    // any removal notice not yet delivered: deliver it through this write
    // rather than lose it (AC21), whichever command made the write. A record
    // that does not parse cannot be checked for one, so it is named as replaced
    // rather than read as holding none (AC22).
    let mut replaced_unreadable = None;
    if let Some(identity) = identity
        && *shape != WriteShape::HostConfig
    {
        let own = own_path(repo, identity);
        // A link leaving the project is refused here, not read as a record
        // that does not parse and replaced.
        contained(repo, &own)?;
        if !crate::primitives::is_missing(&own) {
            match ProcessRecord::load(repo, &own) {
                Ok(record) => {
                    outcome.notices = record.notice.iter().map(removal_notice).collect();
                }
                Err(_) => replaced_unreadable = Some(own),
            }
        }
    }

    // The own record is built here and stored last, after the default and the
    // sweep, so a failure part-way leaves the replaced record — and any notice
    // it holds — in place for the next resolution rather than lost.
    let mut own_record = None;
    match shape {
        WriteShape::Target(target) => {
            default.set_target(Some(target), Some(stamp.clone()));
            if let Some(identity) = identity {
                let (peers, unreadable) = peers_of(repo, Some(identity), &target.feature, now)?;
                let mut record = ProcessRecord {
                    source: Some(identity.source.clone()),
                    set_at: Some(stamp.clone()),
                    used_at: Some(stamp),
                    seen_peers: peers.iter().map(|peer| peer.session.clone()).collect(),
                    ..ProcessRecord::default()
                };
                record.set_target(Some(target));
                own_record = Some((own_path(repo, identity), record));
                outcome.peers = peers;
                outcome.unreadable = unreadable;
            }
        }
        WriteShape::Clear => {
            default.set_target(None, None);
            if let Some(identity) = identity {
                let mut record = ProcessRecord {
                    source: Some(identity.source.clone()),
                    used_at: Some(stamp),
                    ..ProcessRecord::default()
                };
                record.set_target(None);
                own_record = Some((own_path(repo, identity), record));
            }
        }
        WriteShape::HostConfig => {}
    }
    outcome.unreadable.extend(replaced_unreadable);
    if default_unreadable {
        outcome.unreadable.push(default_path.clone());
    }
    if let Some(dir) = cli_config_dir {
        default.cli_config_dir = Some(dir);
    } else if *shape == WriteShape::HostConfig {
        // A host-config write with no value records none, as it always has.
        default.cli_config_dir = None;
    }
    default.store(&default_path)?;

    if lock.is_some() && *shape != WriteShape::HostConfig {
        let (expired, unreadable) = sweep(repo, identity, now)?;
        outcome.expired = expired;
        for path in unreadable {
            if !outcome.unreadable.contains(&path) {
                outcome.unreadable.push(path);
            }
        }
    }
    if let Some((own, record)) = own_record {
        record.store(repo, &own)?;
        outcome.own_path = Some(own);
    }
    Ok(outcome)
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use std::collections::HashMap;
    use tempfile::tempdir;

    fn env(pairs: &[(&str, &str)]) -> impl Fn(&str) -> Option<String> {
        let map: HashMap<String, String> = pairs
            .iter()
            .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
            .collect();
        move |key| map.get(key).cloned()
    }

    #[test]
    fn ductus_session_takes_precedence_over_the_platform_identity() {
        let id = identity_from_env(env(&[
            ("DUCTUS_SESSION", "review"),
            (
                "CLAUDE_CODE_SESSION_ID",
                "3f2a9c1d-0000-4000-8000-000000000000",
            ),
        ]))
        .unwrap()
        .unwrap();
        assert_eq!(id.key, "review");
        assert_eq!(id.source, NAMED_SOURCE);
    }

    #[test]
    fn two_processes_with_the_same_name_share_one_identity() {
        let a = identity_from_env(env(&[("DUCTUS_SESSION", "Review")])).unwrap();
        let b = identity_from_env(env(&[("DUCTUS_SESSION", "review")])).unwrap();
        assert_eq!(a, b);
        assert_eq!(
            own_path(Path::new("/r"), &a.unwrap()),
            PathBuf::from("/r/.ductus/sessions/review.toml")
        );
    }

    #[test]
    fn claude_code_session_id_identifies_a_process_with_no_name() {
        let id = identity_from_env(env(&[(
            "CLAUDE_CODE_SESSION_ID",
            "3F2A9C1D-0000-4000-8000-000000000000",
        )]))
        .unwrap()
        .unwrap();
        assert_eq!(id.key, "3f2a9c1d-0000-4000-8000-000000000000");
        assert_eq!(id.source, "claude-code");
        assert_eq!(id.label(), "claude-code:3f2a9c1d");
    }

    #[test]
    fn distinct_platform_ids_are_distinct_identities() {
        let a = identity_from_env(env(&[("CLAUDE_CODE_SESSION_ID", "aaaa-1")])).unwrap();
        let b = identity_from_env(env(&[("CLAUDE_CODE_SESSION_ID", "bbbb-2")])).unwrap();
        assert_ne!(a, b);
    }

    #[test]
    fn empty_ductus_session_is_unset() {
        let id = identity_from_env(env(&[
            ("DUCTUS_SESSION", "   "),
            ("CLAUDE_CODE_SESSION_ID", "abc"),
        ]))
        .unwrap()
        .unwrap();
        assert_eq!(id.source, "claude-code", "falls through to the platform");
        assert_eq!(
            identity_from_env(env(&[("DUCTUS_SESSION", "")])).unwrap(),
            None
        );
    }

    /// No test calls [`init_process_identity`], so the test process is
    /// unidentified — and stays so with an identity in its environment. The
    /// test re-runs itself as a child test process with `CLAUDE_CODE_SESSION_ID`
    /// set, so it fails wherever `process_identity` reads the environment per
    /// call, not only in a shell that happens to carry a session id.
    #[test]
    fn a_process_that_never_captured_its_environment_is_unidentified() {
        const NAME: &str =
            "session::tests::a_process_that_never_captured_its_environment_is_unidentified";
        const CHILD: &str = "DUCTUS_TEST_IDENTITY_CHILD";
        if std::env::var_os(CHILD).is_none() {
            let output = std::process::Command::new(std::env::current_exe().unwrap())
                .args(["--exact", NAME, "--test-threads=1"])
                .env(CHILD, "1")
                .env(
                    "CLAUDE_CODE_SESSION_ID",
                    "aaaaaaaa-0000-4000-8000-000000000001",
                )
                .env_remove(DUCTUS_SESSION_VAR)
                .output()
                .unwrap();
            let stdout = String::from_utf8_lossy(&output.stdout);
            assert!(
                output.status.success() && stdout.contains("1 passed"),
                "the child run, with an identity set, did not pass: {stdout}"
            );
        }
        assert_eq!(process_identity().unwrap(), None);
    }

    #[test]
    fn no_identity_at_all_is_none() {
        assert_eq!(identity_from_env(env(&[])).unwrap(), None);
    }

    #[test]
    fn a_name_is_sanitized_by_the_slug_rule() {
        let id = identity_from_env(env(&[("DUCTUS_SESSION", "../My Review!")]))
            .unwrap()
            .unwrap();
        assert_eq!(id.key, "my-review");
        assert_eq!(id.label(), "my-review");
    }

    #[test]
    fn a_name_that_sanitizes_to_nothing_is_refused_naming_the_variable() {
        let err = identity_from_env(env(&[("DUCTUS_SESSION", "!!!")])).unwrap_err();
        let message = err.to_string();
        assert!(message.contains("DUCTUS_SESSION"), "{message}");
        assert!(matches!(err, PrimitiveError::InvalidArgument { .. }));
    }

    #[test]
    fn a_platform_value_that_sanitizes_to_nothing_is_passed_over() {
        assert_eq!(
            identity_from_env(env(&[("CLAUDE_CODE_SESSION_ID", "---")])).unwrap(),
            None
        );
    }

    #[test]
    fn per_process_targets_need_the_ductus_layout() {
        let tmp = tempdir().unwrap();
        let repo = tmp.path();
        assert!(per_process_enabled(repo), "a fresh project cuts over");

        std::fs::write(repo.join(".govern.session.toml"), "feature = \"x\"\n").unwrap();
        assert!(!per_process_enabled(repo), "legacy root tier is active");
        let id = Identity::named("review").unwrap();
        assert_eq!(effective(repo, Some(&id)), None);

        std::fs::create_dir_all(repo.join(".ductus")).unwrap();
        std::fs::write(repo.join(".ductus/session.toml"), "").unwrap();
        assert!(
            per_process_enabled(repo),
            "the .ductus tier wins once it exists"
        );
        assert_eq!(effective(repo, Some(&id)), Some(&id));
    }

    #[test]
    fn the_sessions_directory_ignores_itself() {
        let tmp = tempdir().unwrap();
        let _held = lock(tmp.path()).unwrap();
        let ignore =
            std::fs::read_to_string(tmp.path().join(".ductus/sessions/.gitignore")).unwrap();
        assert_eq!(ignore, "*\n");
    }

    /// Scenario `first-writers-create-the-ignore-file-once`, first edge case:
    /// a sessions directory that already holds its `.gitignore` has nothing
    /// rewritten, whatever that file says.
    #[test]
    fn an_existing_ignore_file_is_left_as_it_is() {
        let tmp = tempdir().unwrap();
        let dir = sessions_dir(tmp.path());
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join(".gitignore"), "*\n!keep.toml\n").unwrap();
        drop(lock(tmp.path()).unwrap());
        assert_eq!(
            std::fs::read_to_string(dir.join(".gitignore")).unwrap(),
            "*\n!keep.toml\n"
        );
    }

    /// `BE-RETRY-001`: the bound on each wait starts at the first value and
    /// doubles, and it never passes the cap however many attempts fail.
    #[test]
    fn the_retry_bound_doubles_from_the_first_wait_to_the_cap() {
        let bounds: Vec<Duration> = (0..8).map(retry_bound).collect();
        assert_eq!(
            bounds,
            [1, 2, 4, 8, 16, 32, 50, 50].map(Duration::from_millis),
            "the bound must double from LOCK_RETRY_FIRST and stop at LOCK_RETRY_CAP"
        );
        assert_eq!(retry_bound(u32::MAX), LOCK_RETRY_CAP);
    }

    /// The jitter: every wait lies within its bound, and waits drawn from
    /// fresh seeds are not all equal, so contenders do not retry in step.
    #[test]
    fn a_wait_is_drawn_within_its_bound_and_varies() {
        let bound = Duration::from_millis(32);
        let waits: Vec<Duration> = (0..64).map(|_| jittered(bound, jitter_seed())).collect();
        assert!(waits.iter().all(|wait| *wait <= bound), "{waits:?}");
        assert!(
            waits.iter().any(|wait| *wait != waits[0]),
            "64 waits were all {:?}",
            waits[0]
        );
        assert_eq!(jittered(bound, 0), Duration::ZERO);
        assert_eq!(jittered(Duration::ZERO, u64::MAX), Duration::ZERO);
    }

    /// The loop takes its waits from the backoff: each lies within its
    /// attempt's bound, they are not all one interval, and a later one passes
    /// the first bound, so the bound grew with the attempts.
    #[test]
    fn the_lock_loop_waits_by_the_jittered_backoff() {
        let tmp = tempdir().unwrap();
        let _held = lock(tmp.path()).unwrap();
        let mut waits = Vec::new();
        let err = lock_waiting(tmp.path(), Duration::from_millis(300), |wait| {
            waits.push(wait);
            std::thread::sleep(wait);
        })
        .unwrap_err();
        assert!(err.to_string().contains("held the lock"), "{err}");
        assert!(waits.len() >= 3, "{waits:?}");
        for (attempt, wait) in waits.iter().enumerate() {
            let attempt = u32::try_from(attempt).unwrap();
            assert!(*wait <= retry_bound(attempt), "{waits:?}");
        }
        assert!(waits.iter().any(|wait| *wait != waits[0]), "{waits:?}");
        assert!(
            waits.iter().any(|wait| *wait > LOCK_RETRY_FIRST),
            "{waits:?}"
        );
    }

    /// `BE-RETRY-001`'s attempt bound: a wait that never sleeps still stops
    /// after `LOCK_MAX_ATTEMPTS` attempts, long before its deadline.
    #[test]
    fn the_lock_loop_stops_at_its_attempt_bound() {
        let tmp = tempdir().unwrap();
        let _held = lock(tmp.path()).unwrap();
        let mut pauses: u32 = 0;
        let err = lock_waiting(tmp.path(), Duration::from_secs(2), |_| pauses += 1).unwrap_err();
        assert!(err.to_string().contains("held the lock"), "{err}");
        assert_eq!(
            pauses + 1,
            LOCK_MAX_ATTEMPTS,
            "a pause between each two of its attempts"
        );
    }

    #[test]
    fn a_held_lock_times_out_a_second_acquirer_naming_the_file() {
        let tmp = tempdir().unwrap();
        let _held = lock(tmp.path()).unwrap();
        let err = lock_within(tmp.path(), Duration::from_millis(50)).unwrap_err();
        assert!(err.to_string().contains(".lock"), "{err}");
        assert!(err.to_string().contains("held the lock"), "{err}");
    }

    #[test]
    fn a_released_lock_is_taken_by_the_waiting_acquirer() {
        let tmp = tempdir().unwrap();
        let held = lock(tmp.path()).unwrap();
        let repo = tmp.path().to_path_buf();
        let waiter = std::thread::spawn(move || lock(&repo).map(drop));
        std::thread::sleep(Duration::from_millis(50));
        drop(held);
        waiter.join().unwrap().unwrap();
    }

    /// `BE-TXN-002`: an unidentified write takes the lock even in a repo no
    /// identified process has used yet — where `.ductus/sessions/` does not
    /// exist — so the first identified write cannot interleave with its
    /// read-modify-write of the default.
    #[test]
    fn an_unidentified_write_in_a_fresh_repo_takes_the_lock() {
        let tmp = tempdir().unwrap();
        set(tmp.path(), None, "055-a", t0());
        assert!(tmp.path().join(paths::SESSIONS_LOCK).is_file());
        assert_eq!(
            session_files(tmp.path()).unwrap(),
            [] as [(Identity, PathBuf); 0]
        );
    }

    /// With the lock held elsewhere, an unidentified write waits for it
    /// rather than writing the default underneath the holder.
    #[test]
    fn an_unidentified_write_waits_on_a_held_lock() {
        let tmp = tempdir().unwrap();
        let held = lock(tmp.path()).unwrap();
        let repo = tmp.path().to_path_buf();
        let writer = std::thread::spawn(move || {
            write(
                &repo,
                None,
                &WriteShape::Target(target("055-a")),
                None,
                t0(),
            )
            .map(drop)
        });
        std::thread::sleep(Duration::from_millis(100));
        assert!(
            !tmp.path().join(".ductus/session.toml").exists(),
            "the write proceeded while another process held the lock"
        );
        drop(held);
        writer.join().unwrap().unwrap();
        assert!(default_text(tmp.path()).contains("055-a"));
    }

    /// Spec 062, scenario `first-writers-create-the-ignore-file-once`: the
    /// sessions directory's `.gitignore` is written only by the lock holder.
    /// Written before the lock, every first writer racing a fresh tree
    /// replaced it by rename, which Windows refuses while another process is
    /// replacing it. Held from outside here, the lock times out a contender
    /// that must not have touched the file.
    #[test]
    fn only_the_lock_holder_writes_the_ignore_file() {
        let tmp = repo();
        let dir = sessions_dir(tmp.path());
        std::fs::create_dir_all(&dir).unwrap();
        let held = OpenOptions::new()
            .create(true)
            .truncate(false)
            .write(true)
            .open(tmp.path().join(paths::SESSIONS_LOCK))
            .unwrap();
        held.lock().unwrap();
        let err = lock_within(tmp.path(), Duration::from_millis(50)).unwrap_err();
        assert!(err.to_string().contains(".lock"), "{err}");
        assert!(
            !dir.join(".gitignore").exists(),
            "a writer that never held the lock wrote the ignore file"
        );
        drop(held);
        drop(lock(tmp.path()).unwrap());
        assert_eq!(
            std::fs::read_to_string(dir.join(".gitignore")).unwrap(),
            "*\n"
        );
    }

    #[test]
    fn lock_if_shared_creates_nothing_in_an_unused_repo() {
        let tmp = tempdir().unwrap();
        assert!(lock_if_shared(tmp.path()).unwrap().is_none());
        assert!(!tmp.path().join(".ductus/sessions").exists());
    }

    #[test]
    fn a_process_record_round_trips_with_its_notice_table_last() {
        let tmp = tempdir().unwrap();
        let path = tmp.path().join("r.toml");
        let record = ProcessRecord {
            source: Some("named".into()),
            feature: Some("055-x".into()),
            path: Some("specs/055-x".into()),
            used_at: Some("2026-09-29T00:00:00Z".into()),
            seen_peers: vec!["a".into()],
            notice: Some(RemovalNotice {
                cause: "fold".into(),
                from: "1.1-y".into(),
                to: Some("055-x".into()),
                by: "b".into(),
            }),
            ..ProcessRecord::default()
        };
        record.store(tmp.path(), &path).unwrap();
        assert_eq!(ProcessRecord::load(tmp.path(), &path).unwrap(), record);
    }

    #[test]
    fn an_unparseable_record_names_its_file() {
        let tmp = tempdir().unwrap();
        let path = tmp.path().join("bad.toml");
        std::fs::write(&path, "feature = [unterminated").unwrap();
        let err = ProcessRecord::load(tmp.path(), &path).unwrap_err();
        assert!(err.to_string().contains("bad.toml"), "{err}");
    }

    // -- resolve, write, sweep (task 2) --------------------------------------

    fn t0() -> SystemTime {
        // 2026-09-29T12:00:00Z
        UNIX_EPOCH + Duration::from_secs(1_790_683_200)
    }

    fn at(secs: u64) -> SystemTime {
        t0() + Duration::from_secs(secs)
    }

    fn id(name: &str) -> Identity {
        Identity::named(name).unwrap()
    }

    fn target(feature: &str) -> SessionTarget {
        SessionTarget {
            feature: feature.into(),
            path: format!("specs/{feature}"),
            scenario: None,
            scenario_path: None,
        }
    }

    fn repo() -> tempfile::TempDir {
        let tmp = tempdir().unwrap();
        std::fs::create_dir_all(tmp.path().join(".ductus")).unwrap();
        tmp
    }

    fn set(repo: &Path, who: Option<&Identity>, feature: &str, now: SystemTime) -> WriteOutcome {
        write(repo, who, &WriteShape::Target(target(feature)), None, now).unwrap()
    }

    fn default_text(repo: &Path) -> String {
        std::fs::read_to_string(repo.join(".ductus/session.toml")).unwrap()
    }

    fn feature_of(resolution: &Resolution) -> Option<&str> {
        resolution.target.as_ref().map(|t| t.feature.as_str())
    }

    #[test]
    fn a_target_write_in_one_process_leaves_the_others_target_alone() {
        let tmp = repo();
        let (x, y) = (id("x"), id("y"));
        set(tmp.path(), Some(&x), "055-a", t0());
        set(tmp.path(), Some(&y), "056-b", at(1));
        let rx = resolve(tmp.path(), Some(&x), at(2)).unwrap();
        let ry = resolve(tmp.path(), Some(&y), at(2)).unwrap();
        assert_eq!(
            (rx.source, feature_of(&rx)),
            (SessionSource::Own, Some("055-a"))
        );
        assert_eq!(
            (ry.source, feature_of(&ry)),
            (SessionSource::Own, Some("056-b"))
        );
    }

    #[test]
    fn a_process_adopts_the_default_once_and_is_pinned_to_it() {
        let tmp = repo();
        let (x, y) = (id("x"), id("y"));
        set(tmp.path(), None, "055-a", t0());

        let first = resolve(tmp.path(), Some(&x), at(1)).unwrap();
        assert_eq!(first.source, SessionSource::Adopted);
        assert_eq!(feature_of(&first), Some("055-a"));
        assert_eq!(first.notices.len(), 1);
        assert_eq!(first.notices[0].kind, SessionNoticeKind::Adopted);
        assert!(
            first.notices[0].message.contains("055-a"),
            "{:?}",
            first.notices
        );

        set(tmp.path(), Some(&y), "056-b", at(2));
        assert!(default_text(tmp.path()).contains("056-b"), "default moved");
        let again = resolve(tmp.path(), Some(&x), at(3)).unwrap();
        assert_eq!(
            (again.source, feature_of(&again)),
            (SessionSource::Own, Some("055-a"))
        );
        assert!(again.notices.is_empty(), "adoption is announced once");
    }

    #[test]
    fn a_restarted_agent_resumes_the_most_recent_target() {
        let tmp = repo();
        set(tmp.path(), Some(&id("before-restart")), "055-a", t0());
        let after = resolve(tmp.path(), Some(&id("after-restart")), at(1)).unwrap();
        assert_eq!(feature_of(&after), Some("055-a"));
    }

    #[test]
    fn an_empty_default_pins_nothing() {
        let tmp = repo();
        let x = id("x");
        let r = resolve(tmp.path(), Some(&x), t0()).unwrap();
        assert_eq!((r.source, r.target), (SessionSource::None, None));
        assert!(!own_path(tmp.path(), &x).exists(), "nothing written");

        set(tmp.path(), None, "055-a", at(1));
        let later = resolve(tmp.path(), Some(&x), at(2)).unwrap();
        assert_eq!(
            later.source,
            SessionSource::Adopted,
            "nothing had been pinned"
        );
    }

    #[test]
    fn a_cleared_process_never_adopts_the_default() {
        let tmp = repo();
        let (x, y) = (id("x"), id("y"));
        set(tmp.path(), Some(&x), "055-a", t0());
        write(tmp.path(), Some(&x), &WriteShape::Clear, None, at(1)).unwrap();
        set(tmp.path(), Some(&y), "056-b", at(2));
        let r = resolve(tmp.path(), Some(&x), at(3)).unwrap();
        assert_eq!((r.source, r.target), (SessionSource::Cleared, None));
    }

    #[test]
    fn the_default_always_holds_the_latest_target_change() {
        let tmp = repo();
        let (x, y) = (id("x"), id("y"));
        set(tmp.path(), Some(&x), "055-a", t0());
        set(tmp.path(), Some(&y), "056-b", at(1));
        assert!(default_text(tmp.path()).contains("feature = \"056-b\""));
        write(tmp.path(), Some(&x), &WriteShape::Clear, None, at(2)).unwrap();
        assert!(
            !default_text(tmp.path()).contains("feature"),
            "a clear clears it"
        );
    }

    #[test]
    fn cli_config_dir_survives_every_write() {
        let tmp = repo();
        write(
            tmp.path(),
            None,
            &WriteShape::HostConfig,
            Some(".claude".into()),
            t0(),
        )
        .unwrap();
        let x = id("x");
        set(tmp.path(), Some(&x), "055-a", at(1));
        assert!(default_text(tmp.path()).contains("cli-config-dir = \".claude\""));
        write(tmp.path(), Some(&x), &WriteShape::Clear, None, at(2)).unwrap();
        assert!(default_text(tmp.path()).contains("cli-config-dir = \".claude\""));
        set(tmp.path(), None, "056-b", at(3));
        assert_eq!(
            default_text(tmp.path()),
            "feature = \"056-b\"\npath = \"specs/056-b\"\nset-at = \"2026-09-29T12:00:03Z\"\n\
             cli-config-dir = \".claude\"\n"
        );
    }

    #[test]
    fn an_unidentified_process_touches_only_the_default() {
        let tmp = repo();
        let out = set(tmp.path(), None, "055-a", t0());
        assert_eq!((out.identity, out.own_path), (None, None));
        let files = session_files(tmp.path()).unwrap();
        assert!(files.is_empty(), "no per-process target: {files:?}");
        let r = resolve(tmp.path(), None, at(1)).unwrap();
        assert_eq!(
            (r.source, feature_of(&r)),
            (SessionSource::Default, Some("055-a"))
        );

        set(tmp.path(), None, "056-b", at(2));
        let shared = resolve(tmp.path(), None, at(3)).unwrap();
        assert_eq!(
            feature_of(&shared),
            Some("056-b"),
            "unidentified processes share it"
        );
    }

    #[test]
    fn co_targeting_is_noticed_once_per_side_and_again_when_the_set_changes() {
        let tmp = repo();
        let (x, y, z) = (id("x"), id("y"), id("z"));
        set(tmp.path(), Some(&x), "055-a", t0());

        let joined = set(tmp.path(), Some(&y), "055-a", at(1));
        assert_eq!(joined.peers.len(), 1, "the writer is told at write time");
        assert_eq!(joined.peers[0].session, "x");
        assert_eq!(
            joined.peers[0].last_used.as_deref(),
            Some("2026-09-29T12:00:00Z")
        );
        let writer_next = resolve(tmp.path(), Some(&y), at(2)).unwrap();
        assert!(
            writer_next.notices.is_empty(),
            "the writer is not told twice"
        );

        let told = resolve(tmp.path(), Some(&x), at(3)).unwrap();
        assert_eq!(told.notices.len(), 1);
        assert_eq!(told.notices[0].kind, SessionNoticeKind::CoTarget);
        assert!(told.notices[0].message.contains('y'), "{:?}", told.notices);
        let quiet = resolve(tmp.path(), Some(&x), at(4)).unwrap();
        assert!(quiet.notices.is_empty(), "told once");

        set(tmp.path(), Some(&z), "055-a", at(5));
        let changed = resolve(tmp.path(), Some(&x), at(6)).unwrap();
        assert_eq!(changed.notices.len(), 1, "the set changed");
        assert!(
            changed.notices[0].message.starts_with("Sessions y"),
            "{:?}",
            changed.notices
        );
    }

    #[test]
    fn a_target_idle_past_seven_days_is_swept_and_one_within_it_is_kept() {
        let tmp = repo();
        let (old, edge, writer) = (id("old"), id("edge"), id("writer"));
        let week = IDLE_EXPIRY.as_secs();
        set(tmp.path(), Some(&old), "055-a", t0());
        set(tmp.path(), Some(&edge), "055-a", at(1));
        let out = set(tmp.path(), Some(&writer), "056-b", at(week + 1));
        assert_eq!(out.expired, vec!["old".to_owned()], "idle 7d+1s is swept");
        assert!(!own_path(tmp.path(), &old).exists());
        assert!(
            own_path(tmp.path(), &edge).exists(),
            "idle exactly 7d is kept"
        );
    }

    #[test]
    fn resolving_counts_as_use_and_the_writer_is_never_swept() {
        let tmp = repo();
        let (x, y) = (id("x"), id("y"));
        let week = IDLE_EXPIRY.as_secs();
        set(tmp.path(), Some(&x), "055-a", t0());
        resolve(tmp.path(), Some(&x), at(week)).unwrap();
        let out = set(tmp.path(), Some(&y), "056-b", at(week + 10));
        assert!(out.expired.is_empty(), "{:?}", out.expired);

        let late = set(tmp.path(), Some(&x), "055-a", at(10 * week));
        assert!(!late.expired.contains(&"x".to_owned()));
        assert!(own_path(tmp.path(), &x).exists());
    }

    #[test]
    fn an_unparseable_file_is_reported_by_the_sweep_and_left_in_place() {
        let tmp = repo();
        let x = id("x");
        set(tmp.path(), Some(&x), "055-a", t0());
        let bad = tmp.path().join(".ductus/sessions/broken.toml");
        std::fs::write(&bad, "feature = [").unwrap();
        let out = set(
            tmp.path(),
            Some(&x),
            "055-a",
            at(100 * IDLE_EXPIRY.as_secs()),
        );
        assert_eq!(out.unreadable, vec![bad.clone()]);
        assert!(bad.exists());
    }

    /// `QUAL-CLAIM-001`, AC22: a peer file that does not parse is named by
    /// the resolution and the peek alike, so "no co-target" never hides
    /// "could not check".
    #[test]
    fn a_resolution_names_the_peer_files_it_could_not_check() {
        let tmp = repo();
        let x = id("x");
        set(tmp.path(), Some(&x), "055-a", t0());
        let bad = tmp.path().join(".ductus/sessions/broken.toml");
        std::fs::write(&bad, "feature = [").unwrap();

        let peeked = peek(tmp.path(), Some(&x), at(1)).unwrap();
        assert_eq!(peeked.unreadable, vec![bad.clone()]);
        let resolved = resolve(tmp.path(), Some(&x), at(1)).unwrap();
        assert_eq!(resolved.unreadable, vec![bad.clone()]);
        assert!(resolved.notices.is_empty(), "{:?}", resolved.notices);

        let unidentified = resolve(tmp.path(), None, at(2)).unwrap();
        assert!(unidentified.unreadable.is_empty(), "nothing was checked");
    }

    /// `QUAL-TEST-001`: the sweep spares the caller's own file however long
    /// it has been idle. Called from a write, the file was just stamped, so
    /// only a direct call can show the guard at work.
    #[test]
    fn the_sweep_spares_the_callers_own_file_however_idle() {
        let tmp = repo();
        let x = id("x");
        set(tmp.path(), Some(&x), "055-a", t0());
        let _lock = lock(tmp.path()).unwrap();
        let long_after = at(100 * IDLE_EXPIRY.as_secs());

        let (expired, _) = sweep(tmp.path(), Some(&x), long_after).unwrap();
        assert!(expired.is_empty(), "{expired:?}");
        assert!(own_path(tmp.path(), &x).exists());

        let (expired, _) = sweep(tmp.path(), None, long_after).unwrap();
        assert_eq!(expired, ["x"]);
        assert!(!own_path(tmp.path(), &x).exists());
    }

    /// AC21: a target write replaces the process's own record, so it delivers
    /// the removal notice that record held — once — rather than discarding it.
    #[test]
    fn a_write_delivers_the_removal_notice_it_replaces() {
        let tmp = repo();
        let (x, y) = (id("x"), id("y"));
        set(tmp.path(), Some(&x), "1234.1-b", t0());
        retarget(
            tmp.path(),
            Some(&y),
            "1234.1-b",
            None,
            RemovalCause::Consolidate,
            at(1),
        )
        .unwrap();

        let out = set(tmp.path(), Some(&x), "055-a", at(2));
        assert_eq!(out.notices.len(), 1, "{:?}", out.notices);
        assert_eq!(out.notices[0].kind, SessionNoticeKind::Consolidated);
        assert!(
            resolve(tmp.path(), Some(&x), at(3))
                .unwrap()
                .notices
                .is_empty(),
            "delivered once"
        );
        assert_eq!(
            set(tmp.path(), Some(&x), "056-b", at(4)).notices,
            [] as [SessionNotice; 0]
        );
    }

    /// AC22: a write over an own record that does not parse names it, as
    /// replaced, rather than reading it as holding no notice.
    #[test]
    fn a_write_over_a_malformed_own_record_names_it() {
        let tmp = repo();
        let x = id("x");
        set(tmp.path(), Some(&x), "055-a", t0());
        let own = own_path(tmp.path(), &x);
        std::fs::write(&own, "feature = [").unwrap();

        let out = set(tmp.path(), Some(&x), "056-b", at(1));
        assert_eq!(out.unreadable, vec![own]);
        assert_eq!(out.notices, [] as [SessionNotice; 0]);
        let resolved = resolve(tmp.path(), Some(&x), at(2)).unwrap();
        assert_eq!(
            feature_of(&resolved),
            Some("056-b"),
            "the record was replaced"
        );
    }

    /// AC22: a write over a shared default that does not parse names it, as
    /// replaced, rather than reading it as absent.
    #[test]
    fn a_write_over_a_malformed_default_names_it() {
        let tmp = repo();
        let default = tmp.path().join(".ductus/session.toml");
        std::fs::write(&default, "cli-config-dir = \".claude\"\nfeature = [").unwrap();

        let out = set(tmp.path(), None, "055-a", t0());
        assert_eq!(out.unreadable, vec![default]);
        assert!(
            default_text(tmp.path()).contains("055-a"),
            "the default was replaced"
        );
    }

    /// The repair path (`CFG-ENV-008`): a malformed shared default halts every
    /// read naming it — resolution and `Host::load` — while a `write-session`
    /// target write replaces it, names it in `unreadable`, and leaves the
    /// project readable again.
    #[test]
    fn a_malformed_default_halts_reads_until_a_target_write_repairs_it() {
        let tmp = repo();
        let default = tmp.path().join(".ductus/session.toml");
        std::fs::write(&default, "cli-config-dir = [broken\n").unwrap();

        let err = resolve(tmp.path(), None, t0()).unwrap_err();
        assert!(err.to_string().contains("session.toml"), "{err}");
        let err = crate::host::Host::load(tmp.path()).unwrap_err();
        assert!(err.to_string().contains("session.toml"), "{err}");

        let out = set(tmp.path(), None, "055-a", at(1));
        assert_eq!(out.unreadable, vec![default]);
        assert!(crate::host::Host::load(tmp.path()).is_ok());
        let resolved = resolve(tmp.path(), None, at(2)).unwrap();
        assert_eq!(feature_of(&resolved), Some("055-a"));
    }

    /// A write over a dangling shared default names it replaced, as for one
    /// that does not parse, and does not report it created: it was there.
    #[cfg(unix)]
    #[test]
    fn a_write_over_a_dangling_default_names_it_replaced_not_created() {
        let tmp = repo();
        let default = tmp.path().join(".ductus/session.toml");
        std::os::unix::fs::symlink(tmp.path().join("gone.toml"), &default).unwrap();
        let out = set(tmp.path(), None, "055-a", at(1));
        assert_eq!(out.unreadable, vec![default.clone()]);
        assert!(!out.created);
        assert!(default.is_file());
    }

    /// A write over a dangling own record names it replaced, as for one that
    /// does not parse: it was there, and cannot be checked for a notice.
    #[cfg(unix)]
    #[test]
    fn a_write_over_a_dangling_own_record_names_it_replaced() {
        let tmp = repo();
        let x = id("x");
        std::fs::create_dir_all(tmp.path().join(".ductus/sessions")).unwrap();
        let own = own_path(tmp.path(), &x);
        std::os::unix::fs::symlink(tmp.path().join("gone.toml"), &own).unwrap();
        let out = set(tmp.path(), Some(&x), "055-a", at(1));
        assert!(out.unreadable.contains(&own), "{:?}", out.unreadable);
    }

    /// A retarget over a dangling shared default lists it unreadable, never
    /// skips it as absent.
    #[cfg(unix)]
    #[test]
    fn a_retarget_over_a_dangling_default_lists_it_unreadable() {
        let tmp = repo();
        let default = tmp.path().join(".ductus/session.toml");
        std::os::unix::fs::symlink(tmp.path().join("gone.toml"), &default).unwrap();
        let out = retarget(
            tmp.path(),
            None,
            "055-a",
            None,
            RemovalCause::Consolidate,
            at(1),
        )
        .unwrap();
        assert_eq!(out.unreadable, vec![default]);
    }

    /// A dangling own record is reported naming the file by a resolution and a
    /// peek, never read as absent so the shared default is adopted over it
    /// (AC22).
    #[cfg(unix)]
    #[test]
    fn a_dangling_own_record_is_reported_not_replaced_by_adoption() {
        let tmp = repo();
        let x = id("x");
        set(tmp.path(), None, "055-a", at(1));
        std::fs::create_dir_all(tmp.path().join(".ductus/sessions")).unwrap();
        let own = own_path(tmp.path(), &x);
        std::os::unix::fs::symlink(tmp.path().join("gone.toml"), &own).unwrap();
        let name = own.file_name().unwrap().to_string_lossy().into_owned();
        let err = resolve(tmp.path(), Some(&x), at(2)).unwrap_err();
        assert!(err.to_string().contains(&name), "{err}");
        let err = peek(tmp.path(), Some(&x), at(2)).unwrap_err();
        assert!(err.to_string().contains(&name), "{err}");
        assert!(
            std::fs::symlink_metadata(&own)
                .unwrap()
                .file_type()
                .is_symlink()
        );
    }

    /// A write that fails part-way — here, storing the shared default — leaves
    /// the own record, and the notice it holds, for the next resolution.
    #[test]
    fn a_write_that_fails_part_way_keeps_the_pending_notice() {
        let tmp = repo();
        let (x, y) = (id("x"), id("y"));
        set(tmp.path(), Some(&x), "1234.1-b", t0());
        retarget(
            tmp.path(),
            Some(&y),
            "1234.1-b",
            None,
            RemovalCause::Consolidate,
            at(1),
        )
        .unwrap();
        let default = tmp.path().join(".ductus/session.toml");
        std::fs::remove_file(&default).unwrap();
        std::fs::create_dir(&default).unwrap();

        let shape = WriteShape::Target(target("055-a"));
        assert!(write(tmp.path(), Some(&x), &shape, None, at(2)).is_err());
        let record = ProcessRecord::load(tmp.path(), &own_path(tmp.path(), &x)).unwrap();
        assert!(
            record.notice.is_some(),
            "the notice survived the failed write"
        );
    }

    #[test]
    fn a_malformed_own_file_is_an_error_never_an_adoption() {
        let tmp = repo();
        let x = id("x");
        set(tmp.path(), None, "055-a", t0());
        let own = own_path(tmp.path(), &x);
        drop(lock(tmp.path()).unwrap());
        std::fs::write(&own, "feature = [").unwrap();
        let err = resolve(tmp.path(), Some(&x), at(1)).unwrap_err();
        assert!(err.to_string().contains("x.toml"), "{err}");
        assert_eq!(std::fs::read_to_string(&own).unwrap(), "feature = [");
    }

    #[test]
    fn a_malformed_default_is_an_error_when_it_would_be_adopted() {
        let tmp = repo();
        std::fs::write(tmp.path().join(".ductus/session.toml"), "feature = [").unwrap();
        let err = resolve(tmp.path(), Some(&id("x")), t0()).unwrap_err();
        assert!(err.to_string().contains("session.toml"), "{err}");
        let err = resolve(tmp.path(), None, t0()).unwrap_err();
        assert!(err.to_string().contains("session.toml"), "{err}");
    }

    #[test]
    fn a_pending_removal_notice_is_delivered_once() {
        let tmp = repo();
        let x = id("x");
        set(tmp.path(), Some(&x), "055-a", t0());
        let own = own_path(tmp.path(), &x);
        let mut record = ProcessRecord::load(tmp.path(), &own).unwrap();
        record.notice = Some(RemovalNotice {
            cause: "fold".into(),
            from: "1234.1-b".into(),
            to: Some("055-a".into()),
            by: "y".into(),
        });
        record.store(tmp.path(), &own).unwrap();

        let first = resolve(tmp.path(), Some(&x), at(1)).unwrap();
        assert_eq!(first.notices.len(), 1);
        assert_eq!(first.notices[0].kind, SessionNoticeKind::Folded);
        assert!(first.notices[0].message.contains("1234.1-b"));
        assert_eq!(
            resolve(tmp.path(), Some(&x), at(2)).unwrap().notices,
            [] as [SessionNotice; 0]
        );
    }

    #[test]
    fn a_legacy_layout_resolves_and_writes_as_unidentified() {
        let tmp = tempdir().unwrap();
        std::fs::write(
            tmp.path().join(".govern.session.toml"),
            "feature = \"055-a\"\npath = \"specs/055-a\"\n",
        )
        .unwrap();
        let x = id("x");
        let r = resolve(tmp.path(), Some(&x), t0()).unwrap();
        assert_eq!((r.identity, r.source), (None, SessionSource::Default));
        let out = set(tmp.path(), Some(&x), "056-b", at(1));
        assert_eq!(out.own_path, None);
        assert!(
            !tmp.path().join(".ductus").exists(),
            "no .ductus state created"
        );
    }

    #[test]
    fn a_peek_answers_like_resolve_and_writes_nothing() {
        let tmp = repo();
        let (x, y) = (id("x"), id("y"));
        set(tmp.path(), None, "055-a", t0());

        let peeked = peek(tmp.path(), Some(&x), t0()).unwrap();
        assert_eq!(
            (peeked.source, feature_of(&peeked)),
            (SessionSource::Adopted, Some("055-a"))
        );
        assert_eq!(peeked.notices.len(), 1);
        assert_eq!(peeked.notices[0].kind, SessionNoticeKind::Adopted);
        assert!(
            peeked.notices[0].message.contains("will adopt 055-a"),
            "worded as pending: {:?}",
            peeked.notices
        );
        let files = session_files(tmp.path()).unwrap();
        assert!(files.is_empty(), "nothing pinned: {files:?}");

        set(tmp.path(), Some(&y), "055-a", at(1));
        let before = std::fs::read_to_string(own_path(tmp.path(), &y)).unwrap();
        set(tmp.path(), Some(&x), "055-a", at(2));
        let own = peek(tmp.path(), Some(&y), at(3)).unwrap();
        assert_eq!(own.source, SessionSource::Own);
        assert_eq!(own.notices.len(), 1);
        assert_eq!(own.notices[0].kind, SessionNoticeKind::CoTarget);
        assert_eq!(
            peek(tmp.path(), Some(&y), at(3)).unwrap(),
            own,
            "a peek is repeatable"
        );
        assert_eq!(
            std::fs::read_to_string(own_path(tmp.path(), &y)).unwrap(),
            before,
            "no used-at refresh, no notice consumed"
        );
        let real = resolve(tmp.path(), Some(&y), at(3)).unwrap();
        assert_eq!(
            real.notices, own.notices,
            "the resolution delivers what the peek showed"
        );
        assert!(
            peek(tmp.path(), Some(&y), at(4))
                .unwrap()
                .notices
                .is_empty(),
            "delivered once"
        );
    }

    #[test]
    fn a_peek_shows_a_pending_removal_notice_without_taking_it() {
        let tmp = repo();
        let (x, y) = (id("x"), id("y"));
        set(tmp.path(), Some(&x), "1234.1-b", t0());
        retarget(
            tmp.path(),
            Some(&y),
            "1234.1-b",
            None,
            RemovalCause::Consolidate,
            at(1),
        )
        .unwrap();

        let peeked = peek(tmp.path(), Some(&x), at(2)).unwrap();
        assert_eq!(peeked.source, SessionSource::Cleared);
        assert_eq!(peeked.notices.len(), 1);
        assert_eq!(peeked.notices[0].kind, SessionNoticeKind::Consolidated);
        let real = resolve(tmp.path(), Some(&x), at(3)).unwrap();
        assert_eq!(real.notices, peeked.notices);
    }

    // -- retarget (task 5) ----------------------------------------------------

    #[test]
    fn a_fold_retargets_every_session_naming_the_spec_and_notifies_the_others() {
        let tmp = repo();
        let (actor, other, bystander) = (id("actor"), id("other"), id("bystander"));
        set(tmp.path(), Some(&other), "1234.1-b", t0());
        set(tmp.path(), Some(&bystander), "057-c", at(1));
        set(tmp.path(), Some(&actor), "1234.1-b", at(2));
        let bystander_before = std::fs::read_to_string(own_path(tmp.path(), &bystander)).unwrap();

        let out = retarget(
            tmp.path(),
            Some(&actor),
            "1234.1-b",
            Some(&target("055-a")),
            RemovalCause::Fold,
            at(3),
        )
        .unwrap();
        // The default first, then per-process files in key order.
        assert_eq!(out.retargeted, ["default", "actor", "other"]);
        assert_eq!(out.cleared, [] as [String; 0]);
        assert!(default_text(tmp.path()).contains("feature = \"055-a\""));
        assert_eq!(
            std::fs::read_to_string(own_path(tmp.path(), &bystander)).unwrap(),
            bystander_before,
            "a session naming another feature is not written"
        );

        let acting = resolve(tmp.path(), Some(&actor), at(4)).unwrap();
        assert_eq!(feature_of(&acting), Some("055-a"));
        assert!(
            acting
                .notices
                .iter()
                .all(|n| n.kind != SessionNoticeKind::Folded),
            "the acting session is not told what it just did: {:?}",
            acting.notices
        );
        let told = resolve(tmp.path(), Some(&other), at(4)).unwrap();
        assert_eq!(feature_of(&told), Some("055-a"));
        let folded: Vec<_> = told
            .notices
            .iter()
            .filter(|n| n.kind == SessionNoticeKind::Folded)
            .collect();
        assert_eq!(folded.len(), 1, "{:?}", told.notices);
        assert!(folded[0].message.contains("1234.1-b"));
        assert!(folded[0].message.contains("session actor"));
    }

    #[test]
    fn a_consolidation_clears_every_session_naming_the_spec() {
        let tmp = repo();
        let (actor, other) = (id("actor"), id("other"));
        set(tmp.path(), Some(&other), "058-gone", t0());
        let out = retarget(
            tmp.path(),
            Some(&actor),
            "058-gone",
            None,
            RemovalCause::Consolidate,
            at(1),
        )
        .unwrap();
        assert_eq!(out.cleared, ["default", "other"]);
        assert!(!default_text(tmp.path()).contains("058-gone"));

        let r = resolve(tmp.path(), Some(&other), at(2)).unwrap();
        assert_eq!((r.source, r.target.clone()), (SessionSource::Cleared, None));
        assert_eq!(r.notices.len(), 1);
        assert_eq!(r.notices[0].kind, SessionNoticeKind::Consolidated);
        assert!(r.notices[0].message.contains("session actor"));

        set(tmp.path(), None, "059-new", at(3));
        let later = resolve(tmp.path(), Some(&other), at(4)).unwrap();
        assert_eq!(
            later.source,
            SessionSource::Cleared,
            "a cleared session never adopts"
        );
    }

    #[test]
    fn an_unidentified_actor_is_named_as_such() {
        let tmp = repo();
        let other = id("other");
        set(tmp.path(), Some(&other), "058-gone", t0());
        retarget(
            tmp.path(),
            None,
            "058-gone",
            None,
            RemovalCause::Consolidate,
            at(1),
        )
        .unwrap();
        let r = resolve(tmp.path(), Some(&other), at(2)).unwrap();
        assert!(
            r.notices[0].message.contains("an unidentified session"),
            "{:?}",
            r.notices
        );
    }

    #[test]
    fn a_removal_reports_files_it_cannot_read_and_leaves_them() {
        let tmp = repo();
        set(tmp.path(), Some(&id("x")), "057-c", t0());
        let bad = tmp.path().join(".ductus/sessions/broken.toml");
        std::fs::write(&bad, "feature = [").unwrap();
        let out = retarget(
            tmp.path(),
            None,
            "058-gone",
            None,
            RemovalCause::Consolidate,
            at(1),
        )
        .unwrap();
        assert_eq!(out.unreadable, vec![bad.clone()]);
        assert!(out.cleared.is_empty() && out.retargeted.is_empty());
        assert_eq!(std::fs::read_to_string(&bad).unwrap(), "feature = [");
    }

    // -- containment (BE-INPUT-004, spec 022 task 34) -------------------------
    //
    // Each test links a session file to somewhere outside the project; the
    // mutant that turns each red is in
    // `scripts/mutation/session-file-containment.py`. The cells:
    //
    // - another session's file, on a write, a resolution and a sweep: left
    //   unread, listed in `unreadable`, never swept;
    // - the caller's own file, on a resolve and a peek: refused; on a write:
    //   refused before the default is written; where it would be adopted:
    //   refused, not replaced;
    // - the shared default, on a resolution and a write: refused;
    // - a retarget: refuses the default and the caller's own file, and a
    //   sessions directory that is a link, on a legacy layout where no lock
    //   was taken first;
    // - the lock: refuses a sessions directory that is a link, creating
    //   nothing there, and a lock file that is one.

    #[cfg(unix)]
    fn outside(tmp: &tempfile::TempDir, body: &str) -> PathBuf {
        let dir = tmp.path().parent().unwrap().to_path_buf();
        let file = dir.join(format!(
            "{}-outside.toml",
            tmp.path().file_name().unwrap().to_string_lossy()
        ));
        std::fs::write(&file, body).unwrap();
        file
    }

    #[cfg(unix)]
    fn peer_record(feature: &str, used_at: &str) -> String {
        format!("feature = \"{feature}\"\npath = \"specs/{feature}\"\nused-at = \"{used_at}\"\n")
    }

    #[cfg(unix)]
    fn is_outward(err: &PrimitiveError) -> bool {
        matches!(err, PrimitiveError::InvalidPath { .. })
    }

    #[cfg(unix)]
    #[test]
    fn another_sessions_outward_link_is_left_unread_and_reported() {
        let tmp = repo();
        let x = id("x");
        set(tmp.path(), Some(&x), "055-a", t0());
        let far = outside(&tmp, &peer_record("055-a", &iso8601_utc(t0())));
        let link = tmp.path().join(".ductus/sessions/y.toml");
        std::os::unix::fs::symlink(&far, &link).unwrap();

        let outcome = write(
            tmp.path(),
            Some(&x),
            &WriteShape::Target(target("055-a")),
            None,
            at(1),
        )
        .unwrap();
        assert!(outcome.peers.is_empty(), "{:?}", outcome.peers);
        assert_eq!(outcome.unreadable, vec![link.clone()]);
        let resolved = resolve(tmp.path(), Some(&x), at(2)).unwrap();
        assert_eq!(resolved.unreadable, vec![link]);
        std::fs::remove_file(&far).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn an_outward_link_idle_past_expiry_is_not_swept() {
        let tmp = repo();
        let x = id("x");
        set(tmp.path(), Some(&x), "055-a", t0());
        let far = outside(&tmp, &peer_record("056-b", &iso8601_utc(t0())));
        let link = tmp.path().join(".ductus/sessions/y.toml");
        std::os::unix::fs::symlink(&far, &link).unwrap();

        let outcome = write(
            tmp.path(),
            Some(&x),
            &WriteShape::Target(target("055-a")),
            None,
            t0() + IDLE_EXPIRY + Duration::from_secs(60),
        )
        .unwrap();
        assert!(outcome.expired.is_empty(), "{:?}", outcome.expired);
        assert_eq!(outcome.unreadable, vec![link.clone()]);
        assert!(link.symlink_metadata().is_ok(), "the link stays");
        std::fs::remove_file(&far).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn an_outward_link_as_the_callers_own_file_is_refused() {
        let tmp = repo();
        let x = id("x");
        let far = outside(&tmp, &peer_record("055-a", &iso8601_utc(t0())));
        std::fs::create_dir_all(tmp.path().join(".ductus/sessions")).unwrap();
        let own = own_path(tmp.path(), &x);
        std::os::unix::fs::symlink(&far, &own).unwrap();

        let err = resolve(tmp.path(), Some(&x), at(1)).unwrap_err();
        assert!(is_outward(&err), "{err}");
        let err = peek(tmp.path(), Some(&x), at(1)).unwrap_err();
        assert!(is_outward(&err), "{err}");
        assert_eq!(
            std::fs::read_to_string(&far).unwrap(),
            peer_record("055-a", &iso8601_utc(t0()))
        );
        std::fs::remove_file(&far).unwrap();
    }

    /// The self-ignoring `.gitignore` is created exclusively: an entry already
    /// at that name, a dangling link included, is left as it is, never replaced
    /// by a rename, which is what raced between two writers under locks that do
    /// not exclude each other.
    #[cfg(unix)]
    #[test]
    fn a_lock_directorys_ignore_file_is_created_exclusively_and_never_replaced() {
        let tmp = repo();
        let sessions = tmp.path().join(".ductus/sessions");
        std::fs::create_dir_all(&sessions).unwrap();
        let ignore = sessions.join(".gitignore");
        std::os::unix::fs::symlink(tmp.path().join("gone"), &ignore).unwrap();
        drop(lock(tmp.path()).unwrap());
        assert!(
            ignore.symlink_metadata().unwrap().file_type().is_symlink(),
            "the entry already there is left as it is"
        );

        let fresh = repo();
        drop(lock(fresh.path()).unwrap());
        assert_eq!(
            std::fs::read_to_string(fresh.path().join(".ductus/sessions/.gitignore")).unwrap(),
            "*\n"
        );
    }

    /// A dangling shared default is an unreadable file the resolution reports
    /// naming it, never an absent one, and an older tier does not answer for it.
    #[cfg(unix)]
    #[test]
    fn a_dangling_shared_default_is_reported_naming_the_file() {
        let tmp = repo();
        std::fs::write(
            tmp.path().join(".govern.session.toml"),
            "feature = \"old\"\npath = \"specs/old\"\n",
        )
        .unwrap();
        std::os::unix::fs::symlink(
            tmp.path().join("gone.toml"),
            tmp.path().join(".ductus/session.toml"),
        )
        .unwrap();
        let err = resolve(tmp.path(), None, at(1)).unwrap_err();
        assert!(matches!(err, PrimitiveError::Io { .. }), "{err}");
        assert!(err.to_string().contains("session.toml"), "{err}");
    }

    #[cfg(unix)]
    #[test]
    fn a_peek_refuses_an_outward_own_link_whose_target_is_absent() {
        let tmp = repo();
        let x = id("x");
        std::fs::create_dir_all(tmp.path().join(".ductus/sessions")).unwrap();
        let missing = tmp.path().parent().unwrap().join(format!(
            "{}-gone.toml",
            tmp.path().file_name().unwrap().to_string_lossy()
        ));
        std::os::unix::fs::symlink(&missing, own_path(tmp.path(), &x)).unwrap();

        let err = peek(tmp.path(), Some(&x), at(1)).unwrap_err();
        assert!(is_outward(&err), "{err}");
        assert!(!missing.exists());
    }

    #[cfg(unix)]
    #[test]
    fn a_write_over_an_outward_own_link_is_refused_before_it_writes_anything() {
        let tmp = repo();
        let x = id("x");
        let far = outside(&tmp, "feature = [");
        std::fs::create_dir_all(tmp.path().join(".ductus/sessions")).unwrap();
        std::os::unix::fs::symlink(&far, own_path(tmp.path(), &x)).unwrap();

        let err = write(
            tmp.path(),
            Some(&x),
            &WriteShape::Target(target("055-a")),
            None,
            t0(),
        )
        .unwrap_err();
        assert!(is_outward(&err), "{err}");
        assert!(
            !tmp.path().join(".ductus/session.toml").exists(),
            "the default is not written when the own file is refused"
        );
        assert_eq!(std::fs::read_to_string(&far).unwrap(), "feature = [");
        std::fs::remove_file(&far).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn an_outward_link_where_the_own_file_would_be_adopted_is_not_replaced() {
        let tmp = repo();
        let x = id("x");
        let y = id("y");
        set(tmp.path(), Some(&y), "055-a", t0());
        let missing = tmp.path().parent().unwrap().join(format!(
            "{}-gone.toml",
            tmp.path().file_name().unwrap().to_string_lossy()
        ));
        let own = own_path(tmp.path(), &x);
        std::os::unix::fs::symlink(&missing, &own).unwrap();

        let err = resolve(tmp.path(), Some(&x), at(1)).unwrap_err();
        assert!(is_outward(&err), "{err}");
        assert!(
            own.symlink_metadata().unwrap().file_type().is_symlink(),
            "the link is refused, not replaced by an adopted record"
        );
        assert!(!missing.exists());
    }

    #[cfg(unix)]
    #[test]
    fn an_outward_link_as_the_shared_default_is_refused() {
        let tmp = repo();
        let far = outside(&tmp, "feature = \"055-a\"\npath = \"specs/055-a\"\n");
        let default = tmp.path().join(".ductus/session.toml");
        std::os::unix::fs::symlink(&far, &default).unwrap();

        let err = resolve(tmp.path(), None, at(1)).unwrap_err();
        assert!(is_outward(&err), "{err}");
        let err = write(
            tmp.path(),
            None,
            &WriteShape::Target(target("056-b")),
            None,
            at(2),
        )
        .unwrap_err();
        assert!(is_outward(&err), "{err}");
        assert!(
            std::fs::read_to_string(&far).unwrap().contains("055-a"),
            "nothing is written through the link"
        );
        std::fs::remove_file(&far).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn a_retarget_refuses_an_outward_default_and_an_outward_own_file() {
        let tmp = repo();
        let x = id("x");
        set(tmp.path(), Some(&x), "058-gone", t0());
        let record = "feature = \"058-gone\"\npath = \"specs/058-gone\"\n";
        let far = outside(&tmp, record);
        let default = tmp.path().join(".ductus/session.toml");
        std::fs::remove_file(&default).unwrap();
        std::os::unix::fs::symlink(&far, &default).unwrap();
        let err = retarget(
            tmp.path(),
            None,
            "058-gone",
            None,
            RemovalCause::Consolidate,
            at(1),
        )
        .unwrap_err();
        assert!(is_outward(&err), "{err}");

        std::fs::remove_file(&default).unwrap();
        let own = own_path(tmp.path(), &x);
        std::fs::remove_file(&own).unwrap();
        std::os::unix::fs::symlink(&far, &own).unwrap();
        let err = retarget(
            tmp.path(),
            Some(&x),
            "058-gone",
            None,
            RemovalCause::Consolidate,
            at(2),
        )
        .unwrap_err();
        assert!(is_outward(&err), "{err}");
        assert_eq!(std::fs::read_to_string(&far).unwrap(), record);
        std::fs::remove_file(&far).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn an_outward_sessions_directory_is_refused_by_the_lock_and_creates_nothing_there() {
        let tmp = repo();
        let elsewhere = tmp.path().parent().unwrap().join(format!(
            "{}-sessions",
            tmp.path().file_name().unwrap().to_string_lossy()
        ));
        std::os::unix::fs::symlink(&elsewhere, tmp.path().join(".ductus/sessions")).unwrap();

        let err = lock(tmp.path()).unwrap_err();
        assert!(is_outward(&err), "{err}");
        assert!(
            !elsewhere.exists(),
            "creating the directory followed the link"
        );
    }

    #[cfg(unix)]
    #[test]
    fn an_outward_sessions_directory_fails_a_retarget_on_a_legacy_layout() {
        let tmp = tempdir().unwrap();
        std::fs::write(tmp.path().join(".govern.session.toml"), "").unwrap();
        std::fs::create_dir_all(tmp.path().join(".ductus")).unwrap();
        let elsewhere = tempdir().unwrap();
        std::fs::write(
            elsewhere.path().join("y.toml"),
            "feature = \"058-gone\"\npath = \"specs/058-gone\"\n",
        )
        .unwrap();
        std::os::unix::fs::symlink(elsewhere.path(), tmp.path().join(".ductus/sessions")).unwrap();

        let err = retarget(
            tmp.path(),
            None,
            "058-gone",
            None,
            RemovalCause::Consolidate,
            at(1),
        )
        .unwrap_err();
        assert!(is_outward(&err), "{err}");
        assert!(
            std::fs::read_to_string(elsewhere.path().join("y.toml"))
                .unwrap()
                .contains("058-gone"),
            "no file outside the project is rewritten"
        );
    }

    #[cfg(unix)]
    #[test]
    fn an_outward_lock_file_is_refused_and_not_opened() {
        let tmp = repo();
        std::fs::create_dir_all(tmp.path().join(".ductus/sessions")).unwrap();
        let missing = tmp.path().parent().unwrap().join(format!(
            "{}-lock",
            tmp.path().file_name().unwrap().to_string_lossy()
        ));
        std::os::unix::fs::symlink(&missing, tmp.path().join(paths::SESSIONS_LOCK)).unwrap();

        let err = lock(tmp.path()).unwrap_err();
        assert!(is_outward(&err), "{err}");
        assert!(!missing.exists(), "the lock open did not create the far");
    }

    #[test]
    fn timestamps_round_trip_and_foreign_shapes_are_refused() {
        for secs in [0, 1_700_000_000, 1_790_683_200, 4_102_444_799] {
            let t = UNIX_EPOCH + Duration::from_secs(secs);
            assert_eq!(parse_iso8601_utc(&iso8601_utc(t)), Some(t), "{secs}");
        }
        for bad in [
            "",
            "2026-09-29",
            "2026-09-29T12:00:00",
            "2026-13-01T00:00:00Z",
            "x",
        ] {
            assert_eq!(parse_iso8601_utc(bad), None, "{bad:?}");
        }
    }
}
