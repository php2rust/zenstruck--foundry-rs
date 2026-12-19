//! `tests/Fixture/App/`: the controllers, as the program the kernel's
//! controller resolver finds ([`declare_controllers`]), and the command;
//! with their constructors ([`register_services`]). Their `#[Route]`
//! attributes come with the recorded classes.
//!
//! Upstream: zenstruck/foundry tests/Fixture/App/Command/UpdateGenericModelCommand.php tests/Fixture/App/Controller/CreateContact.php tests/Fixture/App/Controller/CreateGenericModel.php tests/Fixture/App/Controller/DeleteGenericModel.php tests/Fixture/App/Controller/HelloWorld.php tests/Fixture/App/Controller/HelloWorldController.php tests/Fixture/App/Controller/UpdateGenericModel.php

#![expect(
    clippy::disallowed_types,
    reason = "the managers are shared services (Arc), as PHP shares objects"
)]

use std::sync::Arc;

use doctrine_mongodb_bundle::services::DocumentManagerObject;
use php_value::constants::Registry;
use php_value::{Handle, PhpArray, Thrown, Value, php_array};
use php2rust_doctrine_dbal::ParameterTypes;
use php2rust_doctrine_mongodb_odm::document_manager::DocumentManager;
use php2rust_doctrine_orm::entity_manager_interface::EntityManagerInterface;
use php2rust_doctrine_orm::exception::from_dbal;
use php2rust_doctrine_orm::object::construct;
use php2rust_doctrine_orm::run_now::run_now;
use php2rust_doctrine_persistence::ObjectManager;
use symfony_console::application::SharedCommand;
use symfony_console::command::command::{Command, CommandHandler};
use symfony_console::exception::{ConsoleError, Result as ConsoleResult};
use symfony_console::input::input::Input;
use symfony_console::input::{SuggestedValues, input_argument};
use symfony_console::output::output::OutputInterface;
use symfony_dependency_injection::class_metadata::ClassRegistry;
use symfony_dependency_injection::service_object::{
    ServiceObject as DiObject, initialize_lazy_object,
};
use symfony_doctrine_bridge::form::values::ObjectManagerObject;
use symfony_http_foundation::header_bag::ResponseHeaderBag;
use symfony_http_foundation::response::Response;
use symfony_http_kernel::controller::{Controller, ControllerResult, Parameter, as_request};
use symfony_http_kernel::controller_resolver::{Class, ClassRegistry as Controllers, Method};
use symfony_http_kernel::exception::{PhpClass, PhpException, Throwable};
use symfony_http_kernel::program::{self, Program};
use symfony_http_kernel::services::argument;

use super::foundry_test::thrown;
use super::services::add;
use crate::fixture::classes::{ADDRESS, CATEGORY, CONTACT, GENERIC_ENTITY};
use crate::fixture::documents::{self, GENERIC_DOCUMENT};
use crate::fixture::{text, try_call};

const CREATE_CONTACT: &str = "Zenstruck\\Foundry\\Tests\\Fixture\\App\\Controller\\CreateContact";
const CREATE_GENERIC_MODEL: &str =
    "Zenstruck\\Foundry\\Tests\\Fixture\\App\\Controller\\CreateGenericModel";
const DELETE_GENERIC_MODEL: &str =
    "Zenstruck\\Foundry\\Tests\\Fixture\\App\\Controller\\DeleteGenericModel";
const HELLO_WORLD: &str = "Zenstruck\\Foundry\\Tests\\Fixture\\App\\Controller\\HelloWorld";
const HELLO_WORLD_CONTROLLER: &str =
    "Zenstruck\\Foundry\\Tests\\Fixture\\App\\Controller\\HelloWorldController";
const UPDATE_GENERIC_MODEL: &str =
    "Zenstruck\\Foundry\\Tests\\Fixture\\App\\Controller\\UpdateGenericModel";

/// The controllers `TestKernel::configureContainer()` registers (tagged
/// `controller.service_arguments`).
pub const CONTROLLER_SERVICES: [&str; 4] = [
    DELETE_GENERIC_MODEL,
    UPDATE_GENERIC_MODEL,
    CREATE_CONTACT,
    HELLO_WORLD,
];

/// `UpdateGenericModelCommand::class`.
pub const UPDATE_GENERIC_MODEL_COMMAND: &str =
    "Zenstruck\\Foundry\\Tests\\Fixture\\App\\Command\\UpdateGenericModelCommand";

