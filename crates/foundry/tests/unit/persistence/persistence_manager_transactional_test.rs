//! Upstream: zenstruck/foundry tests/Unit/Persistence/PersistenceManagerTransactionalTest.php

use std::sync::{Arc, Mutex};
use std::thread::panicking;

use php2rs_compatibility_tools::value::{Object, PhpArray, Thrown, Value};
use php2rs_doctrine_persistence::ManagerRegistry;
use php2rs_zenstruck_foundry::persistence::persistence_manager::PersistenceManager;
use php2rs_zenstruck_foundry::persistence::persistence_strategy::PersistenceStrategy;
use php2rs_zenstruck_foundry::persistence::reset_database::reset_database_manager::ResetDatabaseManager;

type Log = Arc<Mutex<Vec<String>>>;

/// `createMock(PersistenceStrategy::class)` whose `transactional()` logs
/// around the callback; it expects one call.
struct Strategy {
    name: &'static str,
    log: Log,
    calls: Mutex<usize>,
}

impl Drop for Strategy {
    fn drop(&mut self) {
        if !panicking() {
            assert_eq!(1, *self.calls.lock().unwrap(), "transactional() once");
        }
    }
}

/// The methods the test does not configure: a mock returns null.
fn unconfigured() -> Thrown {
    Thrown::new("LogicException", "not configured", 0)
}

impl PersistenceStrategy for Strategy {
    fn registry(&self) -> Result<Arc<dyn ManagerRegistry>, Thrown> {
        Err(unconfigured())
    }

    fn contains(&self, _object: &Object) -> Result<bool, Thrown> {
        Err(unconfigured())
    }

    fn get_identifier_values(&self, _object: &Object) -> Result<PhpArray, Thrown> {
        Err(unconfigured())
    }

    fn is_embeddable(&self, _object: &Object) -> Result<bool, Thrown> {
        Err(unconfigured())
    }

    fn embeddable_properties_for(
        &self,
        _object: &Object,
        _owner: &str,
    ) -> Result<Option<PhpArray>, Thrown> {
        Err(unconfigured())
    }

    fn is_scheduled_for_insert(&self, _object: &Object) -> Result<bool, Thrown> {
        Err(unconfigured())
    }

    fn transactional(
        &self,
        callback: &mut dyn FnMut() -> Result<Value, Thrown>,
    ) -> Result<Value, Thrown> {
        *self.calls.lock().unwrap() += 1;
        self.log
            .lock()
            .unwrap()
            .push(format!("begin {}", self.name));
        let result = callback()?;
        self.log.lock().unwrap().push(format!("end {}", self.name));

        Ok(result)
    }
}

fn strategy(name: &'static str, log: &Log) -> Arc<dyn PersistenceStrategy> {
    Arc::new(Strategy {
        name,
        log: Arc::clone(log),
        calls: Mutex::new(0),
    })
}

#[test]
fn it_runs_the_callback_once_inside_the_transaction_of_every_strategy() {
    let log: Log = Arc::default();

    let strategies = vec![strategy("orm", &log), strategy("mongo", &log)];
    let manager = PersistenceManager::new(
        Box::new(move || Ok(strategies.clone())),
        Arc::new(ResetDatabaseManager::new(
            Box::new(|| Ok(Vec::new())),
            Box::new(|| Ok(Vec::new())),
        )),
    );

    let callback_log = Arc::clone(&log);
    let result = manager
        .transactional(&mut || {
            callback_log.lock().unwrap().push("callback".to_owned());

            Ok(Value::from("result"))
        })
        .unwrap();

    assert_eq!(Value::from("result"), result);
    assert_eq!(
        vec![
            "begin mongo",
            "begin orm",
            "callback",
            "end orm",
            "end mongo"
        ],
        *log.lock().unwrap()
    );
}
