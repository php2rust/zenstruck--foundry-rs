//! Port of `DoctrineScalarFieldsDefaultPropertiesGuesser`.
//!
//! Upstream: zenstruck/foundry src/Maker/Factory/DoctrineScalarFieldsDefaultPropertiesGuesser.php

#![expect(
    clippy::disallowed_types,
    reason = "the persistence manager is a shared service (Arc), as PHP shares objects"
)]

use std::result::Result as StdResult;
use std::sync::Arc;

use php2rs_compatibility_tools::value::{Key, PhpArray, Thrown, Value};
#[cfg(feature = "mongodb")]
use php2rs_doctrine_mongodb_odm::mapping::class_metadata as odm;
use php2rs_doctrine_orm::mapping::class_metadata as orm;
use php2rs_doctrine_persistence::mapping::ClassMetadata;
use symfony_console::exception::{ConsoleError, Result};
use symfony_console::style::symfony_style::SymfonyStyle;

use super::default_properties_guesser::{DefaultPropertiesGuesser, get_class_metadata};
use super::faker_formatter_guesser;
use super::make_factory_data::{DefaultValue, MakeFactoryData};
use super::make_factory_query::MakeFactoryQuery;
use crate::maker::text;
use crate::persistence::persistence_manager::PersistenceManager;

const ARRAY_TYPES: [&str; 7] = [
    "ARRAY",
    "COLLECTION",
    "HASH",
    "JSON",
    "JSON_ARRAY",
    "JSONB",
    "SIMPLE_ARRAY",
];

/// `DEFAULTS[$type] ?? null`.
fn default_for(type_name: &str) -> Option<&'static str> {
    Some(match type_name {
        "ARRAY" | "JSON" | "JSONB" | "JSON_ARRAY" | "SIMPLE_ARRAY" => "[],",
        "ASCII_STRING" | "STRING" | "TEXT" => "self::faker()->text({length}),",
        "BIGINT" | "INTEGER" | "INT" => "self::faker()->randomNumber(),",
        "BLOB" => "self::faker()->text(),",
        "BOOLEAN" => "self::faker()->boolean(),",
        "DATE" | "DATE_MUTABLE" | "DATETIME" | "DATETIME_MUTABLE" | "DATETIMETZ_MUTABLE" => {
            "self::faker()->dateTime(),"
        }
        "DATE_IMMUTABLE" | "DATETIME_IMMUTABLE" | "DATETIMETZ_IMMUTABLE" => {
            "\\DateTimeImmutable::createFromMutable(self::faker()->dateTime()),"
        }
        "DECIMAL" | "FLOAT" => "self::faker()->randomFloat(),",
        "GUID" => "self::faker()->uuid(),",
        "SMALLINT" => "self::faker()->numberBetween(1, 32767),",
        "TIME_MUTABLE" => "self::faker()->datetime(),",
        "TIME_IMMUTABLE" => "\\DateTimeImmutable::createFromMutable(self::faker()->datetime()),",
        "ULID" => "Ulid::fromString(self::faker()->uuid()),",
        "UUID" => "Uuid::fromString(self::faker()->uuid()),",
        _ => return None,
    })
}

/// The placeholder of a field's length in a formatter.
const LENGTH: &str = "{length}";

/// What `extractFieldMappingData()` reads of a field of the ORM (a
/// `FieldMapping`) or of the ODM (an array).
#[expect(
    clippy::struct_excessive_bools,
    reason = "each is a value of the mapping, as in PHP"
)]
struct Field {
    name: String,
    nullable: bool,
    unique: bool,
    /// Whether the field is one of a document.
    is_document: bool,
    r#type: String,
    enum_type: Option<String>,
    length: Option<i64>,
}

/// `Zenstruck\Foundry\Maker\Factory\DoctrineScalarFieldsDefaultPropertiesGuesser`.
#[derive(Debug)]
pub struct DoctrineScalarFieldsDefaultPropertiesGuesser {
    persistence_manager: Arc<PersistenceManager>,
}

impl DoctrineScalarFieldsDefaultPropertiesGuesser {
    /// `DoctrineScalarFieldsDefaultPropertiesGuesser::class`.
    pub const CLASS: &'static str =
        "Zenstruck\\Foundry\\Maker\\Factory\\DoctrineScalarFieldsDefaultPropertiesGuesser";

    /// `new DoctrineScalarFieldsDefaultPropertiesGuesser(
    /// $persistenceManager, $factoryClassMap, $factoryGenerator)`: it does
    /// not use the last two.
    #[must_use]
    pub const fn new(persistence_manager: Arc<PersistenceManager>) -> Self {
        Self {
            persistence_manager,
        }
    }
}

