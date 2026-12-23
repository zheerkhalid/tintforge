//! Apply and undo, as the window, the self-test and the tests run them:
//! write, record in the history, tell Windows.

use crate::backend::System;
use crate::engine::{self, Change, Outcome};
use crate::journal::{self, Journal};
use crate::model::{Refresh, Setting};

#[derive(Clone, Debug, Default)]
pub struct Done {
    pub outcomes: Vec<Outcome>,
    /// What the user still has to do for the changes to show.
    pub manual: Vec<Refresh>,
    /// Refreshes that failed (the changes themselves are made).
    pub refresh_errors: Vec<String>,
    /// History entries closed by an undo.
    pub closed: usize,
}

impl Done {
    pub fn ok(&self) -> usize {
        self.outcomes.iter().filter(|o| o.error.is_none()).count()
    }

    /// Adds what a second step did.
    pub fn join(&mut self, other: Done) {
        self.outcomes.extend(other.outcomes);
        for r in other.manual {
            if !self.manual.contains(&r) {
                self.manual.push(r);
            }
        }
        self.refresh_errors.extend(other.refresh_errors);
        self.closed += other.closed;
    }

    pub fn errors(&self) -> Vec<String> {
        self.outcomes.iter().filter_map(|o| o.error.as_ref().map(|e| format!("{}: {e}", o.change.title))).collect()
    }
}

pub fn now() -> i64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0)
}

/// Makes the changes, records the ones that worked as one history batch
/// (with the values they replaced), then refreshes.
pub fn apply(sys: &mut dyn System, catalog: &[Setting], journal: &mut Journal, changes: &[Change], label: &str) -> Done {
    let outcomes = engine::execute(sys, changes);
    journal.record(label, &outcomes, now());
    let (manual, refresh_errors) = engine::refresh(sys, catalog, &outcomes);
    Done { outcomes, manual, refresh_errors, closed: 0 }
}

/// Undoes history entries: puts back the values they replaced.
pub fn undo(sys: &mut dyn System, catalog: &[Setting], journal: &mut Journal, ids: &[u64]) -> Done {
    let steps = journal.undo_plan(ids);
    let changes = journal::changes_of(&steps);
    let outcomes = engine::execute(sys, &changes);
    let worked = |c: &Change| outcomes.iter().any(|o| o.error.is_none() && o.change.target == c.target && o.change.after == c.after);
    let closed = journal.commit_undo(&steps, worked);
    let (manual, refresh_errors) = engine::refresh(sys, catalog, &outcomes);
    Done { outcomes, manual, refresh_errors, closed }
}
