//! Port of the `Zenstruck\Foundry\Persistence\Relationship` classes: a
//! bidirectional relationship between two classes.
//!
//! Upstream: zenstruck/foundry src/Persistence/Relationship/RelationshipMetadata.php src/Persistence/Relationship/OneToOneRelationship.php src/Persistence/Relationship/OneToManyRelationship.php src/Persistence/Relationship/ManyToOneRelationship.php

/// `RelationshipMetadata`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RelationshipMetadata {
    /// `OneToOneRelationship`.
    OneToOne {
        /// `inverseField()`.
        inverse_field: String,
        /// `$isOwning`.
        is_owning: bool,
    },
    /// `OneToManyRelationship`.
    OneToMany {
        /// `inverseField()`.
        inverse_field: String,
        /// `$collectionIndexByPath`.
        collection_index_by_path: Option<Vec<String>>,
    },
    /// `ManyToOneRelationship`.
    ManyToOne {
        /// `inverseField()`.
        inverse_field: String,
        /// `$collectionIndexByPath`.
        collection_index_by_path: Option<Vec<String>>,
    },
}

impl RelationshipMetadata {
    /// `inverseField()`.
    #[must_use]
    pub fn inverse_field(&self) -> &str {
        match self {
            Self::OneToOne { inverse_field, .. }
            | Self::OneToMany { inverse_field, .. }
            | Self::ManyToOne { inverse_field, .. } => inverse_field,
        }
    }
}
