//! Port of `MakeFactoryData`: what the template of a factory shows.
//!
//! The properties that cannot be set are left out by symfony/property-info,
//! which reads the class from symfony/type-info's class table (see
//! [`Classes`]).
//!
//! zenstruck/foundry source copyright (c) Kevin Bond; distributed under MIT.
//!
//! Upstream: zenstruck/foundry src/Maker/Factory/MakeFactoryData.php

#![expect(
    clippy::disallowed_types,
    reason = "the class is shared with the guessers that read it while they change the data (Arc)"
)]

use std::collections::BTreeMap;
use std::fmt;
use std::sync::{Arc, LazyLock};

use maker_bundle::Str;
use maker_bundle::util::ClassNameDetails;
use php_value::reflection::Type;
use php_value::{PhpString, Thrown};
use symfony_property_info::extractor::ReflectionExtractor;
use symfony_property_info::{Context, PropertyInitializableExtractor, WriteType};
use symfony_type_info::class_table::ClassEntry;

use super::make_factory_php_doc_method::MakeFactoryPhpDocMethod;
use crate::maker::classes::Classes;

const OBJECT_FACTORY: &str = "Zenstruck\\Foundry\\ObjectFactory";
const PERSISTENT_OBJECT_FACTORY: &str = "Zenstruck\\Foundry\\Persistence\\PersistentObjectFactory";
const PROXY: &str = "Zenstruck\\Foundry\\Persistence\\Proxy";
const PROXY_REPOSITORY_DECORATOR: &str =
    "Zenstruck\\Foundry\\Persistence\\ProxyRepositoryDecorator";
const ENTITY_REPOSITORY: &str = "Doctrine\\ORM\\EntityRepository";
const DOCUMENT_REPOSITORY: &str = "Doctrine\\ODM\\MongoDB\\Repository\\DocumentRepository";

/// `self::$propertyInfo`.
static PROPERTY_INFO: LazyLock<ReflectionExtractor> = LazyLock::new(ReflectionExtractor::default);

/// `STATIC_ANALYSIS_TOOL_*`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StaticAnalysisTool {
    /// `STATIC_ANALYSIS_TOOL_NONE`.
    None,
    /// `STATIC_ANALYSIS_TOOL_PHPSTAN`.
    Phpstan,
    /// `STATIC_ANALYSIS_TOOL_PSALM`.
    Psalm,
}

impl StaticAnalysisTool {
    /// The constant's value.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::Phpstan => "phpstan",
            Self::Psalm => "psalm",
        }
    }
}

/// `bool $isList` of `addEnumDefaultProperty()`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EnumValues {
    /// The property is one case.
    One,
    /// The property is a list of cases.
    List,
}

/// The repository of an object (`?\ReflectionClass $repository`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Repository {
    /// Its class.
    pub name: String,
    /// Whether it is a `DocumentRepository`.
    pub is_document_repository: bool,
}

impl Repository {
    /// The repository class `name`.
    #[must_use]
    pub fn new(name: String, classes: &Classes) -> Self {
        Self {
            is_document_repository: classes.is_a(&name, DOCUMENT_REPOSITORY),
            name,
        }
    }
}

/// The last arguments of `MakeFactoryData`'s constructor.
#[expect(clippy::struct_excessive_bools, reason = "upstream's options")]
#[derive(Debug, Clone, Copy)]
pub struct MakeFactoryOptions {
    /// `$staticAnalysisTool`.
    pub static_analysis_tool: StaticAnalysisTool,
    /// `$persisted`.
    pub persisted: bool,
    /// `$withPhpDoc`.
    pub with_php_doc: bool,
    /// `$forceProperties`.
    pub force_properties: bool,
    /// `$addHints`.
    pub add_hints: bool,
}

/// `Zenstruck\Foundry\Maker\Factory\MakeFactoryData`.
#[derive(Clone)]
pub struct MakeFactoryData {
    classes: Classes,
    object: Arc<ClassEntry>,
    factory_class_name_details: ClassNameDetails,
    repository: Option<Repository>,
    options: MakeFactoryOptions,
    uses: Vec<String>,
    /// PHP sorts them by key (`ksort`) when they are read.
    default_properties: BTreeMap<String, String>,
    methods_in_php_doc: Vec<MakeFactoryPhpDocMethod>,
}

impl fmt::Debug for MakeFactoryData {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("MakeFactoryData")
            .field("object", &self.object.info.name)
            .field("options", &self.options)
            .field("uses", &self.uses)
            .field("default_properties", &self.default_properties)
            .finish_non_exhaustive()
    }
}