/// `EntityManagerInterface::class`.
pub const ENTITY_MANAGER: &str = "Doctrine\\ORM\\EntityManagerInterface";
/// `DocumentManager::class`.
pub const DOCUMENT_MANAGER: &str = "Doctrine\\ODM\\MongoDB\\DocumentManager";
const REQUEST: &str = "Symfony\\Component\\HttpFoundation\\Request";

/// What a service or a controller's argument is, once created.
fn real(value: &Value) -> Result<Value, Thrown> {
    initialize_lazy_object(value).map_err(|e| thrown(&e))
}

fn type_error(expected: &str, given: &Value) -> Thrown {
    Thrown::new(
        "TypeError",
        format!("must be of type {expected}, {} given", given.debug_type()),
        0,
    )
}

/// The `EntityManagerInterface` a service is.
pub fn entity_manager(value: &Value) -> Result<Arc<dyn EntityManagerInterface>, Thrown> {
    let value = real(value)?;
    ObjectManagerObject::entity_manager_of(&value).ok_or_else(|| type_error(ENTITY_MANAGER, &value))
}

/// The same manager as an `ObjectManager`.
pub fn orm_object_manager(value: &Value) -> Result<Arc<dyn ObjectManager>, Thrown> {
    let value = real(value)?;
    ObjectManagerObject::manager_of(&value).ok_or_else(|| type_error(ENTITY_MANAGER, &value))
}

/// The `DocumentManager` a service is.
pub fn document_manager(value: &Value) -> Result<Arc<DocumentManager>, Thrown> {
    let value = real(value)?;
    DocumentManagerObject::of(&value).ok_or_else(|| type_error(DOCUMENT_MANAGER, &value))
}

fn runtime_exception(message: &str) -> Thrown {
    Thrown::new("RuntimeException", message, 0)
}

/// `int $id`: PHP converts the route's string.
fn int(value: &Value) -> i64 {
    match value {
        Value::Int(id) => *id,
        other => text(other).parse().expect("an int"),
    }
}

/// `new Response($content)`.
fn response(content: &str) -> Result<ControllerResult, Throwable> {
    let response = Response::new(Some(content), 200, ResponseHeaderBag::empty())
        .map_err(|e| Arc::new(e) as Throwable)?;
    Ok(ControllerResult::Response(Handle::new(response)))
}

/// The action `$class::$method($parameters)` with the body `body`, which
/// returns `new Response($content)` with the content `body` gives.
fn action(
    class: &str,
    method: &str,
    parameters: Vec<Parameter>,
    body: impl Fn(&[Value]) -> Result<&'static str, Thrown> + Send + Sync + 'static,
) -> Method {
    let name = format!("{class}::{method}");
    let message = format!("Non-static method {name}() cannot be called statically");
    let unbound = Controller::new(move |_| {
        Err(PhpException::new(PhpClass::Error, message.clone()).throwable())
    })
    .with_name(&name)
    .with_parameters(parameters);
    Method::new(method, unbound).with_this(move |_this, arguments| {
        let content = body(arguments).map_err(|e| Arc::new(e) as Throwable)?;
        response(content)
    })
}

/// An action on a manager (`$entityManager`, `$documentManager`) and the
/// parameters that follow it.
fn manager_parameters(manager: &str, class: &str, others: Vec<Parameter>) -> Vec<Parameter> {
    let mut parameters = vec![Parameter::new(manager).typed(class)];
    parameters.extend(others);
    parameters
}

fn orm_parameters(others: Vec<Parameter>) -> Vec<Parameter> {
    manager_parameters("entityManager", ENTITY_MANAGER, others)
}

fn mongo_parameters(others: Vec<Parameter>) -> Vec<Parameter> {
    manager_parameters("documentManager", DOCUMENT_MANAGER, others)
}

fn id_parameter() -> Parameter {
    Parameter::new("id").typed("int")
}

/// `CreateContact`.
fn create_contact() -> Class {
    let invoke = action(
        CREATE_CONTACT,
        "__invoke",
        vec![
            Parameter::new("request").typed(REQUEST),
            Parameter::new("entityManager").typed(ENTITY_MANAGER),
        ],
        |arguments| {
            let request =
                as_request(&arguments[0]).ok_or_else(|| type_error(REQUEST, &arguments[0]))?;
            let entity_manager = orm_object_manager(&arguments[1])?;
            let category_id = request
                .with_mut(|request| request.query().get_int("category_id", 0))
                .map_err(|e| runtime_exception(&e.to_string()))?;
            let category = entity_manager
                .find(CATEGORY, &Value::Int(category_id))?
                .ok_or_else(|| {
                    Thrown::new(
                        "Webmozart\\Assert\\InvalidArgumentException",
                        "Expected a value other than null.",
                        0,
                    )
                })?;

            let address = construct(ADDRESS, &[Value::from("city")])?;
            entity_manager.persist(&address)?;

            let contact = construct(CONTACT, &[Value::from("name"), Value::Object(address)])?;
            entity_manager.persist(&contact)?;

            try_call(&contact, "setCategory", &[Value::Object(category)])?;

            entity_manager.flush()?;

            Ok("")
        },
    );
    Class::new(CREATE_CONTACT)
        .with_method(invoke)
        .with_method(hello_world(CREATE_CONTACT))
}

