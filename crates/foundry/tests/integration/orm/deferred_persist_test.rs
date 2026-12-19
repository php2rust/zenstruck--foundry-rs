//! Upstream: zenstruck/foundry tests/Integration/ORM/DeferredPersistTest.php

#![expect(
    clippy::disallowed_types,
    reason = "hooks and listeners share their state with the test (Arc)"
)]

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use foundry::factory::Attributes;
use foundry::persistence::persistent_object_factory::PRIORITY_SCHEDULE_FOR_INSERT;
use php_value::{PhpArray, Thrown, Value, php_array};
use php2rust_doctrine_event_manager::{
    EventArgs, EventListener, EventListenerRegistry as _, ListenerError, undefined_method,
};
use php2rust_doctrine_orm::object::construct;
use php2rust_doctrine_orm::run_now::run_now;
use php2rust_doctrine_orm::{collection_object as collection, events};

use super::edge_case::{
    assert_collection_count, assert_count, create, entity_manager, factory, int, many, with,
};
use crate::fixture::edge_cases::edge_case;
use crate::fixture::{call, entity, object, objects, prop, s};
use crate::integration::persistence::generic_factory_test_case::ok;
use crate::kernel::foundry_test::{KernelTest, Traits};

/// `CascadePersistChain\ChainA`.
const CHAIN_A: &str = edge_case!("CascadePersistChain\\ChainA");
/// `CascadePersistChain\ChainB`.
const CHAIN_B: &str = edge_case!("CascadePersistChain\\ChainB");
/// `CascadePersistChain\ChainC`.
const CHAIN_C: &str = edge_case!("CascadePersistChain\\ChainC");
/// `OrphanRemoval\ParentEntity`.
const ORPHAN_REMOVAL_PARENT: &str = edge_case!("OrphanRemoval\\ParentEntity");
/// `OrphanRemoval\ChildEntity`.
const ORPHAN_REMOVAL_CHILD: &str = edge_case!("OrphanRemoval\\ChildEntity");

/// `DeferredPersistTest` (`use Factories, RequiresORM, ResetDatabase;`).
fn test() -> KernelTest {
    KernelTest::new(
        "Zenstruck\\Foundry\\Tests\\Integration\\ORM\\DeferredPersistTest",
        Traits::FactoriesAndResetDatabase,
    )
}

/// `$collection->first()`.
fn first(collection: &Value) -> Value {
    ok(run_now(collection::first(collection)))
}

#[test]
fn pre_persist_can_access_populated_one_to_many_collection() {
    let _test = test();
    let a_factory = factory(CHAIN_A);
    let b_factory = factory(CHAIN_B);
    let c_factory = factory(CHAIN_C);

    let a = create(
        &a_factory,
        php_array![
            "bs" => many(&with(&b_factory, php_array!["cs" => many(&c_factory, 1)]), 1),
        ],
    );

    assert_count(&a_factory, 1);
    assert_count(&b_factory, 1);
    assert_count(&c_factory, 1);

    assert_eq!(1, int(&a, "bsCountAtPrePersist"));

    let b = object(&first(&call(&a, "getBs", &[])));
    assert_eq!(Value::Bool(true), prop(&b, "hasAAtPrePersist"));
    assert_eq!(1, int(&b, "csCountAtPrePersist"));

    let c = object(&first(&call(&b, "getCs", &[])));
    assert_eq!(Value::Bool(true), prop(&c, "hasBAtPrePersist"));
}

#[test]
fn pre_persist_sees_populated_collections_when_created_from_child_side() {
    let _test = test();
    let a_factory = factory(CHAIN_A);
    let b_factory = factory(CHAIN_B);
    let c_factory = factory(CHAIN_C);

    let c = create(
        &c_factory,
        php_array!["b" => with(&b_factory, php_array!["a" => a_factory.value()]).value()],
    );

    let b = object(&call(&c, "getB", &[]));
    let a = object(&call(&b, "getA", &[]));

    assert_eq!(Value::Bool(true), prop(&c, "hasBAtPrePersist"));
    assert_eq!(Value::Bool(true), prop(&b, "hasAAtPrePersist"));
    assert_eq!(1, int(&b, "csCountAtPrePersist"));
    assert_eq!(1, int(&a, "bsCountAtPrePersist"));
}

