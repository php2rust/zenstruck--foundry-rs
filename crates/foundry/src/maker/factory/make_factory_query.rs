//! Port of `MakeFactoryQuery`.
//!
//! Upstream: zenstruck/foundry src/Maker/Factory/MakeFactoryQuery.php

use maker_bundle::Generator;
use symfony_console::exception::Result;
use symfony_console::input::input::Input;

use super::Hints;
use crate::maker::flag;
use crate::maker::namespace_guesser::Directory;

/// `Zenstruck\Foundry\Maker\Factory\MakeFactoryQuery`.
#[expect(clippy::struct_excessive_bools, reason = "the command's options")]
#[derive(Debug, Clone)]
pub struct MakeFactoryQuery<'a> {
    namespace: String,
    test: bool,
    persisted: bool,
    all_fields: bool,
    with_php_doc: bool,
    class: String,
    generate_all_factories: bool,
    add_hints: Hints,
    generator: &'a Generator,
}

impl<'a> MakeFactoryQuery<'a> {
    /// `MakeFactoryQuery::fromInput($input, $class,
    /// $generateAllFactories, $generator, $defaultNamespace, $addHints)`.
    ///
    /// # Errors
    ///
    /// When the input does not have the options of `make:factory`.
    pub fn from_input(
        input: &Input,
        class: String,
        generate_all_factories: bool,
        generator: &'a Generator,
        default_namespace: String,
        add_hints: Hints,
    ) -> Result<Self> {
        Ok(Self {
            namespace: default_namespace,
            test: flag(input, "test")?,
            persisted: !flag(input, "no-persistence")?,
            all_fields: flag(input, "all-fields")?,
            with_php_doc: flag(input, "with-phpdoc")?,
            class,
            generate_all_factories,
            add_hints,
            generator,
        })
    }

    /// `getNamespace()`.
    #[must_use]
    pub fn get_namespace(&self) -> &str {
        &self.namespace
    }

    /// `isTest()`, as the directory of the factory.
    #[must_use]
    pub const fn directory(&self) -> Directory {
        if self.test {
            Directory::Tests
        } else {
            Directory::Src
        }
    }

    /// `isPersisted()`.
    #[must_use]
    pub const fn is_persisted(&self) -> bool {
        self.persisted
    }

    /// `isAllFields()`.
    #[must_use]
    pub const fn is_all_fields(&self) -> bool {
        self.all_fields
    }

    /// `addPhpDoc()`.
    #[must_use]
    pub const fn add_php_doc(&self) -> bool {
        self.with_php_doc
    }

    /// `getClass()`.
    #[must_use]
    pub fn get_class(&self) -> &str {
        &self.class
    }

    /// `generateAllFactories()`.
    #[must_use]
    pub const fn generate_all_factories(&self) -> bool {
        self.generate_all_factories
    }

    /// `getGenerator()`.
    #[must_use]
    pub const fn get_generator(&self) -> &'a Generator {
        self.generator
    }

    /// `withClass($class)`.
    #[must_use]
    pub fn with_class(&self, class: &str) -> Self {
        Self {
            class: class.to_owned(),
            ..self.clone()
        }
    }

    /// `shouldAddHints()`.
    #[must_use]
    pub const fn should_add_hints(&self) -> Hints {
        self.add_hints
    }
}
