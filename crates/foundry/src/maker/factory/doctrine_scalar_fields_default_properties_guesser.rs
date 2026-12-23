//! Port of `DoctrineScalarFieldsDefaultPropertiesGuesser`: default values
//! for the mapped fields, by their Doctrine type.
//!
//! zenstruck/foundry source copyright (c) Kevin Bond; distributed under MIT.
//!
//! Upstream: zenstruck/foundry src/Maker/Factory/DoctrineScalarFieldsDefaultPropertiesGuesser.php

#![expect(
    clippy::disallowed_types,
    reason = "the guessers share the persistence manager and the generator (Arc), as PHP shares objects"
)]

use std::result::Result as StdResult;
use std::sync::Arc;

use php_value::{Key, PhpArray, Thrown, Value};
use php2rust_doctrine_mongodb_odm::mapping::class_metadata::ClassMetadata as OdmClassMetadata;
use php2rust_doctrine_orm::mapping::class_metadata::ClassMetadata as OrmClassMetadata;
use php2rust_doctrine_orm::mapping::field_mapping::FieldMapping;
use php2rust_doctrine_persistence::mapping::ClassMetadata;
use symfony_console::exception::{ConsoleError, Result};
use symfony_console::style::symfony_style::SymfonyStyle;

use super::abstract_doctrine_default_properties_guesser::AbstractDoctrineDefaultPropertiesGuesser;
use super::default_properties_guesser::DefaultPropertiesGuesser;
use super::factory_class_map::FactoryClassMap;
use super::factory_generator::FactoryGenerator;
use super::make_factory_data::{EnumValues, MakeFactoryData};
use super::make_factory_query::MakeFactoryQuery;
use crate::persistence::persistence_manager::PersistenceManager;

const ULID: &str = "Symfony\\Component\\Uid\\Ulid";
const UUID: &str = "Symfony\\Component\\Uid\\Uuid";

const DEFAULTS: [(&str, &str); 29] = [
    ("ARRAY", "[],"),
    ("ASCII_STRING", "self::faker()->text({length}),"),
    ("BIGINT", "self::faker()->randomNumber(),"),
    ("BLOB", "self::faker()->text(),"),
    ("BOOLEAN", "self::faker()->boolean(),"),
    ("DATE", "self::faker()->dateTime(),"),
    ("DATE_MUTABLE", "self::faker()->dateTime(),"),
    (
        "DATE_IMMUTABLE",
        "\\DateTimeImmutable::createFromMutable(self::faker()->dateTime()),",
    ),
    ("DATETIME", "self::faker()->dateTime(),"),
    ("DATETIME_MUTABLE", "self::faker()->dateTime(),"),
    (
        "DATETIME_IMMUTABLE",
        "\\DateTimeImmutable::createFromMutable(self::faker()->dateTime()),",
    ),
    ("DATETIMETZ_MUTABLE", "self::faker()->dateTime(),"),
    (
        "DATETIMETZ_IMMUTABLE",
        "\\DateTimeImmutable::createFromMutable(self::faker()->dateTime()),",
    ),
    ("DECIMAL", "self::faker()->randomFloat(),"),
    ("FLOAT", "self::faker()->randomFloat(),"),
    ("GUID", "self::faker()->uuid(),"),
    ("INTEGER", "self::faker()->randomNumber(),"),
    ("INT", "self::faker()->randomNumber(),"),
    ("JSON", "[],"),
    ("JSONB", "[],"),
    ("JSON_ARRAY", "[],"),
    ("SIMPLE_ARRAY", "[],"),
    ("SMALLINT", "self::faker()->numberBetween(1, 32767),"),
    ("STRING", "self::faker()->text({length}),"),
    ("TEXT", "self::faker()->text({length}),"),
    ("TIME_MUTABLE", "self::faker()->datetime(),"),
    (
        "TIME_IMMUTABLE",
        "\\DateTimeImmutable::createFromMutable(self::faker()->datetime()),",
    ),
    ("ULID", "Ulid::fromString(self::faker()->uuid()),"),
    ("UUID", "Uuid::fromString(self::faker()->uuid()),"),
];

const ARRAY_TYPES: [&str; 7] = [
    "ARRAY",
    "COLLECTION",
    "HASH",
    "JSON",
    "JSON_ARRAY",
    "JSONB",
    "SIMPLE_ARRAY",
];

/// What `extractFieldMappingData()` reads of a field mapping.
struct Field {
    field_name: String,
    nullable: bool,
    type_: String,
    enum_type: Option<String>,
    length: String,
}

impl Field {
    fn of_orm(mapping: &FieldMapping) -> Self {
        Self {
            field_name: mapping.field_name.clone(),
            nullable: mapping.nullable.unwrap_or(false),
            type_: mapping.r#type.clone(),
            enum_type: mapping.enum_type.clone(),
            length: mapping
                .length
                .map_or_else(String::new, |length| length.to_string()),
        }
    }