#[test]
fn pre_persist_sees_populated_collection_with_unpersisted_parent_instance() {
    let _test = test();
    let b_factory = factory(CHAIN_B);

    let a = ok(construct(CHAIN_A, &[]));
    let b = create(&b_factory, php_array!["a" => Value::Object(a.clone())]);

    assert_eq!(Value::Bool(true), prop(&b, "hasAAtPrePersist"));
    assert_eq!(1, int(&a, "bsCountAtPrePersist"));
}

#[test]
fn pre_persist_sees_children_when_child_constructor_requires_parent_with_cascade() {
    let _test = test();
    let parent_factory = factory(edge_case!("CascadeCtorRequiredParent\\ParentEntity"));
    let child_factory = factory(edge_case!("CascadeCtorRequiredParent\\ChildEntity"));

    let parent = create(
        &parent_factory,
        php_array!["children" => many(&child_factory, 2)],
    );

    assert_eq!(2, int(&parent, "childrenCountAtPrePersist"));
    assert_count(&parent_factory, 1);
    assert_count(&child_factory, 2);
}

#[test]
fn pre_persist_sees_child_when_created_from_child_side_with_cascade() {
    let _test = test();
    let parent_factory = factory(edge_case!("CascadeCtorRequiredParent\\ParentEntity"));
    let child_factory = factory(edge_case!("CascadeCtorRequiredParent\\ChildEntity"));

    let child = create(
        &child_factory,
        php_array!["parent" => parent_factory.value()],
    );

    assert_eq!(
        1,
        int(
            &object(&prop(&child, "parent")),
            "childrenCountAtPrePersist"
        )
    );
    assert_count(&child_factory, 1);
}

/// See <https://github.com/zenstruck/foundry/pull/1134#issuecomment-5021148915>.
#[test]
fn lifecycle_state_of_nested_objects_is_visible_below_schedule_for_insert_priority() {
    let _test = test();
    let a_factory = factory(CHAIN_A);
    let b_factory = factory(CHAIN_B);
    let c_factory = factory(CHAIN_C);

    let has_a_at_default_priority = Arc::new(Mutex::new(Value::Null));
    let state_after_insert = Arc::new(Mutex::new((Value::Null, Value::Null)));

    let default_priority = Arc::clone(&has_a_at_default_priority);
    let after_insert = Arc::clone(&state_after_insert);
    let c_factory = c_factory
        .after_instantiate(
            Arc::new(move |c, _, _| {
                let b = object(&call(c, "getB", &[]));
                *default_priority.lock().expect("lock") = prop(&b, "hasAAtPrePersist");
                Ok(())
            }),
            0,
        )
        .after_instantiate(
            Arc::new(move |c, _, _| {
                let b = object(&call(c, "getB", &[]));
                let a = object(&call(&b, "getA", &[]));
                *after_insert.lock().expect("lock") = (
                    prop(&b, "hasAAtPrePersist"),
                    prop(&a, "bsCountAtPrePersist"),
                );
                Ok(())
            }),
            PRIORITY_SCHEDULE_FOR_INSERT - 1,
        );
    create(
        &c_factory,
        php_array!["b" => with(&b_factory, php_array!["a" => a_factory.value()]).value()],
    );

    assert_eq!(
        Value::Bool(false),
        *has_a_at_default_priority.lock().expect("lock")
    );
    assert_eq!(
        (Value::Bool(true), Value::Int(1)),
        *state_after_insert.lock().expect("lock")
    );
}

#[test]
fn lifecycle_state_of_collection_items_is_visible_below_schedule_for_insert_priority() {
    let _test = test();
    let a_factory = factory(CHAIN_A);
    let b_factory = factory(CHAIN_B);

    let has_a_at_pre_persist = Arc::new(Mutex::new(Value::Null));

    let seen = Arc::clone(&has_a_at_pre_persist);
    let a_factory = a_factory.after_instantiate(
        Arc::new(move |a, _, _| {
            if let Value::Object(b) = first(&call(a, "getBs", &[])) {
                *seen.lock().expect("lock") = prop(&b, "hasAAtPrePersist");
            }
            Ok(())
        }),
        PRIORITY_SCHEDULE_FOR_INSERT - 1,
    );
    create(&a_factory, php_array!["bs" => many(&b_factory, 1)]);

    assert_eq!(
        Value::Bool(true),
        *has_a_at_pre_persist.lock().expect("lock")
    );
}