impl MakeFactoryData {
    /// `new MakeFactoryData($object, $factoryClassNameDetails, $repository,
    /// $staticAnalysisTool, $persisted, $withPhpDoc, $forceProperties,
    /// $addHints)`.
    #[must_use]
    pub fn new(
        classes: Classes,
        object: Arc<ClassEntry>,
        factory_class_name_details: ClassNameDetails,
        repository: Option<Repository>,
        options: MakeFactoryOptions,
    ) -> Self {
        let mut data = Self {
            classes,
            uses: Vec::new(),
            object,
            factory_class_name_details,
            repository,
            options,
            default_properties: BTreeMap::new(),
            methods_in_php_doc: Vec::new(),
        };
        data.uses = vec![
            data.get_factory_class().to_owned(),
            data.object.info.name.clone(),
        ];

        if !options.with_php_doc {
            return data;
        }

        // the following classes are only referenced in the PHPDoc
        if options.persisted {
            data.uses.push(PROXY.to_owned());
        }

        if let Some(repository) = &data.repository {
            data.uses.push(repository.name.clone());
            data.uses.push(PROXY_REPOSITORY_DECORATOR.to_owned());
            if !repository.name.starts_with("Doctrine") {
                let parent = if repository.is_document_repository {
                    DOCUMENT_REPOSITORY
                } else {
                    ENTITY_REPOSITORY
                };
                data.uses.push(parent.to_owned());
            }
        }

        data.methods_in_php_doc = MakeFactoryPhpDocMethod::create_all(&data);
        data
    }

    /// `getObject()`.
    #[must_use]
    pub fn get_object(&self) -> Arc<ClassEntry> {
        Arc::clone(&self.object)
    }

    /// `getObjectShortName()`.
    #[must_use]
    pub fn get_object_short_name(&self) -> PhpString {
        Str::get_short_class_name(self.object.info.name.as_bytes())
    }

