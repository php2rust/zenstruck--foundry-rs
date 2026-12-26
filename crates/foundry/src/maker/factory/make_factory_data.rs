//! Port of `MakeFactoryData`.
//!
//! Upstream: zenstruck/foundry src/Maker/Factory/MakeFactoryData.php

#![expect(
    clippy::disallowed_types,
    reason = "the class table shares its entries (Arc)"
)]

use std::collections::BTreeMap;
use std::sync::Arc;

use maker_bundle::util::ClassNameDetails;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_compatibility_tools::value::reflection::Type;
use symfony_property_info::extractor::reflection_extractor::ReflectionExtractor;
use symfony_property_info::{Context, PropertyInitializableExtractor, WriteType};
use symfony_type_info::class_table::{self, ClassEntry, ClassKind};

use super::Hints;
use super::make_factory_php_doc_method::MakeFactoryPhpDocMethod;
use crate::maker::{namespace_of, short_class_name};
use crate::persistence::repository_class::RepositoryClass;

/// `MakeFactoryData::STATIC_ANALYSIS_TOOL_*`; none is `None` where it is
/// optional.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StaticAnalysisTool {
    /// `STATIC_ANALYSIS_TOOL_PHPSTAN`.
    PhpStan,
    /// `STATIC_ANALYSIS_TOOL_PSALM`.
    Psalm,
}

impl StaticAnalysisTool {
    /// The constant's value.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::PhpStan => "phpstan",
            Self::Psalm => "psalm",
        }
    }
}

/// How a default value is made from its code.
#[expect(
    clippy::struct_excessive_bools,
    reason = "upstream's named arguments $nullable and $unique"
)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct DefaultValue {
    /// `null` is possible.
    pub nullable: bool,
    /// Each value must be different.
    pub unique: bool,
}

/// What `new MakeFactoryData()` takes after the class names.
#[expect(
    clippy::struct_excessive_bools,
    reason = "upstream's constructor arguments"
)]
#[derive(Debug, Clone)]
pub struct Options {
    /// `$repository`.
    pub repository: Option<RepositoryClass>,
    /// `$staticAnalysisTool`.
    pub static_analysis_tool: Option<StaticAnalysisTool>,
    /// `$persisted`.
    pub persisted: bool,
    /// `$withPhpDoc`.
    pub with_php_doc: bool,
    /// `$forceProperties`.
    pub force_properties: bool,
    /// `$addHints`.
    pub add_hints: Hints,
}

/// `Zenstruck\Foundry\Maker\Factory\MakeFactoryData`.
#[derive(Debug, Clone)]
pub struct MakeFactoryData {
    object: Arc<ClassEntry>,
    factory_class_name_details: ClassNameDetails,
    options: Options,
    uses: Vec<String>,
    default_properties: BTreeMap<String, String>,
    methods_in_php_doc: Vec<MakeFactoryPhpDocMethod>,
}

impl MakeFactoryData {
    /// `new MakeFactoryData($object, $factoryClassNameDetails, ...)`.
    #[must_use]
    pub fn new(
        object: Arc<ClassEntry>,
        factory_class_name_details: ClassNameDetails,
        options: Options,
    ) -> Self {
        let mut data = Self {
            uses: Vec::new(),
            object,
            factory_class_name_details,
            options,
            default_properties: BTreeMap::new(),
            methods_in_php_doc: Vec::new(),
        };
        data.uses = vec![
            data.get_factory_class().to_owned(),
            data.object.info.name.clone(),
        ];

        if !data.options.with_php_doc {
            return data;
        }

        // the following classes are only referenced in the PHPDoc
        if data.options.persisted {
            data.uses
                .push("Zenstruck\\Foundry\\Persistence\\Proxy".to_owned());
        }

        if let Some(repository) = &data.options.repository {
            data.uses.push(repository.name.clone());
            data.uses
                .push("Zenstruck\\Foundry\\Persistence\\ProxyRepositoryDecorator".to_owned());
            if !repository.name.starts_with("Doctrine") {
                data.uses.push(repository.kind.base_class().to_owned());
            }
        }

        data.methods_in_php_doc = MakeFactoryPhpDocMethod::create_all(&data);
        data
    }

