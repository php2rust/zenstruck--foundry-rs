//! Upstream: zenstruck/foundry tests/Unit/Persistence/OrmTransactionalTest.php

use std::sync::{Arc, Mutex};

use php2rs_compatibility_tools::value::{Thrown, Value};
use php2rs_zenstruck_foundry::orm::orm_v3_persistence_strategy::{
    TransactionalConnection, transactional_on,
};

/// `createMock(Connection::class)`: counts its calls, and throws what the
/// test configures.
#[derive(Default)]
struct Connection {
    begins: Mutex<usize>,
    commits: Mutex<usize>,
    roll_backs: Mutex<usize>,
    commit_throws: Option<Thrown>,
    roll_back_throws: Option<Thrown>,
}

impl TransactionalConnection for Connection {
    fn begin_transaction(&self) -> Result<(), Thrown> {
        *self.begins.lock().unwrap() += 1;
        Ok(())
    }

    fn commit(&self) -> Result<(), Thrown> {
        *self.commits.lock().unwrap() += 1;
        self.commit_throws.clone().map_or(Ok(()), Err)
    }

    fn roll_back(&self) -> Result<(), Thrown> {
        *self.roll_backs.lock().unwrap() += 1;
        self.roll_back_throws.clone().map_or(Ok(()), Err)
    }
}

impl Connection {
    /// The expectations of `connection($commits, $rollBacks)`.
    fn verify(&self, commits: usize, roll_backs: Option<usize>) {
        assert_eq!(1, *self.begins.lock().unwrap(), "beginTransaction() once");
        assert_eq!(commits, *self.commits.lock().unwrap(), "commit()");
        if let Some(roll_backs) = roll_backs {
            assert_eq!(roll_backs, *self.roll_backs.lock().unwrap(), "rollBack()");
        }
    }
}

/// `strategy(...$connections)`: the connections of its managers.
fn strategy(connections: &[&Arc<Connection>]) -> Vec<Arc<dyn TransactionalConnection>> {
    connections
        .iter()
        .map(|connection| Arc::clone(*connection) as Arc<dyn TransactionalConnection>)
        .collect()
}

#[test]
fn it_commits_each_connection_once() {
    let shared = Arc::new(Connection::default());
    let other = Arc::new(Connection::default());

    let strategy = strategy(&[&shared, &shared, &other]);

    assert_eq!(
        Value::from("result"),
        transactional_on(&strategy, &mut || Ok(Value::from("result"))).unwrap()
    );
    shared.verify(1, None);
    other.verify(1, None);
}

#[test]
fn it_rolls_back_when_the_callback_fails() {
    let connection = Arc::new(Connection::default());

    let e = transactional_on(&strategy(&[&connection]), &mut || {
        Err(Thrown::new("RuntimeException", "story failed", 0))
    })
    .unwrap_err();

    assert_eq!(Thrown::new("RuntimeException", "story failed", 0), e);
    connection.verify(0, Some(1));
}

#[test]
fn it_keeps_the_original_error_when_the_rollback_fails() {
    let connection = Arc::new(Connection {
        roll_back_throws: Some(Thrown::new("LogicException", "rollback failed", 0)),
        ..Connection::default()
    });

    let e = transactional_on(&strategy(&[&connection]), &mut || {
        Err(Thrown::new("RuntimeException", "story failed", 0))
    })
    .expect_err("The rollback error should have been thrown.");

    assert_eq!("LogicException", e.class);
    assert_eq!("rollback failed", e.message.to_string_lossy());
    assert_eq!(
        Some("story failed".to_owned()),
        e.previous
            .map(|previous| previous.message.to_string_lossy().into_owned())
    );
    connection.verify(0, None);
}

#[test]
fn it_only_rolls_back_the_transactions_it_still_has_open() {
    // both connections are already in an outer transaction (eg: DAMA), so they stay
    // active once their own level is committed
    let committed = Arc::new(Connection::default());
    let failing = Arc::new(Connection {
        commit_throws: Some(Thrown::new("RuntimeException", "commit failed", 0)),
        ..Connection::default()
    });

    let e = transactional_on(&strategy(&[&committed, &failing]), &mut || {
        Ok(Value::from("result"))
    })
    .unwrap_err();

    assert_eq!(Thrown::new("RuntimeException", "commit failed", 0), e);
    committed.verify(1, Some(0));
    failing.verify(1, Some(1));
}
