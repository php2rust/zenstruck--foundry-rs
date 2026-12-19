//! Port of `MongoSchemaResetter`, the [`MONGO_RESETTER`] of
//! `config/mongo.php`: recreates the collections and indexes of the
//! document managers with `DoctrineMongoDBBundle`'s schema commands.
//!
//! Upstream: zenstruck/foundry src/Mongo/MongoSchemaResetter.php src/Mongo/MongoResetter.php

#![expect(
    clippy::disallowed_types,
    reason = "the kernel is a shared object (Arc), as PHP shares objects"
)]

use std::sync::Arc;

use php_value::Thrown;
use symfony_http_kernel::kernel::KernelInterface;

use crate::persistence::reset_database::resetter::BeforeEachTestResetter;
use crate::symfony_console::{application, run_command};

/// `MongoResetter::class`: the interface of the resetter services, which a
/// decorator implements too.
pub const MONGO_RESETTER: &str = "Zenstruck\\Foundry\\Mongo\\MongoResetter";

/// `Zenstruck\Foundry\Mongo\MongoSchemaResetter`.
#[derive(Debug)]
pub struct MongoSchemaResetter {
    managers: Vec<String>,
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

impl BeforeEachTestResetter for MongoSchemaResetter {
    fn reset_before_each_test(&self, kernel: &Arc<dyn KernelInterface>) -> Result<(), Thrown> {
        let mut application = application(kernel)?;

        for manager in &self.managers {
            // `catch (\Exception)`: there is nothing to drop the first time
            drop(run_command(
                &mut application,
                &format!("doctrine:mongodb:schema:drop --dm={manager}"),
                false,
            ));

            run_command(
                &mut application,
                &format!("doctrine:mongodb:schema:create --dm={manager}"),
                false,
            )?;
        }
        Ok(())
    }
}
