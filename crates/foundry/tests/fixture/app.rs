//! `tests/Fixture/App/`: the controllers and the command of the test
//! kernel, on Doctrine ORM (their MongoDB actions are not ported).
//!
//! `HelloWorldController` is not ported: upstream's kernel does not
//! register it as a service, and no test asks for its route.
//!
//! Upstream: zenstruck/foundry tests/Fixture/App/Controller/CreateContact.php tests/Fixture/App/Controller/DeleteGenericModel.php tests/Fixture/App/Controller/HelloWorld.php tests/Fixture/App/Controller/UpdateGenericModel.php tests/Fixture/App/Command/UpdateGenericModelCommand.php

#![expect(
    clippy::disallowed_types,
    reason = "Doctrine's entity manager is a shared object (Arc), as PHP shares objects"
)]

use std::collections::BTreeMap;
use std::fmt::Display;
use std::sync::Arc;

use php2rs_compatibility_tools::value::constants::Registry;
use php2rs_compatibility_tools::value::ops::to_int;
use php2rs_compatibility_tools::value::{Handle, Object, Thrown, Value, php_array};
use php2rs_doctrine_orm::entity_manager_interface::EntityManagerInterface;
use php2rs_doctrine_orm::exception::from_dbal;
use php2rs_doctrine_orm::object::construct;
use php2rs_doctrine_orm::run_now::run_now;
use symfony_config::Error as ConfigError;
use symfony_console::command::command::{Command, CommandHandler};
use symfony_console::exception::{ConsoleError, Result as ConsoleResult};
use symfony_console::input::input::Input;
use symfony_console::input::{SuggestedValues, input_argument};
use symfony_console::output::output::OutputInterface;
use symfony_dependency_injection::container_builder::container_handle_of;
use symfony_dependency_injection::container_interface::{ContainerInterface, InvalidBehavior};
use symfony_doctrine_bridge::form::values::ObjectManagerObject;
use symfony_http_foundation::header_bag::ResponseHeaderBag;
use symfony_http_foundation::response::Response;
use symfony_http_kernel::controller::{Controller, ControllerResult, Parameter, as_request};
use symfony_http_kernel::controller_resolver::{Class, ClassRegistry, Method};
use symfony_http_kernel::exception::{PhpClass, PhpException, Throwable};
use symfony_http_kernel::program::Program;
use symfony_routing::loader::configurator::RoutingConfigurator;
use symfony_routing::loader::configurator::traits::{AddTrait as _, RouteTrait as _};

use super::classes::{ADDRESS, CATEGORY, CONTACT, GENERIC_ENTITY};
use super::{call, s, text};

/// `CreateContact::class`.
pub const CREATE_CONTACT: &str =
    "Zenstruck\\Foundry\\Tests\\Fixture\\App\\Controller\\CreateContact";
/// `DeleteGenericModel::class`.
pub const DELETE_GENERIC_MODEL: &str =
    "Zenstruck\\Foundry\\Tests\\Fixture\\App\\Controller\\DeleteGenericModel";
/// `HelloWorld::class`.
pub const HELLO_WORLD: &str = "Zenstruck\\Foundry\\Tests\\Fixture\\App\\Controller\\HelloWorld";
/// `UpdateGenericModel::class`.
pub const UPDATE_GENERIC_MODEL: &str =
    "Zenstruck\\Foundry\\Tests\\Fixture\\App\\Controller\\UpdateGenericModel";
/// `UpdateGenericModelCommand::class`.
pub const UPDATE_GENERIC_MODEL_COMMAND: &str =
    "Zenstruck\\Foundry\\Tests\\Fixture\\App\\Command\\UpdateGenericModelCommand";

const ENTITY_MANAGER_INTERFACE: &str = "Doctrine\\ORM\\EntityManagerInterface";
const REQUEST: &str = "Symfony\\Component\\HttpFoundation\\Request";

/// What an action returns.
type ActionResult = Result<ControllerResult, Throwable>;

/// A PHP exception of a failed step.
fn thrown(error: impl Display) -> Throwable {
    PhpException::new(PhpClass::RuntimeException, error.to_string()).throwable()
}

/// A thrown error's text.
fn error(e: &Thrown) -> Throwable {
    thrown(format!("{}: {}", e.class, e.message.to_string_lossy()))
}

/// `new Response($content)`.
fn response(content: Option<&str>) -> ActionResult {
    let response = Response::new(content, 200, ResponseHeaderBag::empty()).map_err(thrown)?;
    Ok(ControllerResult::Response(Handle::new(response)))
}

