//! Records for the long-term archive (`history.db`, written by habitd). The
//! engine only queues them; state.json keeps what the engine itself needs.

use crate::state::{Event, HistoryEntry};
use serde::{Deserialize, Serialize};

/// Most records kept waiting when nothing drains the queue (no archive).
pub const MAX_QUEUED: usize = 10_000;

/// One stretch of focus on an app or site: from `start` to `end`, of which
/// `active_ms` wasn't idle. `key` is an app id or `site:<host>`, as in
/// screen time.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Visit {
    pub key: String,
    pub start: u64,
    pub end: u64,
    pub active_ms: u64,
    /// The habit whose session was counting, so the time reads as "Reading"
    /// rather than as the app it happened in.
    #[serde(default)]
    pub habit: Option<String>,
    /// The tmux session a terminal showed, so category rules can tell
    /// projects apart. Recorded since archive schema 5.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tmux_session: Option<String>,
}

/// A stretch away from the computer: idle (no input for `idle_timeout`, from
/// the moment idle was reported) or asleep (suspended: time habitd didn't see).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Afk {
    pub start: u64,
    pub end: u64,
    pub reason: AfkReason,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AfkReason {
    Idle,
    Asleep,
}

/// Progress logged on a `manual` or `counter` habit (`hf done`): `amount`
/// added at `at`, negative when a mistake was taken back. Only the change goes
/// in, so other devices can add it to their own count.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Count {
    pub habit: String,
    pub at: u64,
    pub amount: i64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Record {
    Event(Event),
    Session(HistoryEntry),
    Visit(Visit),
    Afk(Afk),
    Count(Count),
}
