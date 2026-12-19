//! Port of `LoadFixturesCommand`: `foundry:load-fixtures`, which loads
//! the `#[AsFixture]` stories.
//!
//! The resetters take no kernel (see
//! [`resetter`](crate::persistence::reset_database::resetter)), so the
//! command keeps none. Not ported: the DAMA test bundle's
//! `StaticDriver`, which the command turns off.
//!
//! Upstream: zenstruck/foundry src/Command/LoadFixturesCommand.php

#![expect(
    clippy::disallowed_types,
    reason = "the resolver and the persistence manager are shared services (Arc), as PHP shares objects"
)]

use std::collections::HashSet;
use std::fmt;
use std::result::Result as StdResult;
use std::sync::{Arc, Weak};

use php_value::{PhpArray, Thrown, Value};
use symfony_console::command::command::{Command, CommandHandler};
use symfony_console::exception::{ConsoleError, Result};
use symfony_console::input::input::Input;
use symfony_console::input::{SuggestedValues, input_argument, input_option};
use symfony_console::output::output::OutputInterface;
use symfony_console::style::symfony_style::SymfonyStyle;
use symfony_http_kernel::kernel::KernelInterface;

use crate::persistence::persistence_manager::PersistenceManager;
use crate::persistence::reset_database::reset_database_manager::BeforeFirstTestResetters;
use crate::story::StoryClass;
use crate::story::fixture_story_resolver::FixtureStoryResolver;

/// `Zenstruck\Foundry\Command\LoadFixturesCommand`.
pub struct LoadFixturesCommand {
    fixture_story_resolver: Arc<FixtureStoryResolver>,
    database_resetters: BeforeFirstTestResetters,
    /// The kernel's container holds the command.
    kernel: Weak<dyn KernelInterface>,
    persistence_manager: Arc<PersistenceManager>,
}

impl fmt::Debug for LoadFixturesCommand {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("LoadFixturesCommand")
            .field("fixture_story_resolver", &self.fixture_story_resolver)
            .finish_non_exhaustive()
    }
}

impl LoadFixturesCommand {
    /// `LoadFixturesCommand::class`.
    pub const CLASS: &'static str = "Zenstruck\\Foundry\\Command\\LoadFixturesCommand";

    /// `new LoadFixturesCommand($fixtureStoryResolver,
    /// $databaseResetters, $kernel, $persistenceManager)`.
    ///
    /// # Errors
    ///
    /// None in practice: the arguments and options it adds are valid.
    pub fn command(
        fixture_story_resolver: Arc<FixtureStoryResolver>,
        database_resetters: BeforeFirstTestResetters,
        kernel: Weak<dyn KernelInterface>,
        persistence_manager: Arc<PersistenceManager>,
    ) -> Result<Command> {
        Command::with_handler(
            Self {
                fixture_story_resolver,
                database_resetters,
                kernel,
                persistence_manager,
            },
            None,
        )
    }

    /// `loadStories($io, $resolvedStories)`: each name or group with its
    /// story classes by fixture name.
    fn load_stories(
        &self,
        io: &mut SymfonyStyle<'_>,
        resolved_stories: &[(String, PhpArray)],
    ) -> Result<()> {
        let mut loaded_story_classes = HashSet::new();
        for (fixture_name_or_group, stories) in resolved_stories {
            let kind = if self
                .fixture_story_resolver
                .has_fixture(fixture_name_or_group)
            {
                "story with name"
            } else {
                "stories group"
            };
            io.comment(&[&format!("Loading {kind} \"{fixture_name_or_group}\"...")])?;

            for (name, story_class) in stories.iter() {
                let name = String::from_utf8_lossy(&name.bytes()).into_owned();
                let story_class = text(story_class);
                if loaded_story_classes.contains(&story_class) {
                    io.warning(&[&format!(
                        "Story \"{story_class}\" (name: {name}) already loaded. Skipping..."
                    )])?;

                    continue;
                }

                StoryClass::named(&story_class)
                    .and_then(StoryClass::load)
                    .map_err(ConsoleError::Thrown)?;

                if io.output().is_verbose() {
                    io.info(&[&format!("Story \"{story_class}\" loaded (name: {name}).")])?;
                }
                loaded_story_classes.insert(story_class);
            }
        }
        Ok(())
    }

    /// `resetDatabase()`.
    fn reset_database(&self) -> StdResult<(), Thrown> {
        let kernel = self
            .kernel
            .upgrade()
            .ok_or_else(|| Thrown::new("LogicException", "The kernel no longer exists.", 0))?;
        for database_resetter in (self.database_resetters)()? {
            database_resetter.reset_before_first_test(&kernel)?;
        }
        Ok(())
    }

