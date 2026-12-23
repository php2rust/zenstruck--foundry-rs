//! Port of `MakeStory`: the `make:story` maker.
//!
//! zenstruck/foundry source copyright (c) Kevin Bond; distributed under MIT.
//!
//! Upstream: zenstruck/foundry src/Maker/MakeStory.php

#![expect(
    clippy::disallowed_types,
    reason = "the maker shares services with the container (Arc), as PHP shares objects"
)]

use std::sync::Arc;

use maker_bundle::{
    AbstractMaker, ConsoleStyle, DependencyBuilder, Generator, InputConfiguration, MakerInterface,
    Template, TemplateVariables, Validator,
};
use php_value::{PhpString, Thrown, Value};
use symfony_console::command::command::Command;
use symfony_console::exception::{ConsoleError, Result};
use symfony_console::input::input::Input;
use symfony_console::input::input_argument::OPTIONAL;
use symfony_console::input::input_option::{Shortcut, VALUE_NONE, VALUE_REQUIRED};
use symfony_console::input::SuggestedValues;

use super::namespace_guesser::NamespaceGuesser;

/// The template's name, as upstream's maker gives it.
pub const STORY_TEMPLATE: &str = "zenstruck/foundry/skeleton/Story.tpl.php";

/// The variables of `skeleton/Story.tpl.php`.
#[derive(askama::Template)]
#[template(path = "Story.tpl.php", escape = "none")]
struct Skeleton<'a> {
    namespace: &'a str,
    class_name: &'a str,
}

/// `skeleton/Story.tpl.php`, compiled in with askama.
#[derive(Debug, Clone, Copy, Default)]
pub struct StoryTemplate;

impl Template for StoryTemplate {
    fn name(&self) -> &str {
        STORY_TEMPLATE
    }

    fn render(&self, variables: &TemplateVariables) -> std::result::Result<PhpString, Thrown> {
        askama::Template::render(&Skeleton {
            namespace: &variables.namespace.to_string_lossy(),
            class_name: &variables.class_name.to_string_lossy(),
        })
        .map(PhpString::from)
        .map_err(|e| Thrown::new("Error", e.to_string(), 0))
    }
}

/// `Zenstruck\Foundry\Maker\MakeStory`.
#[derive(Debug)]
pub struct MakeStory {
    namespace_guesser: Arc<NamespaceGuesser>,
    default_namespace: String,
}

impl MakeStory {
    /// `MakeStory::class`.
    pub const CLASS: &'static str = "Zenstruck\\Foundry\\Maker\\MakeStory";

    /// `MakeStory::getCommandDescription()`.
    pub const DESCRIPTION: &'static str = "Creates a Foundry story";

    /// `new MakeStory($namespaceGuesser, $defaultNamespace)`.
    #[must_use]
    pub const fn new(namespace_guesser: Arc<NamespaceGuesser>, default_namespace: String) -> Self {
        Self {
            namespace_guesser,
            default_namespace,
        }
    }
}

impl MakerInterface for MakeStory {
    fn get_command_name(&self) -> &'static str {
        "make:story"
    }

    fn configure_command(
        &self,
        command: &mut Command,
        input_config: &mut InputConfiguration,
    ) -> Result<()> {
        command
            .set_description(Self::DESCRIPTION)
            .add_argument(
                "name",
                Some(OPTIONAL),
                "The name of the story class (e.g. <fg=yellow>DefaultCategoriesStory</>)",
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
                "namespace",
                Shortcut::None,
                Some(VALUE_REQUIRED),
                "Customize the namespace for generated factories",
                Value::Null,
                SuggestedValues::None,
            )?;

        input_config.set_argument_as_non_interactive("name");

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
        if input.get_argument("name")?.is_truthy() {
            return Ok(());
        }

        if !input.get_option("test")?.is_truthy() {
            io.text(&[
                "// Note: pass <fg=yellow>--test</> if you want to generate stories in your <fg=yellow>tests/</> directory",
            ])?;
            io.new_line(1)?;
        }

        let argument = command.get_definition().get_argument("name")?;
        let description = argument.get_description().to_owned();
        let value = io.ask(
            &description,
            None,
            Some(Arc::new(|value: Value| {
                let value = if value.is_null() {
                    None
                } else {
                    Some(value.to_php_string().unwrap_or_default())
                };
                Validator::not_blank(value.as_deref())
                    .map(Value::from)
                    .map_err(ConsoleError::Thrown)
            })),
        )?;
        input.set_argument("name", value)
    }

    fn generate(
        &self,
        input: &mut Input,
        io: &mut ConsoleStyle<'_>,
        generator: &Generator,
    ) -> Result<()> {
        let class = input.get_argument("name")?.to_php_string().unwrap_or_default();
        let namespace = input.get_option("namespace")?;
        let namespace = if namespace.is_null() {
            PhpString::from(self.default_namespace.as_str())
        } else {
            namespace.to_php_string().unwrap_or_default()
        };
        let namespace = self.namespace_guesser.guess(
            generator,
            &class,
            &namespace,
            input.get_option("test")?.is_truthy(),
        );

        let story_class_name_details = generator
            .create_class_name_details(&class, &namespace, b"Story", "")
            .map_err(ConsoleError::Thrown)?;

        generator
            .generate_class(
                story_class_name_details.get_full_name(),
                Arc::new(StoryTemplate),
            )
            .map_err(ConsoleError::Thrown)?;

        generator.write_changes(None).map_err(ConsoleError::Thrown)?;

        self.write_success_message(io)?;

        io.text(&[
            "Next: Open your story class and start customizing it.",
            "Find the documentation at https://symfony.com/bundles/ZenstruckFoundryBundle/current/index.html#stories",
        ])
    }
}

impl AbstractMaker for MakeStory {}
