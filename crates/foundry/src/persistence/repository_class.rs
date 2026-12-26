//! The class of a repository, as `make:factory` writes it.
//!
//! PHP takes it from the repository object (`$repository::class`).
//!
//! Upstream: none

/// The Doctrine package of a repository class.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RepositoryKind {
    /// It extends the ORM's `EntityRepository`.
    Entity,
    /// It extends the ODM's `DocumentRepository`.
    Document,
}

impl RepositoryKind {
    /// `EntityRepository::class` or `DocumentRepository::class`.
    #[must_use]
    pub const fn base_class(self) -> &'static str {
        match self {
            Self::Entity => "Doctrine\\ORM\\EntityRepository",
            Self::Document => "Doctrine\\ODM\\MongoDB\\Repository\\DocumentRepository",
        }
    }
}

/// The class of the repository of an entity or a document.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RepositoryClass {
    /// The class name.
    pub name: String,
    /// Which repository it extends.
    pub kind: RepositoryKind,
}