/// The `EntityManagerInterface` argument at `index`.
fn entity_manager(
    arguments: &[Value],
    index: usize,
) -> Result<Arc<dyn EntityManagerInterface>, Throwable> {
    arguments
        .get(index)
        .and_then(ObjectManagerObject::entity_manager_of)
        .ok_or_else(|| thrown("The entity manager argument is missing."))
}

/// The `int $id` argument at `index`.
fn id(arguments: &[Value], index: usize) -> Value {
    Value::from(arguments.get(index).map_or(0, to_int))
}

/// `$entityManager->find($class, $id)`.
fn find(
    em: &dyn EntityManagerInterface,
    class: &str,
    id: &Value,
) -> Result<Option<Object>, Throwable> {
    em.as_object_manager()
        .find(class, id)
        .map_err(|e| error(&e))
}

/// `$entityManager->flush()`.
fn flush(em: &dyn EntityManagerInterface) -> Result<(), Throwable> {
    run_now(em.flush()).map_err(|e| error(&e))
}

/// `CreateContact::__invoke($request, $entityManager)`.
fn create_contact(_: &Value, arguments: &[Value]) -> ActionResult {
    let request = arguments
        .first()
        .and_then(as_request)
        .ok_or_else(|| thrown("The request argument is missing."))?;
    let em = entity_manager(arguments, 1)?;
    let category_id = request
        .with(|request| request.query().get_int("category_id", 0))
        .map_err(thrown)?;
    let category = find(&*em, CATEGORY, &Value::from(category_id))?
        .ok_or_else(|| thrown("Expected a value other than null."))?;

    let new = |class: &str, arguments: &[Value]| construct(class, arguments).map_err(|e| error(&e));
    let address = new(ADDRESS, &[s("city")])?;
    em.persist(&address).map_err(|e| error(&e))?;

    let contact = new(CONTACT, &[s("name"), Value::Object(address)])?;
    em.persist(&contact).map_err(|e| error(&e))?;

    call(&contact, "setCategory", &[Value::Object(category)]);

    flush(&*em)?;

    response(None)
}

/// `HelloWorld::index()` and `CreateContact::index()`.
fn hello_world(_: &Value, _: &[Value]) -> ActionResult {
    response(Some("Hello World"))
}

/// `DeleteGenericModel::ormDelete($entityManager, $id)`.
fn orm_delete(_: &Value, arguments: &[Value]) -> ActionResult {
    let em = entity_manager(arguments, 0)?;
    let entity =
        find(&*em, GENERIC_ENTITY, &id(arguments, 1))?.ok_or_else(|| thrown("Entity not found"))?;
    run_now(em.remove(&entity)).map_err(|e| error(&e))?;
    flush(&*em)?;

    response(None)
}

/// `DeleteGenericModel::ormDbDelete($entityManager, $id)`.
fn orm_db_delete(_: &Value, arguments: &[Value]) -> ActionResult {
    let em = entity_manager(arguments, 0)?;
    let criteria = php_array!["id" => id(arguments, 1)];
    run_now(async {
        em.get_connection()
            .delete("generic_entity", &criteria, &BTreeMap::new())
            .await
            .map_err(|e| from_dbal(&e))
    })
    .map_err(|e| error(&e))?;

    response(None)
}

/// `UpdateGenericModel::ormUpdate($entityManager, $id, $newValue)`.
fn orm_update(_: &Value, arguments: &[Value]) -> ActionResult {
    let em = entity_manager(arguments, 0)?;
    if let Some(entity) = find(&*em, GENERIC_ENTITY, &id(arguments, 1))? {
        let new_value = arguments.get(2).cloned().unwrap_or_else(|| s("foo"));
        call(&entity, "setProp1", &[new_value]);
    }
    flush(&*em)?;

    response(None)
}

/// The action `method` of `class`.
fn action(
    class: &str,
    method: &str,
    parameters: impl IntoIterator<Item = Parameter>,
    body: fn(&Value, &[Value]) -> ActionResult,
) -> Method {
    let name = format!("{class}::{method}");
    let message = format!("Non-static method {name}() cannot be called statically");
    let unbound = Controller::new(move |_| {
        Err(PhpException::new(PhpClass::Error, message.clone()).throwable())
    })
    .with_name(&name)
    .with_parameters(parameters);
    Method::new(method, unbound).with_this(body)
}

