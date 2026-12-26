//! Upstream: zenstruck/foundry tests/Unit/Persistence/DoctrineEventsScopeTest.php

use std::sync::{Arc, Mutex};

use php2rs_compatibility_tools::value::Thrown;
use php2rs_zenstruck_foundry::persistence::doctrine_events_scope::{
    DisableDoctrineEvents, DoctrineEventsScope, Restorer,
};

const SOME_ENTITY: &str = "Zenstruck\\Foundry\\Tests\\Unit\\Persistence\\SomeEntity";
const OTHER_ENTITY: &str = "Zenstruck\\Foundry\\Tests\\Unit\\Persistence\\OtherEntity";
const SOME_LISTENER: &str = "Zenstruck\\Foundry\\Tests\\Unit\\Persistence\\SomeListener";
const OTHER_LISTENER: &str = "Zenstruck\\Foundry\\Tests\\Unit\\Persistence\\OtherListener";

/// `list<array{string, array<mixed>}>`.
type Calls = Vec<(String, Vec<String>)>;

/// The test case's properties.
#[derive(Default)]
struct State {
    disable_calls: Calls,
    restorations: Vec<usize>,
    attempts: usize,
}

/// The stub of `PersistenceManager::disableDoctrineEvents()` of
/// `createScope()`.
struct Stub(Arc<Mutex<State>>);

impl DisableDoctrineEvents for Stub {
    fn disable_doctrine_events(
        &self,
        entity_class: &str,
        disabled_classes: &[String],
    ) -> Result<Restorer, Thrown> {
        let index = {
            let mut state = self.0.lock().unwrap();
            state
                .disable_calls
                .push((entity_class.to_owned(), disabled_classes.to_vec()));
            state.disable_calls.len() - 1
        };
        let shared = Arc::clone(&self.0);
        Ok(Box::new(move || {
            shared.lock().unwrap().restorations.push(index);
        }))
    }
}

/// The stub of `a_failed_registration_can_be_retried()`.
struct FailingOnce(Arc<Mutex<State>>);

impl DisableDoctrineEvents for FailingOnce {
    fn disable_doctrine_events(
        &self,
        entity_class: &str,
        disabled_classes: &[String],
    ) -> Result<Restorer, Thrown> {
        {
            let mut state = self.0.lock().unwrap();
            state.attempts += 1;
            if state.attempts == 1 {
                return Err(Thrown::new("RuntimeException", "registration failed", 0));
            }

            state
                .disable_calls
                .push((entity_class.to_owned(), disabled_classes.to_vec()));
        }
        Ok(Box::new(|| {}))
    }
}

/// `setUp()` and `createScope()`.
fn create_scope() -> (DoctrineEventsScope, Arc<Mutex<State>>) {
    let state = Arc::new(Mutex::new(State::default()));
    (
        DoctrineEventsScope::new(Arc::new(Stub(Arc::clone(&state)))),
        state,
    )
}

fn classes(classes: &[&str]) -> Vec<String> {
    classes.iter().map(|class| (*class).to_owned()).collect()
}

fn call(entity: &str, disabled: &[&str]) -> (String, Vec<String>) {
    (entity.to_owned(), classes(disabled))
}

#[test]
fn it_is_open_until_closed() {
    let (scope, _) = create_scope();

    assert!(scope.is_open());

    scope.close();

    assert!(!scope.is_open());
}

#[test]
fn it_does_nothing_when_no_factory_requests_disabling() {
    let (scope, state) = create_scope();

    scope.disable(SOME_ENTITY, None).unwrap();
    scope.disable(OTHER_ENTITY, None).unwrap();
    scope.close();

    let state = state.lock().unwrap();
    assert_eq!(Calls::new(), state.disable_calls);
    assert_eq!(Vec::<usize>::new(), state.restorations);
}

