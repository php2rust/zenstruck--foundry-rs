//! The entities of `tests/Fixture/Entity/EdgeCases/`: their constructors
//! and method bodies (their properties and mapping are recorded).
//!
//! Upstream: zenstruck/foundry tests/Fixture/Entity/EdgeCases/AccessorDirectionality/CategoryEntity.php tests/Fixture/Entity/EdgeCases/AccessorDirectionality/ItemEntity.php

use php_value::{Object, Value};
use php2rust_doctrine_orm::collection_object as collection;
use php2rust_doctrine_orm::object::{Call, invoke, method, register_method};
use php2rust_doctrine_orm::run_now::run_now;

use super::classes::{array_collection, constructor, getter, set};
use super::prop;

/// `...\EdgeCases\AccessorDirectionality\CategoryEntity`.
pub const ACCESSOR_DIRECTIONALITY_CATEGORY: &str =
    "Zenstruck\\Foundry\\Tests\\Fixture\\Entity\\EdgeCases\\AccessorDirectionality\\CategoryEntity";
/// `...\EdgeCases\AccessorDirectionality\ItemEntity`.
pub const ACCESSOR_DIRECTIONALITY_ITEM: &str =
    "Zenstruck\\Foundry\\Tests\\Fixture\\Entity\\EdgeCases\\AccessorDirectionality\\ItemEntity";

/// Declares the method bodies of the edge case entities.
pub fn register() {
    register_accessor_directionality();
}

/// `++$this->$counter`.
fn increment(this: &Object, counter: &str) {
    let count = match prop(this, counter) {
        Value::Int(count) => count,
        _ => 0,
    };
    set(this, counter, Value::Int(count + 1));
}

fn register_accessor_directionality() {
    const CATEGORY: &str = ACCESSOR_DIRECTIONALITY_CATEGORY;
    const ITEM: &str = ACCESSOR_DIRECTIONALITY_ITEM;

    constructor(CATEGORY, Vec::new(), |this, _| {
        set(this, "items", array_collection());
        Ok(())
    });
    register_method(
        CATEGORY,
        "addItem",
        method(|this, call| {
            increment(this, "adderCalls");

            let items = prop(this, "items");
            let item = call.argument(0);
            if !run_now(collection::contains(&items, &item))? {
                collection::add(&items, item.clone())?;
                if let Value::Object(item) = &item {
                    invoke(
                        item,
                        "setCategory",
                        Call::with(&[Value::Object(this.clone())]),
                    )?;
                }
            }
            Ok(Value::Null)
        }),
    );
    register_method(
        CATEGORY,
        "removeItem",
        method(|this, call| {
            let item = call.argument(0);
            if run_now(collection::remove_element(&prop(this, "items"), &item))?
                && let Value::Object(item) = &item
                && invoke(item, "getCategory", Call::default())?
                    .identical(&Value::Object(this.clone()))
            {
                invoke(item, "setCategory", Call::with(&[Value::Null]))?;
            }
            Ok(Value::Null)
        }),
    );
    getter(CATEGORY, "getItems", "items");

    getter(ITEM, "getCategory", "category");
    register_method(
        ITEM,
        "setCategory",
        method(|this, call| {
            increment(this, "setterCalls");
            set(this, "category", call.argument(0));
            Ok(Value::Null)
        }),
    );
}
