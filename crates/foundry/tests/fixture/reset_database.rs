//! The services of the reset-database suite's kernel.
//!
//! Upstream: zenstruck/foundry tests/Fixture/ResetDatabase/DoctrineMiddleware.php tests/Fixture/ResetDatabase/OrmResetterDecorator.php tests/Fixture/ResetDatabase/MongoResetterDecorator.php

#![expect(
    clippy::disallowed_types,
    reason = "drivers and resetters are shared services (Arc)"
)]

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

use foundry::persistence::reset_database::resetter::{
    BeforeEachTestResetter, BeforeFirstTestResetter,
};
use foundry::services::ResetterService;
use php_value::Thrown;
use php2rust_doctrine_dbal::driver::Driver;
use php2rust_doctrine_dbal::driver::middleware::Middleware;
use symfony_http_kernel::kernel::KernelInterface;

/// `DoctrineMiddleware::class`.
pub const DOCTRINE_MIDDLEWARE: &str =
    "Zenstruck\\Foundry\\Tests\\Fixture\\ResetDatabase\\DoctrineMiddleware";

/// How many drivers [`DoctrineMiddleware`] wrapped: a middleware object
/// does not tell its class.
pub static WRAPPED_DRIVERS: AtomicUsize = AtomicUsize::new(0);

/// `final class DoctrineMiddleware implements Middleware` (its kernel is
/// only written).
pub struct DoctrineMiddleware;

impl Middleware for DoctrineMiddleware {
    fn wrap(&self, driver: Arc<dyn Driver>) -> Arc<dyn Driver> {
        WRAPPED_DRIVERS.fetch_add(1, Ordering::SeqCst);
        driver
    }
}

/// `OrmResetterDecorator::class`.
pub const ORM_RESETTER_DECORATOR: &str =
    "Zenstruck\\Foundry\\Tests\\Fixture\\ResetDatabase\\OrmResetterDecorator";

/// `OrmResetterDecorator::$calledBeforeFirstTest`.
pub static CALLED_BEFORE_FIRST_TEST: AtomicBool = AtomicBool::new(false);

/// `OrmResetterDecorator::$calledBeforeEachTest`.
pub static CALLED_BEFORE_EACH_TEST: AtomicBool = AtomicBool::new(false);

/// `#[AsDecorator(OrmResetter::class)] final class OrmResetterDecorator
/// implements OrmResetter`.
pub struct OrmResetterDecorator {
    decorated: ResetterService,
}

impl OrmResetterDecorator {
    /// `new OrmResetterDecorator($decorated)`, as a service.
    pub fn service(decorated: ResetterService) -> ResetterService {
        let decorator = Arc::new(Self { decorated });
        ResetterService {
            before_first_test: Some(Arc::clone(&decorator) as Arc<dyn BeforeFirstTestResetter>),
            before_each_test: Some(decorator as Arc<dyn BeforeEachTestResetter>),
        }
    }

    /// `OrmResetterDecorator::reset()`.
    pub fn reset() {
        CALLED_BEFORE_FIRST_TEST.store(false, Ordering::SeqCst);
        CALLED_BEFORE_EACH_TEST.store(false, Ordering::SeqCst);
    }
}

impl BeforeFirstTestResetter for OrmResetterDecorator {
    fn reset_before_first_test(&self, kernel: &Arc<dyn KernelInterface>) -> Result<(), Thrown> {
        CALLED_BEFORE_FIRST_TEST.store(true, Ordering::SeqCst);

        self.decorated
            .before_first_test
            .as_ref()
            .map_or(Ok(()), |decorated| {
                decorated.reset_before_first_test(kernel)
            })
    }
}

impl BeforeEachTestResetter for OrmResetterDecorator {
    fn reset_before_each_test(&self, kernel: &Arc<dyn KernelInterface>) -> Result<(), Thrown> {
        CALLED_BEFORE_EACH_TEST.store(true, Ordering::SeqCst);

        self.decorated
            .before_each_test
            .as_ref()
            .map_or(Ok(()), |decorated| decorated.reset_before_each_test(kernel))
    }
}

/// `MongoResetterDecorator::class`.
pub const MONGO_RESETTER_DECORATOR: &str =
    "Zenstruck\\Foundry\\Tests\\Fixture\\ResetDatabase\\MongoResetterDecorator";

/// `MongoResetterDecorator::$calledBeforeEachTest`.
pub static MONGO_CALLED_BEFORE_EACH_TEST: AtomicBool = AtomicBool::new(false);

/// `#[AsDecorator(MongoResetter::class)] final class MongoResetterDecorator
/// implements MongoResetter`.
pub struct MongoResetterDecorator {
    decorated: ResetterService,
}

impl MongoResetterDecorator {
    /// `new MongoResetterDecorator($decorated)`, as a service.
    pub fn service(decorated: ResetterService) -> ResetterService {
        ResetterService {
            before_first_test: None,
            before_each_test: Some(Arc::new(Self { decorated })),
        }
    }
}

impl BeforeEachTestResetter for MongoResetterDecorator {
    fn reset_before_each_test(&self, kernel: &Arc<dyn KernelInterface>) -> Result<(), Thrown> {
        MONGO_CALLED_BEFORE_EACH_TEST.store(true, Ordering::SeqCst);

        self.decorated
            .before_each_test
            .as_ref()
            .map_or(Ok(()), |decorated| decorated.reset_before_each_test(kernel))
    }
}
