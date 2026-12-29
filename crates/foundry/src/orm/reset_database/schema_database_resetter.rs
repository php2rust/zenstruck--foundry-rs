//! Port of `SchemaDatabaseResetter`, with what it inherits from
//! `BaseOrmResetter`: resets the database with the schema tool.
//!
//! PHP runs Doctrine's console commands (`doctrine:schema:update
//! --force`, `doctrine:schema:drop --full-database --force`); the port
//! calls what they call, the ORM's `SchemaTool`. Before the first test, a
//! database that is not SQLite is dropped and created with the commands of
//! the bundle, `doctrine:database:drop` and `doctrine:database:create`.
//!
//! `$inFirstTest` is a static of the PHP process: one for the Rust test
//! process too.
//!
//! Upstream: zenstruck/foundry src/ORM/ResetDatabase/SchemaDatabaseResetter.php src/ORM/ResetDatabase/BaseOrmResetter.php

#![expect(
    clippy::disallowed_types,
    reason = "Doctrine's managers and connections are shared objects (Arc), as PHP shares objects"
)]

use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::{fmt, fs};

use php2rs_compatibility_tools::value::{Key, PhpArray, Thrown, Value};
use php2rs_doctrine_dbal::platforms::{PostgreSQL120Platform, PostgreSQLPlatform, SQLitePlatform};
use php2rs_doctrine_dbal::{Connection, ParameterTypes};
use php2rs_doctrine_doctrinebundle::command::create_database_doctrine_command::CreateDatabaseDoctrineCommand;
use php2rs_doctrine_doctrinebundle::command::drop_database_doctrine_command::DropDatabaseDoctrineCommand;
use php2rs_doctrine_orm::entity_manager_interface::{EntityManagerInterface, entity_manager_of};
use php2rs_doctrine_orm::exception::from_dbal;
use php2rs_doctrine_orm::run_now::run_now;
use php2rs_doctrine_orm::tools::schema_tool::SchemaTool;
use php2rs_doctrine_persistence::ManagerRegistry;
use php2rs_doctrine_persistence::mapping::AbstractClassMetadataFactory as _;
use symfony_dependency_injection::service_object::initialize_lazy_object;
use symfony_doctrine_bridge::manager_registry_object::ManagerRegistryObject;

use crate::persistence::reset_database::resetter::{
    BeforeEachTestResetter, BeforeFirstTestResetter,
};
use crate::symfony_console::run_command;

/// The query that closes the other connections to a PostgreSQL database.
const TERMINATE_BACKENDS: &str = "SELECT pid, pg_terminate_backend(pid) FROM pg_stat_activity WHERE datname = current_database() AND pid <> pg_backend_pid()";

/// `BaseOrmResetter::$inFirstTest`.
static IN_FIRST_TEST: AtomicBool = AtomicBool::new(true);

/// `Zenstruck\Foundry\ORM\ResetDatabase\SchemaDatabaseResetter`.
pub struct SchemaDatabaseResetter {
    registry: Value,
    managers: Vec<String>,
    connections: Vec<String>,
}

impl fmt::Debug for SchemaDatabaseResetter {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SchemaDatabaseResetter")
            .field("managers", &self.managers)
            .field("connections", &self.connections)
            .finish_non_exhaustive()
    }
}

impl SchemaDatabaseResetter {
    /// `SchemaDatabaseResetter::class`.
    pub const CLASS: &'static str =
        "Zenstruck\\Foundry\\ORM\\ResetDatabase\\SchemaDatabaseResetter";

    /// `new SchemaDatabaseResetter($registry, $managers, $connections)`.
    #[must_use]
    pub const fn new(registry: Value, managers: Vec<String>, connections: Vec<String>) -> Self {
        Self {
            registry,
            managers,
            connections,
        }
    }

    fn registry(&self) -> Result<Arc<dyn ManagerRegistry>, Thrown> {
        let registry = initialize_lazy_object(&self.registry)
            .map_err(|e| Thrown::new(e.class(), e.message(), e.code()))?;
        ManagerRegistryObject::of(&registry).ok_or_else(|| {
            Thrown::new(
                "TypeError",
                format!(
                    "Zenstruck\\Foundry\\ORM\\ResetDatabase\\BaseOrmResetter::__construct(): Argument #1 ($registry) must be of type Doctrine\\Bundle\\DoctrineBundle\\Registry, {} given",
                    registry.debug_type()
                ),
                0,
            )
        })
    }

