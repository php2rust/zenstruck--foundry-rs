//! `tests/Integration/Attribute/WithStory/`.
//!
//! Upstream: none

mod with_story_on_class_test;
mod with_story_on_method_test;
mod with_story_on_parent_class_test;

use foundry::story::StoryClass;
use php_value::Value;

use crate::fixture::factories::GenericEntityFactory;
use crate::fixture::{call, new, object};
use crate::integration::orm::edge_case;
use crate::integration::persistence::generic_factory_test_case::ok;

/// `GenericEntityFactory::assert()->count($count)`.
#[track_caller]
fn assert_count(count: i64) {
    edge_case::assert_count(&new::<GenericEntityFactory>(), count);
}

/// `$story::foo()->getProp1()`.
fn foo_prop1(story: StoryClass) -> Value {
    call(&object(&ok(story.get("foo"))), "getProp1", &[])
}
