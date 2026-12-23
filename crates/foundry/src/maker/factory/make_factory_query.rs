//! Port of `MakeFactoryQuery`: what the user asks `make:factory` for.
//!
//! zenstruck/foundry source copyright (c) Kevin Bond; distributed under MIT.
//!
//! Upstream: zenstruck/foundry src/Maker/Factory/MakeFactoryQuery.php

use maker_bundle::Generator;
use php_value::PhpString;
use symfony_console::exception::Result;
use symfony_console::input::input::Input;

/// `Zenstruck\Foundry\Maker\Factory\MakeFactoryQuery`.
#[expect(clippy::struct_excessive_bools, reason = "upstream's options")]
#[derive(Debug, Clone)]
pub struct MakeFactoryQuery<'a> {
    namespace: PhpString,
    test: bool,
    persisted: bool,
    all_fields: bool,
    with_php_doc: bool,
    class: PhpString,
    generate_all_factories: bool,
    add_hints: bool,
    generator: &'a Generator,
}

impl<'a> MakeFactoryQuery<'a> {
    /// `fromInput($input, $class, $generateAllFactories, $generator,
    /// $defaultNamespace, $addHints)`.
    ///
    /// # Errors
    ///
    /// An `InvalidArgumentException` for an input without the options.
    #[expect(
        clippy::fn_params_excessive_bools,
        reason = "upstream's parameters, in order"
    )]
    pub fn from_input(
        input: &Input,
        class: PhpString,
        generate_all_factories: bool,
        generator: &'a Generator,
        default_namespace: PhpString,
        add_hints: bool,
    ) -> Result<Self> {
        Ok(Self {
            namespace: default_namespace,
            test: input.get_option("test")?.is_truthy(),
            persisted: !input.get_option("no-persistence")?.is_truthy(),
            all_fields: input.get_option("all-fields")?.is_truthy(),
            with_php_doc: input.get_option("with-phpdoc")?.is_truthy(),
            class,
            generate_all_factories,
            add_hints,
            generator,
        })
    }

    /// `getNamespace()`.
    #[must_use]
    pub const fn get_namespace(&self) -> &PhpString {
        &self.namespace
    }

    /// `isTest()`.
    #[must_use]
    pub const fn is_test(&self) -> bool {
        self.test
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
    pub const fn get_class(&self) -> &PhpString {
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
            class: PhpString::from(class),
            ..self.clone()
        }
    }

    /// `shouldAddHints()`.
    #[must_use]
    pub const fn should_add_hints(&self) -> bool {
        self.add_hints
    }
}