/// `public function index(): Response { return new Response('Hello
/// World'); }`.
fn hello_world(class: &str) -> Method {
    action(class, "index", Vec::new(), |_| Ok("Hello World"))
}

/// `CreateGenericModel`.
fn create_generic_model() -> Class {
    let value = || Parameter::new("value").typed("string");
    Class::new(CREATE_GENERIC_MODEL)
        .with_method(action(
            CREATE_GENERIC_MODEL,
            "ormCreate",
            orm_parameters(vec![value()]),
            |arguments| {
                let entity_manager = orm_object_manager(&arguments[0])?;
                entity_manager.persist(&construct(GENERIC_ENTITY, &arguments[1..])?)?;
                entity_manager.flush()?;
                Ok("")
            },
        ))
        .with_method(action(
            CREATE_GENERIC_MODEL,
            "mongoCreate",
            mongo_parameters(vec![value()]),
            |arguments| {
                let document_manager = document_manager(&arguments[0])?;
                document_manager
                    .persist(&documents::construct(GENERIC_DOCUMENT, &arguments[1..]))?;
                document_manager.flush()?;
                Ok("")
            },
        ))
}

/// `DeleteGenericModel`.
fn delete_generic_model() -> Class {
    Class::new(DELETE_GENERIC_MODEL)
        .with_method(action(
            DELETE_GENERIC_MODEL,
            "ormDelete",
            orm_parameters(vec![id_parameter()]),
            |arguments| {
                let entity_manager = orm_object_manager(&arguments[0])?;
                let generic_entity = entity_manager
                    .find(GENERIC_ENTITY, &arguments[1])?
                    .ok_or_else(|| runtime_exception("Entity not found"))?;
                entity_manager.remove(&generic_entity)?;
                entity_manager.flush()?;
                Ok("")
            },
        ))
        .with_method(action(
            DELETE_GENERIC_MODEL,
            "mongoDelete",
            mongo_parameters(vec![id_parameter()]),
            |arguments| {
                let document_manager = document_manager(&arguments[0])?;
                let generic_document = document_manager
                    .find(GENERIC_DOCUMENT, &arguments[1])?
                    .ok_or_else(|| runtime_exception("Document not found"))?;
                document_manager.remove(&generic_document)?;
                document_manager.flush()?;
                Ok("")
            },
        ))
        .with_method(action(
            DELETE_GENERIC_MODEL,
            "ormDbDelete",
            orm_parameters(vec![id_parameter()]),
            |arguments| {
                let entity_manager = entity_manager(&arguments[0])?;
                let criteria = php_array!["id" => int(&arguments[1])];
                run_now(async {
                    entity_manager
                        .get_connection()
                        .delete("generic_entity", &criteria, &ParameterTypes::new())
                        .await
                        .map_err(|e| from_dbal(&e))
                })?;
                Ok("")
            },
        ))
        .with_method(action(
            DELETE_GENERIC_MODEL,
            "mongoDbDelete",
            mongo_parameters(vec![id_parameter()]),
            |arguments| {
                let filter = php_array!["_id" => int(&arguments[1])];
                document_manager(&arguments[0])?
                    .get_document_collection(GENERIC_DOCUMENT)?
                    .delete_one(&Value::Array(filter), &PhpArray::new())?;
                Ok("")
            },
        ))
}

