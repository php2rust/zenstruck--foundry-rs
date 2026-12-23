//! Port of `MakeFactory`: the `make:factory` maker.
//!
//! zenstruck/foundry source copyright (c) Kevin Bond; distributed under MIT.
//!
//! Upstream: zenstruck/foundry src/Maker/MakeFactory.php

#![expect(
    clippy::disallowed_types,
    reason = "the maker shares services with the container (Arc), as PHP shares objects"
)]

use std::sync::{Arc, Weak};

use maker_bundle::{
    AbstractMaker, ConsoleStyle, DependencyBuilder, Generator, InputConfiguration, MakerInterface,
    RuntimeCommandException,
};
use php_value::{PhpArray, PhpString, Value};
use symfony_console::command::command::Command;
use symfony_console::exception::{ConsoleError, Result};
use symfony_console::input::input::Input;
use symfony_console::input::input_argument::OPTIONAL;
use symfony_console::input::input_option::{Shortcut, VALUE_NONE, VALUE_REQUIRED};
use symfony_console::input::SuggestedValues;
use symfony_console::question::question::Question;
use symfony_deprecation_contracts::trigger_deprecation;
use symfony_http_kernel::kernel::KernelInterface;

use super::classes::Classes;
use super::factory::factory_candidates_classes_extractor::FactoryCandidatesClassesExtractor;
use super::factory::factory_generator::FactoryGenerator;
use super::factory::make_factory_query::MakeFactoryQuery;
use super::factory::no_persistence_objects_auto_completer::NoPersistenceObjectsAutoCompleter;

/// `MakeFactory::GENERATE_ALL_FACTORIES`.
pub const GENERATE_ALL_FACTORIES: &str = "All";

/// `Zenstruck\Foundry\Maker\MakeFactory`.
pub struct MakeFactory {
    /// The kernel's container holds the maker.
    kernel: Weak<dyn KernelInterface>,
    factory_generator: Arc<FactoryGenerator>,
    no_persistence_objects_auto_completer: NoPersistenceObjectsAutoCompleter,
    factory_candidates_classes_extractor: Arc<FactoryCandidatesClassesExtractor>,
    default_namespace: String,
    add_hints: bool,
    /// `class_exists()`.
    classes: Classes,
}

impl std::fmt::Debug for MakeFactory {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("MakeFactory")
            .field("default_namespace", &self.default_namespace)
            .field("add_hints", &self.add_hints)
            .finish_non_exhaustive()
    }
}

impl MakeFactory {
    /// `MakeFactory::class`.
    pub const CLASS: &'static str = "Zenstruck\\Foundry\\Maker\\MakeFactory";

    /// `MakeFactory::getCommandDescription()`.
    pub const DESCRIPTION: &'static str =
        "Creates a Foundry model factory for a Doctrine entity class or a regular object";

    /// `new MakeFactory($kernel, $factoryGenerator,
    /// $noPersistenceObjectsAutoCompleter,
    /// $factoryCandidatesClassesExtractor, $defaultNamespace, $addHints)`.
    #[must_use]
    pub const fn new(
        kernel: Weak<dyn KernelInterface>,
        factory_generator: Arc<FactoryGenerator>,
        no_persistence_objects_auto_completer: NoPersistenceObjectsAutoCompleter,
        factory_candidates_classes_extractor: Arc<FactoryCandidatesClassesExtractor>,
        default_namespace: String,
        add_hints: bool,
        classes: Classes,
    ) -> Self {
        Self {
            kernel,
            factory_generator,
            no_persistence_objects_auto_completer,
            factory_candidates_classes_extractor,
            default_namespace,
            add_hints,
            classes,
        }
    }

    /// `doctrineEnabled()`.
    fn doctrine_enabled(&self) -> bool {
        self.kernel.upgrade().is_some_and(|kernel| {
            let orm_enabled = kernel.get_bundle("DoctrineBundle").is_ok();
            let odm_enabled = kernel.get_bundle("DoctrineMongoDBBundle").is_ok();

            orm_enabled || odm_enabled
        })
    }
}

