//! Port of `MakeFactory`.
//!
//! Upstream: zenstruck/foundry src/Maker/MakeFactory.php

#![expect(
    clippy::disallowed_types,
    reason = "the collaborators are shared services (Arc), as PHP shares objects"
)]

use std::fmt;
use std::sync::Arc;

use maker_bundle::{
    AbstractMaker, ConsoleStyle, DependencyBuilder, Generator, InputConfiguration, MakerInterface,
    RuntimeCommandException,
};
use php2rs_compatibility_tools::value::{PhpArray, Thrown, Value};
use symfony_console::command::command::Command;
use symfony_console::exception::{ConsoleError, Result};
use symfony_console::input::input::Input;
use symfony_console::input::input_option::Shortcut;
use symfony_console::input::{SuggestedValues, input_argument, input_option};
use symfony_console::question::question::Question;
use symfony_type_info::class_table;

use super::factory::factory_candidates_classes_extractor::FactoryCandidatesClassesExtractor;
use super::factory::factory_generator::FactoryGenerator;
use super::factory::make_factory_query::MakeFactoryQuery;
use super::factory::no_persistence_objects_auto_completer::NoPersistenceObjectsAutoCompleter;
use super::factory::{Hints, kernel_method};
use super::{flag, text};

const GENERATE_ALL_FACTORIES: &str = "All";

/// `Zenstruck\Foundry\Maker\MakeFactory`.
pub struct MakeFactory {
    kernel: Value,
    factory_generator: Arc<FactoryGenerator>,
    no_persistence_objects_auto_completer: Arc<NoPersistenceObjectsAutoCompleter>,
    factory_candidates_classes_extractor: Arc<FactoryCandidatesClassesExtractor>,
    default_namespace: String,
    add_hints: Hints,
}

impl fmt::Debug for MakeFactory {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("MakeFactory")
            .field("default_namespace", &self.default_namespace)
            .field("add_hints", &self.add_hints)
            .finish_non_exhaustive()
    }
}

impl MakeFactory {
    /// `MakeFactory::class`.
    pub const CLASS: &'static str = "Zenstruck\\Foundry\\Maker\\MakeFactory";
    /// `getCommandName()`.
    pub const COMMAND_NAME: &'static str = "make:factory";
    /// `getCommandDescription()`.
    pub const COMMAND_DESCRIPTION: &'static str =
        "Creates a Foundry model factory for a Doctrine entity class or a regular object";

    /// `new MakeFactory($kernel, $factoryGenerator,
    /// $noPersistenceObjectsAutoCompleter,
    /// $factoryCandidatesClassesExtractor, $defaultNamespace,
    /// $addHints)`; `kernel` is the `kernel` service.
    #[must_use]
    pub const fn new(
        kernel: Value,
        factory_generator: Arc<FactoryGenerator>,
        no_persistence_objects_auto_completer: Arc<NoPersistenceObjectsAutoCompleter>,
        factory_candidates_classes_extractor: Arc<FactoryCandidatesClassesExtractor>,
        default_namespace: String,
        add_hints: Hints,
    ) -> Self {
        Self {
            kernel,
            factory_generator,
            no_persistence_objects_auto_completer,
            factory_candidates_classes_extractor,
            default_namespace,
            add_hints,
        }
    }

    fn doctrine_enabled(&self) -> Result<bool> {
        Ok(self.has_bundle("DoctrineBundle")? || self.has_bundle("DoctrineMongoDBBundle")?)
    }

    /// Whether `$this->kernel->getBundle($name)` gives the bundle: it
    /// throws an `InvalidArgumentException` for one that is not enabled.
    fn has_bundle(&self, name: &str) -> Result<bool> {
        match kernel_method(&self.kernel, "getBundle", &[Value::from(name)]) {
            Ok(_) => Ok(true),
            Err(e) if e.class == "InvalidArgumentException" => Ok(false),
            Err(e) => Err(ConsoleError::Thrown(e)),
        }
    }