    /// A field of a document, `None` for an embedded one.
    fn of_odm(mapping: &PhpArray) -> Option<Self> {
        let get = |key: &str| mapping.get(&Key::from(key));
        let string = |key: &str| {
            get(key)
                .and_then(Value::to_php_string)
                .map(|value| value.to_string_lossy().into_owned())
        };
        if get("embedded").is_some_and(Value::is_truthy) {
            return None;
        }
        Some(Self {
            field_name: string("fieldName").unwrap_or_default(),
            nullable: get("nullable").is_some_and(Value::is_truthy),
            type_: string("type").unwrap_or_default(),
            enum_type: string("enumType"),
            length: string("length").unwrap_or_default(),
        })
    }
}

/// `$metadata->fieldMappings`, without the embedded documents.
fn fields(metadata: &dyn ClassMetadata) -> Vec<Field> {
    if let Some(metadata) = metadata.downcast_ref::<OrmClassMetadata>() {
        metadata
            .read()
            .field_mappings
            .values()
            .map(Field::of_orm)
            .collect()
    } else if let Some(metadata) = metadata.downcast_ref::<OdmClassMetadata>() {
        metadata
            .field_mappings()
            .iter()
            .filter_map(|(_, mapping)| Field::of_odm(mapping))
            .collect()
    } else {
        Vec::new()
    }
}

/// `Zenstruck\Foundry\Maker\Factory\DoctrineScalarFieldsDefaultPropertiesGuesser`.
#[derive(Debug)]
pub struct DoctrineScalarFieldsDefaultPropertiesGuesser(AbstractDoctrineDefaultPropertiesGuesser);

impl DoctrineScalarFieldsDefaultPropertiesGuesser {
    /// `DoctrineScalarFieldsDefaultPropertiesGuesser::class`.
    pub const CLASS: &'static str =
        "Zenstruck\\Foundry\\Maker\\Factory\\DoctrineScalarFieldsDefaultPropertiesGuesser";

    /// `new DoctrineScalarFieldsDefaultPropertiesGuesser($persistenceManager,
    /// $factoryClassMap, $factoryGenerator)`.
    #[must_use]
    pub const fn new(
        persistence_manager: Arc<PersistenceManager>,
        factory_class_map: Arc<FactoryClassMap>,
        factory_generator: Arc<FactoryGenerator>,
    ) -> Self {
        Self(AbstractDoctrineDefaultPropertiesGuesser::new(
            persistence_manager,
            factory_class_map,
            factory_generator,
        ))
    }
}

impl DefaultPropertiesGuesser for DoctrineScalarFieldsDefaultPropertiesGuesser {
    fn guess(
        &self,
        _io: &mut SymfonyStyle<'_>,
        make_factory_data: &mut MakeFactoryData,
        make_factory_query: &MakeFactoryQuery<'_>,
    ) -> Result<()> {
        let metadata = self
            .0
            .get_class_metadata(make_factory_data)
            .map_err(ConsoleError::Thrown)?;

        let ids = metadata.get_identifier_field_names();

        for property in fields(&*metadata) {
            let field_name = &property.field_name;

            if field_name.contains('.') {
                // this is a "subfield" of an ORM embeddable field.
                continue;
            }

            // ignore identifiers and nullable fields
            if (!make_factory_query.is_all_fields() && property.nullable)
                || ids.contains(field_name)
            {
                continue;
            }

            let nullable = property.nullable && make_factory_data.accepts_null(field_name);

            let type_ = property.type_.to_uppercase();
            if let Some(enum_type) = property.enum_type.filter(|e| !e.is_empty()) {
                let values = if ARRAY_TYPES.contains(&type_.as_str()) {
                    EnumValues::List
                } else {
                    EnumValues::One
                };
                make_factory_data
                    .add_enum_default_property(field_name, &enum_type, values, nullable)
                    .map_err(ConsoleError::Thrown)?;

                continue;
            }

            if type_ == "ULID" {
                make_factory_data.add_use(ULID);
            }

            if type_ == "UUID" {
                make_factory_data.add_use(UUID);
            }

            let value = DEFAULTS
                .iter()
                .find(|(known, _)| *known == type_)
                .map_or_else(
                    || format!("null, // TODO add {type_} type manually"),
                    |(_, value)| value.replace("{length}", &property.length),
                );

            make_factory_data.add_default_property(field_name, &value, nullable);
        }
        Ok(())
    }

    fn supports(&self, make_factory_data: &MakeFactoryData) -> StdResult<bool, Thrown> {
        Ok(make_factory_data.is_persisted())
    }
}