impl MakerInterface for MakeFactory {
    fn get_command_name(&self) -> &'static str {
        "make:factory"
    }

    fn configure_command(
        &self,
        command: &mut Command,
        input_config: &mut InputConfiguration,
    ) -> Result<()> {
        command
            .set_description(Self::DESCRIPTION)
            .add_argument(
                "class",
                Some(OPTIONAL),
                "Entity, Document or class to create a factory for",
                Value::Null,
                SuggestedValues::None,
            )?
            .add_option(
                "namespace",
                Shortcut::None,
                Some(VALUE_REQUIRED),
                "Customize the namespace for generated factories",
                Value::Null,
                SuggestedValues::None,
            )?
            .add_option(
                "test",
                Shortcut::None,
                Some(VALUE_NONE),
                "Create in <fg=yellow>tests/</> instead of <fg=yellow>src/</>",
                Value::Null,
                SuggestedValues::None,
            )?
            .add_option(
                "all-fields",
                Shortcut::None,
                Some(VALUE_NONE),
                "Create defaults for all entity fields, not only required fields",
                Value::Null,
                SuggestedValues::None,
            )?
            .add_option(
                "no-persistence",
                Shortcut::None,
                Some(VALUE_NONE),
                "Create a factory for an object not managed by Doctrine",
                Value::Null,
                SuggestedValues::None,
            )?
            .add_option(
                "with-phpdoc",
                Shortcut::None,
                Some(VALUE_NONE),
                "Adds @method and @phpstan-method to the Factory (can help with autocompletion in some cases)",
                Value::Null,
                SuggestedValues::None,
            )?;

        input_config.set_argument_as_non_interactive("class");

        Ok(())
    }

    fn configure_dependencies(&self, _dependencies: &mut DependencyBuilder, _input: &Input) {
        // noop
    }

    fn interact(
        &self,
        input: &mut Input,
        io: &mut ConsoleStyle<'_>,
        command: &mut Command,
    ) -> Result<()> {
        // PHP_VERSION_ID >= 80400 holds: the port is PHP 8.4's.
        if input.get_option("with-phpdoc")?.is_truthy() {
            trigger_deprecation(
                b"zenstruck/foundry",
                b"2.7",
                b"The --with-phpdoc option is deprecated and will be removed in 3.0.",
            );
        }

        if !self.doctrine_enabled() && !input.get_option("no-persistence")?.is_truthy() {
            io.text(&[
                "// Note: Doctrine not enabled: auto-activating <fg=yellow>--no-persistence</> option.",
            ])?;
            io.new_line(1)?;

            input.set_option("no-persistence", Value::Bool(true))?;
        }

        if !input.get_option("test")?.is_truthy() {
            io.text(&[
                "// Note: pass <fg=yellow>--test</> if you want to generate factories in your <fg=yellow>tests/</> directory",
            ])?;
            io.new_line(1)?;
        }

        if !input.get_option("all-fields")?.is_truthy() {
            io.text(&[
                "// Note: pass <fg=yellow>--all-fields</> if you want to generate default values for all fields, not only required fields",
            ])?;
            io.new_line(1)?;
        }

        if input.get_argument("class")?.is_truthy() {
            return Ok(());
        }

        let class = if input.get_option("no-persistence")?.is_truthy() {
            let mut question = Question::new(
                "Not persisted fully qualified class name to create a factory for",
                Value::Null,
            );
            let classes = self.classes.clone();
            question.set_validator(Some(Arc::new(move |class: Value| {
                let name = class.to_php_string().unwrap_or_default();
                if !classes.class_exists(&name.to_string_lossy()) {
                    return Err(ConsoleError::Thrown(RuntimeCommandException::thrown(format!(
                        "Given class \"{name}\" does not exist."
                    ))));
                }

                Ok(class)
            })));
            let values = self
                .no_persistence_objects_auto_completer
                .get_autocomplete_values()
                .map_err(ConsoleError::Thrown)?;
            question.set_autocompleter_values(&Value::Array(PhpArray::list(
                values.into_iter().map(Value::from),
            )))?;
            io.ask_question(&question)?
        } else {
            let description = command
                .get_definition()
                .get_argument("class")?
                .get_description()
                .to_owned();

            let mut choices = self
                .factory_candidates_classes_extractor
                .factory_candidates_classes()
                .map_err(ConsoleError::Thrown)?;
            choices.push(GENERATE_ALL_FACTORIES.to_owned());
            io.choice(
                &description,
                PhpArray::list(choices.into_iter().map(Value::from)),
                Value::Null,
                false,
            )?
        };

        input.set_argument("class", class)
    }

    fn generate(
        &self,
        input: &mut Input,
        io: &mut ConsoleStyle<'_>,
        generator: &Generator,
    ) -> Result<()> {
        let class = input.get_argument("class")?.to_php_string().unwrap_or_default();
        let namespace = input.get_option("namespace")?;
        let namespace = if namespace.is_null() {
            PhpString::from(self.default_namespace.as_str())
        } else {
            namespace.to_php_string().unwrap_or_default()
        };
        let generate_all_factories = class.as_bytes() == GENERATE_ALL_FACTORIES.as_bytes();
        let classes = if generate_all_factories {
            self.factory_candidates_classes_extractor
                .factory_candidates_classes()
                .map_err(ConsoleError::Thrown)?
                .into_iter()
                .map(PhpString::from)
                .collect()
        } else {
            vec![class]
        };

        for class in classes {
            self.factory_generator.generate_factory(
                io,
                &MakeFactoryQuery::from_input(
                    input,
                    class,
                    generate_all_factories,
                    generator,
                    namespace.clone(),
                    self.add_hints,
                )?,
            )?;
        }

        generator.write_changes(None).map_err(ConsoleError::Thrown)?;

        self.write_success_message(io)?;

        io.text(&[
            "Next: Open your new factory and set default values/states.",
            "Find the documentation at https://symfony.com/bundles/ZenstruckFoundryBundle/current/index.html#factories",
        ])
    }
}

impl AbstractMaker for MakeFactory {}