    /// The class the user gives for `--no-persistence`.
    fn ask_class(&self, io: &mut ConsoleStyle<'_>) -> Result<Value> {
        let mut question = Question::new(
            "Not persisted fully qualified class name to create a factory for",
            Value::Null,
        );
        question.set_validator(Some(Arc::new(|class: Value| {
            let Some(name) = text(&class) else {
                return Err(ConsoleError::Thrown(Thrown::new(
                    "TypeError",
                    "Zenstruck\\Foundry\\Maker\\MakeFactory::{closure:Zenstruck\\Foundry\\Maker\\MakeFactory::interact():112}(): Argument #1 ($class) must be of type string, null given",
                    0,
                )));
            };
            if !class_table::class_exists(&name) {
                return Err(ConsoleError::Thrown(RuntimeCommandException::thrown(
                    format!("Given class \"{name}\" does not exist."),
                )));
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
        io.ask_question(&question)
    }
}

impl AbstractMaker for MakeFactory {}

impl MakerInterface for MakeFactory {
    fn get_command_name(&self) -> &'static str {
        Self::COMMAND_NAME
    }

    fn configure_dependencies(&self, _dependencies: &mut DependencyBuilder, _input: &Input) {
        // noop
    }

    fn configure_command(
        &self,
        command: &mut Command,
        input_config: &mut InputConfiguration,
    ) -> Result<()> {
        command
            .set_description(Self::COMMAND_DESCRIPTION)
            .add_argument(
                "class",
                Some(input_argument::OPTIONAL),
                "Entity, Document or class to create a factory for",
                Value::Null,
                SuggestedValues::None,
            )?;
        for (name, mode, description) in [
            (
                "namespace",
                input_option::VALUE_REQUIRED,
                "Customize the namespace for generated factories",
            ),
            (
                "test",
                input_option::VALUE_NONE,
                "Create in <fg=yellow>tests/</> instead of <fg=yellow>src/</>",
            ),
            (
                "all-fields",
                input_option::VALUE_NONE,
                "Create defaults for all entity fields, not only required fields",
            ),
            (
                "no-persistence",
                input_option::VALUE_NONE,
                "Create a factory for an object not managed by Doctrine",
            ),
            (
                "with-phpdoc",
                input_option::VALUE_NONE,
                "Adds @method and @phpstan-method to the Factory (can help with autocompletion in some cases)",
            ),
        ] {
            command.add_option(
                name,
                Shortcut::None,
                Some(mode),
                description,
                Value::Null,
                SuggestedValues::None,
            )?;
        }

        input_config.set_argument_as_non_interactive("class");
        Ok(())
    }

    fn interact(
        &self,
        input: &mut Input,
        io: &mut ConsoleStyle<'_>,
        command: &mut Command,
    ) -> Result<()> {
        if flag(input, "with-phpdoc")? {
            symfony_deprecation_contracts::trigger_deprecation(
                b"zenstruck/foundry",
                b"2.7",
                b"The --with-phpdoc option is deprecated and will be removed in 3.0.",
            );
        }

        if !self.doctrine_enabled()? && !flag(input, "no-persistence")? {
            io.text(&["// Note: Doctrine not enabled: auto-activating <fg=yellow>--no-persistence</> option."])?;
            io.new_line(1)?;

            input.set_option("no-persistence", Value::Bool(true))?;
        }

        if !flag(input, "test")? {
            io.text(&["// Note: pass <fg=yellow>--test</> if you want to generate factories in your <fg=yellow>tests/</> directory"])?;
            io.new_line(1)?;
        }

        if !flag(input, "all-fields")? {
            io.text(&["// Note: pass <fg=yellow>--all-fields</> if you want to generate default values for all fields, not only required fields"])?;
            io.new_line(1)?;
        }

        if input.get_argument("class")?.is_truthy() {
            return Ok(());
        }

        let class = if flag(input, "no-persistence")? {
            self.ask_class(io)?
        } else {
            let argument = command.get_definition().get_argument("class")?;
            let mut choices = self
                .factory_candidates_classes_extractor
                .factory_candidates_classes()
                .map_err(ConsoleError::Thrown)?;
            choices.push(GENERATE_ALL_FACTORIES.to_owned());

            io.choice(
                argument.get_description(),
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
        let class = text(&input.get_argument("class")?).ok_or_else(|| {
            ConsoleError::Thrown(Thrown::new(
                "TypeError",
                "Zenstruck\\Foundry\\Maker\\Factory\\MakeFactoryQuery::fromInput(): Argument #2 ($class) must be of type string, null given",
                0,
            ))
        })?;
        let namespace =
            text(&input.get_option("namespace")?).unwrap_or_else(|| self.default_namespace.clone());
        let generate_all_factories = class == GENERATE_ALL_FACTORIES;
        let classes = if generate_all_factories {
            self.factory_candidates_classes_extractor
                .factory_candidates_classes()
                .map_err(ConsoleError::Thrown)?
        } else {
            vec![class]
        };

        for class in classes {
            let query = MakeFactoryQuery::from_input(
                input,
                class,
                generate_all_factories,
                generator,
                namespace.clone(),
                self.add_hints,
            )?;
            self.factory_generator.generate_factory(io, &query)?;
        }

        generator
            .write_changes(Some(io))
            .map_err(ConsoleError::Thrown)?;

        self.write_success_message(io)?;

        io.text(&[
            "Next: Open your new factory and set default values/states.",
            "Find the documentation at https://symfony.com/bundles/ZenstruckFoundryBundle/current/index.html#factories",
        ])
    }
}