#[test]
fn it_disables_immediately_and_restores_only_on_close() {
    let (scope, state) = create_scope();

    scope
        .disable(SOME_ENTITY, Some(&classes(&[SOME_LISTENER])))
        .unwrap();

    assert_eq!(
        vec![call(SOME_ENTITY, &[SOME_LISTENER])],
        state.lock().unwrap().disable_calls
    );
    assert_eq!(Vec::<usize>::new(), state.lock().unwrap().restorations);

    scope.close();

    assert_eq!(vec![0], state.lock().unwrap().restorations);
}

#[test]
fn it_accumulates_classes_across_registrations() {
    let (scope, state) = create_scope();

    scope
        .disable(SOME_ENTITY, Some(&classes(&[SOME_LISTENER])))
        .unwrap();
    scope
        .disable(OTHER_ENTITY, Some(&classes(&[OTHER_LISTENER])))
        .unwrap();
    scope.disable(SOME_ENTITY, None).unwrap();

    assert_eq!(
        vec![
            call(SOME_ENTITY, &[SOME_LISTENER]),
            call(OTHER_ENTITY, &[SOME_LISTENER, OTHER_LISTENER]),
            call(SOME_ENTITY, &[SOME_LISTENER, OTHER_LISTENER]),
        ],
        state.lock().unwrap().disable_calls,
    );
}

#[test]
fn it_restores_in_reverse_order() {
    let (scope, state) = create_scope();

    scope
        .disable(SOME_ENTITY, Some(&classes(&[SOME_LISTENER])))
        .unwrap();
    scope.disable(OTHER_ENTITY, None).unwrap();
    scope.close();

    assert_eq!(vec![1, 0], state.lock().unwrap().restorations);
}

#[test]
fn it_deduplicates_identical_registrations() {
    let (scope, state) = create_scope();

    scope
        .disable(SOME_ENTITY, Some(&classes(&[SOME_LISTENER])))
        .unwrap();
    scope
        .disable(SOME_ENTITY, Some(&classes(&[SOME_LISTENER])))
        .unwrap();
    scope.disable(SOME_ENTITY, None).unwrap();
    scope.close();

    assert_eq!(1, state.lock().unwrap().disable_calls.len());
    assert_eq!(vec![0], state.lock().unwrap().restorations);
}

#[test]
fn it_ignores_class_order_when_deduplicating() {
    let (scope, state) = create_scope();

    scope
        .disable(
            SOME_ENTITY,
            Some(&classes(&[SOME_LISTENER, OTHER_LISTENER])),
        )
        .unwrap();
    scope
        .disable(
            SOME_ENTITY,
            Some(&classes(&[OTHER_LISTENER, SOME_LISTENER])),
        )
        .unwrap();

    assert_eq!(1, state.lock().unwrap().disable_calls.len());
}

#[test]
fn an_empty_list_means_all_and_absorbs_specific_classes() {
    let (scope, state) = create_scope();

    scope
        .disable(SOME_ENTITY, Some(&classes(&[SOME_LISTENER])))
        .unwrap();
    scope.disable(OTHER_ENTITY, Some(&[])).unwrap();

    assert_eq!(
        vec![call(SOME_ENTITY, &[SOME_LISTENER]), call(OTHER_ENTITY, &[])],
        state.lock().unwrap().disable_calls,
    );
}

#[test]
fn it_closes_only_once() {
    let (scope, state) = create_scope();

    scope
        .disable(SOME_ENTITY, Some(&classes(&[SOME_LISTENER])))
        .unwrap();
    scope.close();
    scope.close();

    assert_eq!(vec![0], state.lock().unwrap().restorations);
}

#[test]
fn a_failed_registration_can_be_retried() {
    let state = Arc::new(Mutex::new(State::default()));
    let scope = DoctrineEventsScope::new(Arc::new(FailingOnce(Arc::clone(&state))));

    let e = scope
        .disable(SOME_ENTITY, Some(&classes(&[SOME_LISTENER])))
        .expect_err("exception was not thrown");
    assert_eq!("RuntimeException", e.class);

    scope
        .disable(SOME_ENTITY, Some(&classes(&[SOME_LISTENER])))
        .unwrap();

    assert_eq!(2, state.lock().unwrap().attempts);
    assert_eq!(1, state.lock().unwrap().disable_calls.len());
}