#[test]
fn refreshing_managed_attribute_does_not_fire_lifecycle_events_on_scheduled_objects() {
    let _test = test();
    let parent_factory = factory(edge_case!("SharedManagedParent\\ParentEntity"));
    let child_factory = factory(edge_case!("SharedManagedParent\\ChildEntity"));
    let root_factory = factory(edge_case!("SharedManagedParent\\RootEntity"));

    // a flushed, managed entity, shared by the two children created below
    let parent = create(&parent_factory, PhpArray::new());

    // both children are scheduled until the root create completes; normalizing the second
    // child's "parent" attribute must not fire prePersist on the first (still scheduled) one
    let root = create(
        &root_factory,
        php_array![
            "items" => many(
                &with(&child_factory, php_array!["parent" => Value::Object(parent)]),
                2,
            ),
        ],
    );

    let items = call(&root, "getItems", &[]);
    assert_collection_count(2, &items);

    for item in objects(&ok(run_now(collection::get_values(&items)))) {
        assert_eq!(1, int(&item, "prePersistCount"));
    }
}

#[test]
fn orphan_removal_does_not_delete_children_on_subsequent_flushes() {
    let _test = test();
    let parent_factory = factory(ORPHAN_REMOVAL_PARENT);
    let child_factory = factory(ORPHAN_REMOVAL_CHILD);

    let parent = create(
        &parent_factory,
        php_array!["children" => many(&child_factory, 2)],
    );

    assert_eq!(2, int(&parent, "childrenCount"));
    assert_count(&child_factory, 2);

    entity(&parent).set("name", s("updated"));
    ok(entity_manager().as_object_manager().flush());

    assert_count(&child_factory, 2);
    assert_eq!(2, int(&parent, "childrenCount"));
}

/// The anonymous class of `only_one_flush_per_root_create()`.
#[derive(Debug, Default)]
struct FlushListener {
    flushes: AtomicUsize,
}

impl EventListener for FlushListener {
    fn call(&self, event_name: &str, _event_args: &dyn EventArgs) -> Result<(), ListenerError> {
        if event_name != events::POST_FLUSH {
            return Err(undefined_method("class@anonymous", event_name));
        }
        self.flushes.fetch_add(1, Ordering::Relaxed);
        Ok(())
    }
}

#[test]
fn only_one_flush_per_root_create() {
    let _test = test();
    let a_factory = factory(CHAIN_A);
    let b_factory = factory(CHAIN_B);
    let c_factory = factory(CHAIN_C);

    let em = entity_manager();
    let listener = Arc::new(FlushListener::default());
    let registered: Arc<dyn EventListener> = listener.clone();
    em.with_event_manager(|event_manager| {
        event_manager.add_event_listener(&[events::POST_FLUSH], Arc::clone(&registered));
    });

    let created = c_factory.create(Attributes::Array(
        php_array!["b" => with(&b_factory, php_array!["a" => a_factory.value()]).value()],
    ));
    em.with_event_manager(|event_manager| {
        event_manager.remove_event_listener(&[events::POST_FLUSH], &registered);
    });
    ok(created);

    assert_eq!(1, listener.flushes.load(Ordering::Relaxed));
}

/// `throw new \RuntimeException('boom')`.
fn boom() -> Thrown {
    Thrown::new("RuntimeException", "boom", 0)
}

#[test]
fn a_failing_create_does_not_leak_scheduled_objects_into_the_next_one() {
    let _test = test();
    let a_factory = factory(CHAIN_A);
    let b_factory = factory(CHAIN_B);

    let e = a_factory
        .after_instantiate(Arc::new(|_, _, _| Err(boom())), 0)
        .create(Attributes::Array(php_array!["bs" => many(&b_factory, 2)]))
        .expect_err("create() should have thrown");
    assert_eq!("RuntimeException", e.class);

    create(&factory(ORPHAN_REMOVAL_PARENT), PhpArray::new());

    assert_count(&a_factory, 0);
    assert_count(&b_factory, 0);
}

#[test]
fn a_failing_item_in_a_flush_once_batch_does_not_leak_scheduled_objects() {
    let _test = test();
    let parent_factory = factory(ORPHAN_REMOVAL_PARENT);
    let count = AtomicUsize::new(0);

    let failing = parent_factory.after_instantiate(
        Arc::new(move |_, _, _| {
            if count.fetch_add(1, Ordering::Relaxed) + 1 == 2 {
                return Err(boom());
            }
            Ok(())
        }),
        0,
    );
    let e = ok(failing.many(3))
        .create(Attributes::default())
        .expect_err("create() should have thrown");
    assert_eq!("RuntimeException", e.class);

    create(&factory(ORPHAN_REMOVAL_CHILD), PhpArray::new());

    assert_count(&parent_factory, 0);
}