    /// `getNameWhenNotProvided($io)`.
    fn name_when_not_provided(&self, io: &mut SymfonyStyle<'_>) -> Result<String> {
        let mut story_names = self.fixture_story_resolver.available_fixture_names();
        if self.fixture_story_resolver.has_only_one_fixture() {
            return Ok(story_names.swap_remove(0));
        }

        let groups_names = self.fixture_story_resolver.available_group_names();
        if !groups_names.is_empty() {
            story_names.push("(choose a group of stories...)".to_owned());
        }
        let name = choice(io, "Choose a story to load:", story_names)?;

        if self.fixture_story_resolver.has_fixture(&name) {
            return Ok(name);
        }
        choice(io, "Choose a group of stories:", groups_names)
    }
}

/// `$io->choice($question, $choices)`.
fn choice(io: &mut SymfonyStyle<'_>, question: &str, choices: Vec<String>) -> Result<String> {
    let choices = PhpArray::list(choices.into_iter().map(Value::from));
    io.choice(question, choices, Value::Null, false)
        .map(|name| text(&name))
}

/// `(string) $value`.
fn text(value: &Value) -> String {
    value
        .to_php_string()
        .map_or_else(String::new, |s| s.to_string_lossy().into_owned())
}

/// `array_unique($names)`, as strings.
fn unique(names: &PhpArray) -> Vec<String> {
    let mut unique = Vec::new();
    for name in names.values().map(text) {
        if !unique.contains(&name) {
            unique.push(name);
        }
    }
    unique
}

impl CommandHandler for LoadFixturesCommand {
    fn class(&self) -> &str {
        Self::CLASS
    }

    fn configure(&mut self, command: &mut Command) -> Result<()> {
        command
            .add_argument(
                "name",
                Some(input_argument::OPTIONAL | input_argument::IS_ARRAY),
                "Stories' names or stories groups' names to load.",
                Value::Null,
                SuggestedValues::None,
            )?
            .add_option(
                "append",
                input_option::Shortcut::One("a"),
                Some(input_option::VALUE_NONE),
                "Skip resetting database and append data to the existing database.",
                Value::Null,
                SuggestedValues::None,
            )?
            .add_option(
                "no-transaction",
                input_option::Shortcut::None,
                Some(input_option::VALUE_NONE),
                "Do not load the stories in a transaction.",
                Value::Null,
                SuggestedValues::None,
            )?;
        Ok(())
    }

    fn execute(
        &mut self,
        _command: &mut Command,
        input: &mut Input,
        output: &mut dyn OutputInterface,
    ) -> Result<i64> {
        if !self.fixture_story_resolver.has_any_fixtures() {
            return Err(ConsoleError::Logic(
                "No story as fixture available: add attribute #[AsFixture] to your story classes before running this command.".to_owned(),
            ));
        }

        let mut io = SymfonyStyle::new(input, output)?;

        if !input.get_option("append")?.is_truthy() {
            if !io.confirm(
                "The database will be recreated! Do you want to continue?",
                true,
            )? {
                io.warning(&[
                    "Aborting command execution. Use the --append option to skip database reset.",
                ])?;

                return Ok(0);
            }

            self.reset_database().map_err(ConsoleError::Thrown)?;
        }

        let mut fixture_names_or_groups = match input.get_argument("name")? {
            Value::Array(names) => unique(&names),
            name @ Value::String(_) => {
                symfony_deprecation_contracts::trigger_deprecation(
                    b"zenstruck/foundry",
                    b"2.12",
                    b"Passing a string as the \"name\" argument of the \"foundry:load-fixtures\" command is deprecated and will throw an error in Foundry 3: pass an array of names instead.",
                );

                vec![text(&name)]
            }
            _ => Vec::new(),
        };

        if fixture_names_or_groups.is_empty() {
            fixture_names_or_groups.push(self.name_when_not_provided(&mut io)?);
        }

        let resolved_stories = fixture_names_or_groups
            .into_iter()
            .map(|name| {
                let stories = self.fixture_story_resolver.resolve(&name)?;
                Ok((name, stories))
            })
            .collect::<StdResult<Vec<_>, Thrown>>()
            .map_err(ConsoleError::Thrown)?;

        if input.get_option("no-transaction")?.is_truthy() {
            self.load_stories(&mut io, &resolved_stories)?;
        } else {
            self.persistence_manager
                .transactional(&mut || {
                    self.load_stories(&mut io, &resolved_stories)
                        .map(|()| Value::Null)
                        .map_err(ConsoleError::into_thrown)
                })
                .map_err(ConsoleError::Thrown)?;
        }

        io.success(&["Stories successfully loaded!"])?;

        Ok(0)
    }
}
