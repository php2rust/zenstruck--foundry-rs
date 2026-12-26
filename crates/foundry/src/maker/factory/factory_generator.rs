//! Port of `FactoryGenerator`.
//!
//! Upstream: zenstruck/foundry src/Maker/Factory/FactoryGenerator.php

#![expect(
    clippy::disallowed_types,
    reason = "the collaborators are shared services (Arc), as PHP shares objects"
)]

use std::fmt;
use std::path::Path;
use std::result::Result as StdResult;
use std::sync::Arc;

use maker_bundle::{Generator, RuntimeCommandException};
use php2rs_compatibility_tools::value::{Thrown, Value};
#[cfg(feature = "mongodb")]
use php2rs_doctrine_mongodb_odm::mapping::class_metadata::ClassMetadata as OdmClassMetadata;
use php2rs_doctrine_persistence::mapping::ClassMetadata;
use symfony_console::exception::{ConsoleError, Result};
use symfony_console::question::question::Question;
use symfony_console::style::symfony_style::SymfonyStyle;
use symfony_type_info::class_table::{self, ClassEntry};

use super::default_properties_guesser::{DefaultPropertiesGuesser, persistence_manager_metadata};
use super::factory_class_map::{FACTORY_CLASS_ALREADY_EXIST_EXCEPTION, FactoryClassMap};
use super::kernel_method;
use super::make_factory_data::{MakeFactoryData, Options, StaticAnalysisTool};
use super::make_factory_query::MakeFactoryQuery;
use super::template::FactoryTemplate;
use crate::maker::namespace_guesser::NamespaceGuesser;
use crate::maker::{namespace_of, short_class_name, text};
use crate::persistence::persistence_manager::PersistenceManager;

/// `$defaultPropertiesGuessers`, made when they are used: they need the
/// generator.
pub type DefaultPropertiesGuessers =
    Box<dyn Fn() -> StdResult<Vec<Arc<dyn DefaultPropertiesGuesser>>, Thrown> + Send + Sync>;

/// Whether the values of all properties are given to the object
/// (`instantiator.always_force_properties`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ForceProperties {
    /// The factories have a default for each property.
    Always,
    /// Only for the properties that code outside the class can set.
    No,
}

/// `Zenstruck\Foundry\Maker\Factory\FactoryGenerator`.
pub struct FactoryGenerator {
    persistence_manager: Option<Arc<PersistenceManager>>,
    kernel: Value,
    default_properties_guessers: DefaultPropertiesGuessers,
    factory_class_map: Arc<FactoryClassMap>,
    namespace_guesser: Arc<NamespaceGuesser>,
    force_properties: ForceProperties,
}

impl fmt::Debug for FactoryGenerator {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("FactoryGenerator")
            .field("factory_class_map", &self.factory_class_map)
            .field("force_properties", &self.force_properties)
            .finish_non_exhaustive()
    }
}

impl FactoryGenerator {
    /// `FactoryGenerator::class`.
    pub const CLASS: &'static str = "Zenstruck\\Foundry\\Maker\\Factory\\FactoryGenerator";
    /// `PHPSTAN_PATH`.
    pub const PHPSTAN_PATH: &'static str = "/vendor/phpstan/phpstan/phpstan";
    /// `PSALM_PATH`.
    pub const PSALM_PATH: &'static str = "/vendor/vimeo/psalm/psalm";

    /// `new FactoryGenerator($persistenceManager, $kernel,
    /// $defaultPropertiesGuessers, $factoryClassMap, $namespaceGuesser,
    /// $forceProperties)`; `kernel` is the `kernel` service.
    #[must_use]
    pub const fn new(
        persistence_manager: Option<Arc<PersistenceManager>>,
        kernel: Value,
        default_properties_guessers: DefaultPropertiesGuessers,
        factory_class_map: Arc<FactoryClassMap>,
        namespace_guesser: Arc<NamespaceGuesser>,
        force_properties: ForceProperties,
    ) -> Self {
        Self {
            persistence_manager,
            kernel,
            default_properties_guessers,
            factory_class_map,
            namespace_guesser,
            force_properties,
        }
    }

