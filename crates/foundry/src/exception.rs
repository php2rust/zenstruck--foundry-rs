//! The exceptions of the `Zenstruck\Foundry\Exception` and
//! `Zenstruck\Foundry\Persistence\Exception` namespaces that the ported
//! code throws, and the error of code that is not ported.
//!
//! Upstream: zenstruck/foundry src/Exception/FoundryNotBooted.php src/Exception/PersistenceDisabled.php src/Exception/PersistenceNotAvailable.php src/Persistence/Exception/NoPersistenceStrategy.php src/Persistence/Exception/ObjectHasUnsavedChanges.php src/Persistence/Exception/ObjectNoLongerExist.php

pub mod factories_trait_not_used;

use php_value::Thrown;

/// `new FoundryNotBooted()` (no PHPUnit extension).
#[must_use]
pub fn foundry_not_booted() -> Thrown {
    Thrown::new(
        "Zenstruck\\Foundry\\Exception\\FoundryNotBooted",
        "Foundry is not yet booted. Ensure ZenstruckFoundryBundle is enabled. If in a test, ensure your TestCase has the Factories trait.",
        0,
    )
}

/// `new PersistenceNotAvailable($message)`.
#[must_use]
pub fn persistence_not_available(message: &str) -> Thrown {
    Thrown::new(
        "Zenstruck\\Foundry\\Exception\\PersistenceNotAvailable",
        message,
        0,
    )
}

/// `new PersistenceDisabled($message)`.
#[must_use]
pub fn persistence_disabled(message: &str) -> Thrown {
    Thrown::new(
        "Zenstruck\\Foundry\\Exception\\PersistenceDisabled",
        message,
        0,
    )
}

/// `NoPersistenceStrategy::class`.
pub const NO_PERSISTENCE_STRATEGY: &str =
    "Zenstruck\\Foundry\\Persistence\\Exception\\NoPersistenceStrategy";

/// `new NoPersistenceStrategy($class)`.
#[must_use]
pub fn no_persistence_strategy(class: &str) -> Thrown {
    Thrown::new(
        NO_PERSISTENCE_STRATEGY,
        format!("No persistence strategy found for \"{class}\"."),
        0,
    )
}

/// `new ObjectHasUnsavedChanges($objectClass)`.
#[must_use]
pub fn object_has_unsaved_changes(object_class: &str) -> Thrown {
    Thrown::new(
        "Zenstruck\\Foundry\\Persistence\\Exception\\ObjectHasUnsavedChanges",
        format!(
            "Cannot auto refresh \"{object_class}\" as there are unsaved changes. Be sure to to save your changes or disable auto refreshing (see https://symfony.com/bundles/ZenstruckFoundryBundle/current/index.html#auto-refresh for details)."
        ),
        0,
    )
}

/// `new ObjectNoLongerExist($originalObject)`, for an object of class
/// `object_class`.
#[must_use]
pub fn object_no_longer_exist(object_class: &str) -> Thrown {
    Thrown::new(
        "Zenstruck\\Foundry\\Persistence\\Exception\\ObjectNoLongerExist",
        format!(
            "Object \"{object_class}\" no longer exists in the database: it was deleted or rolled back."
        ),
        0,
    )
}

/// A `LogicException`.
#[must_use]
pub fn logic(message: impl Into<String>) -> Thrown {
    Thrown::new("LogicException", message.into(), 0)
}

/// A `LogicException` for a feature of Foundry that the port does not
/// have.
#[must_use]
pub fn not_ported(what: &str) -> Thrown {
    logic(format!("{what} is not ported"))
}
