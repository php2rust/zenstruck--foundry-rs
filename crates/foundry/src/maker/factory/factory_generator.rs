//! Port of `FactoryGenerator`: describes the factory of a class, completes
//! it with the default values the guessers find, and gives it to the
//! maker's generator.
//!
//! zenstruck/foundry source copyright (c) Kevin Bond; distributed under MIT.
//!
//! Upstream: zenstruck/foundry src/Maker/Factory/FactoryGenerator.php

#![expect(
    clippy::disallowed_types,
    reason = "the generator shares services with the container (Arc), as PHP shares objects"
)]

use std::fmt;
use std::path::Path;
use std::result::Result as StdResult;
use std::sync::{Arc, Weak};

use maker_bundle::{Generator, RuntimeCommandException, Str};
use php2rust_doctrine_mongodb_odm::mapping::class_metadata::ClassMetadata as OdmClassMetadata;
use php_value::{Thrown, Value};
use symfony_console::exception::{ConsoleError, Result};
use symfony_console::question::question::Question;
use symfony_console::style::symfony_style::SymfonyStyle;
use symfony_http_kernel::kernel::KernelInterface;

use super::default_properties_guesser::DefaultPropertiesGuesser;
use super::exception::FACTORY_CLASS_ALREADY_EXIST;
use super::factory_class_map::FactoryClassMap;
use super::factory_template::FactoryTemplate;
use super::make_factory_data::{
    MakeFactoryData, MakeFactoryOptions, Repository, StaticAnalysisTool,
};
use super::make_factory_query::MakeFactoryQuery;
use crate::exception::NO_PERSISTENCE_STRATEGY;
use crate::maker::classes::Classes;
use crate::maker::namespace_guesser::NamespaceGuesser;
use crate::persistence::persistence_manager::PersistenceManager;

/// `FactoryGenerator::PHPSTAN_PATH`.
pub const PHPSTAN_PATH: &str = "/vendor/phpstan/phpstan/phpstan";
/// `FactoryGenerator::PSALM_PATH`.
pub const PSALM_PATH: &str = "/vendor/vimeo/psalm/psalm";

/// `\Traversable<int, DefaultPropertiesGuesser> $defaultPropertiesGuessers`:
/// read at each use (a tagged iterator, whose guessers hold the
/// generator).
pub type DefaultPropertiesGuessers =
    Box<dyn Fn() -> StdResult<Vec<Arc<dyn DefaultPropertiesGuesser>>, Thrown> + Send + Sync>;

/// `Zenstruck\Foundry\Maker\Factory\FactoryGenerator`.
pub struct FactoryGenerator {
    classes: Classes,
    persistence_manager: Option<Arc<PersistenceManager>>,
    /// The kernel's container holds the generator.
    kernel: Weak<dyn KernelInterface>,
    default_properties_guessers: DefaultPropertiesGuessers,
    factory_class_map: Arc<FactoryClassMap>,
    namespace_guesser: Arc<NamespaceGuesser>,
    force_properties: bool,
}

impl fmt::Debug for FactoryGenerator {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("FactoryGenerator")
            .field("force_properties", &self.force_properties)
            .finish_non_exhaustive()
    }
}

fn thrown(e: Thrown) -> ConsoleError {
    ConsoleError::Thrown(e)
}

impl FactoryGenerator {
    /// `FactoryGenerator::class`.
    pub const CLASS: &'static str = "Zenstruck\\Foundry\\Maker\\Factory\\FactoryGenerator";

    /// `new FactoryGenerator($persistenceManager, $kernel,
    /// $defaultPropertiesGuessers, $factoryClassMap, $namespaceGuesser,
    /// $forceProperties)`.
    #[must_use]
    pub fn new(
        classes: Classes,
        persistence_manager: Option<Arc<PersistenceManager>>,
        kernel: Weak<dyn KernelInterface>,
        default_properties_guessers: DefaultPropertiesGuessers,
        factory_class_map: Arc<FactoryClassMap>,
        namespace_guesser: Arc<NamespaceGuesser>,
        force_properties: bool,
    ) -> Self {
        Self {
            classes,
            persistence_manager,
            kernel,
            default_properties_guessers,
            factory_class_map,
            namespace_guesser,
            force_properties,
        }
    }

