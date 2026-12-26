//! The fixture classes, as PHP's reflection describes them, in the class
//! table (`symfony_type_info::class_table`) that the maker commands read.
//!
//! Upstream: none

use std::fs;
use std::sync::{LazyLock, Once};

use php2rs_compatibility_tools::value::Value;
use php2rs_compatibility_tools::value::reflection::{
    ClassInfo, Hooks, MethodInfo, ParameterInfo, PropertyInfo, PropertyKind, Type, Visibility,
};
use serde_json::Value as Json;
use symfony_type_info::TypeIdentifier;
use symfony_type_info::class_table::{ClassKind, ClassSource, declare_with_source};

use super::ROOT;

/// `data/makers.json`.
pub static MAKERS: LazyLock<Json> = LazyLock::new(|| {
    let text = fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/data/makers.json"
    ))
    .expect("tests/data/makers.json");
    serde_json::from_str(&text).expect("JSON")
});

fn text(value: &Json) -> String {
    value.as_str().expect("a string").to_owned()
}

fn flag(value: &Json) -> bool {
    value.as_bool().expect("a boolean")
}

/// The items of a list, none for a class recorded without members.
fn list(value: &Json) -> &[Json] {
    value.as_array().map_or(&[], Vec::as_slice)
}

fn visibility(value: &Json) -> Visibility {
    match value.as_str() {
        Some("private") => Visibility::Private,
        Some("protected") => Visibility::Protected,
        _ => Visibility::Public,
    }
}

fn ty(value: &Json) -> Option<Type> {
    value.as_str().map(|ty| Type::parse(ty).expect("a type"))
}

fn property(json: &Json) -> PropertyInfo {
    let mut property =
        PropertyInfo::new(&text(&json["name"])).visibility(visibility(&json["visibility"]));
    property.class = text(&json["class"]);
    if json["set_visibility"].is_string() {
        property = property.set_visibility(visibility(&json["set_visibility"]));
    }
    if flag(&json["static"]) {
        property = property.kind(PropertyKind::Static);
    } else if flag(&json["readonly"]) {
        property = property.kind(PropertyKind::Readonly);
    }
    if flag(&json["virtual"]) {
        property = property.hooks(Hooks::Get);
    }
    property.ty = ty(&json["type"]);
    // the value itself is not recorded
    property.default = flag(&json["has_default"]).then_some(Value::Null);
    property
}

fn method(json: &Json) -> MethodInfo {
    let mut method =
        MethodInfo::new(&text(&json["name"])).visibility(visibility(&json["visibility"]));
    if flag(&json["static"]) {
        method = method.static_();
    }
    method.return_type = ty(&json["return"]);
    for json in list(&json["parameters"]) {
        let mut parameter = ParameterInfo::new(&text(&json["name"]));
        if flag(&json["optional"]) {
            parameter = parameter.optional(Value::Null);
        }
        if flag(&json["variadic"]) {
            parameter = parameter.variadic();
        }
        parameter.ty = ty(&json["type"]);
        method = method.parameter(parameter);
    }
    method.class = text(&json["class"]);
    method
}

fn declare_class(json: &Json) {
    let strings = |name: &str| list(&json[name]).iter().map(text).collect::<Vec<_>>();
    let mut info = ClassInfo::new(&text(&json["name"]));
    info.parents = strings("parents");
    info.interfaces = strings("interfaces");
    info.internal = flag(&json["internal"]);
    info.properties = list(&json["properties"]).iter().map(property).collect();
    info.parent_private_properties = list(&json["parent_private_properties"])
        .iter()
        .map(property)
        .collect();
    info.methods = list(&json["methods"]).iter().map(method).collect();

    let kind = match json["kind"].as_str() {
        Some("interface") => ClassKind::Interface,
        Some("trait") => ClassKind::Trait,
        Some("enum") => ClassKind::Enum {
            backing: json["backing"].as_str().map(|backing| match backing {
                "int" => TypeIdentifier::Int,
                _ => TypeIdentifier::String,
            }),
        },
        _ => ClassKind::Class,
    };
    let source = ClassSource {
        file_name: json["file"]
            .as_str()
            .map(|file| file.replace("ROOT", &ROOT)),
        is_abstract: flag(&json["abstract"]),
        abstract_methods: list(&json["methods"])
            .iter()
            .filter(|method| flag(&method["abstract"]))
            .map(|method| text(&method["name"]))
            .collect(),
        promoted_properties: list(&json["properties"])
            .iter()
            .filter(|property| flag(&property["promoted"]))
            .map(|property| text(&property["name"]))
            .collect(),
        ..ClassSource::default()
    };
    declare_with_source(info, kind, source);
}

/// Declares the fixture classes and the classes that they name.
pub fn declare() {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| list(&MAKERS["classes"]).iter().for_each(declare_class));
}
