//! Port of `NamespaceGuesser`.
//!
//! Upstream: zenstruck/foundry src/Maker/NamespaceGuesser.php

use maker_bundle::Generator;
use php2rs_compatibility_tools::value::Thrown;

use super::namespace_of;
use crate::persistence::persistence_manager::PersistenceManager;

/// Whether the class goes in the `tests/` directory (`--test`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Directory {
    /// `src/`.
    Src,
    /// `tests/`.
    Tests,
}

/// Guesses namespaces depending on:
/// - user input "--namespace": will be used as a prefix (after root namespace "App\")
/// - user input "--test": will add "Test\" just after root namespace
/// - doctrine mapping: if the original class is a doctrine object, will suffix the namespace relative to doctrine's mapping.
#[derive(Debug)]
pub struct NamespaceGuesser {
    doctrine_namespaces: Vec<String>,
}

impl NamespaceGuesser {
    /// `NamespaceGuesser::class`.
    pub const CLASS: &'static str = "Zenstruck\\Foundry\\Maker\\NamespaceGuesser";

    /// `new NamespaceGuesser($persistenceManager)`.
    ///
    /// # Errors
    ///
    /// What the registries throw.
    pub fn new(persistence_manager: Option<&PersistenceManager>) -> Result<Self, Thrown> {
        Ok(Self {
            doctrine_namespaces: persistence_manager
                .map_or_else(|| Ok(Vec::new()), PersistenceManager::managed_namespaces)?,
        })
    }

    /// `$guesser($generator, $originalClass, $baseNamespace, $test)`.
    #[must_use]
    pub fn guess(
        &self,
        generator: &Generator,
        original_class: &str,
        base_namespace: &str,
        directory: Directory,
    ) -> String {
        // strip maker's root namespace if set
        let mut base_namespace = strip_root_namespace(
            base_namespace,
            &generator.get_root_namespace().to_string_lossy(),
        );

        if let Some(doctrine_based_namespace) = self
            .namespace_suffix_from_doctrine_mapping(original_class)
            .filter(|namespace| !matches!(namespace.as_str(), "" | "0"))
        {
            base_namespace = format!("{base_namespace}\\{doctrine_based_namespace}");
        }

        // if creating in tests dir, ensure namespace prefixed with Tests\
        if directory == Directory::Tests && !base_namespace.starts_with("Tests\\") {
            base_namespace = format!("Tests\\{base_namespace}");
        }

        base_namespace
    }

    fn namespace_suffix_from_doctrine_mapping(&self, original_class: &str) -> Option<String> {
        let original_class_namespace = namespace_of(original_class);

        self.doctrine_namespaces
            .iter()
            .find(|namespace| original_class_namespace.starts_with(namespace.as_str()))
            .map(|namespace| strip_root_namespace(&original_class_namespace, namespace))
    }
}

fn strip_root_namespace(class: &str, root_namespace: &str) -> String {
    class
        .strip_prefix(root_namespace)
        .unwrap_or(class)
        .trim_matches('\\')
        .to_owned()
}
