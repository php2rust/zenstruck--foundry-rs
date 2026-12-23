//! How `make:factory` describes, completes and generates a factory.
//!
//! Upstream: none

pub mod abstract_default_property_guesser;
pub mod abstract_doctrine_default_properties_guesser;
pub mod default_properties_guesser;
pub mod doctrine_scalar_fields_default_properties_guesser;
pub mod exception;
pub mod factory_candidates_classes_extractor;
pub mod factory_class_map;
pub mod factory_generator;
pub mod factory_template;
pub mod make_factory_data;
pub mod make_factory_php_doc_method;
pub mod make_factory_query;
pub mod no_persistence_objects_auto_completer;
pub mod object_default_properties_guesser;
pub mod odm_default_properties_guesser;
pub mod orm_default_properties_guesser;