    /// `generateFactory($io, $makeFactoryQuery)`: the factory's FQCN.
    ///
    /// # Errors
    ///
    /// A `RuntimeCommandException` when the class does not exist; what a
    /// question, the mapping or the generator throws.
    pub fn generate_factory(
        &self,
        io: &mut SymfonyStyle<'_>,
        make_factory_query: &MakeFactoryQuery<'_>,
    ) -> Result<String> {
        let mut class = make_factory_query.get_class().to_owned();
        let generator = make_factory_query.get_generator();

        if !class_table::class_exists(&class) {
            class = generator
                .create_class_name_details(class.as_bytes(), b"Entity\\", b"", "")
                .map_err(ConsoleError::Thrown)?
                .get_full_name()
                .to_string_lossy()
                .into_owned();
        }

        let Some(object) = class_table::get(&class).filter(|_| class_table::class_exists(&class))
        else {
            return Err(ConsoleError::Thrown(RuntimeCommandException::thrown(
                format!("Class \"{}\" not found.", make_factory_query.get_class()),
            )));
        };

        let mut make_factory_data = self
            .create_make_factory_data(generator, &class, object, make_factory_query)
            .map_err(ConsoleError::Thrown)?;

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
                Err(e) if e.class == FACTORY_CLASS_ALREADY_EXIST_EXCEPTION => {
                    factory_class = self.ask_factory_class(io, &factory_class)?;
                    self.factory_class_map
                        .add_factory_for_class(&factory_class, &class)
                        .map_err(ConsoleError::Thrown)?;
                }
                Err(e) => return Err(ConsoleError::Thrown(e)),
            }
        }

        for guesser in (self.default_properties_guessers)().map_err(ConsoleError::Thrown)? {
            if guesser
                .supports(&make_factory_data)
                .map_err(ConsoleError::Thrown)?
            {
                guesser.guess(io, &mut make_factory_data, make_factory_query)?;
            }
        }

        generator
            .generate_class(
                factory_class.as_bytes(),
                Arc::new(FactoryTemplate(make_factory_data)),
            )
            .map_err(ConsoleError::Thrown)?;

        Ok(factory_class)
    }

    /// Asks for another class name when `factory_class` exists.
    fn ask_factory_class(&self, io: &mut SymfonyStyle<'_>, factory_class: &str) -> Result<String> {
        let namespace = namespace_of(factory_class);
        let mut question = Question::new(
            format!(
                "Class \"{}\" already exists. Chose another one please (it will be generated in namespace \"{namespace}\")",
                short_class_name(factory_class),
            ),
            Value::Null,
        );

        let factory_class_map = Arc::clone(&self.factory_class_map);
        question.set_validator(Some(Arc::new(move |new_class_name: Value| {
            let Some(new_class_name) = text(&new_class_name) else {
                return Err(ConsoleError::Thrown(Thrown::new(
                    "TypeError",
                    "Zenstruck\\Foundry\\Maker\\Factory\\FactoryGenerator::{closure:Zenstruck\\Foundry\\Maker\\Factory\\FactoryGenerator::generateFactory():86}(): Argument #1 ($newClassName) must be of type string, null given",
                    0,
                )));
            };
            let new_factory_class = format!("{namespace}\\{new_class_name}");
            if factory_class_map.factory_class_exists(&new_factory_class) {
                return Err(ConsoleError::Thrown(RuntimeCommandException::thrown(
                    format!("Class \"{new_factory_class}\" also already exists!"),
                )));
            }

            Ok(Value::from(new_factory_class))
        })));

        Ok(text(&io.ask_question(&question)?).unwrap_or_default())
    }

    /// `createMakeFactoryData($generator, $class, $makeFactoryQuery)`.
    fn create_make_factory_data(
        &self,
        generator: &Generator,
        class: &str,
        object: Arc<ClassEntry>,
        make_factory_query: &MakeFactoryQuery<'_>,
    ) -> StdResult<MakeFactoryData, Thrown> {
        let namespace = self.namespace_guesser.guess(
            generator,
            class,
            make_factory_query.get_namespace(),
            make_factory_query.directory(),
        );
        let factory = generator.create_class_name_details(
            short_class_name(&object.info.name).as_bytes(),
            namespace.as_bytes(),
            b"Factory",
            "",
        )?;

        let mut repository = None;
        if let Some(persistence_manager) = self
            .persistence_manager
            .as_ref()
            .filter(|_| make_factory_query.is_persisted())
        {
            // Doctrine ORM will not return a metadata for embedded classes but Doctrine ODM will.
            // We have to remove persisting for both cases.
            let persisted = persistence_manager_metadata(persistence_manager, class)?
                .is_some_and(|metadata| !is_embedded_document(&*metadata));

            if persisted {
                repository = Some(persistence_manager.repository_class(&object.info.name)?);
            }
        }

        let options = Options {
            persisted: repository.is_some(),
            repository,
            static_analysis_tool: self.static_analysis_tool()?,
            with_php_doc: make_factory_query.add_php_doc(),
            force_properties: self.force_properties == ForceProperties::Always,
            add_hints: make_factory_query.should_add_hints(),
        };
        Ok(MakeFactoryData::new(object, factory, options))
    }

    /// `staticAnalysisTool()`.
    fn static_analysis_tool(&self) -> StdResult<Option<StaticAnalysisTool>, Thrown> {
        let project_dir =
            text(&kernel_method(&self.kernel, "getProjectDir", &[])?).unwrap_or_default();
        let exists = |path: &str| Path::new(&format!("{project_dir}{path}")).exists();
        Ok(if exists(Self::PHPSTAN_PATH) {
            Some(StaticAnalysisTool::PhpStan)
        } else if exists(Self::PSALM_PATH) {
            Some(StaticAnalysisTool::Psalm)
        } else {
            None
        })
    }
}

/// `$metadata instanceof ODMClassMetadata && $metadata->isEmbeddedDocument`.
#[cfg(feature = "mongodb")]
fn is_embedded_document(metadata: &dyn ClassMetadata) -> bool {
    metadata
        .downcast_ref::<OdmClassMetadata>()
        .is_some_and(OdmClassMetadata::is_embedded_document)
}

#[cfg(not(feature = "mongodb"))]
fn is_embedded_document(_metadata: &dyn ClassMetadata) -> bool {
    false
}