/// `UpdateGenericModel`.
fn update_generic_model() -> Class {
    let parameters = || {
        vec![
            id_parameter(),
            Parameter::new("newValue")
                .typed("string")
                .with_default(Value::from("foo")),
        ]
    };
    Class::new(UPDATE_GENERIC_MODEL)
        .with_method(action(
            UPDATE_GENERIC_MODEL,
            "ormUpdate",
            orm_parameters(parameters()),
            |arguments| {
                let entity_manager = orm_object_manager(&arguments[0])?;
                if let Some(entity) = entity_manager.find(GENERIC_ENTITY, &arguments[1])? {
                    try_call(&entity, "setProp1", &arguments[2..])?;
                }
                entity_manager.flush()?;
                Ok("")
            },
        ))
        .with_method(action(
            UPDATE_GENERIC_MODEL,
            "mongoUpdate",
            manager_parameters("entityManager", DOCUMENT_MANAGER, parameters()),
            |arguments| {
                let document_manager = document_manager(&arguments[0])?;
                if let Some(document) = document_manager.find(GENERIC_DOCUMENT, &arguments[1])? {
                    try_call(&document, "setProp1", &arguments[2..])?;
                }
                document_manager.flush()?;
                Ok("")
            },
        ))
}

/// Declares the controllers as this thread's program.
pub fn declare_controllers() {
    let mut controllers = Controllers::new();
    for class in [
        create_contact(),
        create_generic_model(),
        delete_generic_model(),
        Class::new(HELLO_WORLD).with_method(hello_world(HELLO_WORLD)),
        Class::new(HELLO_WORLD_CONTROLLER).with_method(hello_world(HELLO_WORLD_CONTROLLER)),
        update_generic_model(),
    ] {
        controllers.declare_class(class).expect("a new class");
    }
    program::declare(Program::new(controllers, Registry::default()));
}

/// Adds the constructors of the controllers and of the command.
pub fn register_services(registry: &mut ClassRegistry) {
    for class in [
        CREATE_CONTACT,
        CREATE_GENERIC_MODEL,
        DELETE_GENERIC_MODEL,
        HELLO_WORLD,
        HELLO_WORLD_CONTROLLER,
        UPDATE_GENERIC_MODEL,
    ] {
        add(registry, class, move |_| {
            Ok(DiObject::new(class).into_value())
        });
    }
    add(registry, UPDATE_GENERIC_MODEL_COMMAND, |arguments| {
        let container = argument(arguments, 0, "container");
        let command = Command::with_handler(UpdateGenericModelCommand { container }, None)
            .expect("the command's arguments are valid");
        Ok(SharedCommand::new(command).to_value())
    });
}

/// `#[AsCommand(name: 'foundry:test:update-generic-model')]
/// UpdateGenericModelCommand`.
#[derive(Debug)]
struct UpdateGenericModelCommand {
    container: Value,
}

impl UpdateGenericModelCommand {
    /// `$this->container->get($id)`.
    fn get(&self, id: &str) -> Result<Value, Thrown> {
        try_call_service(&self.container, id)
    }

    fn update(&self, dbms: &str, id: &Value) -> Result<(), Thrown> {
        let set_prop1 = |object: Option<_>| {
            let object = object.ok_or_else(|| runtime_exception("object not found"))?;
            try_call(&object, "setProp1", &[Value::from("foo")])
        };
        match dbms {
            "orm" => {
                let entity_manager = orm_object_manager(&self.get("doctrine.orm.entity_manager")?)?;
                set_prop1(entity_manager.find(GENERIC_ENTITY, id)?)?;
                entity_manager.flush()
            }
            "mongo" => {
                let document_manager =
                    document_manager(&self.get("doctrine_mongodb.odm.document_manager")?)?;
                set_prop1(document_manager.find(GENERIC_DOCUMENT, id)?)?;
                document_manager.flush()
            }
            _ => Err(runtime_exception("Invalid dbms")),
        }
    }
}

/// `$container->get($id)`.
fn try_call_service(container: &Value, id: &str) -> Result<Value, Thrown> {
    container
        .as_object()
        .and_then(|container| container.call_method("get", &[Value::from(id)]))
        .unwrap_or_else(|| Err(runtime_exception("The container has no method get().")))
}

impl CommandHandler for UpdateGenericModelCommand {
    fn class(&self) -> &str {
        UPDATE_GENERIC_MODEL_COMMAND
    }

    fn configure(&mut self, command: &mut Command) -> ConsoleResult<()> {
        command.set_name("foundry:test:update-generic-model")?;
        for argument in ["dbms", "id"] {
            command.add_argument(
                argument,
                Some(input_argument::REQUIRED),
                "",
                Value::Null,
                SuggestedValues::None,
            )?;
        }
        Ok(())
    }

    fn execute(
        &mut self,
        _command: &mut Command,
        input: &mut Input,
        _output: &mut dyn OutputInterface,
    ) -> ConsoleResult<i64> {
        let dbms = text(&input.get_argument("dbms")?);
        let id = input.get_argument("id")?;
        self.update(&dbms, &id).map_err(ConsoleError::Thrown)?;

        Ok(0)
    }
}