/// The program the controllers are.
pub fn program() -> Program {
    let em = || Parameter::new("entityManager").typed(ENTITY_MANAGER_INTERFACE);
    let id = || Parameter::new("id").typed("int");
    let mut classes = ClassRegistry::new();
    for class in [
        Class::new(CREATE_CONTACT)
            .with_method(action(
                CREATE_CONTACT,
                "__invoke",
                [Parameter::new("request").typed(REQUEST), em()],
                create_contact,
            ))
            .with_method(action(CREATE_CONTACT, "index", [], hello_world)),
        Class::new(DELETE_GENERIC_MODEL)
            .with_method(action(
                DELETE_GENERIC_MODEL,
                "ormDelete",
                [em(), id()],
                orm_delete,
            ))
            .with_method(action(
                DELETE_GENERIC_MODEL,
                "ormDbDelete",
                [em(), id()],
                orm_db_delete,
            )),
        Class::new(HELLO_WORLD).with_method(action(HELLO_WORLD, "index", [], hello_world)),
        Class::new(UPDATE_GENERIC_MODEL).with_method(action(
            UPDATE_GENERIC_MODEL,
            "ormUpdate",
            [
                em(),
                id(),
                Parameter::new("newValue")
                    .typed("string")
                    .with_default(s("foo")),
            ],
            orm_update,
        )),
    ] {
        classes.declare_class(class).expect("a controller class");
    }
    Program::new(classes, Registry::default())
}

/// The `#[Route]` attributes of the controllers, in the order of their
/// files.
pub fn routes(routes: &RoutingConfigurator) -> Result<(), ConfigError> {
    routes
        .add("create_contact", "/orm/contacts")?
        .controller(CREATE_CONTACT)?
        .methods(&["POST"])?;
    for (name, path, controller) in [
        (
            "create_contact_index",
            "/hello-world",
            (CREATE_CONTACT, "index"),
        ),
        (
            "orm_delete",
            "/orm/delete/{id}",
            (DELETE_GENERIC_MODEL, "ormDelete"),
        ),
        (
            "orm_db_delete",
            "/orm/db/delete/{id}",
            (DELETE_GENERIC_MODEL, "ormDbDelete"),
        ),
        ("hello_world", "/hello-world", (HELLO_WORLD, "index")),
    ] {
        let (class, method) = controller;
        routes
            .add(name, path)?
            .controller(format!("{class}::{method}"))?;
    }
    routes
        .add("orm_update", "/orm/update/{id}/{newValue}")?
        .controller(format!("{UPDATE_GENERIC_MODEL}::ormUpdate"))?
        // the attribute loader reads the parameter's default
        .defaults(&php_array!["newValue" => "foo"])?;
    Ok(())
}

/// `UpdateGenericModelCommand`.
struct UpdateGenericModelCommand {
    container: Arc<dyn ContainerInterface>,
}

/// `new UpdateGenericModelCommand($container)`.
pub fn update_generic_model_command(container: &Value) -> ConsoleResult<Command> {
    let container = container_handle_of(container)
        .ok_or_else(|| ConsoleError::Logic("$container is not a container".to_owned()))?;
    Command::with_handler(UpdateGenericModelCommand { container }, None)
}

impl CommandHandler for UpdateGenericModelCommand {
    fn class(&self) -> &str {
        UPDATE_GENERIC_MODEL_COMMAND
    }

    fn configure(&mut self, command: &mut Command) -> ConsoleResult<()> {
        // #[AsCommand(name: 'foundry:test:update-generic-model')]
        command.set_name("foundry:test:update-generic-model")?;
        for name in ["dbms", "id"] {
            command.add_argument(
                name,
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
        let runtime =
            |message: &str| ConsoleError::Thrown(Thrown::new("RuntimeException", message, 0));
        if text(&input.get_argument("dbms")?) != "orm" {
            return Err(runtime("Invalid dbms"));
        }
        let em = self
            .container
            .get("doctrine.orm.entity_manager", InvalidBehavior::Exception)
            .map_err(|e| runtime(&e.message()))?
            .as_ref()
            .and_then(ObjectManagerObject::entity_manager_of)
            .ok_or_else(|| runtime("no entity manager"))?;

        let object = em
            .as_object_manager()
            .find(GENERIC_ENTITY, &input.get_argument("id")?)
            .map_err(ConsoleError::Thrown)?
            .ok_or_else(|| runtime("object not found"))?;
        call(&object, "setProp1", &[s("foo")]);
        run_now(em.flush()).map_err(ConsoleError::Thrown)?;

        Ok(0)
    }
}