    /// `dropAndResetDatabase($application)`.
    fn drop_and_reset_database(&self) -> Result<(), Thrown> {
        let registry = self.registry()?;
        for connection_name in &self.connections {
            let connection = registry
                .get_connection(Some(connection_name))?
                .downcast::<Connection>()
                .map_err(|_| {
                    Thrown::new(
                        "TypeError",
                        format!("The connection \"{connection_name}\" is not a Doctrine\\DBAL\\Connection"),
                        0,
                    )
                })?;
            let database_platform = run_now(async {
                connection
                    .get_database_platform()
                    .await
                    .map(|platform| platform.class().to_owned())
                    .map_err(|e| from_dbal(&e))
            })?;

            if database_platform == SQLitePlatform::CLASS {
                // we don't need to create the sqlite database - it's created when the schema is created
                // let's only drop the .db file
                let db_path = connection
                    .get_params()
                    .get(&Key::from("path"))
                    .and_then(Value::to_php_string)
                    .map(|path| path.to_string_lossy().into_owned())
                    .filter(|path| !path.is_empty());

                if let Some(db_path) = db_path
                    && Path::new(&db_path).exists()
                {
                    fs::write(&db_path, b"").map_err(|e| {
                        Thrown::new(
                            "ErrorException",
                            format!("file_put_contents({db_path}): Failed to open stream: {e}"),
                            0,
                        )
                    })?;
                }

                continue;
            }

            if [PostgreSQLPlatform::CLASS, PostgreSQL120Platform::CLASS]
                .contains(&database_platform.as_str())
            {
                // let's drop all connections to the database to be able to drop it
                // (`dbal:run-sql`, which can fail)
                let _can_fail = run_now(async {
                    Ok(connection
                        .fetch_all_associative(
                            TERMINATE_BACKENDS,
                            &PhpArray::new(),
                            &ParameterTypes::new(),
                        )
                        .await
                        .map(drop))
                })?;
            }

            run_command(
                DropDatabaseDoctrineCommand::command(Arc::clone(&registry)),
                &format!(
                    "doctrine:database:drop --connection={connection_name} --force --if-exists"
                ),
            )?;
            run_command(
                CreateDatabaseDoctrineCommand::command(Arc::clone(&registry)),
                &format!("doctrine:database:create --connection={connection_name}"),
            )?;
        }
        Ok(())
    }

    /// `createSchema($application)`: `doctrine:schema:update --force`
    /// for each manager.
    fn create_schema(&self) -> Result<(), Thrown> {
        let registry = self.registry()?;
        for manager in &self.managers {
            let em = entity_manager(&*registry, manager)?;
            let metadatas = em.get_metadata_factory().get_all_metadata()?;
            if metadatas.is_empty() {
                continue;
            }
            run_now(SchemaTool::new(&em).update_schema(&metadatas))?;
        }
        Ok(())
    }

    /// `dropSchema($application)`: `doctrine:schema:drop --force
    /// --full-database` for each manager.
    fn drop_schema(&self) -> Result<(), Thrown> {
        let registry = self.registry()?;
        for manager in &self.managers {
            let em = entity_manager(&*registry, manager)?;
            run_now(SchemaTool::new(&em).drop_database())?;
        }
        Ok(())
    }
}

/// The entity manager named `--em={$manager}`.
fn entity_manager(
    registry: &dyn ManagerRegistry,
    manager: &str,
) -> Result<Arc<dyn EntityManagerInterface>, Thrown> {
    let om = registry.get_manager(Some(manager))?;
    entity_manager_of(om).ok_or_else(|| {
        Thrown::new(
            "InvalidArgumentException",
            format!(
                "The object manager \"{manager}\" is not a Doctrine\\ORM\\EntityManagerInterface"
            ),
            0,
        )
    })
}

impl BeforeFirstTestResetter for SchemaDatabaseResetter {
    fn reset_before_first_test(&self) -> Result<(), Thrown> {
        self.drop_and_reset_database()?;
        self.create_schema()
    }
}

impl BeforeEachTestResetter for SchemaDatabaseResetter {
    fn reset_before_each_test(&self) -> Result<(), Thrown> {
        if IN_FIRST_TEST.swap(false, Ordering::SeqCst) {
            return Ok(());
        }

        self.drop_schema()?;
        self.create_schema()
    }
}
