//! Port of `MongoSchemaResetter`: drops and creates the collections and
//! indexes of the document managers before each test.
//!
//! PHP runs the console commands `doctrine:mongodb:schema:drop` and
//! `doctrine:mongodb:schema:create` of `DoctrineMongoDBBundle`. The port
//! does what these commands do, with the schema manager of the ODM, so it
//! needs no application. The document managers come from the registry of
//! the persistence strategies.
//!
//! Upstream: zenstruck/foundry src/Mongo/MongoSchemaResetter.php src/Mongo/MongoResetter.php

#![expect(
    clippy::disallowed_types,
    reason = "Doctrine's managers are shared objects (Arc), as PHP shares objects"
)]

use std::sync::Arc;

use php2rs_compatibility_tools::value::Thrown;
use php2rs_doctrine_mongodb_odm::document_manager::{DocumentManager, document_manager_of};
use php2rs_doctrine_mongodb_odm::schema_manager::SchemaManager;

use crate::configuration::Configuration;
use crate::persistence::reset_database::resetter::BeforeEachTestResetter;

/// `Zenstruck\Foundry\Mongo\MongoSchemaResetter`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MongoSchemaResetter {
    managers: Vec<String>,
}

/// One step of a schema command: what it handles, and its call.
type Step = (&'static str, fn(&SchemaManager) -> Result<(), Thrown>);

/// What `doctrine:mongodb:schema:drop` does without options.
const DROP: [Step; 4] = [
    ("search indexes", SchemaManager::delete_search_indexes),
    ("indexes", |sm| sm.delete_indexes(None, None)),
    ("collections", |sm| sm.drop_collections(None, None)),
    ("databases", |sm| sm.drop_databases(None, None)),
];

/// What `doctrine:mongodb:schema:create` does without options.
const CREATE: [Step; 3] = [
    ("collections", |sm| sm.create_collections(None, None)),
    ("indexes", |sm| sm.ensure_indexes(None, None, false)),
    ("search indexes", SchemaManager::create_search_indexes),
];

/// Runs every step, as the command does after an error: its output, and
/// whether a step failed.
fn run(dm: &DocumentManager, done: &str, steps: &[Step]) -> (String, bool) {
    let mut output = String::new();
    let mut is_errored = false;
    for (what, step) in steps {
        match step(dm.get_schema_manager()) {
            Ok(()) => {
                output.extend([done, " ", what, " for all classes\n"]);
            }
            Err(e) => {
                output.push_str(&e.message.to_string_lossy());
                output.push('\n');
                is_errored = true;
            }
        }
    }
    (output, is_errored)
}

impl MongoSchemaResetter {
    /// `MongoSchemaResetter::class`.
    pub const CLASS: &'static str = "Zenstruck\\Foundry\\Mongo\\MongoSchemaResetter";

    /// `new MongoSchemaResetter($managers)`.
    #[must_use]
    pub const fn new(managers: Vec<String>) -> Self {
        Self { managers }
    }
}

/// The document manager named `--dm={$manager}`.
fn document_manager(manager: &str) -> Result<Arc<DocumentManager>, Thrown> {
    for registry in Configuration::instance()?.persistence()?.registries()? {
        if let Ok(om) = registry.get_manager(Some(manager))
            && let Some(dm) = document_manager_of(om)
        {
            return Ok(dm);
        }
    }
    Err(Thrown::new(
        "InvalidArgumentException",
        format!("Doctrine MongoDB Manager named \"{manager}\" does not exist."),
        0,
    ))
}

impl BeforeEachTestResetter for MongoSchemaResetter {
    fn reset_before_each_test(&self) -> Result<(), Thrown> {
        for manager in &self.managers {
            let dm = document_manager(manager)?;

            // an error of the drop is ignored
            let _ = run(&dm, "Dropped", &DROP);

            let (output, is_errored) = run(&dm, "Created", &CREATE);
            if is_errored {
                return Err(Thrown::new(
                    "RuntimeException",
                    format!(
                        "Error running \"doctrine:mongodb:schema:create --dm={manager}\": {output}"
                    ),
                    0,
                ));
            }
        }
        Ok(())
    }
}