    /// `getFactoryClass()`, on PHP 8.4.
    #[must_use]
    pub const fn get_factory_class(&self) -> &'static str {
        if self.is_persisted() {
            PERSISTENT_OBJECT_FACTORY
        } else {
            OBJECT_FACTORY
        }
    }

    /// `getFactoryClassShortName()`.
    #[must_use]
    pub fn get_factory_class_short_name(&self) -> PhpString {
        Str::get_short_class_name(self.get_factory_class().as_bytes())
    }

    /// `getFactoryClassNameDetails()`.
    #[must_use]
    pub const fn get_factory_class_name_details(&self) -> &ClassNameDetails {
        &self.factory_class_name_details
    }

    /// `getObjectFullyQualifiedClassName()`.
    #[must_use]
    pub fn get_object_fully_qualified_class_name(&self) -> &str {
        &self.object.info.name
    }

    /// `getRepositoryReflectionClass()`.
    #[must_use]
    pub const fn get_repository(&self) -> Option<&Repository> {
        self.repository.as_ref()
    }

    /// `isPersisted()`.
    #[must_use]
    pub const fn is_persisted(&self) -> bool {
        self.options.persisted
    }

    /// `staticAnalysisTool()`.
    #[must_use]
    pub const fn static_analysis_tool(&self) -> StaticAnalysisTool {
        match self.options.static_analysis_tool {
            // if none was detected, let's fallback on phpstan: both psalm and phpstan can read `@phpstan` annotations
            StaticAnalysisTool::None => StaticAnalysisTool::Phpstan,
            tool => tool,
        }
    }

    /// `addUse($use)`.
    pub fn add_use(&mut self, r#use: &str) {
        // prevent to add an un-needed "use"
        let namespace = Str::get_namespace(self.factory_class_name_details.get_full_name());
        if namespace == Str::get_namespace(r#use.as_bytes()) {
            return;
        }

        if !self.uses.iter().any(|known| known == r#use) {
            self.uses.push(r#use.to_owned());
        }
    }

    /// `getUses()`.
    #[must_use]
    pub fn get_uses(&self) -> Vec<String> {
        let mut uses = self.uses.clone();
        uses.sort();
        uses
    }

    /// `addDefaultProperty($propertyName, $defaultValue, $nullable)`.
    pub fn add_default_property(
        &mut self,
        property_name: &str,
        default_value: &str,
        nullable: bool,
    ) {
        let default_value = if nullable {
            optional(default_value)
        } else {
            default_value.to_owned()
        };
        self.default_properties
            .insert(property_name.to_owned(), default_value);
    }

    /// Whether null can be given to the property, whatever the way Foundry
    /// sets it (constructor, setter or property).
    #[must_use]
    pub fn accepts_null(&self, property_name: &str) -> bool {
        let class = &self.object.info;
        // same lookup as the PropertyAccessor hydrating the objects does for a null value
        let write_info = PROPERTY_INFO.write_info(
            class,
            property_name,
            &Context {
                enable_getter_setter_extraction: Some(true),
                enable_constructor_extraction: Some(false),
                enable_adder_remover_extraction: Some(false),
                ..Context::default()
            },
        );

        // PropertyLocator::find(): the parents' private properties too
        let property = class.get_property(property_name).or_else(|| {
            class
                .parent_private_properties
                .iter()
                .find(|property| property.name == property_name)
        });
        let constructor_parameter = class.constructor().and_then(|constructor| {
            constructor
                .parameters
                .iter()
                .find(|parameter| parameter.name == property_name)
        });
        let setter_parameter = if write_info.get_type() == WriteType::Method {
            write_info
                .get_name()
                .ok()
                .and_then(|name| class.get_method(name))
                .and_then(|method| method.parameters.first())
        } else {
            None
        };

        [
            property.and_then(|property| property.ty.as_ref()),
            constructor_parameter.and_then(|parameter| parameter.ty.as_ref()),
            setter_parameter.and_then(|parameter| parameter.ty.as_ref()),
        ]
        .into_iter()
        .flatten()
        .all(Type::allows_null)
    }

    /// `getDefaultProperties()`: the name and the default value of each
    /// property.
    #[must_use]
    pub fn get_default_properties(&self) -> Vec<(&str, &str)> {
        let class = self.object.info.name.as_str();

        // If forceProperties is not set we filter out properties that can not be set because they're either readonly or have no setter.
        // Useful for properties that auto generate when the entity is created and can not be changed like a createdAt property for example.
        //
        // We do this here because we need to get the class of the Entity which only seems to be accessible here.
        let context = Context::default();
        self.default_properties
            .iter()
            .filter(|(property_name, _)| {
                self.options.force_properties
                    || PROPERTY_INFO
                        .is_writable(class, property_name, &context)
                        .unwrap_or(false)
                    || PROPERTY_INFO
                        .is_initializable(class, property_name, &context)
                        .unwrap_or(false)
            })
            .map(|(property_name, default_value)| (property_name.as_str(), default_value.as_str()))
            .collect()
    }

    /// `getMethodsPHPDoc()`.
    #[must_use]
    pub fn get_methods_php_doc(&self) -> Vec<MakeFactoryPhpDocMethod> {
        let mut methods_in_php_doc = self.methods_in_php_doc.clone();
        methods_in_php_doc.sort_by_cached_key(MakeFactoryPhpDocMethod::sort_value);
        methods_in_php_doc
    }

    /// `addEnumDefaultProperty($propertyName, $enumClass, $isList,
    /// $nullable)`.
    ///
    /// # Errors
    ///
    /// An `InvalidArgumentException` when the enum does not exist.
    pub fn add_enum_default_property(
        &mut self,
        property_name: &str,
        enum_class: &str,
        values: EnumValues,
        nullable: bool,
    ) -> Result<(), Thrown> {
        if !self.classes.enum_exists(enum_class) {
            return Err(Thrown::new(
                "InvalidArgumentException",
                format!("Enum of class \"{enum_class}\" does not exist."),
                0,
            ));
        }

        self.add_use(enum_class);

        let enum_short_class_name = Str::get_short_class_name(enum_class.as_bytes());
        let default_value = match values {
            EnumValues::List => {
                format!("self::faker()->randomElements({enum_short_class_name}::cases(), null),")
            }
            EnumValues::One => {
                format!("self::faker()->randomElement({enum_short_class_name}::cases()),")
            }
        };
        self.add_default_property(property_name, &default_value, nullable);
        Ok(())
    }

    /// `shouldAddHints()`.
    #[must_use]
    pub const fn should_add_hints(&self) -> bool {
        self.options.add_hints
    }
}

/// `optional($defaultValue)`.
fn optional(default_value: &str) -> String {
    if let Some(call) = default_value
        .strip_prefix("self::faker()")
        .filter(|call| call.starts_with("->"))
    {
        return format!("self::faker()->optional(){call}");
    }

    // the faker call is wrapped in another call: it cannot be made optional by itself
    if default_value.contains("self::faker()") {
        let call = default_value.trim_end_matches(',');
        return format!("self::faker()->optional()->passthrough({call}),");
    }

    default_value.to_owned()
}
