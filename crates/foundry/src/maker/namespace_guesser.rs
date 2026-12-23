//! Port of `NamespaceGuesser`: the namespace of a generated class, from
//! the maker's root namespace, the Doctrine mapping and `--test`.
//!
//! zenstruck/foundry source copyright (c) Kevin Bond; distributed under MIT.
//!
//! Upstream: zenstruck/foundry src/Maker/NamespaceGuesser.php

use maker_bundle::{Generator, Str};
use php_value::{PhpString, Thrown};

use crate::persistence::persistence_manager::PersistenceManager;

/// `Zenstruck\Foundry\Maker\NamespaceGuesser`.
#[derive(Debug, Clone, Default)]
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
    /// What the mapping throws.
    pub fn new(persistence_manager: Option<&PersistenceManager>) -> Result<Self, Thrown> {
        Ok(Self {
            doctrine_namespaces: match persistence_manager {
                Some(persistence_manager) => persistence_manager.managed_namespaces()?,
                None => Vec::new(),
            },
        })
    }

    /// `__invoke($generator, $originalClass, $baseNamespace, $test)`.
    #[must_use]
    pub fn guess(
        &self,
        generator: &Generator,
        original_class: &[u8],
        base_namespace: &[u8],
        test: bool,
    ) -> PhpString {
        // strip maker's root namespace if set
        let mut base_namespace = strip_root_namespace(base_namespace, generator.get_root_namespace());

        if let Some(doctrine_based_namespace) =
            self.namespace_suffix_from_doctrine_mapping(original_class)
            // PHP's truthiness of a string
            && !doctrine_based_namespace.is_empty()
            && doctrine_based_namespace != b"0"
        {
            base_namespace = [base_namespace.as_slice(), b"\\", &doctrine_based_namespace].concat();
        }

        // if creating in tests dir, ensure namespace prefixed with Tests\
        if test && !base_namespace.starts_with(b"Tests\\") {
            base_namespace = [b"Tests\\".as_slice(), &base_namespace].concat();
        }

        PhpString::from(base_namespace)
    }

    /// `namespaceSuffixFromDoctrineMapping($originalClass)`.
    fn namespace_suffix_from_doctrine_mapping(&self, original_class: &[u8]) -> Option<Vec<u8>> {
        let original_class_namespace = Str::get_namespace(original_class);

        self.doctrine_namespaces
            .iter()
            .find(|doctrine_namespace| original_class_namespace.starts_with(doctrine_namespace.as_bytes()))
            .map(|doctrine_namespace| {
                strip_root_namespace(&original_class_namespace, doctrine_namespace.as_bytes())
            })
    }
}

/// `stripRootNamespace($class, $rootNamespace)`.
fn strip_root_namespace(class: &[u8], root_namespace: &[u8]) -> Vec<u8> {
    let class = class.strip_prefix(root_namespace).unwrap_or(class);

    // trim($class, '\\')
    let start = class.iter().position(|&b| b != b'\\').unwrap_or(class.len());
    let end = class.iter().rposition(|&b| b != b'\\').map_or(start, |i| i + 1);
    class[start..end].to_vec()
}

#[cfg(test)]
mod tests {
    use super::strip_root_namespace;

    #[test]
    fn strips_the_root_namespace_and_backslashes() {
        assert_eq!(strip_root_namespace(b"App\\Factory", b"App"), b"Factory");
        assert_eq!(strip_root_namespace(b"\\Factory\\", b""), b"Factory");
        assert_eq!(strip_root_namespace(b"Other\\Factory", b"App"), b"Other\\Factory");
    }
}
