//! PHP's classes as the makers read them: `class_exists()`, `is_a()` and
//! `\ReflectionClass`, answered by the container's class registry.
//!
//! symfony/property-info's `ReflectionExtractor` finds a class in
//! `symfony-type-info`'s class table: [`Classes::reflection_class()`]
//! declares there the classes it describes.
//!
//! Upstream: none

#![expect(
    clippy::disallowed_types,
    reason = "the container shares its class registry (Arc)"
)]

use std::sync::Arc;

use php_value::reflection::{
    Binding, ClassInfo, MethodInfo, ParameterInfo, ParameterKind, PropertyInfo, PropertyKind, Type,
    Visibility,
};
use symfony_dependency_injection::class_metadata::{
    ClassKind, ClassMetadata, ClassRegistry, MethodMetadata, ParameterMetadata, PropertyMetadata,
    Visibility as DeclaredVisibility,
};
use symfony_type_info::class_table::{
    self, ClassEntry, ClassKind as EntryKind, ClassSource as EntrySource,
};

/// The classes of the application.
#[derive(Debug, Clone)]
pub struct Classes(Arc<ClassRegistry>);

impl Classes {
    /// The classes of a container.
    #[must_use]
    pub const fn new(registry: Arc<ClassRegistry>) -> Self {
        Self(registry)
    }

    /// `\class_exists($class)`.
    #[must_use]
    pub fn class_exists(&self, class: &str) -> bool {
        self.kind(class)
            .is_some_and(|kind| matches!(kind, ClassKind::Class | ClassKind::Enum))
    }

    /// `\enum_exists($enum)`.
    #[must_use]
    pub fn enum_exists(&self, class: &str) -> bool {
        self.kind(class) == Some(ClassKind::Enum)
    }

    fn kind(&self, class: &str) -> Option<ClassKind> {
        self.0.class(class).map(|metadata| metadata.kind)
    }

    /// `\is_a($class, $parent, allow_string: true)`.
    #[must_use]
    pub fn is_a(&self, class: &str, parent: &str) -> bool {
        self.0.is_a(class, parent)
    }

    /// `new \ReflectionClass($class)`, `None` where PHP throws a
    /// `\ReflectionException`.
    #[must_use]
    pub fn reflection_class(&self, class: &str) -> Option<Arc<ClassEntry>> {
        let metadata = self.0.reflect(class).ok().flatten()?;
        let entry = self.entry(&metadata);
        if !class_table::exists(&entry.info.name) {
            class_table::declare_with_source(entry.info.clone(), entry.kind, entry.source.clone());
        }
        Some(Arc::new(entry))
    }

    fn entry(&self, metadata: &ClassMetadata) -> ClassEntry {
        ClassEntry {
            info: self.class_info(metadata),
            kind: match metadata.kind {
                ClassKind::Class => EntryKind::Class,
                ClassKind::Interface => EntryKind::Interface,
                ClassKind::Trait => EntryKind::Trait,
                ClassKind::Enum => EntryKind::Enum { backing: None },
            },
            source: EntrySource {
                file_name: metadata.file.clone(),
                traits: metadata.traits.clone(),
                doc_comment: metadata.doc_comment.clone(),
                is_abstract: metadata.is_abstract,
                ..EntrySource::default()
            },
        }
    }

    /// The class with what it inherits. The registry's `reflect()` followed
    /// the parents to the end, so they make no cycle.
    fn class_info(&self, metadata: &ClassMetadata) -> ClassInfo {
        let mut info = ClassInfo::new(&metadata.name);
        info.internal = metadata.is_internal;
        info.interfaces = self.0.interface_names(metadata);
        for method in &metadata.methods {
            info = info.method(method_info(method));
        }
        for property in &metadata.properties {
            info = info.property(property_info(property));
        }
        match metadata
            .parent
            .as_deref()
            .and_then(|parent| self.0.class(parent))
        {
            Some(parent) => info.extends(&self.class_info(&parent)),
            None => info,
        }
    }
}

/// `$class->isInstantiable()`.
#[must_use]
pub fn is_instantiable(class: &ClassEntry) -> bool {
    class.kind == EntryKind::Class
        && !class.source.is_abstract
        && class
            .info
            .constructor()
            .is_none_or(|constructor| constructor.visibility == Visibility::Public)
}

const fn visibility(visibility: DeclaredVisibility) -> Visibility {
    match visibility {
        DeclaredVisibility::Public => Visibility::Public,
        DeclaredVisibility::Protected => Visibility::Protected,
        DeclaredVisibility::Private => Visibility::Private,
    }
}

fn declared_type(type_: Option<&str>) -> Option<Type> {
    type_.and_then(|type_| Type::parse(type_).ok())
}

fn method_info(method: &MethodMetadata) -> MethodInfo {
    let mut info = MethodInfo::new(&method.name).visibility(visibility(method.visibility));
    if method.is_static {
        info.binding = Binding::Static;
    }
    info.parameters = method.parameters.iter().map(parameter_info).collect();
    info.return_type = declared_type(method.return_type.as_deref());
    info
}

fn parameter_info(parameter: &ParameterMetadata) -> ParameterInfo {
    ParameterInfo {
        name: parameter.name.clone(),
        ty: declared_type(parameter.type_.as_deref()),
        kind: if parameter.is_variadic {
            ParameterKind::Variadic
        } else if parameter.is_optional || parameter.default.is_some() {
            ParameterKind::Optional
        } else {
            ParameterKind::Required
        },
        default: parameter.default.clone(),
    }
}

fn property_info(property: &PropertyMetadata) -> PropertyInfo {
    let mut info = PropertyInfo::new(&property.name).visibility(visibility(property.visibility));
    info.set_visibility = property.set_visibility.map(visibility);
    info.kind = if property.is_static {
        PropertyKind::Static
    } else if property.is_readonly {
        PropertyKind::Readonly
    } else {
        PropertyKind::Instance
    };
    info.ty = declared_type(property.type_.as_deref());
    info.default.clone_from(&property.default);
    info
}