    /// `generateFactory($io, $makeFactoryQuery)`: the factory's class.
    ///
    /// # Errors
    ///
    /// A `RuntimeCommandException` for a class that does not exist, or
    /// what the guessers, the mapping and the generator throw.
    pub fn generate_factory(
        &self,
        io: &mut SymfonyStyle<'_>,
        make_factory_query: &MakeFactoryQuery<'_>,
    ) -> Result<String> {
        let generator = make_factory_query.get_generator();
        let mut class = make_factory_query.get_class().to_string_lossy().into_owned();

        if !self.classes.class_exists(&class) {
            class = generator
                .create_class_name_details(class.as_bytes(), b"Entity\\", b"", "")
                .map_err(thrown)?
                .get_full_name()
                .to_string_lossy()
                .into_owned();
        }

        if !self.classes.class_exists(&class) {
            return Err(thrown(RuntimeCommandException::thrown(format!(
                "Class \"{}\" not found.",
                make_factory_query.get_class()
            ))));
        }

        let mut make_factory_data = self
            .create_make_factory_data(generator, &class, make_factory_query)
            .map_err(thrown)?;

        let mut factory_class = make_factory_data
            .get_factory_class_name_details()
            .get_full_name()
            .to_string_lossy()
            .into_owned();

        if !self.factory_class_map.class_has_factory(&class) {
            match self
                .factory_class_map
                .add_factory_for_class(&factory_class, &class)
            {
                Ok(()) => {}
                Err(e) if e.class == FACTORY_CLASS_ALREADY_EXIST => {
                    factory_class = self.ask_factory_class(io, &factory_class)?;
                    self.factory_class_map
                        .add_factory_for_class(&factory_class, &class)
                        .map_err(thrown)?;
                }
                Err(e) => return Err(thrown(e)),
            }
        }

        for default_properties_guesser in (self.default_properties_guessers)().map_err(thrown)? {
            if default_properties_guesser
                .supports(&make_factory_data)
                .map_err(thrown)?
            {
                default_properties_guesser.guess(io, &mut make_factory_data, make_factory_query)?;
            }
        }

        generator
            .generate_class(
                factory_class.as_bytes(),
                Arc::new(FactoryTemplate::new(make_factory_data)),
            )
            .map_err(thrown)?;

        Ok(factory_class)
    }

    /// The question for another name when the factory class exists.
    fn ask_factory_class(&self, io: &mut SymfonyStyle<'_>, factory_class: &str) -> Result<String> {
        let namespace = Str::get_namespace(factory_class.as_bytes());
        let mut question = Question::new(
            format!(
                "Class \"{}\" already exists. Chose another one please (it will be generated in namespace \"{namespace}\")",
                Str::get_short_class_name(factory_class.as_bytes()),
            ),
            Value::Null,
        );

        let factory_class_map = Arc::clone(&self.factory_class_map);
        question.set_validator(Some(Arc::new(move |new_class_name: Value| {
            let new_class_name = new_class_name.to_php_string().unwrap_or_default();
            let new_factory_class = format!("{namespace}\\{new_class_name}");
            if factory_class_map.factory_class_exists(&new_factory_class) {
                return Err(thrown(RuntimeCommandException::thrown(format!(
                    "Class \"{new_factory_class}\" also already exists!"
                ))));
            }

            Ok(Value::from(new_factory_class))
        })));

        Ok(io
            .ask_question(&question)?
            .to_php_string()
            .map(|answer| answer.to_string_lossy().into_owned())
            .unwrap_or_default())
    }

    /// `createMakeFactoryData($generator, $class, $makeFactoryQuery)`.
    fn create_make_factory_data(
        &self,
        generator: &Generator,
        class: &str,
        make_factory_query: &MakeFactoryQuery<'_>,
    ) -> StdResult<MakeFactoryData, Thrown> {
        let object = self.classes.reflection_class(class).ok_or_else(|| {
            Thrown::new(
                "ReflectionException",
                format!("Class \"{class}\" does not exist"),
                -1,
            )
        })?;

        let namespace = self.namespace_guesser.guess(
            generator,
            object.info.name.as_bytes(),
            make_factory_query.get_namespace(),
            make_factory_query.is_test(),
        );
        let factory = generator.create_class_name_details(
            &Str::get_short_class_name(object.info.name.as_bytes()),
            &namespace,
            b"Factory",
            "",
        )?;

        let mut persisted = false;
        let mut repository = None;
        if let Some(persistence_manager) = &self.persistence_manager
            && make_factory_query.is_persisted()
        {
            persisted = true;

            match persistence_manager.metadata_for(class) {
                // Doctrine ORM will not return a metadata for embedded classes but Doctrine ODM will.
                // We have to remove persisting for both cases.
                Ok(metadata) => {
                    if metadata
                        .downcast_ref::<OdmClassMetadata>()
                        .is_some_and(OdmClassMetadata::is_embedded_document)
                    {
                        persisted = false;
                    }
                }
                Err(e) if e.class == NO_PERSISTENCE_STRATEGY => persisted = false,
                Err(e) => return Err(e),
            }

            if persisted {
                let name = persistence_manager.repository_class_for(&object.info.name)?;
                repository = Some(Repository::new(name, &self.classes));
            }
        }

        Ok(MakeFactoryData::new(
            self.classes.clone(),
            object,
            factory,
            repository,
            MakeFactoryOptions {
                static_analysis_tool: self.static_analysis_tool()?,
                persisted,
                with_php_doc: make_factory_query.add_php_doc(),
                force_properties: self.force_properties,
                add_hints: make_factory_query.should_add_hints(),
            },
        ))
    }

    /// `staticAnalysisTool()`.
    fn static_analysis_tool(&self) -> StdResult<StaticAnalysisTool, Thrown> {
        let kernel = self
            .kernel
            .upgrade()
            .ok_or_else(|| Thrown::new("LogicException", "The kernel no longer exists.", 0))?;
        let project_dir = kernel.get_project_dir();
        let exists = |path: &str| Path::new(&format!("{project_dir}{path}")).exists();

        Ok(if exists(PHPSTAN_PATH) {
            StaticAnalysisTool::Phpstan
        } else if exists(PSALM_PATH) {
            StaticAnalysisTool::Psalm
        } else {
            StaticAnalysisTool::None
        })
    }
}