    /// `getObject()`.
    #[must_use]
    pub fn get_object(&self) -> &ClassEntry {
        &self.object
    }

    /// `getObjectShortName()`.
    #[must_use]
    pub fn get_object_short_name(&self) -> String {
        short_class_name(&self.object.info.name)
    }

    /// `getFactoryClass()`.
    #[must_use]
    pub const fn get_factory_class(&self) -> &'static str {
        if self.is_persisted() {
            "Zenstruck\\Foundry\\Persistence\\PersistentObjectFactory"
        } else {
            "Zenstruck\\Foundry\\ObjectFactory"
        }
    }

    /// `getFactoryClassShortName()`.
    #[must_use]
    pub fn get_factory_class_short_name(&self) -> String {
        short_class_name(self.get_factory_class())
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
    pub const fn get_repository_class(&self) -> Option<&RepositoryClass> {
        self.options.repository.as_ref()
    }

    /// `isPersisted()`.
    #[must_use]
    pub const fn is_persisted(&self) -> bool {
        self.options.persisted
    }

    /// `staticAnalysisTool()`: if none was detected, let's fallback on
    /// phpstan: both psalm and phpstan can read `@phpstan` annotations.
    #[must_use]
    pub fn static_analysis_tool(&self) -> StaticAnalysisTool {
        self.options
            .static_analysis_tool
            .unwrap_or(StaticAnalysisTool::PhpStan)
    }

    /// `addUse($use)`.
    pub fn add_use(&mut self, class: &str) {
        // prevent to add an un-needed "use"
        let factory_class = self
            .factory_class_name_details
            .get_full_name()
            .to_string_lossy();
        if namespace_of(&factory_class) == namespace_of(class) {
            return;
        }

        if !self.uses.iter().any(|known| known == class) {
            self.uses.push(class.to_owned());
        }
    }

    /// `getUses()`.
    #[must_use]
    pub fn get_uses(&self) -> Vec<&str> {
        let mut uses: Vec<&str> = self.uses.iter().map(String::as_str).collect();
        uses.sort_unstable();
        uses
    }

    /// `addDefaultProperty($propertyName, $defaultValue, $nullable,
    /// $unique)`.
    pub fn add_default_property(&mut self, property_name: &str, code: &str, value: DefaultValue) {
        let mut code = code.to_owned();
        if value.unique {
            code = code.replace("self::faker()->", "self::faker()->unique()->");
        }
        if value.nullable {
            code = optional(&code);
        }

        self.default_properties
            .insert(property_name.to_owned(), code);
    }

    /// `acceptsNull($propertyName)`: whether null can be given to the
    /// property, whatever the way Foundry sets it (constructor, setter or
    /// property).
    ///
    /// # Errors
    ///
    /// An invalid `#[WithAccessors]` attribute on the property.
    pub fn accepts_null(&self, property_name: &str) -> Result<bool, Thrown> {
        // same lookup as the PropertyAccessor hydrating the objects does for a null value
        let write_info = ReflectionExtractor::default()
            .write_info(
                &self.object.info,
                property_name,
                &Context {
                    enable_getter_setter_extraction: Some(true),
                    enable_constructor_extraction: Some(false),
                    enable_adder_remover_extraction: Some(false),
                    ..Context::default()
                },
            )
            .map_err(Thrown::from)?;

        let property = property_type(&self.object, property_name);
        let constructor_parameter = self.object.info.constructor().and_then(|constructor| {
            constructor
                .parameters
                .iter()
                .find(|parameter| parameter.name == property_name)
                .and_then(|parameter| parameter.ty.clone())
        });
        let setter_parameter = if write_info.get_type() == WriteType::Method {
            self.object
                .info
                .get_method(write_info.get_name()?)
                .and_then(|method| method.parameters.first())
                .and_then(|parameter| parameter.ty.clone())
        } else {
            None
        };

        Ok([property, constructor_parameter, setter_parameter]
            .iter()
            .flatten()
            .all(Type::allows_null))
    }

    /// `getDefaultProperties()`, by name.
    ///
    /// If forceProperties is not set we filter out properties that can not be set because they're either readonly or have no setter.
    /// Useful for properties that auto generate when the entity is created and can not be changed like a createdAt property for example.
    ///
    /// # Errors
    ///
    /// An invalid `#[WithAccessors]` attribute on a property.
    pub fn get_default_properties(&self) -> Result<Vec<(&str, &str)>, Thrown> {
        let extractor = ReflectionExtractor::default();
        let class = &self.object.info.name;
        let context = Context::default();

        let mut default_properties = Vec::new();
        for (name, code) in &self.default_properties {
            if self.options.force_properties
                || extractor
                    .is_writable(class, name, &context)
                    .map_err(Thrown::from)?
                    .unwrap_or(false)
                || extractor
                    .is_initializable(class, name, &context)
                    .unwrap_or(false)
            {
                default_properties.push((name.as_str(), code.as_str()));
            }
        }
        Ok(default_properties)
    }

    /// `getMethodsPHPDoc()`.
    #[must_use]
    pub fn get_methods_php_doc(&self) -> Vec<&MakeFactoryPhpDocMethod> {
        let mut methods: Vec<_> = self.methods_in_php_doc.iter().collect();
        methods.sort_by_key(|method| method.sort_value());
        methods
    }

    /// `addEnumDefaultProperty($propertyName, $enumClass, $isList,
    /// $nullable, $unique)`.
    ///
    /// # Errors
    ///
    /// An `InvalidArgumentException` when the enum does not exist.
    pub fn add_enum_default_property(
        &mut self,
        property_name: &str,
        enum_class: &str,
        is_list: bool,
        value: DefaultValue,
    ) -> Result<(), Thrown> {
        if !enum_exists(enum_class) {
            return Err(Thrown::new(
                "InvalidArgumentException",
                format!("Enum of class \"{enum_class}\" does not exist."),
                0,
            ));
        }

        self.add_use(enum_class);

        let enum_short_class_name = short_class_name(enum_class);
        let code = if is_list {
            format!("self::faker()->randomElements({enum_short_class_name}::cases(), null),")
        } else {
            format!("self::faker()->randomElement({enum_short_class_name}::cases()),")
        };
        self.add_default_property(property_name, &code, value);
        Ok(())
    }

    /// `shouldAddHints()`.
    #[must_use]
    pub fn should_add_hints(&self) -> bool {
        self.options.add_hints == Hints::Add
    }
}

/// `enum_exists($class)`.
pub(super) fn enum_exists(class: &str) -> bool {
    class_table::get(class).is_some_and(|entry| matches!(entry.kind, ClassKind::Enum { .. }))
}

/// `PropertyLocator::find($class, $propertyName)?->getType()`.
fn property_type(class: &Arc<ClassEntry>, property_name: &str) -> Option<Type> {
    let mut current = Some(Arc::clone(class));
    for _ in 0..64 {
        let entry = current?;
        if let Some(property) = entry.info.get_property(property_name) {
            return property.ty.clone();
        }
        current = entry.info.parent().and_then(class_table::get);
    }
    None
}

/// `optional($defaultValue)`.
fn optional(default_value: &str) -> String {
    if let Some(call) = default_value.strip_prefix("self::faker()->")
        && !call.starts_with("unique()->")
    {
        return format!("self::faker()->optional()->{call}");
    }

    // the faker call is wrapped in another call or is unique: it cannot be made optional by itself
    // ("optional()->unique()" is randomly null, the faker method cannot be chained to it)
    if default_value.contains("self::faker()") {
        return format!(
            "self::faker()->optional()->passthrough({}),",
            default_value.trim_end_matches(',')
        );
    }

    default_value.to_owned()
}
