//! Upstream: zenstruck/foundry tests/Integration/ORM/CascadePersistPermutationsTest.php tests/Fixture/DoctrineCascadeRelationship/ChangesEntityRelationshipCascadePersist.php
//!
//! `#[UsingRelationships(Contact::class, ['category'])]` gives one data
//! set without DAMA's test bundle
//! (`DoctrineCascadeRelationshipMetadata::allCombinations()`): the first
//! relationship, not cascading.

use rstest::rstest;

use super::edge_case::entity_manager;
use crate::integration::persistence::generic_factory_test_case::ok;
use crate::kernel::CASCADE_LISTENER;
use crate::kernel::foundry_test::{KernelTest, Traits};
use crate::kernel::services::{DoctrineCascadeRelationshipMetadata, with_metadata};

const CONTACT: &str = "Zenstruck\\Foundry\\Tests\\Fixture\\Entity\\Contact";
const CATEGORY: &str = "Zenstruck\\Foundry\\Tests\\Fixture\\Entity\\Category";

/// `CascadePersistPermutationsTest` (`use
/// ChangesEntityRelationshipCascadePersist;`): Foundry booted only to
/// reach the entity manager.
fn test() -> KernelTest {
    let test = KernelTest::new(
        "Zenstruck\\Foundry\\Tests\\Integration\\ORM\\CascadePersistPermutationsTest",
        Traits::None,
    );
    test.boot_foundry();
    test
}

/// `cascadeRelationshipsCombinations()`'s only combination.
fn cascade_persist_combination() -> Vec<DoctrineCascadeRelationshipMetadata> {
    let em = entity_manager();
    let metadata = ok(em.get_class_metadata(CONTACT));
    let association = ok(metadata.read().get_association_mapping("category").cloned());
    vec![DoctrineCascadeRelationshipMetadata {
        class: association.source_entity,
        field: association.field_name,
        cascade: false,
        orphan_removal: false,
    }]
}

/// `self::cascadeOf($class, $field)`: cascade persist, orphan removal.
fn cascade_of(class: &str, field: &str) -> (bool, bool) {
    let em = entity_manager();
    let metadata = ok(em.get_class_metadata(class));
    let mapping = ok(metadata.read().get_association_mapping(field).cloned());
    (mapping.is_cascade_persist(), mapping.orphan_removal)
}

/// A test on the combination: the data provider's kernel, then
/// `setUpCascadePersistMetadata()` on the test's and
/// `assertCascadeIsApplied()`.
fn assert_cascade_is_applied() {
    let test = test();
    let combination = cascade_persist_combination();
    test.ensure_kernel_shutdown();

    with_metadata(&test.get(CASCADE_LISTENER), combination.clone()).expect("withMetadata()");

    assert_ne!(combination, []);
    for metadatum in combination {
        assert_eq!(
            (metadatum.cascade, metadatum.orphan_removal),
            cascade_of(&metadatum.class, &metadatum.field)
        );
    }
    drop(test);
}

#[test]
fn it_applies_the_cascade_of_the_permutation() {
    assert_cascade_is_applied();
}

#[rstest]
#[case::foo("foo")]
#[case::bar("bar")]
fn it_crosses_the_permutations_with_a_data_provider(#[case] name: &str) {
    assert!(["foo", "bar"].contains(&name));
    assert_cascade_is_applied();
}

#[test]
fn it_restores_the_mapping_of_the_fixtures() {
    let _test = test();

    assert_eq!((false, false), cascade_of(CATEGORY, "contacts"));
}