impl DefaultPropertiesGuesser for DoctrineScalarFieldsDefaultPropertiesGuesser {
    fn guess(
        &self,
        _io: &mut SymfonyStyle<'_>,
        make_factory_data: &mut MakeFactoryData,
        make_factory_query: &MakeFactoryQuery<'_>,
    ) -> Result<()> {
        let metadata = get_class_metadata(&self.persistence_manager, make_factory_data)
            .map_err(ConsoleError::Thrown)?;
        let ids = metadata.get_identifier_field_names();

        for field in fields(&*metadata) {
            if field.name.contains('.') {
                // this is a "subfield" of an ORM embeddable field.
                continue;
            }

            // ignore identifiers and nullable fields
            if (!make_factory_query.is_all_fields() && field.nullable) || ids.contains(&field.name)
            {
                continue;
            }

            // unlike relational databases, MongoDB only allows a single null value in a unique index
            let nullable = field.nullable
                && make_factory_data
                    .accepts_null(&field.name)
                    .map_err(ConsoleError::Thrown)?
                && !(field.unique && field.is_document);
            let value = DefaultValue {
                nullable,
                unique: field.unique,
            };

            let field_type = field.r#type.to_uppercase();
            if let Some(enum_type) = &field.enum_type {
                make_factory_data
                    .add_enum_default_property(
                        &field.name,
                        enum_type,
                        ARRAY_TYPES.contains(&field_type.as_str()),
                        value,
                    )
                    .map_err(ConsoleError::Thrown)?;

                continue;
            }

            if field_type == "ULID" {
                make_factory_data.add_use("Symfony\\Component\\Uid\\Ulid");
            }

            if field_type == "UUID" {
                make_factory_data.add_use("Symfony\\Component\\Uid\\Uuid");
            }

            let code = faker_formatter_guesser::guess(&field.name, &field_type, field.length)
                .or_else(|| default_for(&field_type).map(str::to_owned))
                .unwrap_or_else(|| format!("null, // TODO add {field_type} type manually"));
            let length = field.length.map_or_else(String::new, |l| l.to_string());

            make_factory_data.add_default_property(
                &field.name,
                &code.replace(LENGTH, &length),
                value,
            );
        }
        Ok(())
    }

    fn supports(&self, make_factory_data: &MakeFactoryData) -> StdResult<bool, Thrown> {
        Ok(make_factory_data.is_persisted())
    }
}

/// The fields of `$metadata->fieldMappings`, without the ODM's embedded
/// ones.
fn fields(metadata: &dyn ClassMetadata) -> Vec<Field> {
    #[cfg(feature = "mongodb")]
    if let Some(metadata) = metadata.downcast_ref::<odm::ClassMetadata>() {
        let metadata = metadata.read();
        return metadata
            .field_mappings
            .iter()
            .filter(|(_, mapping)| !get(mapping, "embedded").is_truthy())
            .map(|(_, mapping)| Field {
                name: text(&get(mapping, "fieldName")).unwrap_or_default(),
                nullable: get(mapping, "nullable").is_truthy(),
                unique: metadata
                    .indexes
                    .iter()
                    .any(|index| is_unique_index(index, &get(mapping, "name"))),
                is_document: true,
                r#type: text(&get(mapping, "type")).unwrap_or_default(),
                enum_type: text(&get(mapping, "enumType")).filter(|class| !class.is_empty()),
                length: match get(mapping, "length") {
                    Value::Int(length) => Some(length),
                    _ => None,
                },
            })
            .collect();
    }

    metadata
        .downcast_ref::<orm::ClassMetadata>()
        .map_or_else(Vec::new, |metadata| {
            let metadata = metadata.read();
            metadata
                .field_mappings
                .values()
                .map(|mapping| Field {
                    name: mapping.field_name.clone(),
                    nullable: mapping.nullable.unwrap_or(false),
                    unique: mapping.unique.unwrap_or(false)
                        || has_unique_constraint(
                            &metadata.table,
                            &mapping.field_name,
                            &mapping.column_name,
                        ),
                    is_document: false,
                    r#type: mapping.r#type.clone(),
                    enum_type: mapping.enum_type.clone().filter(|class| !class.is_empty()),
                    length: mapping.length,
                })
                .collect()
        })
}

/// Whether a unique constraint of the table is on the field alone.
///
/// Unique constraints on several fields are ignored: none of their fields is unique by itself.
fn has_unique_constraint(table: &PhpArray, field_name: &str, column_name: &str) -> bool {
    let is_only = |names: &Value, name: &str| {
        names
            .as_array()
            .is_some_and(|names| *names == PhpArray::list([Value::from(name)]))
    };
    get(table, "uniqueConstraints")
        .as_array()
        .is_some_and(|constraints| {
            constraints
                .values()
                .filter_map(Value::as_array)
                .any(|constraint| {
                    is_only(&get(constraint, "fields"), field_name)
                        || is_only(&get(constraint, "columns"), column_name)
                })
        })
}

/// Whether an index of a document is unique and on the field alone.
#[cfg(feature = "mongodb")]
fn is_unique_index(index: &PhpArray, name: &Value) -> bool {
    let options = get(index, "options");
    let keys = get(index, "keys");
    options
        .as_array()
        .is_some_and(|options| get(options, "unique").is_truthy())
        && keys.as_array().is_some_and(|keys| {
            let mut keys = keys.keys();
            keys.next() == Key::from_value(name).as_ref() && keys.next().is_none()
        })
}

/// `$array[$key] ?? null`.
fn get(array: &PhpArray, key: &str) -> Value {
    array.get(&Key::from(key)).cloned().unwrap_or_default()
}
