//! Port of `MakeStory`, with its template `skeleton/Story.tpl.php`.
//!
//! Upstream: zenstruck/foundry src/Maker/MakeStory.php skeleton/Story.tpl.php

#![expect(
    clippy::disallowed_types,
    reason = "the namespace guesser is a shared service (Arc), as PHP shares objects"
)]

use std::result::Result as StdResult;
use std::sync::Arc;

use maker_bundle::{
    AbstractMaker, ConsoleStyle, DependencyBuilder, Generator, InputConfiguration, MakerInterface,
    Template, TemplateVariables, Validator,
};
use php2rs_compatibility_tools::value::{PhpString, Thrown, Value};
use symfony_console::command::command::Command;
use symfony_console::exception::{ConsoleError, Result};
use symfony_console::input::input::Input;
use symfony_console::input::input_option::Shortcut;
use symfony_console::input::{SuggestedValues, input_argument, input_option};

use super::namespace_guesser::{Directory, NamespaceGuesser};
use super::{flag, text};

/// `Zenstruck\Foundry\Maker\MakeStory`.
#[derive(Debug)]
pub struct MakeStory {
    namespace_guesser: Arc<NamespaceGuesser>,
    default_namespace: String,
}

impl MakeStory {
    /// `MakeStory::class`.
    pub const CLASS: &'static str = "Zenstruck\\Foundry\\Maker\\MakeStory";
    /// `getCommandName()`.
    pub const COMMAND_NAME: &'static str = "make:story";
    /// `getCommandDescription()`.
    pub const COMMAND_DESCRIPTION: &'static str = "Creates a Foundry story";

    /// `new MakeStory($namespaceGuesser, $defaultNamespace)`.
    #[must_use]
    pub const fn new(namespace_guesser: Arc<NamespaceGuesser>, default_namespace: String) -> Self {
        Self {
            namespace_guesser,
            default_namespace,
        }
    }
}

impl AbstractMaker for MakeStory {}

impl MakerInterface for MakeStory {
    fn get_command_name(&self) -> &'static str {
        Self::COMMAND_NAME
    }

    fn configure_command(
        &self,
        command: &mut Command,
        input_config: &mut InputConfiguration,
    ) -> Result<()> {
        command
            .set_description(Self::COMMAND_DESCRIPTION)
            .add_argument(
                "name",
                Some(input_argument::OPTIONAL),
                "The name of the story class (e.g. <fg=yellow>DefaultCategoriesStory</>)",
                Value::Null,
                SuggestedValues::None,
            )?
            .add_option(
                "test",
                Shortcut::None,
                Some(input_option::VALUE_NONE),
                "Create in <fg=yellow>tests/</> instead of <fg=yellow>src/</>",
                Value::Null,
                SuggestedValues::None,
            )?
            .add_option(
                "namespace",
                Shortcut::None,
                Some(input_option::VALUE_REQUIRED),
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

        if !flag(input, "test")? {
            io.text(&["// Note: pass <fg=yellow>--test</> if you want to generate stories in your <fg=yellow>tests/</> directory"])?;
            io.new_line(1)?;
        }

        let argument = command.get_definition().get_argument("name")?;
        let value = io.ask(
            argument.get_description(),
            None,
            Some(Arc::new(|value: Value| {
                let value = value.to_php_string().filter(|_| !value.is_null());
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
        let class = text(&input.get_argument("name")?).ok_or_else(|| {
            ConsoleError::Thrown(Thrown::new(
                "TypeError",
                "Zenstruck\\Foundry\\Maker\\NamespaceGuesser::__invoke(): Argument #2 ($originalClass) must be of type string, null given",
                0,
            ))
        })?;
        let namespace_option = text(&input.get_option("namespace")?);
        let directory = if flag(input, "test")? {
            Directory::Tests
        } else {
            Directory::Src
        };
        let namespace = self.namespace_guesser.guess(
            generator,
            &class,
            namespace_option
                .as_deref()
                .unwrap_or(&self.default_namespace),
            directory,
        );

        let story_class_name_details = generator
            .create_class_name_details(class.as_bytes(), namespace.as_bytes(), b"Story", "")
            .map_err(ConsoleError::Thrown)?;

        generator
            .generate_class(
                story_class_name_details.get_full_name(),
                Arc::new(StoryTemplate),
            )
            .map_err(ConsoleError::Thrown)?;

        generator
            .write_changes(Some(io))
            .map_err(ConsoleError::Thrown)?;

        self.write_success_message(io)?;

        io.text(&[
            "Next: Open your story class and start customizing it.",
            "Find the documentation at https://symfony.com/bundles/ZenstruckFoundryBundle/current/index.html#stories",
        ])
    }
}

/// `skeleton/Story.tpl.php`.
struct StoryTemplate;

impl Template for StoryTemplate {
    fn name(&self) -> &'static str {
        "skeleton/Story.tpl.php"
    }

    fn render(&self, variables: &TemplateVariables) -> StdResult<PhpString, Thrown> {
        let TemplateVariables {
            class_name,
            namespace,
            ..
        } = variables;
        Ok(PhpString::from(format!(
            "<?php

namespace {namespace};

use Zenstruck\\Foundry\\Story;

final class {class_name} extends Story
{{
    public function build(): void
    {{
        // TODO build your story here (https://symfony.com/bundles/ZenstruckFoundryBundle/current/index.html#stories)
    }}
}}
"
        )))
    }
}
