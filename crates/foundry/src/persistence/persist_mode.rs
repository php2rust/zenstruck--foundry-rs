//! Port of `PersistMode`.
//!
//! Upstream: zenstruck/foundry src/Persistence/PersistMode.php

/// `Zenstruck\Foundry\Persistence\PersistMode`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PersistMode {
    /// `PERSIST`.
    Persist,
    /// `WITHOUT_PERSISTING`.
    WithoutPersisting,
    /// `NO_PERSIST_BUT_SCHEDULE_FOR_INSERT`.
    NoPersistButScheduleForInsert,
}

impl PersistMode {
    /// `isPersisting()`.
    #[must_use]
    pub fn is_persisting(self) -> bool {
        self != Self::WithoutPersisting
    }
}
